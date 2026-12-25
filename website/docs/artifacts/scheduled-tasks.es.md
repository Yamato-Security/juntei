# Archivos de tareas programadas { #scheduled-task-files }

## Qué registran los archivos { #what-the-files-record }

El Programador de tareas 2.0 (Windows Vista y posteriores) guarda cada tarea registrada como un archivo XML en
`C:\Windows\System32\Tasks`. El archivo lleva el nombre de la tarea, sin extensión, dentro de carpetas que reproducen
las de la tarea: `\Microsoft\Windows\Defrag\ScheduledDefrag` es `Tasks\Microsoft\Windows\Defrag\ScheduledDefrag`. Los
archivos están en UTF-16LE con marca de orden de bytes. `schtasks /query /xml` y la consola del Programador de tareas
exportan el mismo XML.

Cada archivo sigue el esquema del Programador de tareas de Microsoft:

- **`RegistrationInfo`**: el URI de la tarea (su nombre), el autor, la descripción, la fecha de registro, el origen,
  la versión, la documentación y el descriptor de seguridad.
- **`Triggers`**: cuándo se inicia la tarea: a una hora determinada, según una programación diaria, semanal o
  mensual, al iniciar el sistema, al iniciar sesión, en inactividad, ante un evento de un registro de eventos, al
  registrarse la tarea, ante un cambio de sesión (conexión, desconexión, bloqueo o desbloqueo) y, en tareas integradas
  de Windows 8 y posteriores, ante un cambio de estado de WNF. Cada desencadenador puede tener límites de inicio y de
  fin (cuándo se activa y cuándo caduca), repetición, retrasos y un límite de tiempo, todos opcionales.
- **`Principals`**: la cuenta con la que se ejecuta la tarea (un usuario o un grupo), su tipo de inicio de sesión y su
  nivel de ejecución.
- **`Settings`**: si la tarea está habilitada y oculta, su límite de tiempo, la configuración de inactividad, red,
  energía y reinicio, entre otras cosas.
- **`Actions`**: lo que ejecuta: programas con argumentos y un directorio de trabajo, controladores COM (un ID de
  clase y datos) y, en sistemas antiguos, correos electrónicos y cuadros de mensaje.

Windows Vista y posteriores también escriben un archivo binario `.job` en `C:\Windows\Tasks`, además del XML de la
tarea, por cada tarea registrada mediante la interfaz más antigua del Programador de tareas 1.0: con `at.exe` o con un
programa que usa esa interfaz antigua, como un instalador antiguo o algunos actualizadores. El archivo lleva el nombre
de la tarea: `At1.job` es la tarea `\At1`. La especificación del formato incluye las versiones de producto de Windows
Vista, 7, 8, 8.1 y 10 entre las que lo escriben. La sección 2.4 de
[MS-TSCH](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-tsch/96446df7-7683-40e0-a713-b01933b93b18)
de Microsoft describe el formato:

- **Una sección de longitud fija** (68 bytes): la versión de Windows que escribió el archivo (la versión de producto),
  la versión del formato de archivo, el UUID de la tarea, los desplazamientos de sus cadenas y desencadenadores, la
  configuración de reintentos e inactividad, la prioridad, el tiempo máximo de ejecución, y el código de salida, el
  estado y la hora de la **ejecución más reciente**.
- **Una sección de longitud variable**: cuántas instancias se están ejecutando, el programa (el nombre de la
  aplicación), sus parámetros y su directorio de trabajo, el autor, un comentario, datos que guardó el programa que
  creó la tarea, datos reservados (el último error de inicio), los desencadenadores y una firma opcional de la tarea.
  Los desencadenadores inician la tarea una vez, a diario, cada semana, cada mes en días concretos del mes o de la
  semana, en inactividad, al iniciar el sistema o al iniciar sesión, a partir de una fecha de comienzo y una hora de
  inicio, con una fecha de fin, una duración y un intervalo de repetición opcionales.

<span class="evidence-strength">Mejor conclusión:</span> en el equipo se registró una tarea con esta definición: estas
acciones se ejecutan con esta cuenta cuando se activan estos desencadenadores. El XML de la tarea no muestra si la
tarea se ejecutó ni cuándo. Un archivo `.job` con una última hora de ejecución muestra que el servicio Programador de
tareas inició la tarea por última vez a esa hora local, con ese estado y ese código de salida; las ejecuciones
anteriores no se conservan.

