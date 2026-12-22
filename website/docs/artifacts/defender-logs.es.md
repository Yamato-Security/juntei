# Registros de protección de Microsoft Defender { #microsoft-defender-protection-logs }

## Qué recogen los registros { #what-the-logs-record }

Microsoft Defender escribe sus propios registros de texto para la solución de problemas, aparte de los registros de
eventos. A menudo siguen conservando lo que se ejecutó y lo que se encontró cuando los registros de eventos ya se han
sobrescrito o se han borrado. `parse-file defender-logs` lee:

- **Registros de protección** (`MPLog-<date>-<time>.log`):
  - los programas para los que Defender analizó archivos, con el ID de proceso de cada programa y el archivo en el que
    Defender empleó más tiempo (`EstimatedImpact`), y los recuentos de un análisis de procesos (`ProcessCounts`);
  - las detecciones (`DetectionAdd`, `DetectionEvent`), lo que se hizo al respecto (`DetectionClean`, `ThreatAction`)
    y los análisis que las encontraron (`ResourceScan`);
  - las líneas de comandos que notificó Defender (`Threat`, `Lowfi`), y los análisis y las detecciones en la memoria de
    los procesos (`EmsScan`, `EmsDetection`);
  - los archivos consultados en la nube, con su SHA-1 y su SHA-256 (`SdnQuery`), los archivos que el filtro del
    sistema de archivos bloqueó o no pudo analizar (`BlockedFile`, `UnsuccessfulScan`), los archivos cuyo veredicto
    Defender dejó de almacenar en caché (`FilterCachingDisabled`) y los nombres originales de los archivos
    (`OriginalFileName`);
  - la telemetría de supervisión del comportamiento: un proceso con su ID, la ruta de su imagen, su SHA-256 y la firma
    de comportamiento con la que coincidió (`BmTelemetry`);
  - las exclusiones de rutas y de procesos (`Exclusion`, `ProcessExclusion`), la configuración y los cambios de la
    protección en tiempo real (`RtpPerf`, `RtpConfigChange`) y los encabezados de los registros del servicio
    (`LogHeader`).
- **Registros de detección** (`MPDetection-<date>-<time>.log`): los inicios y las paradas del servicio y las versiones
  del producto, el motor y las firmas (`ServiceStarted`, `ServiceStopped`, `Version`).

La mayoría de las líneas de estos registros son mensajes de solución de problemas propios de Defender. Juntei exporta
las entradas enumeradas arriba.

<span class="evidence-strength">Mejor conclusión:</span> Defender registró la entrada a la hora registrada. Un programa
de una entrada `EstimatedImpact` o `BmTelemetry` se estaba ejecutando cuando Defender realizó el análisis para él. Una
detección es el veredicto del producto; no demuestra que la amenaza se ejecutara, y una entrada de corrección no
demuestra que se eliminara por completo.

## Ubicación y recopilación { #location-and-collection }

```text
C:\ProgramData\Microsoft\Windows Defender\Support\MPLog-<date>-<time>.log
C:\ProgramData\Microsoft\Windows Defender\Support\MPDetection-<date>-<time>.log
```

La entrada de directorio y `auto-parse` encuentran los registros por su nombre, en cualquier carpeta. Los demás
archivos de Defender en `Support`, como `MpCmdRun.log`, tienen otros formatos y no se leen. Defender empieza registros
nuevos con el tiempo y solo conserva algunos, por lo que el periodo que abarcan varía. Recopile toda la carpeta
`Support`. Kumade la recopila de forma predeterminada junto con el resto de la carpeta de Defender.

El historial de detecciones y la cuarentena son artefactos independientes: consulte
[Historial de detecciones de Defender](defender-history.md) y [Cuarentena de Defender](defender-quarantine.md).

## Precauciones para el analista { #analyst-cautions }

- **Horas.** `TimeZone` indica cómo se escribió cada `Time`:
  - `UTC`: la línea escribe una hora que termina en `Z`, o una hora con un desfase, que Juntei convierte a UTC. Los
    registros más recientes también escriben horas sin la `Z`: se leen como UTC dentro de un registro del servicio cuyo
    encabezado (`Current time: … UTC`) está a 60 segundos o menos de su primera línea con hora.
  - `Local`: los bloques de análisis de recursos y de acciones sobre amenazas escriben la hora local del equipo, con el
    mes primero (`03-10-2022 14:49:22`). Entonces `Time` no tiene desfase: `super-timeline` solo lo usa con
    `--assume-offset`.
  - `Unknown`: otra hora escrita sin su zona, como la de un registro de detección o la de una línea de un registro
    cuyo encabezado no muestra que esté en UTC.

  Juntei nunca toma una hora de las horas propias del archivo.
