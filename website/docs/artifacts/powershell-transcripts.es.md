# Transcripciones de PowerShell { #powershell-transcripts }

## Qué registran las transcripciones { #what-the-transcripts-record }

PowerShell escribe una transcripción cuando un usuario ejecuta `Start-Transcript`, y para cada sesión cuando la
transcripción está activada por directiva (la configuración de directiva de grupo **Turn on PowerShell Transcription**,
o `powershell.config.json` en PowerShell 7). Una transcripción es un archivo de texto con:

- un encabezado por sesión: la hora de inicio, el usuario y el usuario de ejecución (RunAs), la configuración de
  sesión, el equipo y la versión de su sistema operativo, la aplicación host con su línea de comandos completa, el ID
  de proceso y la tabla de versiones de PowerShell;
- cada comando, como el prompt seguido del texto del comando, y su salida tal como la mostró la consola, errores
  incluidos;
- con encabezados de invocación (`Start-Transcript -IncludeInvocationHeader`, o **Include invocation headers** en la
  directiva), la hora a la que se inició cada comando;
- un pie con la hora de finalización cuando se detiene la transcripción.

<span class="evidence-strength">Mejor conclusión:</span> el usuario del encabezado ejecutó una sesión de PowerShell en
el equipo a partir de la hora de inicio, y los comandos registrados se ejecutaron en ella con la salida mostrada. Con
encabezados de invocación, cada comando se inició a la hora registrada.

## Ubicaciones y recopilación { #locations-and-collection }

```text
C:\Users\<user>\Documents\PowerShell_transcript.<computer>.<id>.<time>.txt
C:\Users\<user>\Documents\<yyyyMMdd>\PowerShell_transcript.<computer>.<id>.<time>.txt
<OutputDirectory>\<yyyyMMdd>\PowerShell_transcript.<computer>.<id>.<time>.txt
```

`Start-Transcript` sin `-Path` escribe en la carpeta Documentos del usuario (`$HOME` en Linux y macOS). La
transcripción por directiva escribe en una carpeta por día (`yyyyMMdd`) bajo el directorio de salida de la directiva.
Si no hay ninguno, escribe en la carpeta Documentos del usuario, directamente o en una carpeta por día. El directorio de
salida suele ser un recurso compartido de red: consulte su ruta en `OutputDirectory` bajo
`HKLM\SOFTWARE\Policies\Microsoft\Windows\PowerShell\Transcription` (`PowerShellCore` en PowerShell 7) y recopílelo
también. Windows PowerShell 2.0 a 4.0 llamaba al archivo `PowerShell_transcript.<time>.txt`.

La entrada de directorio y `auto-parse` encuentran los archivos llamados `PowerShell_transcript.*.txt` en cualquier
carpeta, sin distinguir mayúsculas y minúsculas. Una transcripción guardada con `-Path` puede tener cualquier nombre:
analícela con `-f`, que lee cualquier archivo con un encabezado o un pie de transcripción, o con una hora de inicio de
comando. Kumade recopila las transcripciones con `--command-output`.

## Precauciones para el analista { #analyst-cautions }

- **Las horas son locales y no tienen desfase.** PowerShell escribe la hora local del equipo, con precisión de
  segundos. Averigüe la zona horaria del equipo (`TimeZoneInformation` en el hive `SYSTEM`) antes de comparar con
  artefactos en UTC.
- **Sin encabezados de invocación, los comandos no tienen hora.** Solo el inicio y el final de la sesión tienen hora, y
  los comandos aparecen en el orden en que se ejecutaron.
- **No se escriben todos los comandos.** Un script ejecutado con `-Command`, `-File` o `-EncodedCommand` escribe su
  salida, pero no sus comandos. El script está en `HostApplication` con `-Command`, y como texto UTF-16LE en base64 con
  `-EncodedCommand`. Los comandos tecleados en `Enter-PSSession` quedan escritos con el prompt remoto
  (`[SRV01]: PS C:\>`); lo que `Invoke-Command` ejecutó en el otro equipo, no.
- **Una sesión puede terminar sin pie.** Cerrar la ventana o terminar el proceso no deja hora de finalización, y la
  salida del último comando puede quedar incompleta.
- **Las transcripciones pueden modificarse o eliminarse.** Son texto sin formato en una carpeta en la que el usuario
  puede escribir, salvo que el directorio de salida esté protegido. Windows PowerShell 2.0
  (`powershell.exe -Version 2`, donde está instalado) ignora la directiva. La falta de una transcripción no demuestra
  que PowerShell no se ejecutara.
- **Juntei reconoce el prompt predeterminado de PowerShell** (`PS <location>>`). Después de una hora de inicio de
  comando, la línea siguiente es el comando, sea cual sea el prompt. Sin encabezados de invocación, un prompt
  personalizado deja sus comandos en la salida, y la salida que empieza por un prompt predeterminado (como un ejemplo en
  la salida de `Get-Help`) se lee como un comando.

## Análisis con Juntei { #parse-with-juntei }

