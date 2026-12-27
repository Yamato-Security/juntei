# Registros de uso del CLR de .NET { #net-clr-usage-logs }

## Qué recoge el registro { #what-the-log-records }

El runtime de .NET Framework 4 (el CLR) mantiene un pequeño registro de texto por cada programa que ejecuta, para que
Auto NGen, la [tarea de imágenes nativas](https://learn.microsoft.com/en-us/dotnet/framework/tools/ngen-exe-native-image-generator#native-image-task),
pueda compilar imágenes nativas de las bibliotecas que usan los programas. El registro lleva el nombre del archivo de
imagen del programa y se guarda en el perfil de la cuenta que lo ejecutó:

```text
C:\Users\analyst\AppData\Local\Microsoft\CLR_v4.0\UsageLogs\QuillSorter.exe.log
```

Sus líneas enumeran los contextos de enlace y los ensamblados de la caché global de ensamblados (GAC) que cargó el
programa:

```text
1,"fusion","GAC",0
1,"WinRT","NotApp",1
3,"System, Version=4.0.0.0, Culture=neutral, PublicKeyToken=b77a5c561934e089","C:\WINDOWS\assembly\NativeImages_v4.0.30319_64\System\d973369fb896a5260fd1c55d1660e08d\System.ni.dll",0
2,"Microsoft.Activities.Build, Version=4.0.0.0, Culture=neutral, PublicKeyToken=31bf3856ad364e35",0
2,"C:\WINDOWS\system32\WinMetadata\Windows.Data.winmd",1
```

- **`1`** declara un contexto de enlace y el número con el que lo citan las demás líneas. El registro de un programa
  de escritorio empieza con `fusion`/`GAC` (0) y `WinRT`/`NotApp` (1).
- **`3`** es un ensamblado que el runtime cargó desde su imagen nativa, con la ruta de la imagen.
- **`2`** es un ensamblado cargado sin imagen nativa. En el contexto `WinRT` es la ruta de un archivo de metadatos de
  Windows Runtime.

El registro lleva el nombre del proceso, no el del código .NET: un programa nativo que hospeda el runtime, como
`powershell.exe`, obtiene un registro con su propio nombre. No aparecen el propio programa, `mscorlib`, las DLL
privadas cargadas desde la carpeta del programa o con `Assembly.LoadFrom`, los ensamblados cargados desde bytes ni los
ensamblados de recursos específicos de una referencia cultural.

<span class="evidence-strength">Mejor conclusión:</span> un programa de .NET Framework con este nombre de archivo de
imagen se ejecutó con la cuenta de este perfil, y su runtime se cerró con normalidad al menos una vez. Las líneas
enumeran los ensamblados de la GAC de la ejecución que escribió el archivo por última vez. El registro no contiene
ninguna ruta, línea de comandos, hash ni hora.

## Cuándo escribe y elimina el runtime un registro { #when-the-runtime-writes-and-deletes-a-log }

Estas reglas proceden de pruebas en Windows 11 (versión 26H2, ARM64) con el `clr.dll` 4.8.10011.0 del runtime, en
sus compilaciones x64, x86 y ARM64, y del código de esa compilación.

- **Solo cuando el runtime se cierra con normalidad.** El registro se escribe una sola vez, cuando `Main` termina o el
  programa llama a `Environment.Exit`. Un programa que termina con una excepción no controlada o con
  `Environment.FailFast`, o al que se fuerza a cerrarse, no escribe ningún registro, y el registro de un programa en
  ejecución solo aparece cuando este sale.
- **Como mucho una vez cada 24 horas.** Al iniciarse, y de nuevo antes de escribir, el runtime lee la hora de la
  última escritura del registro existente. Si el registro se escribió hace menos de 24 horas, la ejecución lo deja sin
  cambios.
- **Se reemplaza el archivo entero.** Una ejecución posterior escribe un registro nuevo sobre el anterior. El archivo
  conserva su hora de creación, y las líneas son solo las de la última ejecución.
- **Nada por encima de 32 KiB.** Las líneas se guardan en un búfer de 32 KiB. Una ejecución cuyas líneas no caben no
  escribe ningún registro. En las pruebas, un programa que cargó 440 ensamblados de la GAC escribió un registro de
  28 985 bytes, y uno que cargó 500 no escribió ninguno.
- **En esta compilación, solo con un valor del Registro.** La compilación probada solo escribe registros cuando el
  valor DWORD `AllowPotentiallyInsecureAutoNgenBehaviors` es 1 en `HKLM\SOFTWARE\Microsoft\.NETFramework`
  (`HKLM\SOFTWARE\WOW6432Node\Microsoft\.NETFramework` para los programas de 32 bits). Sin él no se escribió ningún
  registro. Una investigación pública de 2021 describe registros en equipos con la configuración predeterminada, así
  que las compilaciones anteriores los escribían sin este valor. Los registros escritos antes de una actualización
  permanecen hasta que se eliminan. No se probó desde cuándo exige el runtime este valor.
- **Otras opciones.** La opción del runtime `NGenAssemblyUsageLog` (un valor de cadena en
  `HKLM\SOFTWARE\Microsoft\.NETFramework` o `HKCU\SOFTWARE\Microsoft\.NETFramework`, o la variable de entorno
  `COMPlus_NGenAssemblyUsageLog`) sustituye a la carpeta del perfil: con `C:\Temp\ulog`, el registro se escribió en
  `C:\Temp\ulog\Microsoft\CLR_v4.0\UsageLogs`. Según una investigación pública, si la carpeta no existe no se escribe
  ningún registro. Según el código del runtime, el valor de directiva `OptimizeUsedBinaries` establecido en 0 en
  `HKLM\SOFTWARE\Microsoft\.NETFramework\NGen\Policy\v4.0` y la opción del runtime `UseLegacyJit` establecida en 1
  también desactivan el registro (no se probó).
- **Eliminación a los 30 días.** Según el código de `NGenTask.exe`, que ejecutan las tareas programadas
  `.NET Framework NGEN v4.0.30319`, la tarea lee los registros y después elimina aquellos cuya última escritura tiene
  más de 30 días, o más que el número de días del valor de directiva `MinDaysInDisuse` en
  `HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\SpaceManagement`. Procesa el perfil de la cuenta con la que
  se ejecuta o todos los perfiles del equipo. Esto no se probó. Un registro más antiguo permanece cuando la tarea no
  ha procesado su perfil.

## Ubicación y recopilación { #location-and-collection }

```text
C:\Users\<user>\AppData\Local\Microsoft\CLR_v4.0\UsageLogs\<program>.log
C:\Users\<user>\AppData\Local\Microsoft\CLR_v4.0_32\UsageLogs\<program>.log
C:\Users\<user>\AppData\Local\Microsoft\CLR_v4.0_ARM64\UsageLogs\<program>.log
C:\Users\<user>\AppData\Local\Packages\<package>\AC\Microsoft\CLR_v4.0\UsageLogs\<program>.log
C:\Windows\System32\config\systemprofile\AppData\Local\Microsoft\CLR_v4.0\UsageLogs\<program>.log
C:\Windows\SysWOW64\config\systemprofile\AppData\Local\Microsoft\CLR_v4.0_32\UsageLogs\<program>.log
C:\Windows\ServiceProfiles\LocalService\AppData\Local\Microsoft\CLR_v4.0\UsageLogs\<program>.log
C:\Windows\ServiceProfiles\NetworkService\AppData\Local\Microsoft\CLR_v4.0_32\UsageLogs\<program>.log
```

El runtime escribe bajo la carpeta `LOCALAPPDATA` del proceso, así que el perfil es el de la cuenta con la que se
ejecutó el programa. La carpeta indica el runtime: `CLR_v4.0` para x64, `CLR_v4.0_32` para x86 y `CLR_v4.0_ARM64`
para ARM64. En Windows para ARM64, un programa AnyCPU o x64 se ejecutó en el runtime x64 bajo emulación y escribió en
`CLR_v4.0`, mientras que Windows PowerShell nativo de ARM64 escribió en `CLR_v4.0_ARM64`. Un programa de 32 bits que
se ejecuta como SYSTEM escribe en la copia `SysWOW64` del perfil del sistema, porque Windows redirige sus accesos a
archivos. Las aplicaciones empaquetadas guardan sus registros bajo la carpeta `AC` de su paquete (no se probó).

Recopile las carpetas `AppData\Local\Microsoft\CLR_*` de todos los perfiles, incluidos los perfiles del sistema y de
servicio. La entrada de directorio y `auto-parse` leen todos los archivos `.log` de una carpeta `UsageLogs` situada en
una carpeta `CLR_*`, sea cual sea el perfil o la carpeta en que se encuentre. `ngen.log`, junto a `UsageLogs`, es el
registro propio de la tarea de NGen y no se lee.

## Lectura de las horas { #reading-the-times }

El registro no contiene horas, y Juntei no toma ninguna del sistema de archivos. Lea las horas del archivo de registro
en `$MFT` (`parse-ntfs mft`) y en el Diario USN (`parse-ntfs usn-journal`):

- **Hora de creación:** el primer cierre normal registrado para este nombre de programa en esta carpeta. Si el
  registro se eliminó y se volvió a escribir, por ejemplo después de que lo eliminara la tarea de NGen, es la primera
  ejecución posterior.
- **Hora de la última modificación:** la ejecución que escribió las líneas actuales, al menos 24 horas después de la
  escritura anterior.
- **Ejecuciones intermedias:** las ejecuciones en las 24 horas siguientes a una escritura, las que terminaron de forma
  anómala y las que cargaron demasiados ensamblados no dejan rastro en el archivo. Si las horas de creación y de
  modificación están a menos de un segundo de distancia, solo una ejecución registrada escribió el archivo.
- **La hora es el final de la ejecución.** El runtime escribe el registro cuando el programa se cierra, así que el
  programa se inició antes, segundos o días antes.
- **Los registros del Diario USN** del archivo muestran cuándo se creó y se reescribió, mientras el diario los
  conserve, incluidas escrituras que sus horas actuales ya no muestran.

La hora de acceso no es una hora de ejecución.

## Precauciones para el analista { #analyst-cautions }

- **El nombre es solo un nombre de archivo de imagen.** Una copia renombrada obtiene un registro con su nuevo nombre,
  y los programas con el mismo nombre en carpetas distintas comparten un registro. El registro no da ninguna ruta ni
  hash.
- **El perfil es la cuenta, no la persona.** Los servicios y las tareas programadas que se ejecutan como SYSTEM,
  LocalService o NetworkService escriben en los perfiles de esas cuentas. Un programa iniciado como otro usuario
  escribe en el perfil de ese usuario.
- **Que no haya registro demuestra poco.** Puede que el programa no use .NET Framework, que se forzara su cierre o se
  bloqueara, que se ejecutara en las 24 horas siguientes a una ejecución registrada anterior, que cargara demasiados
  ensamblados o que se ejecutara en una compilación que solo escribe registros con
  `AllowPotentiallyInsecureAutoNgenBehaviors`. La tarea de NGen, un usuario o una herramienta de limpieza pueden haber
  eliminado el registro, y las opciones del runtime descritas arriba pueden desactivarlo.
- **Las líneas son de la última ejecución registrada.** Las ejecuciones anteriores pueden haber cargado otros
  ensamblados.
- **Los propios programas de Windows también escriben registros.** Son habituales los registros de programas y hosts
  .NET que vienen con Windows, como `powershell.exe.log`.
- **Los registros se pueden modificar.** Cada uno es un archivo de texto en el propio perfil de la cuenta.

## Análisis con Juntei { #parse-with-juntei }

```text
Usage: juntei parse-file clr-usage-logs <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find CLR usage logs
  -f, --file <FILE>      Parse one log

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json or jsonl
  -C, --clobber             Overwrite an existing output
```

```bash
juntei parse-file clr-usage-logs -d evidence/ -o clr-usage-logs.csv
juntei parse-file clr-usage-logs -d evidence/ -t jsonl | jq 'select(.User == "SYSTEM")'
juntei parse-file clr-usage-logs -f Users/analyst/AppData/Local/Microsoft/CLR_v4.0/UsageLogs/powershell.exe.log -t json
```

CSV es el formato de archivo predeterminado. Con `-t csv`, `-t json` o `-t jsonl` y sin `-o`, los registros se
escriben en stdout. Sin ninguna de las dos opciones, solo se muestra un resumen: los archivos de registro, las líneas
de ensamblados, las carpetas del runtime, los usuarios y los programas. Añada `-C` para sobrescribir una salida
existente. La salida nunca se escribe sobre uno de los archivos de entrada, ni siquiera con `-C`.

Juntei escribe un registro por archivo, en el orden de las rutas. Un archivo es un registro de la ejecución que lo
escribió por última vez: el nombre del archivo da el programa, y las carpetas dan el usuario y el runtime. Sus líneas
se convierten en listas. Un registro por línea repetiría el programa y el usuario en cada fila y haría que un
programa que carga muchos ensamblados pareciera muchos eventos.

Con `-f`, cualquier archivo se lee como un registro de uso. El usuario se lee de las carpetas que hay por encima del
archivo en su ruta absoluta, así que un registro indicado con `-f` conserva su usuario. Los daños no detienen la
ejecución: con un archivo vacío, un archivo lleno de bytes NUL, una última línea cortada, relleno de NUL, texto
UTF-16 o una marca de orden de bytes (que el runtime no escribe), saltos de línea LF, bytes que no son UTF-8, tipos
de línea desconocidos, líneas mal formadas y referencias a contextos no declarados se conserva lo que se pudo leer, y
`Problems` indica qué estaba mal. Un archivo se lee hasta 1 MiB.

## Campos de salida { #output-fields }

| Campo | Interpretación |
|---|---|
| `ExecutableName` | El nombre del archivo de registro sin `.log`: el nombre del archivo de imagen del programa, como `powershell.exe`. |
| `User` | La cuenta en cuyo perfil está el registro: el nombre de la carpeta bajo `Users` o `ServiceProfiles`, o `SYSTEM` para el perfil del sistema (`SYSTEM (SysWOW64)` para su copia de 32 bits). Vacío cuando el registro no está bajo la carpeta `AppData\Local` de un perfil. |
| `UserSource` | `ProfilePath` cuando `User` se leyó de las carpetas; vacío en otro caso. |
| `Package` | La carpeta del paquete en el registro de una aplicación empaquetada (`Packages\<package>\AC`). |
| `Architecture` | `x64`, `x86` o `ARM64`: el runtime que escribe en la carpeta. |
| `RuntimeFolder` | `CLR_v4.0`, `CLR_v4.0_32`, `CLR_v4.0_ARM64` u otro nombre de carpeta `CLR_`. |
| `AssemblyCount` | El número de líneas de ensamblado (`2` y `3`). |
| `NativeImageCount` | El número de ensamblados cargados desde imágenes nativas (líneas `3`). |
| `AssemblyNames` | Los nombres simples de los ensamblados (o el nombre de un archivo de metadatos), en el orden del registro. |
| `Assemblies` | Los nombres para mostrar de los ensamblados (o las rutas de los archivos de metadatos), tal como están escritos. |
| `NativeImages` | Las rutas de las imágenes nativas de las líneas `3`. |
| `Contexts` | Los contextos de enlace: `0: fusion, GAC; 1: WinRT, NotApp`. |
| `SourceFile` | El registro, relativo al directorio de entrada. |
| `Problems` | Un archivo vacío o dañado, otra codificación, una línea mal formada, un contexto no declarado o imágenes nativas de una arquitectura distinta de la de la carpeta. No lo suprima. |

El CSV une las listas con `; `. En JSON y JSONL, `AssemblyNames`, `NativeImages` y `Problems` son listas de cadenas,
`Assemblies` es una lista de objetos con `Line`, `Assembly`, `Name`, `Version`, `Culture`, `PublicKeyToken`,
`NativeImage` y `Context` (el número del contexto), y `Contexts` es una lista de objetos con `Line`, `ID`, `Binder` y
`Scope`. Los valores vacíos son `null`.

## Comportamiento en la línea de tiempo { #timeline-behavior }

`auto-parse` guarda los registros como `ProcessExecution/CLRUsageLogs.csv` (o `.json`/`.jsonl`) y los añade a la
línea de tiempo combinada de `-j`. `super-timeline` no genera eventos a partir de ellos, porque los archivos de
registro no contienen horas; los registros permanecen en la entrada analizada. Para situar un registro de uso en una
línea de tiempo, use los registros de `$MFT` y del Diario USN de su archivo.

## Estrategia de investigación { #investigation-strategy }

1. Enumere los programas por usuario, y busque nombres que no sean programas .NET propios de Windows o que se
   ejecutaran con una cuenta inesperada.
2. Lea los nombres de los ensamblados: muestran qué bibliotecas .NET usó un programa, como
   `System.Management.Automation` (el motor de PowerShell), `System.DirectoryServices` o `System.Net.Http`.
3. Obtenga las horas de creación y de modificación de cada registro y sus registros del Diario USN con
   `parse-ntfs mft` y `parse-ntfs usn-journal`.
4. Compare los nombres con [Prefetch](prefetch.md), [Amcache](amcache.md), [BAM](bam.md) y los eventos de creación
   de procesos (Security 4688 o Sysmon 1) para encontrar la ruta del programa y otras horas de ejecución.

## Versiones probadas { #tested-versions }

Las pruebas usan registros que el runtime escribió en una VM de laboratorio con Windows 11 versión 26H2 (compilación
26300, ARM64) y `clr.dll` 4.8.10011.0, para pequeños programas de prueba con nombres inventados y para Windows
PowerShell. Los programas se ejecutaron desde una sesión de WinRM, desde la sesión del usuario que había iniciado
sesión, desde un recurso compartido de red y desde `%TEMP%`, como SYSTEM, LocalService y NetworkService y en los
runtimes x64, x86 y ARM64. Terminaron de forma normal y anómala, se volvieron a ejecutar antes y después de 24 horas y
cargaron desde 3 hasta más de 500 ensamblados de la GAC. Los registros sintéticos cubren archivos dañados y
convertidos y la carpeta de una aplicación empaquetada. Un lector independiente en Python da el mismo valor en cada
campo de cada registro. Consulte [Validación](../resources/validation.md#net-clr-usage-logs).

## Más información { #further-details }

- [Prefetch](prefetch.md), [Amcache](amcache.md) y [BAM](bam.md): otros rastros de ejecución de programas
- [Tabla maestra de archivos ($MFT)](mft.md) y [Diario USN](usn-journal.md): las horas de los archivos de registro
- [Microsoft: Ngen.exe y la tarea de imágenes nativas](https://learn.microsoft.com/en-us/dotnet/framework/tools/ngen-exe-native-image-generator#native-image-task)
- [bohops: Investigating .NET CLR Usage Log Tampering Techniques For EDR Evasion](https://bohops.com/2021/03/16/investigating-net-clr-usage-log-tampering-techniques-for-edr-evasion/)
