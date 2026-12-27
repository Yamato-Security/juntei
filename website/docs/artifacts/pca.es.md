# Registros del Asistente para la compatibilidad de programas { #program-compatibility-assistant-logs }

## Qué recogen los registros { #what-the-logs-record }

El servicio del Asistente para la compatibilidad de programas (PCA) (`PcaSvc`) vigila los programas en busca de
problemas de compatibilidad. Desde Windows 11 22H2 también mantiene tres archivos de texto. `parse-file pca` lee:

- **`PcaAppLaunchDic.txt`**: una línea por programa, con la ruta completa y la última vez que se inició el programa
  (`LastLaunch`). Un programa que se vuelve a ejecutar actualiza su línea. Las pruebas de Sygnia encontraron inicios
  desde el escritorio y desde las ventanas de otros programas (el Explorador, la página de descargas de un navegador,
  7-Zip), también a través de RDP, pero no inicios desde la línea de comandos, por una tarea programada ni con PsExec.
- **`PcaGeneralDb0.txt` y `PcaGeneralDb1.txt`**: una línea por evento de compatibilidad, con su hora, un tipo de
  registro, la ruta del programa, la descripción, el proveedor y la versión del archivo, su ID de programa y un mensaje.
  Sygnia identificó cuatro tipos de registro:
  - `0`, un instalador que falló o se terminó durante la instalación (`InstallerFailed`);
  - `1`, un controlador que Windows bloqueó (`DriverBlocked`), con un motivo como `BlockReasonHvci`;
  - `2`, un programa que salió con un código de salida distinto de cero (`AbnormalExit`), con el código;
  - `3`, una llamada a un solucionador de PCA (`PcaResolve`), con su nombre y su resultado.

<span class="evidence-strength">Mejor conclusión:</span> el programa de la ruta registrada se inició a la hora
registrada (`LastLaunch`), o se ejecutó y salió con el código registrado (`AbnormalExit`). Una hora de inicio es solo
el último inicio que registró el diccionario de inicios. La ausencia de entradas no demuestra que un programa no se
ejecutara nunca.

## Ubicación y recopilación { #location-and-collection }

```text
C:\Windows\appcompat\pca\PcaAppLaunchDic.txt
C:\Windows\appcompat\pca\PcaGeneralDb0.txt
C:\Windows\appcompat\pca\PcaGeneralDb1.txt
```

La entrada de directorio y `auto-parse` encuentran los archivos por su nombre, en cualquier carpeta. Windows escribe
en una base de datos general hasta que alcanza unos 2 MB; después vacía la otra y continúa en ella, por lo que se
conservan entre 2 y 4 MB de eventos. Recopile la carpeta `pca` completa. Kumade la recopila de forma predeterminada.

Los datos del Registro del Asistente para la compatibilidad de programas (`Compatibility Assistant\Store`) son un
artefacto aparte: consulte [Compatibilidad de aplicaciones](appcompat.md).

## Precauciones para el analista { #analyst-cautions }

- **Las horas están en UTC.** Sygnia comprobó que las horas del diccionario de inicios están en UTC. Las bases de
  datos generales usan el mismo reloj: en la VM de prueba pública, el último inicio de MusicBee es a las 16:07:48.304 y
  el registro de resolución de PCA que provocó, a las 16:07:48.536.
- **Solo se registran algunos inicios.** Un programa iniciado desde la línea de comandos, un script, un servicio, una
  tarea programada o de forma remota no deja ninguna línea de inicio. En la VM de prueba pública, FreeFileSync tiene
  salidas anómalas posteriores a su último inicio registrado: se volvió a ejecutar de una forma que el diccionario de
  inicios no registró.
- **Una línea de inicio puede perder su hora.** Windows escribe el diccionario de inicios en la página de códigos ANSI
  (CP-1252) y corta una línea en el primer carácter que no está en ella, como una letra cirílica o japonesa. La ruta
  parcial se conserva sin `Time`, y `Problems` indica el motivo. Sygnia también comprobó que Windows deja entonces de
  añadir programas nuevos al archivo.