```text
Usage: juntei parse-file powershell-transcript <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find PowerShell_transcript.*.txt
  -f, --file <FILE>      Parse one transcript, with any name

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json, or jsonl
  -C, --clobber             Overwrite an existing output
```

```bash
juntei parse-file powershell-transcript -d evidence/ -o transcripts.csv
juntei parse-file powershell-transcript -d evidence/ -t jsonl | jq -r 'select(.EntryType == "Command") | .Command'
juntei parse-file powershell-transcript -f transcript-copy.txt -o transcript.csv
```

CSV es el formato de archivo predeterminado. Con `-t csv`, `-t json` o `-t jsonl` y sin `-o`, los registros se
escriben en stdout. Sin ninguna de las dos opciones, solo se muestra un resumen: los archivos, las sesiones y los
registros contados, las sesiones sin final, y los usuarios, los equipos y las aplicaciones host. Añada `-C` para
sobrescribir una salida existente. La salida nunca se escribe sobre uno de los archivos de entrada, ni siquiera con
`-C`.

Juntei escribe un registro por cada inicio de sesión, comando, final de sesión y bloque de texto fuera de una sesión,
en el orden del archivo:

- **Los encabezados se leen por posición.** Windows PowerShell 5.1 escribe el título y las etiquetas en el idioma del
  sistema (en alemán escribe `Startzeit` y `Befehlsstartzeit`), así que los valores se toman por su lugar en el
  encabezado. También se leen el encabezado más corto de Windows PowerShell 2.0 a 4.0 y `-UseMinimalHeader`.
- **Un comando se conserva con sus líneas de continuación.** Cuando el texto del comando está incompleto (un
  paréntesis, una llave o un corchete sin cerrar, una cadena, una here-string o un comentario sin terminar, o una línea
  que termina en acento grave o en barra vertical), las líneas siguientes forman parte de él hasta que está completo. El
  texto que nunca se completa conserva solo su primera línea. Las líneas que empiezan por `>> ` después de un comando,
  que PowerShell escribe para otros comandos antes de la salida, también forman parte de él.
- **La salida anterior al primer comando pertenece al inicio de sesión**: la línea que nombra el archivo de
  transcripción, o toda la salida de un script.
- **Un archivo puede tener varios encabezados.** `-Append` añade sesiones al mismo archivo, y un proceso puede volver a
  escribir su encabezado (PowerShell 7 lo hizo en las pruebas con transcripción por directiva): cada encabezado empieza
  un nuevo número de sesión.

Los daños no detienen la ejecución. Un archivo vacío, o un archivo sin encabezado ni pie de transcripción ni hora de
inicio de comando, se notifica y se omite. Un archivo de más de 256 MiB no se lee.

## Codificación { #encoding }

PowerShell escribe UTF-8 (Windows PowerShell, con marca de orden de bytes) o conserva la codificación del archivo al
que anexa. Juntei lee UTF-8 con o sin marca de orden de bytes, UTF-16LE y UTF-16BE con marca de orden de bytes, y
UTF-16LE sin ella. Los bytes no válidos se convierten en U+FFFD, y `Problems` lo indica. Se eliminan los finales de
línea CRLF y LF.

## Campos de salida { #output-fields }

| Campo | Interpretación |
|---|---|
| `Time` | La hora escrita: la hora de inicio de la sesión, la hora de inicio del comando (con encabezados de invocación) o la hora de finalización, como `YYYY-MM-DD HH:MM:SS` en la hora local del equipo. Vacío para un comando sin hora de inicio y para el texto fuera de una sesión. |
| `TimeZone` | `Local` cuando hay un `Time`. La transcripción no indica el desfase. |
| `EntryType` | `TranscriptStart`, `Command`, `TranscriptEnd`, u `Output` para el texto fuera de cualquier sesión. `InvocationHeader` indica una hora de inicio sin texto del comando. |
| `Session` | El número de la sesión en el archivo, desde 1. Vacío fuera de una sesión. |
| `SessionStart` | La hora de inicio de la sesión. |
| `Prompt` | El prompt anterior al comando, tal como está escrito: `PS C:\Users\alice>`, `PS>`, `PS C:\>>` (un prompt anidado) o `[SRV01]: PS C:\>`. |
| `Location` | La carpeta actual que figura en el prompt. |
| `RemoteComputer` | El equipo de una sesión remota, tomado del prompt. |
| `Command` | El comando tal como está escrito, con sus líneas de continuación y sus líneas `>> `. |
| `Output` | La salida que sigue, hasta el siguiente comando, encabezado o pie, sin las líneas en blanco anteriores y posteriores. En `TranscriptStart`, la salida anterior al primer comando. |
| `User` | El usuario del encabezado (`Username`). |
| `RunAsUser` | El usuario de ejecución del encabezado. |
| `ConfigurationName` | La configuración de sesión, como un punto de conexión de JEA. Normalmente vacío. |
| `Machine` | El nombre del equipo. |
| `OperatingSystem` | La versión del sistema operativo que sigue al nombre del equipo, como `Microsoft Windows NT 10.0.19045.0`. |
| `HostApplication` | El programa y su línea de comandos, en tantas líneas como tenga. |
| `ProcessID` | El ID de proceso de la sesión. |
| `PowerShellVersion` | `PSVersion` del encabezado. |
| `PowerShellEdition` | `Desktop` (Windows PowerShell) o `Core` (PowerShell 7). |
| `Details` | En `TranscriptStart`, el título y los demás valores de versión (`BuildVersion`, `CLRVersion`, `GitCommitId`, `OS`, `Platform` y otros); en `TranscriptEnd`, el título. Pares `Label: value` separados por `; ` en CSV, un objeto en JSON. |
| `SourceFile` | El archivo leído, relativo al directorio de entrada, o su nombre con `-f`. |
| `FirstLine`, `LastLine` | La primera y la última línea del registro en el archivo. |
| `Problems` | Una hora que no es una fecha, un encabezado truncado, texto antes del primer encabezado del archivo, una hora de inicio de comando sin su comando, texto no válido o una ruta que no es Unicode. No lo suprima. |

