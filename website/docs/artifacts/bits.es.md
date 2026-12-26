# Trabajos BITS { #bits-jobs }

## Qué registra la cola { #what-the-queue-records }

El Background Intelligent Transfer Service (BITS) descarga y sube archivos en segundo plano en nombre de los
programas: lo usan Windows Update, Microsoft Edge, Defender y muchos otros programas, al igual que `bitsadmin` y
`Start-BitsTransfer` de PowerShell. Cada transferencia es un **trabajo** con uno o varios **archivos**. BITS guarda su
cola en una base de datos ESE, `qmgr.db`: una fila por trabajo en la tabla `Jobs` y una por archivo en la tabla
`Files`, cada una con un GUID y un registro binario.

Un trabajo contiene su nombre, su descripción, su tipo (descarga, subida o subida con respuesta), su estado, su
prioridad, el SID de su propietario, el programa que lo creó, una línea de comandos de notificación opcional que BITS
ejecuta con la cuenta del propietario cuando el trabajo termina o falla, la configuración de proxy, los errores, la
configuración de reintentos y tres horas: cuándo se creó el trabajo, cuándo se modificó por última vez y cuándo
terminó de transferirse. Un archivo contiene su URL, su ruta local, el nombre del archivo temporal, sus tamaños, sus
intervalos de bytes y la hora del archivo en su origen.

