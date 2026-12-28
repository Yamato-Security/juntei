# Análisis automático de recopilaciones { #automatic-collection-parsing }

`auto-parse` es la forma más rápida de convertir una recopilación de triaje de Windows de varios
equipos en un directorio de análisis estructurado. Indíquele la raíz de las evidencias y un nuevo
directorio de salida. Descubre los sistemas recopilados, identifica los nombres de sus equipos y
ejecuta en paralelo todos los analizadores de Juntei compatibles.

```bash
juntei auto-parse -d <EVIDENCE> -o <OUTPUT>
```

La salida predeterminada es CSV. Añada una línea de tiempo JSONL para `jq` o para importarla en un
SIEM sin renunciar a esos resultados CSV:

```bash
juntei auto-parse -d <EVIDENCE> -o <OUTPUT> -j <OUTPUT>/timeline.jsonl
```

!!! warning "Mantenga separados los árboles de salida y de evidencias"
    Juntei rechaza un directorio de salida que esté dentro de `<EVIDENCE>` o que contenga
    `<EVIDENCE>`. Así se evita que los datos generados se vuelvan a descubrir como evidencias y que
    `--clobber` toque archivos de la recopilación de origen.

## Imágenes de disco VHDX { #vhdx-disk-images }

En volúmenes NTFS de imágenes VHDX, E01 y Ex01, Juntei lee por bloques los archivos locales de Windows Overlay Filter (WOF) en formato XPRESS4K, XPRESS8K, XPRESS16K o LZX. Examina el contenido descomprimido, omite los alias de ejecución de aplicaciones y las uniones de directorios e indica los archivos ilegibles en `ImageErrors`. Los archivos descargados de OneDrive y las carpetas de OneDrive se leen como cualquier otro archivo o carpeta. Los enlaces simbólicos y los archivos solo en línea no tienen datos locales: quedan como marcadores vacíos y solo se indican en `ImageErrors` cuando un analizador los leería.