Cada registro de una sesión repite los valores de su encabezado, de `User` a `PowerShellEdition`. JSON y JSONL
conservan los mismos campos: `Session`, `FirstLine` y `LastLine` son números, `Problems` es una lista, `Details` un
objeto, y los valores vacíos son `null`.

## Comportamiento en la línea de tiempo { #timeline-behavior }

`auto-parse` guarda los registros como `ShellHistory/PowerShellTranscripts.csv` (o `.json`/`.jsonl`) y los añade a la
línea de tiempo combinada de `-j`. `-Z` no cambia estas horas: no tienen ningún desfase que convertir. `super-timeline`
con `--assume-offset` genera un evento a partir de cada `Time`: `PowerShell transcript start`,
`PowerShell command (transcript)` y `PowerShell transcript end`. Los comandos sin hora de inicio no generan ningún
evento y se cuentan como registros sin hora.

Si solo queda el encabezado de invocación, `PowerShell invocation header (command missing)` conserva su hora. Este dato por sí solo no permite saber qué comando se ejecutó ni si tuvo éxito.

## Estrategia de investigación { #investigation-strategy }

1. Recopile las transcripciones de la carpeta Documentos de cada perfil, del directorio de salida de la directiva y de
   las carpetas que indicaron `$Transcript` o `-Path`.
2. Lea `HostApplication` en busca de scripts ejecutados con `-Command` y decodifique `-EncodedCommand`.
3. Busque en los comandos descargas, comandos codificados, cambios en Defender y en otras configuraciones de seguridad,
   acceso a credenciales y sesiones remotas, y lea la salida para saber qué funcionó y qué falló.
4. Corrobore con los registros de eventos de PowerShell (registro de bloques de script, evento 4104), el
   [Historial de PowerShell](powershell-history.md), los eventos de creación de procesos y Prefetch.

## Versiones probadas { #tested-versions }

Las pruebas usan archivos públicos y transcripciones escritas para ellas:

- Las transcripciones de Windows PowerShell 5.1 de plaso en inglés y en alemán, cotejadas con los valores que espera el
  propio plaso: los valores del encabezado, y los comandos y la salida.
- Transcripciones que escribió PowerShell 7.6.6 en Linux: una sesión interactiva con encabezados de invocación, una
  ejecución con `-Command`, un encabezado mínimo seguido de una sesión anexada, una sesión terminada matando el proceso
  y transcripción por directiva.
- Archivos escritos para las pruebas con la estructura de Windows PowerShell: comandos en varias líneas, prompts remotos
  y anidados, una sesión anexada con una fecha que no existe, una transcripción de directiva en UTF-16LE de un script
  ejecutado como SYSTEM, el encabezado de Windows PowerShell 2.0 a 4.0, un archivo sin su inicio y otro truncado en su
  encabezado.

## Más información { #further-details }

- [Historial de PowerShell](powershell-history.md): el historial de PSReadLine de los comandos tecleados
- [Microsoft — Start-Transcript](https://learn.microsoft.com/en-us/powershell/module/microsoft.powershell.host/start-transcript)
- [Microsoft — about_Group_Policy_Settings: Turn on PowerShell Transcription](https://learn.microsoft.com/en-us/powershell/module/microsoft.powershell.core/about/about_group_policy_settings)
- [Microsoft — about_PowerShell_Config: transcripción](https://learn.microsoft.com/en-us/powershell/module/microsoft.powershell.core/about/about_powershell_config)
- [Microsoft — about_Logging_Windows: registro de bloques de script](https://learn.microsoft.com/en-us/powershell/module/microsoft.powershell.core/about/about_logging_windows)
- [Analizador de transcripciones de PowerShell de plaso](https://github.com/log2timeline/plaso/blob/main/plaso/parsers/text_plugins/powershell_transcript.py)