- **Una entrada de supervisión del comportamiento se fecha por la creación de su proceso**, a partir del FILETIME que
  escribe Defender (`ProcessCreationTime`). El bloque también conserva la hora local que escribió Defender
  (`CreationTime` en `Details`).
- **Los recuentos de un análisis de procesos no tienen hora propia.** `ProcessCounts` toma la hora de la línea con hora
  anterior, es decir, el inicio del análisis.
- **Las líneas de exclusión también enumeran las exclusiones propias de Defender.** Cada vez que se inicia la protección
  en tiempo real, Defender escribe sus exclusiones, incluidas las integradas para sus propios programas y para Informe
  de errores de Windows. La hora de una línea de exclusión es cuándo la escribió Defender, no cuándo se añadió la
  exclusión.
- **Las rutas se conservan tal como las escribió Defender**: una ruta con letra de unidad, una ruta
  `\Device\HarddiskVolume<n>` o una ruta `\\?\`, a veces con un miembro de un archivo comprimido (`->`).

## Análisis con Juntei { #parse-with-juntei }

```text
Usage: juntei parse-file defender-logs <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find MPLog-*.log and MPDetection-*.log
  -f, --file <FILE>      Parse one log

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json, or jsonl
  -C, --clobber             Overwrite an existing output
```

```bash
juntei parse-file defender-logs -d evidence/ -o defender-logs.csv
juntei parse-file defender-logs -d evidence/ -t jsonl \
  | jq 'select(.EntryType == "DetectionAdd" or .EntryType == "Threat")'