## Ubicación y recopilación { #location-and-collection }

```text
C:\Windows\System32\Tasks\<folder>\<task name>
C:\Windows\Tasks\<task name>.job
```

Recopile todo el árbol `System32\Tasks` y los archivos `.job` de `Windows\Tasks` junto con el hive `SOFTWARE` (su
clave `TaskCache` contiene la parte del Registro de cada tarea y sus últimas horas de ejecución) y el registro de
eventos `Microsoft-Windows-TaskScheduler/Operational`. La entrada de directorio y `auto-parse` leen todos los archivos
que hay bajo cada carpeta `Windows\System32\Tasks` y los archivos `.job` que están directamente en cada carpeta
`Windows\Tasks`. `SA.DAT` (el archivo de estado del servicio) y `desktop.ini` de `Windows\Tasks` no son archivos de
tareas. Cuando la propia carpeta de `-d` se llama `Tasks` (una carpeta `Tasks` copiada), se leen todos los archivos que
contiene y los nombres de las tareas parten de ella; los archivos `.job` que están directamente en ella se leen como
archivos `.job`. `-f` lee un
único archivo de tarea, archivo `.job` o XML exportado desde cualquier ubicación; fuera de una carpeta `Tasks`, una
tarea recibe el nombre de su URI, y un archivo `.job`, el de su nombre de archivo sin `.job` (`\At1`). Cada archivo se
lee según su contenido: un XML de tarea guardado con un nombre `.job` se lee como XML, y un archivo `.job` con otro
nombre, como archivo `.job`.

## Precauciones para el analista { #analyst-cautions }

- **La fecha de registro es la que escribió el programa que registró la tarea.** `RegistrationInfo/Date` procede del
  XML, no del sistema de archivos. La consola y `schtasks /create` suelen escribir la hora del registro, pero un
  instalador o una herramienta de un atacante pueden omitirla o escribir cualquier valor, y las tareas integradas
  suelen llevar fechas antiguas (de 2005 a 2010), de cuando Microsoft las escribió.
- **La mayoría de las horas no tienen desfase.** La fecha de registro y los límites de los desencadenadores se
  escriben como fechas XML. Sin desfase, son la hora local del equipo; `Z` significa UTC, y algunas tienen un desfase
  como `-08:00`. Juntei conserva cada valor tal como está escrito e indica a qué referencia corresponde en
  `RegistrationTimeZone` y, para cada límite, en `StartBoundaryTimeZone` o `EndBoundaryTimeZone` (`Local`, `UTC` o
  el desfase).
- **Un desencadenador es una programación, no una ejecución.** Un límite de inicio es el momento a partir del cual un
  desencadenador está activo, y puede ser muy anterior o muy posterior al registro de la tarea. No demuestra que la
  tarea se ejecutara. La última hora de ejecución y el resultado están en [TaskCache](taskcache.md); el registro del
  Programador de tareas anota cada ejecución (eventos 100, 102, 200 y 201).
- **El archivo y el Registro pueden no coincidir.** El Programador de tareas guarda una copia de cada tarea en
  `TaskCache`. Tras una manipulación, un registro incompleto o daños, una tarea puede estar en uno y no en el otro, o
  tener acciones distintas en cada uno. Compare ambos: las filas de acción de este comando y las de
  `parse-registry taskcache` comparten `TaskName` y `ActionIndex`, que empieza por cero.
- **Aquí, `Hidden` es la opción de configuración de la tarea.** `Settings/Hidden` oculta una tarea en la consola a
  menos que se elija «Mostrar tareas ocultas». Muchas tareas integradas la usan. El `Hidden` de TaskCache es otra
  cosa: una tarea cuyas entradas del Registro se modificaron para ocultarla.