Con `--vhdx`, `auto-parse` lee VHDX de forma nativa en **Linux, macOS y Windows** mediante [ys-vhdx-parser](https://github.com/Yamato-Security/ys-vhdx-parser). No requiere montaje del sistema, FUSE ni privilegios de administrador.

```bash
# A directory of images, searched recursively
juntei auto-parse -d /cases/vhdx --vhdx -o parsed
# One image
juntei auto-parse -d host1.vhdx --vhdx -o parsed -j timeline.jsonl
```

Con `--image-layout auto`, un volumen con `Windows` en su raíz y sin marcas de recopilación se trata como un disco para recuperar los índices de directorio. Use `--image-layout collection` para una recopilación lógica, sobre todo si se ha aplanado en la raíz del volumen; así solo se leen los índices exportados. Use `--image-layout disk` para recuperar explícitamente los índices nativos. Las fuentes nativas terminan en `:$INDEX_ALLOCATION:$I30`.

Juntei copia los archivos que necesita para el análisis desde los volúmenes NTFS de la imagen a un espacio de trabajo privado. Algunos ejemplos son los subárboles del Registro, los metadatos NTFS, las bases de datos, los registros de IIS y otros servidores web, los del Firewall de Windows, las transcripciones de PowerShell, los historiales de comandos, las cachés de miniaturas y las tareas programadas. Para las bases de datos ESE, Juntei también copia los registros de transacciones y los archivos de punto de control de la misma carpeta para la [Reproducción de registros de ESE](ese-recover.md). Los demás archivos normales suelen representarse mediante archivos vacíos con la fecha de modificación original. Cuando `persistence-hunter` necesita el contenido de un archivo, por ejemplo un programa de inicio automático, lo lee directamente de la imagen.

**Reserve suficiente espacio temporal en disco para los archivos copiados**, además del que ocupan los resultados. Las lecturas usan búferes limitados; las regiones llenas de ceros se escriben como huecos cuando el sistema de archivos del equipo lo admite. Se conservan los nombres de archivo originales, la estructura de directorios, los vínculos físicos y las fechas de modificación de los archivos. Las fechas de modificación de origen del historial de PowerShell y las fechas de creación, modificación y acceso de origen de LNK y Jump Lists proceden de una copia de los metadatos NTFS originales, nunca de los archivos temporales. El espacio de trabajo se elimina al terminar con normalidad, aunque se hayan notificado errores de los analizadores; una terminación forzada puede dejar archivos temporales. La imagen de origen se abre en modo de solo lectura, y las actualizaciones pendientes del registro de VHDX se aplican solo en memoria.

La detección de equipos, la salida por host, CSV/JSON/JSONL y `-j` usan el mismo flujo de análisis que los directorios de evidencias normales. `Image` en `manifest.json` identifica la imagen original, y `EvidenceRoot`, la ruta relativa dentro del árbol de la imagen preparada. Las imágenes, los volúmenes y los archivos ilegibles, y los nombres de archivo que no se pueden representar de forma segura, se notifican en `ImageErrors` y en filas fallidas de `manifest.csv`. Las evidencias legibles se siguen analizando, y el proceso termina con el estado 1 si alguna imagen de entrada estaba incompleta. Los nombres peligrosos o ambiguos se rechazan en lugar de renombrarse sin avisar. Salvo los índices de directorio que se preparan como se describe arriba, los flujos NTFS con nombre, como el flujo de datos alternativo `Zone.Identifier`, no se extraen; los artefactos ya recopilados que se guardan como archivos normales dentro de una imagen de triaje siguen disponibles.

El [`mount` independiente](mount.md) expone un sistema de archivos a otros programas y sigue necesitando Linux FUSE. `auto-parse --vhdx` no lo utiliza.

La preparación usa de forma predeterminada un directorio privado en el sistema de archivos de salida. Use `--temp-dir` para elegir un directorio existente en otro disco. Los metadatos originales se guardan aparte en el volumen de salida, por lo que un disco de preparación lleno no impide analizar los archivos ya legibles. Reserve espacio para copias y resultados; si el volumen de salida está lleno, no se pueden guardar resultados. Ctrl+C detiene los analizadores, limpia el espacio privado y sale con código 130. SIGKILL o un corte de energía pueden dejar copias. Se omiten los subdirectorios inaccesibles al buscar imágenes; una raíz de entrada ilegible sigue siendo un error.

El directorio de preparación debe estar fuera del directorio de salida. En Linux y macOS, SIGTERM y SIGHUP también detienen los procesos de análisis y limpian el espacio de trabajo.

```bash
juntei auto-parse --vhdx -d evidence.vhdx -o parsed --temp-dir /large-disk/work
```

## Imágenes de disco E01 y Ex01 { #e01-and-ex01-disk-images }

`--e01` lee imágenes físicas EWF1 (`.E01`) y EWF2 (`.Ex01`) de forma nativa en **Linux, macOS y Windows**, sin FUSE, montaje del sistema ni privilegios de administrador. Utiliza [ys-e01-parser](https://github.com/Yamato-Security/ys-e01-parser) y el mismo procesamiento NTFS descrito arriba.

Indique el primer segmento de una imagen dividida. Mantenga todos los archivos asociados, incluido `.E02`, junto a él con sus nombres originales. Se admiten discos completos (MBR/GPT) y volúmenes NTFS individuales. Use `--vhdx --e01` para directorios mixtos.

Se aplican los mismos requisitos de espacio temporal y metadatos de origen. Las imágenes E01 suelen contener discos completos y todas las imágenes se preparan antes de empezar el análisis, pero solo se copian los archivos que leen los analizadores, normalmente una pequeña parte del espacio usado. Las imágenes son de solo lectura. Los huecos de adquisición y los daños detectados al abrir o leer se indican en `ImageErrors` y `manifest.csv`; se conservan los resultados legibles y se devuelve el código 1. Se comprueban los datos consultados, no todos los bloques ni el hash del medio completo. Se rechazan los archivos lógicos `.L01` y `.Lx01`; no hay opción de contraseña.

El comando independiente `mount` sigue necesitando Linux FUSE; el análisis nativo automático no.

```bash
juntei auto-parse --e01 -d evidence -o parsed
juntei auto-parse --e01 -d disk.E01 -o parsed
juntei auto-parse --vhdx --e01 -d evidence -o parsed -j timeline.jsonl
```

En las imágenes VHDX y E01, Juntei compara `SYSTEM\MountedDevices` con los GUID de las particiones GPT o con las firmas de disco MBR y los desplazamientos en bytes. Solo asigna letras si la correspondencia es única. Esto ayuda a localizar la base de datos de Active Directory y sus registros en volúmenes distintos. Consulte `ImageDriveMappings` en `manifest.json` para ver cada asignación y su origen.

En una sola imagen, use `--map-drive D=Volume-3` si otras evidencias identifican el tercer volumen NTFS legible como la unidad D. Compruebe antes el desplazamiento en bytes que se muestra para ese volumen. Repita la opción para otras unidades. Cada letra y cada volumen solo pueden aparecer una vez. Las asignaciones manuales tienen prioridad.

```bash
juntei auto-parse --e01 -d disk.E01 --map-drive D=Volume-3 -o parsed
```

## Zona horaria de salida { #output-time-zone }

Las marcas de tiempo analizadas están en UTC de forma predeterminada, independientemente de la zona
horaria local del equipo del analista. UTC utiliza la forma de los registros de eventos de Windows
`2026-10-20T08:46:38.2001668Z`: una fecha y hora ISO 8601, `T` entre la fecha y la hora, y `Z` para
UTC. Se conservan los dígitos fraccionarios disponibles. El `GeneratedUTC` de `manifest.json`
también utiliza esta forma. Los valores `Start time` y `End time` de la consola están en la hora
local del equipo del analista, como `2026-11-04 09:15:02`, sea cual sea la zona horaria de salida.

Elija un desplazamiento de presentación fijo con `-Z, --timezone`:

```bash
juntei auto-parse -d evidence/ -o parsed-jst/ --timezone "+09:00"
juntei auto-parse -d evidence/ -o parsed-offset/ -Z "-01:00"
juntei auto-parse -d evidence/ -o parsed-half-hour/ -Z "+02:30"
```

Un desplazamiento es un valor `HH:MM` con signo y de dos dígitos (horas `00–23`, minutos `00–59`).
Los nombres como `JST`, los valores abreviados como `+9` y los rangos no válidos producen un error
con un ejemplo de sintaxis. Omita la opción o use `--timezone "+00:00"` para UTC. Un desplazamiento
fijo no aplica las reglas del horario de verano.

La opción se aplica a las marcas de tiempo analizadas de los resultados CSV, JSON y JSONL de cada
artefacto y a la exportación JSONL adicional `-j`. Por ejemplo, `2026-10-20T08:46:38.2001668Z` pasa
a ser `2026-10-20T17:46:38.2001668+09:00`; ambos describen el mismo instante.

Los nombres de campo se mantienen estables, incluidos los nombres existentes que terminan en `UTC`.
Los valores convertidos llevan explícitamente el desplazamiento seleccionado. `OutputTimeZone` en
ambos manifiestos registra el desplazamiento de presentación solicitado, mientras que
`GeneratedUTC` sigue siendo un metadato de ejecución en UTC. Los registros de cada analizador conservan los resúmenes nativos en UTC de los analizadores.

Se conservan los números FILETIME/epoch sin procesar, los diccionarios de valores del Registro, la
configuración de zona horaria de origen, los metadatos de texto, los valores que solo contienen una
fecha y los valores de reloj local sin un desplazamiento conocido. Juntei no añade `Z` a una hora
local desconocida. Los relojes de elementos del shell derivados de FAT (`Item*UTC` en
ShellBags/OpenSaveMRU y `TargetItems` de LNK/Jump List) no tienen un desplazamiento registrado; sus
etiquetas UTC heredadas o el sufijo `Z` mostrado no prueban que estén en UTC, por lo que la opción
de desplazamiento los conserva.
Las columnas CSV que contienen resúmenes de texto libre conservan
su texto registrado; JSON/JSONL conserva como campos estructurados las marcas de tiempo analizadas anidadas.

UTC utiliza directamente la salida existente del analizador. Un desplazamiento explícito distinto
de cero añade una pasada de formato en flujo dentro de cada proceso de trabajo del analizador;
cambia los valores mostrados sin modificar la evidencia.

Si un desplazamiento llevara una marca de tiempo fuera de los años `0000–9999`, ese valor conserva
su desplazamiento explícito original. Los valores con más de nueve dígitos fraccionarios tampoco se
modifican, en lugar de redondearse. Juntei registra una advertencia en el archivo `*-logs.txt` del
analizador y convierte las demás marcas de tiempo. Un CSV/JSON mal formado o un error de salida
siguen haciendo fallar la tarea y dejan sin cambios el archivo de resultados original afectado.

## Qué descubre { #what-it-discovers }

Juntei busca de forma recursiva directorios llamados `Windows` que contengan un directorio
`System32`, `Prefetch` o `AppCompat`, sin distinguir mayúsculas y minúsculas. Reconocer estos dos
últimos permite también procesar recopilaciones dirigidas que solo contienen Prefetch o Amcache.
Esto excluye directorios de perfiles de usuario como `AppData\Roaming\Microsoft\Windows`. Las
instalaciones heredadas anidadas, como `C:\Windows.old\Windows`, se asignan al volumen recopilado
exterior en lugar de convertirse en equipos duplicados. La profundidad máxima predeterminada es 10.
Esto abarca rutas habituales de Velociraptor como:

```text
<EVIDENCE>/<collection>/uploads/auto/C%3A/Windows
```

Cambie el límite solo cuando la recopilación esté anidada a mayor profundidad:

```bash
juntei auto-parse -d evidence -o parsed --max-depth 15
```

Para cada sistema descubierto, el nombre del equipo se elige en este orden:

1. `hostname` en el `client_info.json` del antecesor más cercano (su valor se conserva como `FQDN`
   en el manifiesto).
2. `ComputerName` en un hive del Registro `SYSTEM` recopilado.
3. El nombre útil más cercano de un directorio de la recopilación, omitiendo la unidad y la
   estructura `uploads/auto` de Velociraptor, y quitando un sufijo como `_F.…`.

Los nombres se adaptan para que sean seguros como nombres de directorio. Los nombres duplicados
reciben un sufijo numérico tanto en su directorio de salida como en su valor `Comp`, para que los
sistemas distintos sigan pudiendo distinguirse en JSON. El manifiesto conserva el nombre de host
exactamente como se descubrió en un campo `Hostname` independiente.

Después de enumerar los sistemas, `auto-parse` muestra una línea `Timezone:` justo encima de
`Parser tasks`. Indica la zona horaria de salida seleccionada: `UTC` de forma predeterminada, o un
valor como `UTC+09:00` cuando se usa `--timezone "+09:00"`. La etiqueta es verde y el valor usa el
color de texto predeterminado de la terminal, como los demás valores del resumen.
`-K, --no-color` mantiene la línea sin formato.
La configuración de zona horaria de los sistemas recopilados está disponible en los resultados de
[Información del sistema](../artifacts/system-info.md).

## Analizadores que ejecuta { #parsers-it-runs }

[**295 artefactos individuales en 72 familias**](../overview/supported-evidence.md#individual-artifacts)

El fallo de un analizador no detiene a los demás. `auto-parse` ejecuta estos trabajos para cada
equipo descubierto. Los trabajos usan los mismos comandos agrupados por fuente que el análisis
manual, como `parse-ntfs mft`, `parse-registry amcache`, `parse-ese srum` y `parse-file prefetch`:

- Amcache
- [Archivos de directiva de grupo](../artifacts/group-policy.md#files) (`parse-file group-policy`)
- [Estado de las directivas en el Registro](../artifacts/group-policy.md#registry) (`parse-registry group-policy`)
- `$MFT`
- Registros redo/undo de NTFS de `$LogFile`
- Registros de Prefetch y una línea de tiempo de ejecución de Prefetch independiente
- Diario USN
- Índices de directorios `$I30`
- Sectores de arranque `$Boot` y descriptores de seguridad `$Secure:$SDS`
- SRUM
- Registro de acceso de usuarios (UAL)
- [Base de datos de la entidad de certificación de AD CS](../artifacts/certlog.md): cada solicitud de certificado
  de una CA, con su certificado y notas cuando nombra una identidad distinta de la del solicitante
- [Listas de revocación de certificados](../artifacts/certlog.md#crls)
- Análisis de directivas de grupo del `ntds.dit` de un controlador de dominio, con SYSVOL y todos los equipos recopilados
- Cuentas de Active Directory del `ntds.dit` de un controlador de dominio: usuarios, equipos, grupos, cuentas de
  servicio administradas y cuentas de confianza, con sus indicadores, su delegación, sus horas y sus pertenencias a
  grupos
- Escala de tiempo de Windows (`ActivitiesCache.db`): actividades, subidas pendientes y filas eliminadas recuperadas
- [Capability Access Manager](../artifacts/capability-access.md) (`CapabilityAccessManager.db`,
  `CapabilityConsentStorage.db`): usos de la cámara, el micrófono, la ubicación y otras funcionalidades, avisos y
  configuración de privacidad
- [Datos de diagnóstico](../artifacts/event-transcript.md) (`EventTranscript.db`): los eventos que Windows guardó
  para el Visor de datos de diagnóstico
- Notificaciones de Windows (`wpndatabase.db`): notificaciones del sistema, iconos, distintivos y notificaciones sin
  procesar con su texto, las aplicaciones registradas para recibir notificaciones, los canales push y las
  notificaciones eliminadas recuperadas
- Historial, descargas, cookies e historial de formularios de los navegadores web (navegadores basados en Chromium y en Firefox)
- WebCache de Internet Explorer y del Edge heredado: historial, descargas, cookies y entradas de la caché
- Trabajos BITS (`qmgr.db`): cada descarga y subida en cola con su URL, su ruta local, su propietario, su estado, sus errores y su línea de comandos de notificación, además de registros anteriores recuperados (carving) de la base de datos
- Índice de Windows Search: cada archivo, carpeta, correo electrónico y página web indizados, con sus metadatos y su extracto de texto, de `Windows.edb` y de las bases de datos SQLite de Windows 11 22H2 y posteriores, en una sola tabla
- Archivos PST, OST, MSG y OFT de Outlook: carpetas, elementos, destinatarios, adjuntos, contactos, elementos de calendario y tareas
- Accesos directos LNK
- Jump Lists
- [Pestañas del Bloc de notas](../artifacts/notepad-tabs.md): las pestañas del Bloc de notas de Windows 11 con sus
  archivos, su configuración y su texto (con las ediciones sin guardar reproducidas) y el orden de las pestañas de sus
  ventanas
- Papelera de reciclaje: rutas originales, tamaños, horas de eliminación y usuarios de los elementos eliminados
- [Cachés de miniaturas](../artifacts/thumbcache.md): cada miniatura que el Explorador guardó en la caché, con su ID
  de caché, su tipo de imagen, su tamaño y su SHA-256 (las imágenes no se guardan)
- Archivos de tareas programadas (`Windows\System32\Tasks` y `Windows\Tasks\*.job`): acciones, cuenta,
  desencadenadores, configuración y datos de registro de cada tarea, y la última ejecución de un archivo `.job`
- Cachés de mapas de bits de RDP: las teselas de las pantallas remotas que vio un usuario, con una imagen de collage
  de cada archivo de caché
- Registros de AnyDesk, TeamViewer, Splashtop, RustDesk, Atera y ScreenConnect: conexiones, solicitudes de sesión, ID
  y direcciones remotos, autenticaciones, transferencias de archivos, comandos y finales de sesión
- ShimCache
- Persistence Hunter (131 comprobaciones de persistencia entre fuentes con perfiles de permitidos y
  bloqueados)
- Historial de detecciones de Defender: cada detección con su estado, usuario, proceso y recursos,
  incluidas las amenazas que nunca se pusieron en cuarentena
- Metadatos de la cuarentena de Defender
- Historial de los cuadros de diálogo Abrir y Guardar como
- todas las claves y valores del Registro, incluidos los datos eliminados recuperables
- servicios, RecentDocs, TaskCache, cuentas SAM, ubicaciones de inicio automático del Registro,
  UserAssist, BAM, programas instalados, MuiCache, ShellBags y dispositivos USB
- información del sistema: nombres, versión de Windows, zona horaria, último apagado, perfiles y
  SID
- la directiva de auditoría: qué eventos de seguridad estaba configurado para registrar el sistema
- configuración de arranque (BCD y BCD-Template)
- perfiles de red, interfaces, recursos compartidos, proxies de puertos y rutas
- nombres y horas de los secretos LSA, e inicios de sesión de dominio en caché en uso (no se
  descifra nada)
- [Credenciales y claves de DPAPI](../artifacts/dpapi.md): claves maestras, CREDHIST, archivos del Administrador de
  credenciales, bóvedas, perfiles Wi-Fi y claves de navegadores Chromium, con lo que abre el propio `DPAPI_SYSTEM`
  del equipo (no se aceptan contraseñas y no se revela ningún secreto)
- [Registros del Asistente para la compatibilidad de programas](../artifacts/pca.md)
- [Registros de uso del CLR de .NET](../artifacts/clr-usage-logs.md)
- [Repositorio WMI](../artifacts/wmi-repository.md)
- [Historial de PowerShell](../artifacts/powershell-history.md), [Transcripciones de PowerShell](../artifacts/powershell-transcripts.md), [Historial de shells Unix y REPL](../artifacts/shell-history.md)
- [CryptnetUrlCache](../artifacts/cryptnet-url-cache.md)
- [Registros del Firewall de Windows](../artifacts/firewall.md)
- [Registros W3C de IIS y HTTPERR](execution.md#parse-file-iis)
- [Registros de acceso web](../artifacts/web-access-logs.md) (Apache, Nginx y Tomcat)
- [Registros de protección de Defender](../artifacts/defender-logs.md)
- [Compatibilidad de aplicaciones](../artifacts/appcompat.md), [FeatureUsage, RecentApps y elementos anclados a la barra de tareas](../artifacts/featureusage.md), [Historial de aplicaciones](../artifacts/app-history.md)
- [Listas de elementos usados recientemente](../artifacts/mru.md), [Microsoft Office](../artifacts/office.md), [Configuración de seguridad](../artifacts/security-settings.md)

Persistence Hunter conserva todas las gravedades (`--min-severity info`), incluidas las
coincidencias parciales con la lista de permitidos. `LOW` es una clasificación que hay que
investigar; la ausencia de metadatos de firma también puede producirla para comandos maliciosos. El
inventario automático no descarta estas entradas con el umbral medio predeterminado del comando
manual.

El cazador utiliza un único proceso de trabajo dentro de cada proceso de análisis automático. Así
se evita que `auto-parse -T <N>` multiplique su presupuesto de procesos por otro grupo del tamaño
del número de CPU en cada proceso hijo. El comando independiente `persistence-hunter -T <N>`
controla los hilos de trabajo propios del cazador.

La salida CSV de `$MFT` incluye todas las marcas de tiempo y los nombres cortos. La salida del
Registro incluye los datos sin procesar y una interpretación FILETIME de los valores `REG_QWORD`.
La salida JSON y JSONL de SRUM incluye metadatos del estado de los valores. Los archivos de
Defender y los flujos residentes de `$MFT` **no se extraen** automáticamente.

Con `--mft-slack`, la salida de `$MFT` también incluye los nombres de archivo que quedan en el espacio residual (slack) de los registros FILE, tal como los escribe [`parse-ntfs mft -x`](../artifacts/mft.md): filas marcadas con `FromSlack` en CSV y `SlackFileNames` en JSON y JSONL. `--code-page` se aplica a los archivos LNK, las Jump Lists, ShellBags y OpenSaveMRU.

Un artefacto que no se recopiló es una tarea `skipped` normal, no un fallo.

## Estructura de la salida { #output-layout }

Los resultados se organizan por equipo y por categoría de investigación. Los directorios de
categoría usan PascalCase, como `Accounts` y `FileAndFolderOpening`. Las tablas de Amcache y de Jump
Lists se ubican directamente en sus categorías con prefijos en el nombre de archivo. Los nombres de los directorios de equipo conservan la grafía con la que se descubrieron. Los directorios de salida
existentes no se migran; elija un nuevo directorio de salida al pasar de la nomenclatura antigua. Cada analizador escribe un
archivo `<artifact>-logs.txt` junto a sus resultados, también cuando el artefacto no se recopiló.
CSV mantiene tablas separadas porque cada artefacto tiene columnas diferentes:

```text
<OUTPUT>/
├── manifest.json
├── manifest.csv
├── HOST1/
│   ├── Accounts/
│   │   ├── CertLog.csv
│   │   ├── CertLog-CRLs.csv
│   │   ├── CertLog-logs.txt
│   │   ├── DPAPI.csv
│   │   ├── DPAPI-logs.txt
│   │   ├── Registry-LsaSecrets.csv
│   │   ├── Registry-LsaSecrets-logs.txt
│   │   ├── Registry-SAM.csv
│   │   └── Registry-SAM-logs.txt
│   ├── Applications/
│   │   ├── Registry-AppHistory.csv
│   │   ├── Registry-AppHistory-logs.txt
│   │   ├── Registry-InstalledPrograms.csv
│   │   └── Registry-InstalledPrograms-logs.txt
│   ├── BrowserActivity/
│   │   ├── Browser-Cookies.csv
│   │   ├── Browser-Downloads.csv
│   │   ├── Browser-FormHistory.csv
│   │   ├── Browser-History.csv
│   │   ├── Browser-logs.txt
│   │   ├── WebCache-Containers.csv
│   │   ├── WebCache-Cookies.csv
│   │   ├── WebCache-Downloads.csv
│   │   ├── WebCache-Entries.csv
│   │   ├── WebCache-History.csv
│   │   └── WebCache-logs.txt
│   ├── Communication/
│   │   ├── Notifications.csv
│   │   ├── Notifications-logs.txt
│   │   ├── Outlook-Attachments.csv
│   │   ├── Outlook-Calendar.csv
│   │   ├── Outlook-Contacts.csv
│   │   ├── Outlook-Files.csv
│   │   ├── Outlook-Folders.csv
│   │   ├── Outlook-Items.csv
│   │   ├── Outlook-Recipients.csv
│   │   ├── Outlook-Tasks.csv
│   │   └── Outlook-logs.txt
│   ├── ExternalDevices/
│   │   ├── Registry-USB.csv
│   │   └── Registry-USB-logs.txt
│   ├── FileAndFolderOpening/
│   │   ├── JumpLists-AutomaticDestinations.csv
│   │   ├── JumpLists-CustomDestinations.csv
│   │   ├── JumpLists-logs.txt
│   │   ├── LNK.csv
│   │   ├── LNK-logs.txt
│   │   ├── NotepadTabs.csv
│   │   ├── NotepadTabs-logs.txt
│   │   ├── Registry-Office.csv
│   │   ├── Registry-Office-logs.txt
│   │   ├── Registry-MRU.csv
│   │   ├── Registry-MRU-logs.txt
│   │   ├── Registry-OpenSaveMRU.csv
│   │   ├── Registry-OpenSaveMRU-logs.txt
│   │   ├── Registry-RecentDocs.csv
│   │   ├── Registry-RecentDocs-logs.txt
│   │   ├── Registry-ShellBags.csv
│   │   └── Registry-ShellBags-logs.txt
│   ├── FileExistence/
│   │   ├── RecycleBin.csv
│   │   ├── RecycleBin-logs.txt
│   │   ├── Registry-Amcache-Devices.csv
│   │   ├── Registry-Amcache-Files.csv
│   │   ├── Registry-Amcache-Summary.csv
│   │   ├── Registry-Amcache-logs.txt
│   │   ├── Registry-ShimCache.csv
│   │   ├── Registry-ShimCache-logs.txt
│   │   ├── Thumbcache.csv
│   │   ├── Thumbcache-logs.txt
│   │   ├── WindowsSearch.csv
│   │   └── WindowsSearch-logs.txt
│   ├── FileSystem/
│   │   ├── Boot.csv
│   │   ├── Boot-logs.txt
│   │   ├── I30.csv
│   │   ├── I30-logs.txt
│   │   ├── LogFile.csv
│   │   ├── LogFile-logs.txt
│   │   ├── MFT.csv
│   │   ├── MFT-logs.txt
│   │   ├── SecureSDS.csv
│   │   ├── SecureSDS-logs.txt
│   │   ├── UsnJournal.csv
│   │   └── UsnJournal-logs.txt
│   ├── NetworkActivity/
│   │   ├── BitsJobs.csv
│   │   ├── BitsJobs-logs.txt
│   │   ├── CryptnetUrlCache.csv
│   │   ├── CryptnetUrlCache-logs.txt
│   │   ├── FirewallLogs.csv
│   │   ├── FirewallLogs-logs.txt
│   │   ├── IIS-Requests.csv  # when IIS logs are found
│   │   ├── IIS-SigmaAlerts.csv  # with --sigma or --sigma-rules
│   │   ├── IIS-logs.txt
│   │   ├── Registry-Networks.csv
│   │   ├── Registry-Networks-logs.txt
│   │   ├── SRUM-NetworkConnections.csv
│   │   ├── SRUM-NetworkUsages.csv
│   │   ├── SRUM-PushNotifications.csv
│   │   ├── WebAccessLogs-Requests.csv
│   │   ├── WebAccessLogs-SigmaAlerts.csv
│   │   └── WebAccessLogs-logs.txt
│   ├── LateralMovement/
│   │   ├── GPO-GPOs.csv  # and the other GPO-<Table>.csv tables, from a domain controller
│   │   ├── GPO-logs.txt
│   │   ├── NTDS.csv  # accounts, computers and groups, from a domain controller
│   │   ├── NTDS-logs.txt
│   │   ├── RdpCache/  # collages; also every tile with --extract-rdp-tiles
│   │   ├── RdpCache.csv
│   │   ├── RdpCache-logs.txt
│   │   ├── Registry-RemoteAccess.csv
│   │   ├── Registry-RemoteAccess-logs.txt
│   │   ├── RemoteAccessLogs.csv
│   │   ├── RemoteAccessLogs-logs.txt
│   │   ├── UAL-Clients.csv
│   │   ├── UAL-RoleAccess.csv
│   │   ├── UAL-SystemIdentity.csv
│   │   └── UAL-logs.txt
│   ├── Persistence/
│   │   ├── PersistenceHunter.csv
│   │   ├── PersistenceHunter-logs.txt
│   │   ├── Registry-BCD.csv
│   │   ├── Registry-BCD-logs.txt
│   │   ├── Registry-Persistence.csv
│   │   ├── Registry-Persistence-logs.txt
│   │   ├── Registry-Services.csv
│   │   ├── Registry-Services-logs.txt
│   │   ├── Registry-TaskCache.csv
│   │   ├── Registry-TaskCache-logs.txt
│   │   ├── ScheduledTasks.csv
│   │   ├── ScheduledTasks-logs.txt
│   │   ├── WMIRepository.csv
│   │   └── WMIRepository-logs.txt
│   ├── ProcessExecution/
│   │   ├── ActivitiesCache.csv
│   │   ├── ActivitiesCache-logs.txt
│   │   ├── CapabilityAccess.csv
│   │   ├── CapabilityAccess-logs.txt
│   │   ├── Registry-AppCompat.csv
│   │   ├── Registry-AppCompat-logs.txt
│   │   ├── Registry-FeatureUsage.csv
│   │   ├── Registry-FeatureUsage-logs.txt
│   │   ├── Registry-BAM.csv
│   │   ├── Registry-BAM-logs.txt
│   │   ├── Registry-MuiCache.csv
│   │   ├── Registry-MuiCache-logs.txt
│   │   ├── Prefetch.csv
│   │   ├── Prefetch-logs.txt
│   │   ├── PrefetchTimeline.csv
│   │   ├── PrefetchTimeline-logs.txt
│   │   ├── PCA.csv
│   │   ├── PCA-logs.txt
│   │   ├── CLRUsageLogs.csv
│   │   ├── CLRUsageLogs-logs.txt
│   │   ├── SRUM-AppResourceUseInfo.csv
│   │   ├── SRUM-AppTimelineProvider.csv
│   │   ├── Registry-UserAssist.csv
│   │   └── Registry-UserAssist-logs.txt
│   ├── Registry/
│   │   ├── Registry-Dump.csv
│   │   └── Registry-Dump-logs.txt
│   ├── SecurityProducts/
│   │   ├── Registry-SecuritySettings.csv
│   │   ├── Registry-SecuritySettings-logs.txt
│   │   ├── DefenderHistory.csv
│   │   ├── DefenderHistory-logs.txt
│   │   ├── DefenderLogs.csv
│   │   ├── DefenderLogs-logs.txt
│   │   ├── DefenderQuarantine.csv
│   │   ├── DefenderQuarantine-logs.txt
│   │   └── DefenderQuarantined/  # only with -x
│   ├── ShellHistory/
│   │   ├── PowerShellHistory.csv
│   │   ├── PowerShellHistory-logs.txt
│   │   ├── PowerShellTranscripts.csv
│   │   ├── PowerShellTranscripts-logs.txt
│   │   ├── ShellHistory.csv
│   │   └── ShellHistory-logs.txt
│   └── SystemInformation/
│       ├── EventTranscript.csv
│       ├── EventTranscript-logs.txt
│       ├── GroupPolicy.csv
│       ├── GroupPolicy-logs.txt
│       ├── Registry-AuditPolicy.csv
│       ├── Registry-AuditPolicy-logs.txt
│       ├── Registry-GroupPolicy.csv
│       ├── Registry-GroupPolicy-logs.txt
│       ├── Registry-SystemInfo.csv
│       ├── Registry-SystemInfo-logs.txt
│       ├── SRUM-IdentityMap.csv
│       ├── SRUM-VfuProvider.csv
│       └── SRUM-logs.txt
└── HOST2/
    └── …
```

| Categoría | Artefactos |
|---|---|
| `Accounts` | Cuentas locales SAM, nombres y horas de los secretos LSA, claves maestras, credenciales, bóvedas, perfiles Wi-Fi y claves de navegador de DPAPI, solicitudes de certificado de AD CS |
| `Applications` | Historial de aplicaciones (rastros de herramientas de terceros) |
| `Applications` | Programas instalados |
| `BrowserActivity` | Historial, descargas, cookies e historial de formularios de los navegadores web, con las entradas eliminadas recuperadas; WebCache de Internet Explorer y del Edge heredado |
| `Communication` | Archivos PST, OST, MSG y OFT de Outlook: carpetas, elementos, destinatarios, adjuntos, contactos, elementos de calendario y tareas; notificaciones de Windows (`wpndatabase.db`) |
| `ExternalDevices` | Dispositivos y volúmenes USB |
| `FileAndFolderOpening` | Jump Lists, accesos directos LNK, Microsoft Office, listas MRU, pestañas del Bloc de notas, cuadros de diálogo Abrir y Guardar como, RecentDocs, ShellBags |
| `FileExistence` | Amcache, Papelera de reciclaje, ShimCache, cachés de miniaturas, índice de Windows Search |
| `FileSystem` | `$Boot`, `$I30`, `$LogFile`, `$MFT`, `$Secure:$SDS`, Diario USN |
| `NetworkActivity` | Trabajos BITS (descargas y subidas en cola); caché de URL de CryptoAPI (descargas de `certutil -urlcache`, CRL y respuestas OCSP); registros del Firewall de Windows (conexiones permitidas y paquetes descartados); solicitudes de IIS y, con `--sigma`, sus alertas Sigma; perfiles de red, interfaces, recursos compartidos, proxies de puertos y rutas; conexiones, tráfico y notificaciones push de SRUM; registros de acceso de Apache, Nginx y Tomcat con sus alertas de Sigma |
| `LateralMovement` | Conexiones salientes de Escritorio remoto, PuTTY y WinSCP de los usuarios, unidades asignadas y recursos compartidos; registros de AnyDesk, TeamViewer, Splashtop, RustDesk, Atera y ScreenConnect; cachés de mapas de bits de RDP (las teselas de las pantallas remotas); registro de acceso de usuarios (los clientes de los roles de un servidor); directivas de grupo a partir del `ntds.dit` y de SYSVOL de un controlador de dominio; cuentas, equipos y grupos de Active Directory a partir del `ntds.dit` |
| `Persistence` | Hallazgos de Persistence Hunter, configuración de arranque (BCD), inicios automáticos del Registro, servicios, TaskCache, archivos de tareas programadas (`Windows\System32\Tasks` y `Windows\Tasks\*.job`), Repositorio WMI |
| `ProcessExecution` | Compatibilidad de aplicaciones, BAM y DAM, Capability Access Manager (usos de la cámara, el micrófono y la ubicación), registros de uso del CLR de .NET, FeatureUsage y elementos anclados, MuiCache, Prefetch, línea de tiempo de Prefetch, actividad de aplicaciones/CPU de SRUM, UserAssist, Escala de tiempo de Windows (`ActivitiesCache.db`) |
| `Registry` | Claves y valores generales de los hives, incluidos los registros recuperados |
| `SecurityProducts` | Historial de detecciones de Defender; metadatos de la cuarentena de Defender y contenido extraído opcional; configuración de seguridad (Defender, UAC, protección de credenciales, RDP, cortafuegos, registro) |
| `ShellHistory` | Historial de comandos de PowerShell PSReadLine (la fecha de modificación del archivo es un metadato; no hay horas de ejecución de comandos); historiales de los shells de Unix (Git Bash y WSL) y de los prompts de Python y Node.js |
| `SystemInformation` | Nombres, versión de Windows, zona horaria, último apagado, perfiles, SID y directiva de auditoría; datos de diagnóstico (`EventTranscript.db`); energía/capacidad de SRUM, mapas de identidades y proveedores desconocidos |

Las categorías ayudan a organizar las investigaciones; no son una prueba de una actividad
concreta. Por ejemplo, las entradas de Amcache y ShimCache por sí solas no demuestran una
ejecución. SRUM registra el uso de recursos; consulte la guía del artefacto antes de sacar
conclusiones sobre la ejecución de un programa.

CSV, JSON y JSONL usan las mismas categorías. Un archivo `<artifact>-logs.txt` por cada trabajo de
analizador contiene su comando exacto y sus mensajes; por ejemplo, `HOST1/FileSystem/MFT-logs.txt`
y `HOST1/ProcessExecution/Prefetch-logs.txt`. JSON y JSONL usan los mismos nombres de archivo de
registro. Amcache y Jump Lists tienen cada uno un registro compartido junto a sus tablas con prefijo. Las tablas de proveedores de SRUM se ubican directamente
en `NetworkActivity`, `ProcessExecution` y `SystemInformation`, con un archivo compartido
`SystemInformation/SRUM-logs.txt`. No se crea ningún subdirectorio `logs/`.

Los nombres de archivo CSV predeterminados son `Registry-SAM.csv`, `LNK.csv`, `RecycleBin.csv`, `RdpCache.csv`, `Registry-RecentDocs.csv`, `Registry-ShimCache.csv`, `LogFile.csv`,
`I30.csv`, `MFT.csv`, `UsnJournal.csv`, `Boot.csv`, `SecureSDS.csv`, `Registry-Networks.csv`, `Registry-Persistence.csv`, `Registry-Services.csv`, `Registry-TaskCache.csv`, `Registry-BCD.csv`,
`PersistenceHunter.csv`,
`PCA.csv`,
`CLRUsageLogs.csv`,
`BitsJobs.csv`,
`CryptnetUrlCache.csv`,
`FirewallLogs.csv`,
`NotepadTabs.csv`,
`WebAccessLogs-Requests.csv`, `WebAccessLogs-SigmaAlerts.csv`,
`NTDS.csv`,
`PowerShellHistory.csv`, `PowerShellTranscripts.csv`,
`ShellHistory.csv`,
`ScheduledTasks.csv`, `WMIRepository.csv`,
`Registry-LsaSecrets.csv`,
`DPAPI.csv`,
`GroupPolicy.csv`, `Registry-GroupPolicy.csv`,
`PrefetchTimeline.csv`, `Prefetch.csv`, `Registry-UserAssist.csv`, `Registry-AppCompat.csv`, `Registry-Office.csv`, `Registry-FeatureUsage.csv`, `Registry-AppHistory.csv`, `Registry-MRU.csv`, `Registry-SystemInfo.csv`, `Registry-RemoteAccess.csv`, `RemoteAccessLogs.csv`, `Registry-OpenSaveMRU.csv`, `Registry-InstalledPrograms.csv`, `Registry-BAM.csv`, `Registry-MuiCache.csv`, `Registry-ShellBags.csv`, `Registry-USB.csv`, `Registry-SecuritySettings.csv`, `Registry-AuditPolicy.csv`, `Registry-Dump.csv`,
`DefenderHistory.csv`, `DefenderLogs.csv`, `DefenderQuarantine.csv`, `Thumbcache.csv`, `WindowsSearch.csv`, `ActivitiesCache.csv`, `Notifications.csv`, `CapabilityAccess.csv` y `EventTranscript.csv`. Las tablas derivadas del Registro usan el prefijo `Registry-`, incluidas
`Registry-ShimCache.csv`, `Registry-UserAssist.csv`, `Registry-BAM.csv` y `Registry-SystemInfo.csv`.
Las claves y valores generales de los hives están en `Registry-Dump.csv`. Las tablas de Amcache son
`FileExistence/Registry-Amcache-Devices.csv`, `Registry-Amcache-Files.csv`
y `Registry-Amcache-Summary.csv`. Las Jump Lists usan
`FileAndFolderOpening/JumpLists-AutomaticDestinations.csv` y
`JumpLists-CustomDestinations.csv`. No hay subdirectorios de Amcache ni de Jump Lists.
Las tablas de SRUM usan nombres de archivo `SRUM-` directamente bajo su categoría, por ejemplo
`NetworkActivity/SRUM-NetworkConnections.csv`.
Las solicitudes de IIS están en `NetworkActivity/IIS-Requests.csv`, junto con `IIS-logs.txt`. Con `--sigma` o
`--sigma-rules`, las coincidencias con las reglas están en `IIS-SigmaAlerts.csv`; consulte
[Registros W3C de IIS y HTTPERR](execution.md#parse-file-iis).
Las tablas del registro de acceso de usuarios están en `LateralMovement`, un archivo por tabla, como
`UAL-Clients.csv` y `UAL-SystemIdentity.csv`, junto con `UAL-logs.txt`; consulte
[Registro de acceso de usuarios (UAL)](../artifacts/ual.md#automatic-parsing).
Las tablas de directivas de grupo están en `LateralMovement`, un archivo por tabla, como `GPO-GPOs.csv` y
`GPO-Affected.csv`, junto con `GPO-logs.txt`; consulte
[Análisis de directivas de grupo](gpo-analysis.md#in-auto-parse-and-super-timeline).
Las cuentas de Active Directory están en `LateralMovement/NTDS.csv`, junto a las tablas de directivas de grupo,
con `NTDS-logs.txt`; consulte [Cuentas de Active Directory](../artifacts/ntds.md#automatic-parsing).
Los registros de DPAPI están en `Accounts/DPAPI.csv`, con `DPAPI-logs.txt`. Contienen metadatos y lo que abre el
propio `DPAPI_SYSTEM` del equipo, con solo la longitud de los secretos; consulte
[Credenciales y claves de DPAPI](../artifacts/dpapi.md#automatic-parsing).
Los registros de la caché de mapas de bits de RDP están en `LateralMovement/RdpCache.csv`, y el collage de cada
archivo de caché, en `LateralMovement/RdpCache/<user>/<cache file>/`, con cada tesela al lado cuando se indica
`--extract-rdp-tiles`; consulte [Caché de mapas de bits de RDP](../artifacts/rdp-cache.md#automatic-parsing).
Las tablas de los navegadores web están en `BrowserActivity`: `Browser-History.csv`, `Browser-Downloads.csv`,
`Browser-Cookies.csv` y `Browser-FormHistory.csv`, junto con `Browser-logs.txt`; consulte
[Navegadores web](../artifacts/browser.md#automatic-parsing). Las tablas WebCache de Internet Explorer y del Edge
heredado también están allí: `WebCache-History.csv`, `WebCache-Downloads.csv`,
`WebCache-Cookies.csv`, `WebCache-Entries.csv` y `WebCache-Containers.csv`, junto con
`WebCache-logs.txt`; consulte [Internet Explorer y Edge heredado](../artifacts/webcache.md#automatic-parsing).
Las tablas de Outlook están en `Communication`: `Outlook-Files.csv`, `Outlook-Folders.csv`,
`Outlook-Items.csv`, `Outlook-Recipients.csv`, `Outlook-Attachments.csv`, `Outlook-Contacts.csv`,
`Outlook-Calendar.csv` y `Outlook-Tasks.csv`, junto con `Outlook-logs.txt`; consulte
[Outlook](../artifacts/outlook.md#automatic-parsing). Las notificaciones de Windows están en
`Communication/Notifications.csv`, junto con `Notifications-logs.txt`; consulte
[Notificaciones de Windows](../artifacts/notifications.md#timeline-behavior).
Consulte la [tabla completa de ubicación de SRUM](../artifacts/srum.md#categorized-auto-parse-output).

Los registros coinciden con el nombre del artefacto en mayúsculas, como `Registry-SAM-logs.txt`,
`PrefetchTimeline-logs.txt` y `Registry-UserAssist-logs.txt`. Los archivos JSON/JSONL usan las
mismas raíces, por ejemplo `MFT.jsonl`; el identificador `Artifact` del registro es `mft` para las
consultas. Las salidas con varias tablas tienen `Registry-Amcache-logs.txt` o `JumpLists-logs.txt`
junto a sus tablas. El registro compartido de SRUM está en `SystemInformation`.


`manifest.json` registra el `Hostname` original descubierto, la identidad `Comp` única de la salida
y de los registros, la procedencia del nombre de host, las rutas de las evidencias, la `Category`
del artefacto, las líneas de comandos, la duración, el código de salida, la ruta del resultado, la
ruta del registro, la línea de tiempo JSONL solicitada y cualquier error de exportación, si se
solicitó la extracción de Defender,
y si cada tarea
se completó correctamente, produjo resultados parciales, se omitió o falló. Una tarea que leyó bases de datos ESE sucias las enumera en
`EseLogReplay`, con los registros de transacciones reproducidos o el motivo por el que no se reprodujeron.

Auto-parse no escribe ninguna ruta absoluta, por lo que los resultados pueden compartirse sin
revelar dónde se encuentran las evidencias, los resultados o Juntei en el sistema de análisis:

- Las rutas de las evidencias son relativas al directorio de evidencias. La terminal enumera cada
  equipo con su directorio dentro de las evidencias (`HOST1: ./HOST1_F`), y los analizadores se
  ejecutan en el directorio de evidencias y reciben rutas de ese tipo. Las columnas de ruta de
  origen de los resultados (`SourceFile`, `SourcePath`, …), los registros y los campos
  `EvidenceRoot` y `WindowsDirectories` de los manifiestos indican dónde está cada archivo dentro
  de las evidencias (`./HOST1_F/C/Windows/Prefetch/CMD.EXE-6D6290C5.pf`).
- Las rutas de resultados de los manifiestos y registros (`Output`, `OutputFiles`, `Log`,
  `JSON-Timeline`, las rutas de salida en `Command`) y el `ExtractedFile` de Defender son relativas
  al directorio de salida (`./HOST1/ProcessExecution/Prefetch.csv`, `../siem.jsonl` para una línea
  de tiempo situada junto a él). `Command` empieza por el nombre del programa (`juntei`); sus rutas
  de evidencias son relativas al directorio de evidencias y sus rutas de salida, al directorio de
  salida.
- `EvidenceDirectory` y `OutputDirectory` son los nombres de los dos directorios.
  `ManifestVersion` 2 marca los manifiestos que registran las rutas de resultados desde el
  directorio de salida; los manifiestos anteriores no tienen `ManifestVersion` y las registran tal
  como se pasaron a `-o`. Una nueva ejecución con `-C` lee ambos.
- La terminal muestra una ruta de salida o de línea de tiempo tal como se indicó cuando es
  relativa, y desde el directorio actual cuando es absoluta (`../results/`).

Después del número de procesos en paralelo, la terminal muestra el tamaño total de los archivos de
los sistemas Windows encontrados (`Total filesize: 26.1 MiB`).

El mensaje de progreso muestra el equipo y el artefacto activos seguidos de un tamaño de entrada
aproximado, por ejemplo `HOST1 / prefetch (~2.0 MiB)`. Un grupo de archivos usa su tamaño
combinado; cada tarea de MFT, LogFile o Diario USN muestra el tamaño de su entrada individual. Las
estimaciones excluyen los registros de transacciones auxiliares y los archivos de enriquecimiento,
y no predicen el tamaño de la salida analizada.

`manifest.csv` proporciona el mismo índice de tareas como una tabla apta para hojas de cálculo, con
una fila por tarea de analizador. Incluye `Comp`, el `Hostname` original, `FQDN`, `HostnameSource`,
`EvidenceRoot`, `Artifact`, `Category`, `OutputType`, `Purpose`, `Status`, `DurationMs`,
`ExitCode`, `Output`, `OutputFiles`, `Log`, `Error` y `Command`. `Purpose` es `artifact` para los
resultados clasificados o `json_timeline` para la pasada JSONL nativa adicional que se usa con CSV.
`OutputType` es el formato de salida real del analizador. `Command` es una matriz JSON con el
ejecutable y sus argumentos, que conserva los espacios y las comillas.
Para SRUM, `Output` es el directorio del equipo, `OutputFiles` es una matriz JSON con las rutas de
salida exactas de sus proveedores y `Category` indica la ubicación del registro compartido
(`SystemInformation`). Los archivos se clasifican individualmente; `OutputFiles` también aparece en
el manifiesto JSON.

Filtre `Status` por `skipped` o `failed` para encontrar las tareas que requieren revisión; el
`Error` de una tarea omitida puede estar vacío, con la explicación en su archivo `Log`.

Revise también las tareas WMI marcadas como `partial`. Si quedan datos sin decodificar o se necesita una generación anterior, `auto-parse` conserva las filas legibles, las incluye en la exportación JSONL combinada si se solicita y termina con el código 1. Una recuperación completa desde otra copia de la misma generación solo genera una advertencia.

El resumen de la terminal incluye el número total y el tamaño de los archivos normales que hay en
ese momento bajo el directorio de salida, incluidos ambos manifiestos, los registros de los
analizadores y los archivos extraídos. No se siguen los enlaces simbólicos. Los tamaños se escalan
automáticamente con el mismo formateador que `Total filesize`, con unidades como `KiB`, `MiB` y
`GiB`:

```text
Results saved: output/ ( 125 files / 40.5 MiB )
```

Las tablas de Amcache y SRUM usan `-Source1`, `-Source2`, etc. cuando se recopilaron varias bases de
datos de origen. El registro compartido del analizador registra la correspondencia entre las rutas
originales y las finales, y los registros JSON/JSONL conservan la procedencia de la fuente. Las
tareas CSV de Amcache/Jump Lists enumeran las rutas exactas de sus tablas en el campo
`OutputFiles` del manifiesto; su `Output` es el directorio de la categoría de investigación. Las
exportaciones JSON y JSONL de Amcache y Jump Lists ya son archivos únicos llamados
`Registry-Amcache.json[l]` y `JumpLists.json[l]`. La línea de tiempo combinada `-j` conserva el
mismo contenido de los registros y los mismos valores de `Artifact`.
`--clobber` utiliza el manifiesto anterior para eliminar las salidas registradas, incluidos los
nombres anteriores, conservando los archivos de categoría no relacionados. Una recopilación normal de un solo volumen escribe los registros de `$MFT` y del Diario USN directamente en
`FileSystem/MFT.csv` y `FileSystem/UsnJournal.csv`. Los volúmenes recopilados adicionales usan
archivos hermanos numerados, como `FileSystem/MFT-2.csv` y `FileSystem/MFT-2-logs.txt`.

## Instantáneas de Kumade { #kumade-shadow-copies }

Pase la exportación completa de Kumade a `-d`. Conserve `Plan.json` o `Manifest.jsonl` junto a las
carpetas de los volúmenes. No se crean ni se montan instantáneas. La estructura antigua `C/VSS1_…`
requiere espacio temporal en la salida para aislar una copia de los archivos actuales.

Cada origen tiene su propio inventario. `SourceVolume` y `KumadeSourceID` identifican el volumen y
la carpeta de origen. `SourceKind` distingue la adquisición directa (`Live`), la instantánea tomada
durante la adquisición (`CollectorSnapshot`) y las anteriores (`Historical`). `ShadowCopyID` y
`ShadowCopyCreatedUTC` indican el identificador y la fecha de creación cuando se conocen.

Abra `SystemInformation/ShadowCopyFindings.csv` en la carpeta histórica para buscar eventos EVTX y
claves del Registro que solo figuran en la copia anterior, así como valores ausentes o modificados.
`ComparisonUnavailable` indica que faltan datos para comparar. La retención, la rotación y el
alcance de la adquisición también explican diferencias. La hora del evento o de la última escritura
de la clave no determina cuándo desapareció un dato.

## JSON e ingesta en SIEM { #json-and-siem-ingestion }

Cada registro JSON o JSONL recibe dos campos de nivel superior:

- `Comp`: el sistema de origen.
- `Artifact`: el analizador de Juntei que generó el registro, como `mft` o `prefetch-timeline`.

`-j, --json-timeline <FILE>` crea un archivo JSONL adicional, independientemente del formato de los
resultados individuales. Se conservan todas las salidas clasificadas y sus registros:

```bash
# Default CSV tables plus a SIEM timeline
juntei auto-parse -d evidence -o parsed -j parsed/timeline.jsonl

# Pretty JSON results plus a SIEM timeline
juntei auto-parse -d evidence -o parsed-json -t json -j parsed-json/timeline.jsonl

# Individual JSONL results plus a consolidated JSONL timeline
juntei auto-parse -d evidence -o parsed-jsonl -t jsonl -j parsed-jsonl/timeline.jsonl
```

El nombre de archivo se usa tal como se indica; las rutas relativas lo son respecto al directorio
de trabajo actual. Puede estar en la raíz de la salida, en otro subdirectorio de salida no
reservado o fuera del directorio de salida. No se pueden usar como destino las evidencias, los
manifiestos, los resultados o registros de cada equipo ni los directorios temporales de los
analizadores. Un archivo existente requiere `-C`; una exportación fallida lo deja intacto.

En **modo CSV**, Juntei realiza una pasada JSONL nativa adicional para que el archivo del SIEM
conserve los tipos numéricos y booleanos, los datos anidados, los campos sin procesar y los
metadatos que las tablas CSV pueden omitir. Los trabajos adicionales comparten el mismo límite de
concurrencia `-T`, no vuelven a extraer el contenido de la cuarentena y tienen registros auxiliares
`*-json-timeline-logs.txt` independientes. Ambos manifiestos distinguen su finalidad y su formato de
salida. Los archivos JSONL temporales se eliminan tras una ejecución correcta; se conservan si un
analizador o la exportación fallan. Tenga en cuenta el tiempo de procesamiento adicional y el
espacio temporal en disco.

En **modo JSON**, Juntei transmite los resultados existentes a JSONL compacto sin volver a analizar
las evidencias. Los informes de Amcache se expanden en los mismos registros individuales de
resumen, archivo y dispositivo que el JSONL nativo. En **modo JSONL**, los registros
anotados existentes se combinan directamente. Todos los modos usan la misma estructura de registro
para el SIEM. El conjunto de datos conserva las marcas de tiempo nativas y los campos de cada
artefacto; no inventa una marca de tiempo de evento común ni ordena globalmente artefactos
heterogéneos.

La tabla `Findings` solo se conserva si está presente en un informe histórico; la nueva salida del analizador no la crea.

```bash
jq -c 'select(.Comp == "HOST1" and .Artifact == "prefetch")' parsed/timeline.jsonl
jq -r 'select(.Artifact == "mft") | .FullPath? // empty' parsed/timeline.jsonl
```

`manifest.json` registra la ruta `JSON-Timeline` solicitada y cualquier `JSON-TimelineError`. Sus
registros de tareas, y `manifest.csv`, siguen apuntando a las salidas de artefactos conservadas.
Los trabajos CSV correctos dedicados solo a la línea de tiempo hacen referencia al archivo JSONL
final en lugar de a los archivos temporales eliminados. Si algún analizador falla, la ejecución
termina con error y la línea de tiempo solo contiene los resultados correctos; revise los
manifiestos y los registros de las categorías antes de considerarla completa. El resumen de número
y tamaño de archivos abarca los archivos del directorio de salida; una línea de tiempo externa se
indica por separado como `JSONL timeline: <FILE>`.

## Rendimiento { #performance }

Los trabajos de los analizadores son procesos independientes, por lo que los artefactos que
consumen mucha CPU pueden ejecutarse al mismo tiempo y un daño en un analizador no puede detener la
ejecución completa. De forma predeterminada, Juntei utiliza el número de CPU lógicas. Limite la
concurrencia cuando las evidencias estén en un disco lento o el sistema tenga poca memoria:

```bash
juntei auto-parse -d evidence -o parsed -T 4
```

## Uso { #usage }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei auto-parse -d <EVIDENCE> -o <OUTPUT> [OPTIONS]

Web Server Sigma:
      --sigma               Scan IIS, Apache, Nginx and Tomcat requests with the bundled webserver Sigma rules
      --sigma-rules <PATH>  Also load webserver rules from a YAML file or directory (enables the scan)

Input:
  -d, --directory <EVIDENCE>       Evidence directory containing one or more collected Windows systems
      --max-depth <DEPTH>          Maximum directory depth at which to discover a Windows directory [default: 10]
      --vhdx                       Parse VHDX images natively on Linux, macOS and Windows (read-only; temporary disk space required)
      --e01                        Parse E01/Ex01 images natively (split images from their first segment; temporary disk space required)
      --temp-dir <DIR>             Directory for private image staging (default: output filesystem)
      --image-layout <LAYOUT>      Source layout for native directory indexes (auto detects Windows at the volume root) [default: auto] [possible values: auto, disk, collection]
      --map-drive <LETTER=VOLUME>  Assign a drive letter in one image, e.g. D=Volume-3 (repeatable)
      --no-log-replay              Read ESE databases without replaying transaction logs

Output:
  -o, --output <DIR>                  New directory in which to create per-computer results
  -t, --output-type <TYPE>            Output type: csv (default), json, or jsonl [default: csv]
  -j, --json-timeline <FILE>          Create a single JSONL timeline to import into a SIEM
  -Z, --timezone <OFFSET>             Display parsed timestamps using a fixed UTC offset (UTC by default) [default: +00:00]
  -C, --clobber                       Overwrite outputs in an existing directory (never deletes unrelated files)
  -x, --extract-defender-quarantined  Extract Defender-quarantined files
      --extract-rdp-tiles             Save each RDP bitmap cache tile as a BMP image too, not only the collages

Performance:
  -T, --threads <N>  Parser processes to run at once (default: logical CPU count)

Parsing:
      --code-page <NUMBER>  Windows code page for ANSI strings in LNK files, Jump Lists, ShellBags and OpenSaveMRU [default: 1252]
      --mft-slack           Recover the file names left in the slack of $MFT records

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

Utilice un directorio de salida nuevo siempre que sea posible. `-C` elimina o sobrescribe solo los
destinos exactos generados para esta ejecución, de modo que un artefacto que ahora falte no pueda
dejar un resultado obsoleto. No elimina archivos no relacionados ni el árbol de salida completo.
También elimina, antes del análisis, los directorios `SecurityProducts/DefenderQuarantined/` y
`LateralMovement/RdpCache/` de cada equipo y el directorio reservado `defender-quarantined/` de la
estructura plana anterior, tanto si la nueva ejecución usa `-x` o `--extract-rdp-tiles` como si no.

Utilice un directorio de salida nuevo al pasar de una estructura plana antigua. Los archivos
CSV/JSON anteriores no se reubican ni se eliminan automáticamente.

!!! danger "Trate el contenido extraído de Defender como malware"
    `-x, --extract-defender-quarantined` escribe en disco el contenido en cuarentena dentro del
    directorio `SecurityProducts/DefenderQuarantined/` de cada equipo. Los flujos binarios recuperados terminan en `.quarantined`, y Juntei
    elimina el permiso de ejecución. Cada descriptor de seguridad binario recibe además un informe legible `.security_descriptor.txt`
    con la propiedad, los permisos y el SDDL. No ejecute nunca las cargas útiles recuperadas. Utilice
    un sistema de análisis aislado y cuente con que el antivirus o el software EDR alerten sobre el
    contenido recuperado o lo eliminen.

Consulte [cómo leer el descriptor de seguridad recuperado](../artifacts/defender-quarantine.md#reading-the-recovered-security-descriptor)
para conocer los campos del informe y sus limitaciones forenses.

Auto-parse también lee las conexiones remotas de los usuarios (RDP, PuTTY, WinSCP y unidades
asignadas).

## Crear una súper línea de tiempo cronológica { #build-a-chronological-super-timeline }

Después del análisis, use [`super-timeline`](super-timeline.md) para expandir las marcas de tiempo
registradas en eventos etiquetados. Añada `--sort` para ordenarlos entre todos los equipos y artefactos:

```bash
juntei super-timeline -d output/ -o SuperTimeline.csv --sort
```

La exportación `-j, --json-timeline` existente sigue siendo un archivo JSONL que combina los
registros nativos. Conserva los esquemas de los analizadores; no expande los campos de marca de
tiempo ni ordena los eventos. Consérvela junto con los resultados de cada analizador para la
revisión a nivel de evidencia.

## Historial de PowerShell { #powershell-history }

Los archivos `<Host>_history.txt` directamente dentro de una carpeta `PSReadLine` se descubren recursivamente y se copian durante la preparación de las imágenes VHDX/E01. Se excluyen los archivos con el mismo sufijo fuera de esa carpeta; analice explícitamente las copias renombradas o en ubicaciones personalizadas con `parse-file powershell-history -f <FILE>`.

Los resultados se guardan como `ShellHistory/PowerShellHistory.csv` (o `.json`/`.jsonl` según el formato elegido), con las entradas habituales del manifiesto y del registro del analizador. `FileLastWriteTime` es la fecha de modificación del archivo de origen, incluidos los metadatos originales de la imagen, nunca la hora de ejecución de un comando. `auto-parse -Z` cambia el desfase con que se muestra, junto con las demás horas de la salida; el analizador independiente no tiene opción `-Z`. La línea de tiempo combinada `-j` incluye las filas del historial. No tienen horas, por lo que `super-timeline` no genera eventos a partir de ellas y las cuenta como registros sin hora. Véase [Historial de PowerShell](../artifacts/powershell-history.md).

## Transcripciones de PowerShell { #powershell-transcripts }

Los archivos llamados `PowerShell_transcript.*.txt` se encuentran en cualquier carpeta y se copian durante la preparación de las imágenes VHDX/E01. Los resultados se guardan como `ShellHistory/PowerShellTranscripts.csv` (o `.json`/`.jsonl` según el formato elegido). Las horas son la hora local del equipo sin desfase, por lo que `-Z` las deja tal como están escritas y `super-timeline` necesita `--assume-offset` para situarlas. Los comandos sin hora de inicio quedan solo en los resultados del análisis. Véase [Transcripciones de PowerShell](../artifacts/powershell-transcripts.md).

## Historiales de shells Unix y REPL { #unix-shell-and-repl-histories }

`.bash_history`, `.sh_history`, `.zsh_history`, `.zhistory`, `.local\share\fish\fish_history`, `.python_history` y `.node_repl_history` se encuentran en los perfiles de usuario, de servicio y del sistema y en las carpetas personales de las distribuciones de WSL (`rootfs\home\<user>` y `rootfs\root`, y, en la primera versión de WSL, `lxss\home\<user>` y `lxss\root`), y se copian durante la preparación de las imágenes VHDX/E01. Los mismos nombres en otras carpetas se omiten. Los resultados se guardan como `ShellHistory/ShellHistory.csv` (o `.json`/`.jsonl` según el formato elegido). Las horas están en UTC, por lo que `-Z` las muestra con su desfase, y `super-timeline` genera un evento por cada entrada con hora. La mayoría de las entradas no tienen hora y quedan solo en los resultados del análisis. Véase [Historial de shells Unix y REPL](../artifacts/shell-history.md).

## Pestañas del Bloc de notas { #notepad-tabs }

Los archivos con nombre de GUID (`<GUID>.bin`, `<GUID>.0.bin` y `<GUID>.1.bin`) de las carpetas `TabState` y `WindowState` se encuentran en cualquier perfil y se copian durante la preparación de las imágenes VHDX/E01. Los mismos nombres en otras carpetas se omiten. Los resultados se guardan como `FileAndFolderOpening/NotepadTabs.csv` (o `.json`/`.jsonl` según el formato elegido). Las horas de archivo almacenadas están en UTC, por lo que `-Z` las muestra con su desfase, y `super-timeline` genera un evento a partir de la hora de archivo almacenada de cada pestaña. Véase [Pestañas del Bloc de notas](../artifacts/notepad-tabs.md).

## Cachés de miniaturas { #thumbnail-caches }

Los archivos `thumbcache_*.db`, entre ellos `thumbcache_idx.db`, se encuentran en cualquier carpeta y se copian durante la preparación de las imágenes VHDX/E01. Los resultados se guardan como `FileExistence/Thumbcache.csv` (o `.json`/`.jsonl` según el formato elegido), con una fila por cada miniatura de la caché. Las imágenes no se guardan; para obtenerlas, ejecute `parse-file thumbcache --extract <DIR>` sobre las carpetas `Explorer` recopiladas. Solo el índice de Windows Vista tiene horas, las de la última modificación de los archivos de origen: `-Z` las muestra con su desfase y `super-timeline` genera un evento por cada una. Véase [Caché de miniaturas](../artifacts/thumbcache.md).