- **Las bases de datos generales cambian las rutas.** Sus rutas están en minúsculas, se quita la letra de unidad, las
  carpetas se sustituyen a menudo por variables como `%programfiles%` y `%USERPROFILE%`, y se sustituye el nombre de
  usuario (`%USERNAME%`, o caracteres `x` después de `\users\`). Relaciónelas con el diccionario de inicios y otros
  artefactos por su parte final.
- **`ProgramID` es el ID de programa de Amcache.** Búsquelo en `InventoryApplication` e `InventoryApplicationFile` de
  Amcache.

## Análisis con Juntei { #parse-with-juntei }

```text
Usage: juntei parse-file pca <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find PcaAppLaunchDic.txt and PcaGeneralDb<n>.txt
  -f, --file <FILE>      Parse one file

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json, or jsonl
  -C, --clobber             Overwrite an existing output
```

```bash
juntei parse-file pca -d evidence/ -o pca.csv
juntei parse-file pca -d evidence/ -t jsonl | jq 'select(.EventType == "LastLaunch")'
juntei parse-file pca -f PcaGeneralDb0.txt -o pca-db0.csv
```

CSV es el formato de archivo predeterminado. Con `-t csv`, `-t json` o `-t jsonl` y sin `-o`, los registros se
escriben en stdout. Sin ninguna de las dos opciones, solo se muestra un resumen: los archivos y los registros
contados, los últimos inicios y los programas con más salidas anómalas. Añada `-C` para sobrescribir una salida
existente. La salida nunca se escribe sobre uno de los archivos de entrada, ni siquiera con `-C`.

Juntei escribe un registro por línea, en el orden del archivo. Los daños no detienen la ejecución. Un archivo vacío, o
un archivo con ese nombre pero sin ninguna línea en su formato, se notifica y se omite. Una línea truncada o con una
fecha que no existe conserva su registro, y `Problems` indica qué estaba mal.

## Campos de salida { #output-fields }

| Campo | Interpretación |
|---|---|
| `Time` | La hora escrita, como UTC (RFC 3339, terminada en `Z`), con precisión de milisegundos. Vacío cuando la línea no tiene una hora válida. |
| `TimeZone` | `UTC` cuando hay un `Time`. |
| `Log` | `PcaAppLaunchDic`, `PcaGeneralDb0` o `PcaGeneralDb1`. |
| `EventType` | `LastLaunch`, `InstallerFailed`, `DriverBlocked`, `AbnormalExit`, `PcaResolve`, u `Other` para otro tipo de registro. |
| `RecordType` | El tipo de registro de la base de datos general, tal como está escrito (`0` a `4`). Otras herramientas lo llaman estado de ejecución (run status). |
| `Path` | La ruta del programa, tal como está escrita. |
| `PathUser` | Carpeta del perfil bajo `Users` en la raíz del volumen. Vacío para los nombres enmascarados, los recursos compartidos de red y las carpetas anidadas que no tienen relación con un perfil. La ruta por sí sola no identifica a quien inició el programa. |
| `Description` | La descripción del archivo, de la base de datos general. |
| `Vendor` | El proveedor (la empresa) del archivo, de la base de datos general. |
| `Version` | La versión del archivo, de la base de datos general. |
| `ProgramID` | El ID de programa de Amcache, de la base de datos general. |
| `ExitCode` | El código de salida de una salida anómala, tomado del mensaje (`0xc0000005`). |
| `Message` | El mensaje de la base de datos general, tal como está escrito. |
| `SourceFile` | El archivo leído, relativo al directorio de entrada, o su nombre con `-f`. |
| `Line` | El número de la línea en el archivo. |
| `Problems` | Una línea cortada o dañada, texto no válido o una ruta que no es Unicode. No lo suprima. |

JSON y JSONL conservan los mismos campos: `Line` es un número, `Problems` una lista y los valores vacíos son
`null`.

## Comportamiento en la línea de tiempo { #timeline-behavior }

`auto-parse` guarda los registros como `ProcessExecution/PCA.csv` (o `.json`/`.jsonl`) y los añade a la línea de
tiempo combinada de `-j`. Con `-Z`, las horas se muestran con ese desfase. `super-timeline` genera un evento a partir
del `Time` de cada registro: `PCA last launch`, `PCA abnormal process exit`, `PCA installer failed`,
`PCA driver blocked` o `PCA resolve called`.

## Estrategia de investigación { #investigation-strategy }

1. Enumere los registros `LastLaunch` en carpetas con permisos de escritura para el usuario (`Downloads`, `AppData`,
   `Temp`) y en unidades extraíbles o de red, con sus horas.
2. Busque programas que ya no existen en el disco: la línea de inicio permanece después de eliminar el archivo.
3. Lea los registros `AbnormalExit` en busca de herramientas que se cerraron de forma inesperada o se detuvieron, y los
   registros `DriverBlocked` en busca de controladores vulnerables que un atacante intentó cargar.
4. Combine `ProgramID` con Amcache para obtener los hashes del archivo, y compare las horas con Prefetch, BAM y los
   registros de eventos.

## Versiones probadas { #tested-versions }

Las pruebas usan archivos públicos con resultados que otras herramientas leyeron de forma independiente:

- Archivos de Windows 11 Pro 22H2 de DFIRArtifactMuseum, de la VM del artículo de Andrew Rathbun, cotejados con su
  PCAParser: las 231 filas, todos los campos iguales.
- Los archivos de prueba de plaso, cotejados con los analizadores de PCA de plaso.
- Archivos escritos para las pruebas a partir de la investigación de Sygnia: una ruta en CP-1252, una línea cortada en
  un carácter que no está en CP-1252, finales de línea CRLF, un registro de la base de datos general de cada tipo,
  líneas truncadas, fechas que no existen y un archivo vacío.

## Más información { #further-details }

- [Compatibilidad de aplicaciones](appcompat.md): los datos del Registro del Asistente para la compatibilidad de
  programas
- [Amcache](amcache.md): los ID de programa, con hashes
- [Sygnia: Diving into the new Windows 11 PCA artifact](https://www.sygnia.co/blog/new-windows-11-pca-artifact/)
- [AboutDFIR: New Windows 11 Pro (22H2) Evidence of Execution Artifact](https://aboutdfir.com/new-windows-11-pro-22h2-evidence-of-execution-artifact/)
- [PCAParser](https://github.com/AndrewRathbun/PCAParser)
- [Analizadores de PCA de plaso](https://github.com/log2timeline/plaso/blob/main/plaso/parsers/winpca.py)