- **Los nombres, autores y descripciones son texto libre.** Las tareas integradas usan cadenas de recursos como
  `$(@%SystemRoot%\system32\defragsvc.dll,-801)`. Quien registra una tarea puede escribir cualquier autor, así que una
  tarea puede presentarse como de Microsoft y estar en la carpeta `\Microsoft\`.
- **Un URI que no coincide con la ruta del archivo** significa que el archivo se renombró o se copió ahí con otro
  nombre. `PathMatchesURI` es `false` y el resumen enumera esas tareas. Algunas tareas integradas tienen un URI sin la
  barra invertida inicial, lo que no se cuenta como diferencia.
- **La cuenta es la de la entidad de seguridad.** Las acciones se ejecutan con la entidad de seguridad que nombra su
  `Context`, o con la única entidad de seguridad cuando no hay `Context`. `User` es el usuario de esa entidad de
  seguridad, o su grupo cuando no tiene usuario (`UserSource` indica cuál). Juntei nombra los SID conocidos como
  `S-1-5-18` (`NT AUTHORITY\SYSTEM`) y `S-1-5-4` (`INTERACTIVE`); los demás SID quedan tal como están escritos.
  `LogonType` `Password` significa que se guardó una contraseña al registrar la tarea, y `RunLevel`
  `HighestAvailable` ejecuta la tarea con los máximos privilegios de la cuenta (con elevación, en el caso de un
  administrador).
- **Una acción de controlador COM ejecuta una DLL.** Busque su ID de clase en el hive `SOFTWARE`
  (`Classes\CLSID\{…}\InprocServer32`) para saber cuál.
- **Las acciones de correo electrónico y de mensaje son antiguas.** Windows 8 y posteriores ya no las admiten; una de
  ellas en una tarea registrada recientemente es inusual.
- **Si hay daños, se conserva lo que se pudo leer.** Un archivo truncado o con XML dañado da un registro con los
  valores leídos antes del daño, y `Problems` indica dónde se detuvo la lectura. Los elementos y atributos que el
  esquema no contempla se conservan tal como están escritos en `UnknownXML`. Los archivos que no son XML de tarea (un
  archivo vacío, otro tipo de XML) aparecen en la salida como no leídos y se cuentan en el resumen.

Para los archivos `.job`:

- **Un archivo `.job` solo guarda la ejecución más reciente.** Cada ejecución sobrescribe `LastRunTime`, `ExitCode` y
  `Status`. Las ejecuciones anteriores están en el registro de eventos del Programador de tareas. Una tarea que nunca
  se ha ejecutado no tiene última hora de ejecución y tiene el estado `SCHED_S_TASK_HAS_NOT_RUN`.
- **La última hora de ejecución está en hora local.** Es un SYSTEMTIME sin zona horaria: la hora local del equipo
  cuando el servicio la escribió. `LastRunTimeZone` es `Local`. Compruebe la zona horaria del equipo (hive `SYSTEM`)
  en esa fecha antes de convertirla, y pase `--assume-offset` a `super-timeline`. Juntei comprueba el día de la semana
  guardado con la fecha e informa si no coinciden.
- **El código de salida es el de la última ejecución.** `ExitCode` es el código de salida del programa cuando la última
  ejecución ha terminado (`SCHED_S_TASK_READY`); mientras se ejecuta, o si la tarea nunca se ha ejecutado, no indica
  nada. Un error que impidió que el programa se iniciara se transmite a través del código de salida. `Status` es el
  estado de la tarea: lista, en ejecución, deshabilitada, todavía sin ejecutar, terminada (se detuvo la ejecución) u
  otro valor `SCHED_S_*` o `SCHED_E_*`. `JobDetails.StartError` contiene el último error de inicio. Los valores que
  tienen nombre lo muestran, por ejemplo `SCHED_S_TASK_RUNNING (0x00041301)`.
- **Un archivo `.job` no tiene cuenta de ejecución.** La cuenta la guarda el servicio, no el archivo, así que `User`
  está vacío. `Author` es texto libre que escribe el programa que creó la tarea (a menudo, el usuario que la creó). El
  XML de la tarea con el mismo nombre contiene la cuenta.
- **La misma tarea puede aparecer dos veces.** Una tarea registrada mediante la interfaz 1.0 tiene tanto un archivo
  `.job` como XML de tarea. Ambos registros tienen el mismo `TaskName` (`\At1`); `Format` los distingue. El XML
  contiene la cuenta y los datos de registro, y el archivo `.job`, la última ejecución. Un archivo `.job` sin XML de
  tarea, o al revés, puede indicar que uno de los dos se eliminó o se copió ahí.
- **La firma no se comprueba.** Windows puede firmar un archivo `.job` con un hash del SID de su propietario, el UUID y
  el programa. La firma se conserva en `JobDetails.Signature`, pero no se puede comprobar sin la clave del equipo.
- **Los bits de indicador no definidos son normales.** Los archivos que escribe Windows pueden activar bits de los
  indicadores de la tarea que la especificación no nombra; el archivo de prueba de Windows 7 de plaso activa
  `0x20800000`. Se conservan en `Settings.UndefinedFlags` y no son por sí solos un indicio de manipulación.
- **Se comprueban los desplazamientos y las longitudes.** Cada desplazamiento, longitud de cadena y número de
  desencadenadores se comprueba con el archivo. Un archivo dañado conserva lo que se pudo leer: una cadena que va más
  allá del final del archivo conserva su parte legible, los desencadenadores se localizan por su desplazamiento cuando
  no se pueden leer los datos anteriores, y se decodifican como máximo 256 desencadenadores. Las versiones de producto
  o de archivo, los tipos de desencadenador y las prioridades desconocidos se notifican en `Problems`, y el archivo se
  lee igualmente.

## Análisis con Juntei { #parse-with-juntei }

```text
Usage: juntei parse-file scheduled-tasks <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find Windows\System32\Tasks folders and Windows\Tasks\*.job files (or read a copied Tasks folder)
  -f, --file <FILE>      Parse one task file, .job file or exported task XML

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json or jsonl
  -C, --clobber             Overwrite an existing output