Los atacantes usan BITS para descargar herramientas y para volver a ejecutar un programa más adelante: la línea de
comandos de notificación se ejecuta cada vez que el trabajo termina o falla, y un trabajo puede esperar días
(MITRE ATT&CK [T1197](https://attack.mitre.org/techniques/T1197/)).

<span class="evidence-strength">Mejor conclusión:</span> un programa que se ejecutaba con la cuenta del propietario
puso en cola la transferencia del archivo a la hora de creación y, en el último guardado, BITS tenía el estado, los
tamaños y el error que se muestran. Una línea de comandos de notificación de un trabajo actual se ejecutará cuando el
trabajo termine. La cola no registra si el programa de notificación ya se ha ejecutado.

## Ubicación y recopilación { #location-and-collection }

```text
C:\ProgramData\Microsoft\Network\Downloader\qmgr.db
C:\ProgramData\Microsoft\Network\Downloader\edb.log, edb00001.log, ..., edb.chk, edbres*.jrs
```

Recopile toda la carpeta `Downloader`. BITS mantiene abierta la base de datos, por lo que una copia de un equipo en
ejecución suele estar sucia (dirty): sus cambios más recientes solo están en los registros de transacciones
(`edb*.log`) y en el archivo de punto de control (`edb.chk`) que están a su lado. `parse-ese bits` los reproduce en
memoria, como hace todo comando `parse-ese`; consulte [Reproducción de registros de ESE](../commands/ese-recover.md).
La entrada de directorio y `auto-parse` encuentran todos los archivos `qmgr.db`, y la preparación de imágenes de disco
copia los registros junto con ellos.

Windows Vista a 8.1 (y Server 2008 a 2012 R2) guardaban la cola en `qmgr0.dat` y `qmgr1.dat`, con otro formato.
`parse-ese bits` todavía no los lee: una búsqueda en un directorio los indica como no leídos y continúa.

## Precauciones para el analista { #analyst-cautions }

- **Los trabajos terminados salen de la cola.** Un trabajo se elimina cuando el programa que lo creó lo completa o
  lo cancela, por lo que los trabajos actuales son los que siguen esperando, fallando o suspendidos, o los que se han
  transferido pero aún no se han confirmado. Las versiones anteriores de los trabajos y los registros de trabajos
  eliminados pueden permanecer en el archivo de la base de datos: Juntei los recupera (carving) y los escribe como
  registros `Carved`.
- **El estado es el del último guardado.** BITS escribe un trabajo cuando cambia su estado, no con cada cambio de una
  propiedad: una descripción nueva puede faltar hasta un guardado posterior. Un trabajo con un error transitorio se
  guardó como `Queued` en las pruebas, por lo que es posible que el estado de error transitorio no aparezca nunca.
- **La mayoría de los trabajos son legítimos.** Windows Update, Edge y otros actualizadores usan BITS a diario. Busque
  líneas de comandos de notificación, trabajos creados por `bitsadmin.exe` o `powershell.exe`, URL que apuntan a
  direcciones IP o a hosts desconocidos y rutas locales en carpetas de usuario, `Temp` o `ProgramData`.
- **El propietario es un SID.** Juntei indica en `User` el nombre de las cuentas conocidas (SYSTEM, LOCAL SERVICE,
  NETWORK SERVICE). Busque los demás SID en la SAM, en la clave `ProfileList` o en Active Directory. La línea de
  comandos de notificación se ejecuta con la cuenta del propietario.
- **El creador es el primer programa.** `CreatorProgram` es el programa que creó el trabajo; no se registra ningún
  programa que lo haya modificado después.
- **Un registro recuperado por carving es una versión, no el trabajo.** Un trabajo recuperado por carving muestra los
  campos y las horas de esa versión, y enumera los GUID de los archivos que tenía en ese momento. Juntei nunca lo
  relaciona con archivos por GUID: compare a mano los valores de `FileID` y contrástelo con el trabajo actual que
  tenga el mismo `JobID`.
- **El espacio libre contiene registros de otros programas.** Son habituales los registros de archivos recuperados
  por carving sin trabajo, como los de antiguas actualizaciones de Edge. Indican que se transfirió un archivo, pero no
  cuándo.
- **Los encabezados personalizados están cifrados.** BITS protege con DPAPI los encabezados HTTP personalizados de un
  trabajo; `CustomHeaders` solo indica si el trabajo los tiene.
- **La hora de origen es la del servidor.** `SourceFileTime` es la hora que dio el servidor para un archivo descargado,
  o la hora de la última escritura del archivo local en una subida. No refleja actividad en este equipo.
- **Las horas están en UTC.** Todas las horas son valores FILETIME en UTC.
- **Probado en Windows 11.** La estructura de los registros no está documentada. Se dedujo y se comprobó en Windows 11
  (compilación 26300). Si un campo tiene otra disposición en otra versión, se detiene la lectura de ese registro, que
  conserva lo que se leyó e indica en `Problems` dónde se detuvo.

## Análisis con Juntei { #parse-with-juntei }

```text
Usage: juntei parse-ese bits <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find qmgr.db files
  -f, --file <FILE>      Parse one qmgr.db
      --no-log-replay    Read a dirty qmgr.db as it is

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json, or jsonl
  -C, --clobber             Overwrite an existing output
```

```bash
juntei parse-ese bits -d evidence/ -o bits.csv
juntei parse-ese bits -f qmgr.db -t jsonl | jq 'select(.NotifyCommandLine != null)'
juntei parse-ese bits -f qmgr.db -t jsonl | jq 'select(.Record == "Current") | {JobName, State, RemoteName, LocalName}'
```

Use `-o` para guardar el archivo en CSV, el formato predeterminado. Sin archivo de salida, `-t json`
o `-t jsonl` envían los registros a la salida estándar. En los demás casos se resumen los trabajos y
archivos actuales y recuperados, los trabajos actuales por estado y propietario y los primeros 20
comandos de notificación distintos. Use `-C` para reemplazar un informe. Juntei protege las bases de
datos de entrada, sus registros de transacciones y las colas antiguas encontradas al buscar en
directorios. Si no se lee ningún registro, se conserva el informe anterior.

Juntei escribe un registro por cada archivo de cada trabajo, con los campos del trabajo repetidos, y un registro para
un trabajo sin archivos. Primero van los trabajos actuales, en el orden de la tabla, con sus archivos en el orden en
que los enumera el trabajo; después, los trabajos recuperados por carving en el orden en que aparecen en el archivo
de la base de datos, los archivos actuales que ningún trabajo enumera y los archivos recuperados por carving en el
orden en que aparecen en el archivo de la base de datos.
Cada registro distinto recuperado por carving se escribe una sola vez, y se omiten las copias de un registro actual.
Los daños no detienen la ejecución: un registro que no se puede leer hasta el final conserva lo que se leyó, y
`Problems` indica dónde se detuvo la lectura.

## Campos de salida { #output-fields }

| Campo | Interpretación |
|---|---|
| `CreationTime` | Cuándo se creó el trabajo (UTC, RFC 3339). |
| `ModificationTime` | Cuándo se modificó el trabajo por última vez (UTC). |
| `TransferCompletionTime` | Cuándo terminaron de transferirse todos los archivos del trabajo (UTC). Vacío hasta entonces. |
| `JobName` | El nombre para mostrar del trabajo, tal como lo definió el programa. |
| `Description` | La descripción del trabajo. |
| `JobID` | El GUID del trabajo, tal como lo muestra `bitsadmin`. |
| `JobType` | `Download`, `Upload` o `UploadReply`. |
| `State` | `Queued`, `Connecting`, `Transferring`, `Suspended`, `Error`, `TransientError`, `Transferred`, `Acknowledged` o `Cancelled`. |
| `Priority` | `Foreground`, `High`, `Normal` o `Low`. |
| `OwnerSID` | El SID del propietario del trabajo. |
| `User` | El nombre del propietario, para un SID conocido. |
| `OwnerIntegrity` | El nivel de integridad que BITS registró para el token del propietario: `Low`, `Medium`, `High`, `System` y otros, o el RID en hexadecimal. |
| `OwnerElevated` | Si el token del propietario estaba elevado. |
| `CreatorProgram` | El programa que creó el trabajo. |
| `NotifyCommandLine` | El comando que BITS ejecuta cuando el trabajo termina o falla. BITS suele guardar de nuevo el programa al principio de los parámetros: en ese caso, contiene solo los parámetros; si no, el programa seguido de los parámetros. |
| `NotifyProgram`, `NotifyParameters` | El programa de notificación y sus parámetros, tal como están guardados. |
| `NotifyFlags` | Cuándo notifica el trabajo: `JobTransferred`, `JobError`, `Disable`, `JobModification`, `FileTransferred`, `FileRangesTransferred` o `None`. |
| `FileCount` | Cuántos archivos enumera el trabajo. |
| `FileIndex` | La posición del archivo en la lista del trabajo, empezando por 1. |
| `FileID` | El GUID del archivo. En un archivo recuperado por carving, solo cuando sigue existiendo la fila de la base de datos que lo rodea. |
| `RemoteName` | La URL o la ruta UNC del archivo remoto (el destino de una subida). |
| `LocalName` | El archivo local. |
| `TempName` | El archivo temporal (`BIT*.tmp`) en el que BITS descarga antes de cambiarle el nombre. |
| `BytesTotal` | El tamaño del archivo. Vacío mientras BITS no lo conoce. |
| `BytesTransferred` | Cuántos bytes se han transferido. |
| `Ranges` | Los intervalos de bytes que se descargan, como `offset:length` (`eof` hasta el final). Vacío para el archivo completo. |
| `SourceFileTime` | La hora de la última escritura del archivo remoto en una descarga, o la del archivo local en una subida (UTC). |
| `VolumePath` | El volumen del archivo local, como ruta GUID de volumen. |
| `ReplyFile` | El archivo de respuesta de un trabajo de subida con respuesta. |
| `HttpMethod` | `GET`, o `BITS_POST` en las subidas. |
| `ProxyUsage` | `Preconfig` (la configuración del sistema), `NoProxy`, `Override` o `AutoDetect`. |
| `ProxyList`, `ProxyBypassList` | Los proxies y los hosts que los omiten, con `Override`. |
| `CustomHeaders` | Si el trabajo tiene encabezados HTTP personalizados (guardados cifrados, no se muestran). |
| `ACL-Flags` | Qué partes de los descriptores de seguridad de los archivos copia BITS: `Owner`, `Group`, `Dacl`, `Sacl` o `None`. |
| `ErrorCode` | El último error del trabajo, un HRESULT como `0x80072EE2` (tiempo de espera agotado). |
| `ErrorContext` | Dónde se produjo el error: `LocalFile`, `RemoteFile`, `GeneralTransport`, `RemoteApplication` y otros. |
| `TransientErrorCount` | Cuántos errores transitorios ha tenido el trabajo. |
| `RetryDelay` | Segundos que BITS espera antes de reintentar tras un error transitorio. |
| `NoProgressTimeout` | Segundos sin progreso tras los cuales un error transitorio pasa a ser un error. |
| `MaxDownloadTime` | Segundos que el trabajo puede dedicar a la transferencia. |
| `TransferPolicy` | Los costes de red con los que el trabajo puede transferir, como marcas `BITS_COST_STATE` en hexadecimal (`0x800000FF`: siempre). |
| `Record` | `Current` para una fila de la tabla `Jobs` o `Files`, `Carved` para un registro encontrado en los bytes del archivo. |
| `Page` | La página de la base de datos de la fila o del registro recuperado por carving. |
| `Offset` | Dónde empieza un registro recuperado por carving dentro del archivo. |
| `SourceFile` | La base de datos, relativa al directorio de entrada. |
| `Problems` | Un registro que no se pudo leer hasta el final, una fila cuyo GUID difiere del de su registro, un archivo que ningún trabajo enumera o un archivo de un trabajo sin fila. No lo suprima. |

JSON y JSONL conservan los mismos campos: los tamaños, los recuentos, los segundos, `Page` y `Offset` son números,
`OwnerElevated` y `CustomHeaders` son booleanos, `Ranges` es una lista y los valores vacíos son `null`.

## Comportamiento en la línea de tiempo { #timeline-behavior }

`auto-parse` guarda los registros como `NetworkActivity/BitsJobs.csv` (o `.json`/`.jsonl`) y los añade a la línea de
tiempo combinada de `-j`. `super-timeline` genera hasta tres eventos por registro, a partir de los valores
`CreationTime` (`BITS job created`), `ModificationTime` (`BITS job last modified`) y `TransferCompletionTime`
(`BITS job transfer completed`) del trabajo, con la URL como ruta y el propietario como usuario. `SourceFileTime`
permanece en los detalles. Un registro recuperado por carving conserva su desplazamiento en el ID del evento, por lo
que sus eventos nunca se combinan con los del trabajo actual.

## Estrategia de investigación { #investigation-strategy }

1. Lea en el resumen las líneas de comandos de notificación, actuales y recuperadas por carving, y averigüe qué
   programas ejecutan.
2. Filtre los trabajos creados por `bitsadmin.exe`, `powershell.exe` u otros programas que no son actualizadores, y
   las URL que apuntan a direcciones IP o a hosts poco habituales.
3. Compruebe adónde fueron los archivos (`LocalName`, `TempName`) en la `$MFT`, el Diario USN y el historial de
   Defender, y calcule el hash de lo que siga presente.
4. Compare los registros recuperados por carving con los trabajos actuales: puede aparecer un trabajo eliminado o una
   URL o línea de comandos anterior.
5. Correlacione las horas con el registro de eventos `Microsoft-Windows-Bits-Client/Operational` (eventos 3, 59 y 60:
   trabajo creado, transferencia iniciada y detenida) y con los eventos de creación de procesos de `bitsadmin.exe`.

## Versiones probadas { #tested-versions }

Las pruebas usan una cola real de Windows 11 (compilación 26300) con 16 trabajos creados expresamente: trabajos de
SYSTEM y de NETWORK SERVICE, subidas y subidas con respuesta, una línea de comandos de notificación, varios archivos a
través de un proxy, trabajos transferidos, fallidos y suspendidos y nombres no ASCII, además de versiones anteriores
de los trabajos y antiguas descargas de Edge en el espacio libre. 568 valores coincidieron con lo que indicaron
`Get-BitsTransfer` y `bitsadmin` para los mismos trabajos, y una lectura independiente dio los mismos registros. Una
cola sucia sintética creada con el propio ESE de Windows se lee como la lee la recuperación de Windows. BitsParser de
Mandiant lee los mismos valores hasta donde llega su estructura. No se probaron colas de Windows 10. Consulte
[Validación de analizadores](../resources/validation.md#bits-jobs).

## Más información { #further-details }

- [CryptnetUrlCache](cryptnet-url-cache.md): lo que descargaron CryptoAPI y `certutil`
- [Persistence Hunter](../commands/persistence-hunter.md): recupera por carving las líneas de comandos de notificación de BITS
- [Microsoft: Background Intelligent Transfer Service](https://learn.microsoft.com/en-us/windows/win32/bits/background-intelligent-transfer-service-portal)
- [Microsoft: BG_JOB_STATE](https://learn.microsoft.com/en-us/windows/win32/api/bits/ne-bits-bg_job_state)
- [Microsoft: IBackgroundCopyJob2::SetNotifyCmdLine](https://learn.microsoft.com/en-us/windows/win32/api/bits1_5/nf-bits1_5-ibackgroundcopyjob2-setnotifycmdline)
- [Microsoft: bitsadmin](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/bitsadmin)
- [MITRE ATT&CK: BITS Jobs (T1197)](https://attack.mitre.org/techniques/T1197/)
- [BitsParser](https://github.com/fireeye/BitsParser)
