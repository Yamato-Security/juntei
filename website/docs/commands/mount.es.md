# Montar imágenes de disco { #mounting-disk-images }

`juntei mount` permite leer los archivos de una imagen de disco VHDX / E01 / Ex01 desde un directorio, en modo de solo lectura, mientras se ejecuta. Herramientas como Hayabusa y Juntei pueden analizarlos sin extraer archivos ni requerir permisos de root. Utiliza FUSE y funciona en Linux. El lector y la biblioteca de montaje se mantienen en [ys-vhdx-parser](https://github.com/Yamato-Security/ys-vhdx-parser).

```bash
mkdir /mnt/host1
juntei mount host1-triage.vhdx /mnt/host1
```

En otra terminal:

```bash
hayabusa dfir-timeline -d /mnt/host1 -o host1-hayabusa.csv
juntei auto-parse -d /mnt/host1 -o host1-juntei
```

Pulse Ctrl+C en la primera terminal para desmontar, o ejecute `fusermount3 -u /mnt/host1`.

## Qué muestra el montaje { #what-the-mount-shows }

- Los archivos del volumen NTFS aparecen en el punto de montaje. Una imagen recopilada puede contener directorios como `C` y `LongFileNames`, junto con metadatos del volumen como `$MFT`. Varios volúmenes NTFS aparecen como `Volume1`, `Volume2`, etc.
- Todos los archivos son de solo lectura y pertenecen al propietario del punto de montaje. Las marcas de tiempo
  de los archivos son las de `$STANDARD_INFORMATION` de NTFS.
- Los nombres se enumeran tal como los almacena NTFS y se buscan de forma exacta. No se muestran los nombres
  DOS 8.3 ni los flujos de datos alternativos.
- Los archivos WOF locales (XPRESS4K, XPRESS8K, XPRESS16K y LZX) se descomprimen bajo demanda. El límite de 1 GiB por archivo se aplica a la descompresión LZNT1 convencional. Los archivos EFS y los alias de ejecución de aplicaciones no se pueden abrir como archivos normales. Los archivos descargados de OneDrive se abren con normalidad, pero los enlaces simbólicos y los archivos solo en línea no tienen datos locales y no se pueden abrir.

## Las evidencias no se modifican { #the-evidence-is-not-changed }

La imagen se abre en modo de solo lectura y el montaje rechaza escrituras. Si un VHDX no se cerró correctamente, su registro pendiente se aplica en memoria, sin escribirlo en la imagen. Algunos programas que escriben con DiscUtils dejan a cero la instrucción de salto y la firma `55 AA` del sector de arranque NTFS; Juntei lee estos volúmenes tal como están.

## Uso { #usage }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei mount <IMAGE> <MOUNTPOINT> [OPTIONS]

Input:
  <IMAGE>       The disk image (VHDX or E01; a split E01 image from its first segment)
  <MOUNTPOINT>  An existing directory to mount its NTFS volumes at, read-only, until Ctrl+C

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

## Análisis nativo de imágenes con auto-parse { #parsing-every-image-with-auto-parse }

Con `--vhdx`, `auto-parse` lee VHDX de forma nativa en **Linux, macOS y Windows** mediante [ys-vhdx-parser](https://github.com/Yamato-Security/ys-vhdx-parser). No requiere montaje del sistema, FUSE ni privilegios de administrador.

```bash
# A directory of images, searched recursively
juntei auto-parse -d /cases/vhdx --vhdx -o parsed
# One image
juntei auto-parse -d host1.vhdx --vhdx -o parsed -j timeline.jsonl
```

Con `--image-layout auto`, un volumen con `Windows` en su raíz y sin marcas de recopilación se trata como un disco para recuperar los índices de directorio. Use `--image-layout collection` para una recopilación lógica, sobre todo si se ha aplanado en la raíz del volumen; así solo se leen los índices exportados. Use `--image-layout disk` para recuperar explícitamente los índices nativos. Las fuentes nativas terminan en `:$INDEX_ALLOCATION:$I30`.

Los analizadores de artefactos necesitan rutas del sistema de archivos. Por eso, Juntei copia los archivos que leen desde los volúmenes NTFS del lector a un espacio de preparación privado y después ejecuta los analizadores habituales: hives del Registro y sus registros de transacciones, archivos de metadatos NTFS, bases de datos, archivos de prefetch, accesos directos, Jump Lists, archivos de Outlook, archivos de historial de PSReadLine, archivos de índice de la Papelera de reciclaje, cachés de mapas de bits de RDP, registros de herramientas de acceso remoto, archivos del historial de detecciones de Defender y carpetas de cuarentena de Defender. Los registros de transacciones y los archivos de punto de control que están junto a una base de datos ESE se copian con ella, para que una base de datos sucia se lea con sus registros reproducidos (consulte [Reproducción de registros de ESE](ese-recover.md)). Cualquier otro archivo queda como un marcador vacío con su fecha de modificación original, de modo que los directorios y las rutas se ven como en el disco. persistence-hunter lee el contenido de un marcador desde la imagen solo cuando lo necesita, por ejemplo un ejecutable al que apunta una entrada de persistencia. **Reserve suficiente espacio temporal en disco para los archivos copiados**, además del que ocupan los resultados. Las lecturas usan búferes limitados; las regiones llenas de ceros se escriben como huecos cuando el sistema de archivos del equipo lo admite. Se conservan los nombres de archivo originales, la estructura de directorios, los vínculos físicos y las fechas de modificación de los archivos. Las fechas de modificación de origen del historial de PowerShell y las fechas de creación, modificación y acceso de origen de LNK y Jump Lists proceden de una copia de los metadatos NTFS originales, nunca de los archivos temporales. El espacio de trabajo se elimina al terminar con normalidad, aunque se hayan notificado errores de los analizadores; una terminación forzada puede dejar archivos temporales. La imagen de origen se abre en modo de solo lectura, y las actualizaciones pendientes del registro de VHDX se aplican solo en memoria.

La detección de equipos, la salida por host, CSV/JSON/JSONL y `-j` usan el mismo flujo de análisis que los directorios de evidencias normales. `Image` en `manifest.json` identifica la imagen original, y `EvidenceRoot`, la ruta relativa dentro del árbol de la imagen preparada. Las imágenes, los volúmenes y los archivos ilegibles, y los nombres de archivo que no se pueden representar de forma segura, se notifican en `ImageErrors` y en filas fallidas de `manifest.csv`. Las evidencias legibles se siguen analizando, y el proceso termina con el estado 1 si alguna imagen de entrada estaba incompleta. Los nombres peligrosos o ambiguos se rechazan en lugar de renombrarse sin avisar. Salvo los índices de directorio que se preparan como se describe arriba, los flujos NTFS con nombre, como el flujo de datos alternativo `Zone.Identifier`, no se extraen; los artefactos ya recopilados que se guardan como archivos normales dentro de una imagen de triaje siguen disponibles.

El `mount` independiente expone un sistema de archivos a otros programas y sigue necesitando Linux FUSE. `auto-parse --vhdx` no lo utiliza.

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

## Requisitos del montaje visible para el sistema { #os-visible-mount-requirements }

`juntei mount` necesita Linux FUSE 3 (`fusermount3`) y acceso a `/dev/fuse`. En Windows y macOS, use el análisis nativo anterior.