```

```bash
juntei parse-file scheduled-tasks -d evidence/ -o scheduled-tasks.csv
juntei parse-file scheduled-tasks -d evidence/ -t jsonl | jq 'select(.Hidden == true)'
juntei parse-file scheduled-tasks -f exported-task.xml -t json
juntei parse-file scheduled-tasks -f At1.job -t json
```

CSV es el formato de archivo predeterminado. Con `-t csv`, `-t json` o `-t jsonl` y sin `-o`, los registros se
escriben en stdout. Sin ninguna de las dos opciones, solo se muestra un resumen: las tareas (con cuántas están
deshabilitadas y ocultas), los formatos (cuando hay archivos `.job`, con cuántos tienen una última hora de ejecución),
las acciones y los desencadenadores por tipo, las cuentas con las que se ejecutan las tareas, las tareas cuyo URI no es
su ruta y lo que ejecuta cada tarea fuera de `\Microsoft\` (con la última ejecución de un archivo `.job`). Añada `-C`
para sobrescribir una salida existente. La salida nunca se escribe sobre uno de los archivos de entrada, ni siquiera con
`-C`.

Juntei escribe **un registro por acción**, tarea por tarea en el orden de las rutas. Una tarea con tres acciones da
tres registros, y una tarea sin acciones da igualmente uno. Cada registro contiene la tarea completa, de modo que un
filtro por comando, cuenta u opción de configuración encuentra la tarea sin cruzar tablas, y las filas se corresponden
con las de TaskCache. Los desencadenadores aparecen en `Triggers` como frases, por ejemplo
`Every 2 weeks on Monday and Friday from 2024-03-04T22:30:00-05:00` o
`At logon of any user, delay 30 seconds`, y completos en `TriggerDetails`. Un archivo `.job` contiene un solo
programa, así que da un solo registro: su nombre de aplicación va en `Command`, sus parámetros en `Args` y su
comentario en `Description`, y sus desencadenadores se describen con las mismas palabras que los del XML de tareas
(`Every 3 days from 2024-03-05T09:00:00 (local time)`).

La lectura está acotada: los archivos de más de 8 MiB no se leen, y de un archivo se leen como máximo 65 536
elementos, 128 niveles de profundidad, 256 desencadenadores, 256 acciones y 256 entidades de seguridad, y 256 elementos
desconocidos de hasta 16 384 caracteres cada uno. No se usa ninguna declaración de tipo de documento y las entidades
nunca se expanden. De un archivo `.job` se leen como máximo 256 desencadenadores y 4096 bytes de datos tras
ellos.

## Campos de salida { #output-fields }

| Campo | Interpretación |
|---|---|
| `RegistrationDate` | `RegistrationInfo/Date` tal como está escrito. Vacío cuando la tarea no lo tiene. No es una hora del sistema de archivos ni prueba de cuándo se creó la tarea. |
| `RegistrationTimeZone` | La referencia de la fecha: `Local` (sin desfase; la hora local del equipo), `UTC` o el desfase (`+09:00`). Vacío cuando el valor no es una fecha. |
| `LastRunTime` | La ejecución más reciente de un archivo `.job` tal como está escrita (`2024-03-05T09:14:22.123`), en la hora local del equipo. Vacío cuando la tarea no se ha ejecutado, para el XML de tareas y cuando el valor no es una fecha y hora (los valores sin procesar están en `JobDetails.LastRunSystemTime`). |
| `LastRunTimeZone` | `Local` cuando hay una última hora de ejecución. |
| `TaskName` | La ruta de la tarea bajo la carpeta `Tasks` (`\Microsoft\Windows\Defrag\ScheduledDefrag`), o el nombre de un archivo `.job` sin `.job` (`\At1`). Fuera de una carpeta `Tasks`, el URI del XML de la tarea (el nombre del archivo cuando no lo tiene). |
| `Enabled`, `Hidden` | `Settings/Enabled` y `Settings/Hidden` de la tarea, con los valores predeterminados del esquema (habilitada, no oculta) cuando el archivo no los indica; en un archivo `.job`, sus indicadores `TASK_FLAG_DISABLED` y `TASK_FLAG_HIDDEN`. Vacío cuando el valor no es true ni false. |
| `ActionIndex` | La posición de la acción en la tarea, empezando por 0. Vacío para una tarea sin acciones. |
| `ActionCount` | Cuántas acciones tiene la tarea. |
| `ActionType` | `Exec`, `ComHandler`, `SendEmail` o `ShowMessage` (otro nombre solo en un archivo dañado o inventado, y `Problems` lo notifica). |
| `Command`, `Args`, `WorkingDirectory` | El comando, los argumentos y el directorio de trabajo de una acción de programa (el nombre de la aplicación, los parámetros y el directorio de trabajo de un archivo `.job`), tal como están escritos: las variables de entorno no se expanden. |
| `COM-ClassID` | El ID de clase de un controlador COM. |
| `ActionData` | Los datos de un controlador COM (su XML tal como está escrito cuando contienen elementos), el `From -> To: Subject` de un correo electrónico o el `Title: Body` de un mensaje. |
| `User` | La cuenta con la que se ejecutan las acciones, con el nombre de los SID conocidos. Vacío para un archivo `.job`, que no la registra. |
| `UserSource` | `Principal UserId` o `Principal GroupId`. |
| `LogonType`, `RunLevel` | El tipo de inicio de sesión de la entidad de seguridad (`InteractiveToken`, `Password`, `S4U`, …) y su nivel de ejecución (`LeastPrivilege` o `HighestAvailable`). |
| `Triggers` | Cada desencadenador descrito con palabras, en el orden del archivo. Los límites sin desfase se marcan con `(local time)`, igual que todas las fechas de un archivo `.job`. |
| `ExitCode` | El código de salida de la última ejecución de un archivo `.job`, en hexadecimal, con su nombre cuando es un valor `SCHED_*`. |
| `Status` | El estado de un archivo `.job`: `SCHED_S_TASK_READY (0x00041300)`, `SCHED_S_TASK_RUNNING`, `SCHED_S_TASK_HAS_NOT_RUN`, `SCHED_S_TASK_DISABLED`, `SCHED_S_TASK_TERMINATED` u otro valor. |
| `Author`, `Description`, `URI` | Los datos de registro tal como están escritos (el autor y el comentario de un archivo `.job`, que no tiene URI). |
| `PathMatchesURI` | Si el URI es la ruta de la tarea (sin tener en cuenta una barra invertida inicial ni las mayúsculas y minúsculas). Vacío con `-f` fuera de una carpeta `Tasks` o cuando no hay URI. |
| `TaskSource`, `TaskVersion`, `Documentation` | `RegistrationInfo/Source`, `Version` y `Documentation`. |
| `SecurityDescriptor` | `RegistrationInfo/SecurityDescriptor`, una cadena SDDL tal como está escrita. |
| `Context` | El ID de la entidad de seguridad que nombra el `Context` de las acciones. |
| `UserID`, `GroupID` | El `UserId` y el `GroupId` de esa entidad de seguridad, tal como están escritos. |
| `Settings` | Cada opción de configuración tal como está escrita (`"true"`, `"PT72H"`), con las opciones anidadas (`IdleSettings`, `NetworkSettings`, `RestartOnFailure`, `MaintenanceSettings`) como objetos. En un archivo `.job`: `ErrorRetryCount`, `ErrorRetryIntervalMinutes`, `IdleDeadlineMinutes`, `IdleWaitMinutes`, `Priority` (la clase de prioridad), `MaximumRunTimeMilliseconds`, `Flags` con `FlagNames` y `UndefinedFlags`. |
| `TriggerDetails` | Un objeto por desencadenador: `Type`, `ID` y cada valor tal como está escrito, `StartBoundaryTimeZone` y `EndBoundaryTimeZone`, las programaciones, la repetición y la `Subscription` y las `ValueQueries` de un desencadenador de evento. Un `UserID` va acompañado de su nombre `User`. En un archivo `.job`: `Type` (`ONCE`, `DAILY`, `WEEKLY`, `MONTHLYDATE`, `MONTHLYDOW`, `EVENT_ON_IDLE`, `EVENT_AT_SYSTEMSTART`, `EVENT_AT_LOGON`), `BeginDate`, `StartTime`, `EndDate`, `DurationMinutes`, `IntervalMinutes`, `Flags` con `FlagNames`, los valores propios de cada tipo `DaysInterval`, `WeeksInterval`, `DaysOfWeek`, `DaysOfMonth`, `WhichWeek` y `Months`, los valores `TriggerSpecific` sin procesar y `TriggerSize`. |
| `PrincipalDetails` | Un objeto por entidad de seguridad, con cada valor y el nombre `User` o `Group`. |
| `ActionDetails` | Cada valor de la acción del registro (incluidos los `HeaderFields` y los `Attachments` de un correo electrónico). |
| `TaskData` | El elemento `Data` propio de la tarea, o los datos de usuario de un archivo `.job` en hexadecimal. |
| `JobDetails` | El resto de un archivo `.job`: `ProductVersion` y `ProductName` (la versión de Windows que lo escribió), `FileVersion`, `UUID`, `ApplicationNameOffset`, `TriggerOffset`, `LastRunSystemTime` (los campos sin procesar), `RunningInstanceCount`, `UserDataSize`, `ReservedDataSize` con `StartError` y `TaskFlags`, `TriggerCount`, `Signature` y los datos que siguen a los desencadenadores. Vacío para el XML de tareas. |
| `UnknownXML` | Los elementos y atributos que el esquema no contempla, o que están en otro espacio de nombres, tal como están escritos, con su ubicación (`Task/Settings: <Shiny>true</Shiny>`). |
| `Format`, `FormatVersion` | `XML` y el atributo `version` de `<Task>` (la versión del esquema para la que se guardó la tarea), o `JOB` y la versión del formato del archivo `.job` (`1`). |
| `SourceFile` | El archivo de la tarea, relativo al directorio de entrada (su nombre con `-f`). |
| `Problems` | Errores de XML y dónde se detuvo la lectura, valores que no son fechas ni booleanos, comandos o ID de clase que faltan, un `Context` que no nombra ninguna entidad de seguridad, más de una entidad de seguridad y texto que no es UTF-16 ni UTF-8 válido. En un archivo `.job`: desplazamientos, longitudes y recuentos que no caben en el archivo, versiones, prioridades y tipos de desencadenador desconocidos, fechas y horas no válidas y datos tras los desencadenadores que no son una firma. No lo suprima. |

En CSV, las listas de texto se unen con `; ` y los detalles son JSON compacto. JSON y JSONL conservan los mismos
campos: `Enabled`, `Hidden` y `PathMatchesURI` son booleanos, `ActionIndex` y `ActionCount` son números, `Triggers`,
`UnknownXML` y `Problems` son listas, los detalles (incluido `JobDetails`) son objetos y listas, y los valores vacíos
son `null`.

## Comportamiento en la línea de tiempo { #timeline-behavior }

`auto-parse` guarda los registros como `Persistence/ScheduledTasks.csv` (o `.json`/`.jsonl`) y los añade a la línea
de tiempo combinada de `-j`. `super-timeline` genera un evento por acción a partir del `RegistrationDate` de su tarea,
`Scheduled task registration date (as written in the task)`, con el nombre de la tarea como ruta, la cuenta como
usuario y el comando o el ID de clase en los detalles. Una fecha sin desfase está en hora local y necesita
`--assume-offset`. La tarea de un archivo `.job` se convierte en un evento en su `LastRunTime`,
`Scheduled task last recorded run (.job file)`, con el comando, el código de salida y el estado en los detalles: una
ejecución que registró el servicio Programador de tareas, y solo la más reciente. Siempre está en hora local, así que
necesita `--assume-offset`. Una tarea sin ninguna de las dos horas solo queda en la salida analizada. Los límites y las
fechas de los desencadenadores nunca se convierten en eventos: son programaciones, no hechos que hayan ocurrido.

## Estrategia de investigación { #investigation-strategy }

1. Lea en el resumen la lista de los comandos que ejecutan las tareas fuera de `\Microsoft\` y luego busque tareas
   dentro de `\Microsoft\` cuyo comando no sea un programa de Windows.
2. Filtre por tareas ocultas, `LogonType` `Password` o `S4U`, `RunLevel` `HighestAvailable` y comandos situados en
   carpetas en las que pueden escribir los usuarios (`AppData`, `ProgramData`, `Users\Public`, `Temp`) o que ejecutan
   hosts de scripts (`powershell -enc`, `cmd /c`, `mshta`, `rundll32`, `regsvr32`, `wscript`).
3. Revise los intervalos de repetición cortos y los desencadenadores de inicio de sesión, de inicio del sistema y de
   evento, que mantienen un programa en ejecución.
4. Compare con `parse-registry taskcache` por `TaskName` y `ActionIndex`, y revise allí la última hora de ejecución y
   el resultado.
5. Correlacione el nombre de la tarea con los eventos 4698 a 4702 de Security y con los eventos 106 (registrada), 140
   (actualizada), 141 (eliminada) y 200 y 201 (acción iniciada y completada) del Programador de tareas, así como con
   Prefetch y los eventos de creación de procesos del comando.
6. Un archivo `.job` muestra una tarea registrada mediante la interfaz antigua (un trabajo de `at` o un instalador
   antiguo); compárelo con el XML de la tarea con el mismo `TaskName`.

## Versiones probadas { #tested-versions }

Archivos de tareas de Windows 10 y Windows Server 2022 del DFIR Artifact Museum (los 204, de los que 15 están en las
pruebas de Juntei) y archivos sintéticos que cubren todos los tipos de desencadenador y de acción, todas las opciones
de configuración, UTF-16 en ambos órdenes de bytes, UTF-8, relleno, elementos desconocidos y archivos dañados. Una
lectura independiente con ElementTree de Python encuentra los mismos valores en los 204 archivos públicos.

Archivos `.job`: el archivo de Windows 7 de los datos de prueba de plaso (`wintask.job`) y archivos sintéticos escritos
a partir de la especificación con las versiones de producto de Windows Vista, 7, 8, 8.1 y 10, que cubren todos los
campos, todos los tipos de desencadenador, los códigos de estado, la firma de la tarea y archivos dañados.
Una lectura independiente con el módulo `struct` de Python encuentra los mismos valores en todos ellos, y `wintask.job`
da los valores que esperan las pruebas de plaso. No se encontraron otros archivos `.job` públicos con una licencia
compatible, por lo que no se han probado archivos escritos por Windows Vista, 8, 8.1 y 10.

## Más información { #further-details }

- [Caché del Programador de tareas](taskcache.md): la parte del Registro de cada tarea, con las últimas horas de
  ejecución
- [Persistence Hunter](../commands/persistence-hunter.md): puntúa las acciones de las tareas junto con otros
  mecanismos de persistencia
- [Microsoft: esquema del Programador de tareas](https://learn.microsoft.com/en-us/windows/win32/taskschd/task-scheduler-schema)
- [Microsoft: MS-TSCH, sección 2.4, formato de archivo .JOB](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-tsch/96446df7-7683-40e0-a713-b01933b93b18)
- [Microsoft: constantes de error y de éxito del Programador de tareas](https://learn.microsoft.com/en-us/windows/win32/taskschd/task-scheduler-error-and-success-constants)
- [plaso: analizador de archivos .job del Programador de tareas de Windows](https://github.com/log2timeline/plaso/blob/main/plaso/parsers/winjob.py)
- [Microsoft: schtasks](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/schtasks)
- [MITRE ATT&CK T1053.005 Scheduled Task](https://attack.mitre.org/techniques/T1053/005/)
- [DFIR Artifact Museum](https://github.com/AndrewRathbun/DFIRArtifactMuseum)