juntei parse-file defender-logs -f MPLog-20220310-113238.log -o mplog.csv
```

CSV es el formato de archivo predeterminado. Con `-t csv`, `-t json` o `-t jsonl` y sin `-o`, los registros se
escriben en stdout. Sin ninguna de las dos opciones, solo se muestra un resumen: el número de registros y de entradas,
las amenazas nombradas con más frecuencia y las exclusiones registradas. Añada `-C` para sobrescribir una salida
existente. La salida nunca se escribe sobre uno de los archivos de entrada, ni siquiera con `-C`.

Juntei escribe un registro por entrada, en el orden de los archivos y de las líneas. Los daños no detienen la
ejecución. Un archivo de registro vacío, como un registro de detección que solo contiene su marca de orden de bytes, se
notifica y se omite. Un bloque truncado, o un texto que no es UTF-16 ni UTF-8 válido, conserva sus registros, y
`Problems` indica qué estaba mal.

## Campos de salida { #output-fields }

| Campo | Interpretación |
|---|---|
| `Time` | La hora de la entrada: UTC (RFC 3339, terminada en `Z`), o una hora sin desfase (`YYYY-MM-DD HH:MM:SS`) cuando el registro no escribe su zona. La precisión es la escrita. Vacío cuando la entrada no tiene hora, como un registro de la protección en tiempo real escrito antes de que se iniciara la protección (`RTP Start:N/A`). |
| `TimeZone` | `UTC`, `Local` o `Unknown`. Consulte las precauciones anteriores. |
| `Log` | `MPLog` o `MPDetection`. |
| `EntryType` | `EstimatedImpact`, `ProcessCounts`, `DetectionAdd`, `DetectionEvent`, `DetectionClean`, `ThreatAction`, `ResourceScan`, `Threat`, `Lowfi`, `EmsScan`, `EmsDetection`, `SdnQuery`, `BlockedFile`, `UnsuccessfulScan`, `FilterCachingDisabled`, `OriginalFileName`, `BmTelemetry`, `Exclusion`, `ProcessExclusion`, `RtpPerf`, `RtpConfigChange`, `LogHeader`, `ServiceStarted`, `ServiceStopped` o `Version`. |
| `ThreatName` | El nombre de la amenaza o de la firma, como `Trojan:BAT/Vigorf.A`. |
| `Process` | El proceso: el programa para el que Defender realizó el análisis, el proceso que abrió un archivo bloqueado, el proceso analizado en memoria o la ruta de la imagen de una entrada de supervisión del comportamiento. |
| `ProcessID` | El ID de proceso que escribió Defender. |
| `Path` | El archivo del que trata la entrada: el archivo detectado, analizado, bloqueado, consultado o excluido. |
| `CommandLine` | La línea de comandos de una entrada `Threat` o `Lowfi`. Si el destino de la detección comienza por `CmdLine:`, también se muestra el comando hasta la marca opcional `;internalCmdLine:`. El destino completo se conserva en `Details`. |
| `SHA1` | El SHA-1 de un archivo: el de una consulta a la nube o el del archivo sobre el que actuó una acción sobre amenazas. |
| `SHA256` | El SHA-256 de un archivo: el de una consulta a la nube o el de la imagen de una entrada de supervisión del comportamiento. |
| `Action` | Lo que se hizo, como `MP_THREAT_ACTION_QUARANTINE` o `quarantine`. |
| `Details` | Todos los demás valores, con la etiqueta que escribió Defender, en el orden en que se escribieron (`Label: value; …` en CSV). En JSON, un objeto con esos valores; una etiqueta escrita más de una vez, como los recursos de un bloque, tiene todos sus valores en una lista. |
| `SourceFile` | El archivo leído, relativo al directorio de entrada, o su nombre con `-f`. |
| `Line` | La línea en la que empieza la entrada. |
| `Problems` | Un bloque truncado, texto no válido o una ruta no Unicode. No lo suprima. |

Un valor que tiene columna propia no se repite en `Details`. Cuando una entrada escribe una etiqueta más de una vez, el
primer valor está en la columna y los demás se quedan en `Details`. JSON y JSONL conservan los mismos campos: `Line` es
un número, `Problems` una lista y los valores vacíos son `null`.

## Comportamiento en la línea de tiempo { #timeline-behavior }

`auto-parse` guarda los registros como `SecurityProducts/DefenderLogs.csv` (o `.json`/`.jsonl`) y los añade a la línea
de tiempo combinada de `-j`. Con `-Z`, las horas UTC se muestran con ese desfase; las horas locales y desconocidas se
dejan como están. `super-timeline` genera un evento a partir del `Time` de cada registro, etiquetado con lo que registró
Defender, como `Defender detection added`, `Defender scanned files for a process` o
`Process created (Defender behavior monitoring)`. Una hora sin desfase solo se convierte en evento con
`--assume-offset`.

## Estrategia de investigación { #investigation-strategy }

1. Enumere las detecciones (`DetectionAdd`, `DetectionEvent`), sus amenazas y rutas, y lo que se hizo al respecto
   (`DetectionClean`, `ThreatAction`). Compárelas con el [historial de detecciones](defender-history.md): los
   registros pueden conservar detecciones cuyos archivos de historial ya no existen.
2. Lea las líneas de comandos de `Threat` y `Lowfi`: Defender notifica líneas de comandos sospechosas, como el volcado
   de credenciales o la creación de una tarea programada. Una notificación de baja fidelidad (`Lowfi`) no bloquea nada.
3. Enumere los programas de las entradas `EstimatedImpact` y `BmTelemetry`: cada uno se estaba ejecutando en ese
   momento, con su ID de proceso. Busque herramientas que no tengan ningún otro rastro.
4. Tome los valores SHA-1 y SHA-256 de las entradas `SdnQuery` y `BmTelemetry` como indicadores y búsquelos en los
   registros de otros equipos.
5. Revise las entradas `Exclusion` y `ProcessExclusion` en busca de rutas que no sean del propio Defender: una exclusión
   añadida por un atacante evita que se analicen sus herramientas.
6. Corrobore con los registros de eventos de Defender, Prefetch, Amcache y el Diario USN.

## Versiones probadas { #tested-versions }

Las pruebas usan archivos públicos y cuentan las entradas en el propio texto de los registros:

- Registros de protección de Windows 10 y Windows Server 2022 tras ejecuciones de APT Simulator, y los registros del
  CTF de Belkasoft, de DFIRArtifactMuseum. El analizador lee todas las filas que el `mplog_parser` de Intrinsec lee de
  los tres registros de protección, y también las entradas que este pasa por alto (líneas `DETECTION_ADD#1`
  numeradas, eventos de detección de otros orígenes, más análisis fallidos y análisis EMS).
- Un registro de detección del mismo CTF y uno vacío.
- Un registro de protección escrito para las pruebas del analizador con las formas de línea que documentan
  CrowdStrike, Intrinsec y artefacts.help, con las entradas que faltan en los registros públicos.
- Bloques truncados, un último byte suelto en UTF-16 y otros archivos de la carpeta `Support`.

## Más información { #further-details }

- [Historial de detecciones de Defender](defender-history.md): un archivo por cada detección
- [Cuarentena de Defender](defender-quarantine.md): los archivos en cuarentena
- [CrowdStrike: How to Use Microsoft Protection Logging for Forensic Investigations](https://www.crowdstrike.com/en-us/blog/how-to-use-microsoft-protection-logging-for-forensic-investigations/)
- [mplog_parser de Intrinsec](https://github.com/Intrinsec/mplog_parser)
- [ys-defender-history-parser](https://github.com/Yamato-Security/ys-defender-history-parser)
