# Historial de shells Unix y REPL { #unix-shell-and-repl-history }

## Qué registran los historiales { #what-the-histories-record }

Los shells de Unix y los prompts (REPL) de Python y Node.js guardan los comandos que se teclean en ellos en un archivo
de la carpeta personal del usuario. En Windows, estos archivos proceden de Git Bash, de Python y Node.js ejecutados en
Windows y de los sistemas de archivos Linux de las distribuciones de WSL:

| Archivo | Escrito por | Horas |
|---|---|---|
| `.bash_history` | bash (Git Bash, WSL, Cygwin y MSYS2) | Solo si `HISTTIMEFORMAT` estaba definida: una línea `#<seconds>` antes de cada comando |
| `.sh_history` | ksh93 (un archivo binario) o bash en modo POSIX (texto) | Ninguna |
| `.zsh_history`, `.zhistory` | zsh | Solo con `EXTENDED_HISTORY`: la hora de inicio de cada comando y cuánto tiempo se ejecutó |
| `.local\share\fish\fish_history` | fish | La última ejecución de cada comando (`when`) y, desde fish 4.8, la primera (`added_when`) cuando se ejecutó más de una vez |
| `.python_history` | El prompt de Python: GNU readline, libedit (como en macOS) o el nuevo REPL de Python 3.13 y posteriores (también en Windows) | Ninguna |
| `.node_repl_history` | El prompt de Node.js (`node` sin script) | Ninguna |

<span class="evidence-strength">Mejor conclusión:</span> alguien tecleó el comando en un prompt de ese programa en la
cuenta del usuario (o del usuario de WSL) y, si hay hora, en el momento en que el shell lo registró. Una entrada del
historial no demuestra que el comando tuviera éxito ni qué hizo.

## Ubicaciones y recopilación { #locations-and-collection }

```text
C:\Users\<user>\.bash_history                      Git Bash; also .python_history, .node_repl_history and the others
C:\Users\<user>\.local\share\fish\fish_history
C:\Users\<user>\AppData\Local\Packages\<distribution package>\LocalState\rootfs\home\<user>\.bash_history
C:\Users\<user>\AppData\Local\Packages\<distribution package>\LocalState\rootfs\root\.bash_history
C:\Users\<user>\AppData\Local\lxss\home\<user>\.bash_history       the first WSL release
C:\Users\<user>\AppData\Local\lxss\root\.bash_history
C:\Users\<user>\AppData\Local\wsl\<distribution>\rootfs\home\<user>\.bash_history
C:\WSL\<distribution>\rootfs\home\<user>\.bash_history              a distribution imported to a folder
```

Los mismos nombres se leen en cada una de estas carpetas personales y en los perfiles de servicio y del sistema
(`C:\Windows\ServiceProfiles\<account>`, `C:\Windows\System32\config\systemprofile`). WSL 1 guarda los archivos de cada
distribución en una carpeta `rootfs`. WSL 2 los guarda en un disco `ext4.vhdx`, que Juntei no lee: copie los historiales
desde él (por ejemplo, montándolo en Linux) y analícelos con `-d` o `-f`.

La entrada de directorio y `auto-parse` leen solo estos nombres, sin distinguir mayúsculas y minúsculas, en un perfil o
en una carpeta personal de WSL: un `.bash_history` en `Documents`, por ejemplo, no se lee. `HISTFILE`, `PYTHON_HISTORY`,
`NODE_REPL_HISTORY` y la variable `fish_history` pueden guardar un historial con otro nombre o en otro lugar, y Cygwin y
MSYS2 tienen sus propias carpetas personales (`C:\cygwin64\home\<user>`, `C:\msys64\home\<user>`): analice esos archivos
con `-f`, que lee cualquier archivo y reconoce el formato por su contenido cuando el nombre no lo indica. Kumade
recopila los historiales de los perfiles de usuario y de las distribuciones de WSL.

## Precauciones para el analista { #analyst-cautions }

- **La mayoría de las entradas no tienen hora.** bash escribe marcas de tiempo solo cuando `HISTTIMEFORMAT` estaba
  definida en el shell que guardó el archivo (la mayoría de las distribuciones no la definen), zsh solo con
  `EXTENDED_HISTORY`, y Python, Node.js y ksh93 nunca. Las entradas sin hora aparecen en el orden en que se guardaron.
  Use la fecha de modificación del archivo y otros artefactos para situarlas.
- **Una hora indica cuándo registró el shell el comando.** bash y fish anotan la hora a la que se introduce un comando,
  antes de que se ejecute, y zsh su hora de inicio junto con cuánto tiempo se ejecutó. Un elemento de fish que se
  ejecutó varias veces conserva en `when` la hora de su última ejecución una vez que fish reescribe el archivo, lo que
  hace aproximadamente cada 25 comandos. fish 4.8 y posteriores también guardan la primera ejecución, en el `added_when`
  del elemento.
- **Los historiales se guardan al salir del shell.** bash, Python, Node.js y zsh (salvo que esté activada la opción
  `INC_APPEND_HISTORY` o `SHARE_HISTORY`) escriben su historial cuando termina la sesión, y fish después de cada
  comando. Si se cierra una ventana o se mata un proceso, puede faltar una sesión, y los comandos de una sesión que
  seguía abierta en el momento de la recopilación no están en el archivo.
- **No se guardan todos los comandos.** Los usuarios pueden desactivar o borrar el historial (`unset HISTFILE`,
  `history -c`, `HISTFILE=/dev/null`, `fish --private`), omitir los comandos que empiezan por un espacio (`HISTCONTROL`
  de bash, `HIST_IGNORE_SPACE` de zsh, fish de forma predeterminada) o los repetidos, y editar o eliminar el archivo.
  Además, los shells conservan solo las entradas más recientes (bash, 500 de forma predeterminada; Node.js, 1000). La
  falta de un comando no demuestra nada.
- **Comandos de varias líneas en bash.** Con marcas de tiempo, las líneas que siguen a una línea de marca de tiempo,
  hasta la siguiente, forman una sola entrada, tal como las lee bash cuando `HISTTIMEFORMAT` está definida. Los comandos
  que un shell sin `HISTTIMEFORMAT` añadió más tarde a un archivo así tienen el mismo aspecto y pasan a formar parte de
  la entrada anterior; lea las entradas largas línea por línea. Sin marcas de tiempo, bash guarda un comando de varias
  líneas en una sola línea (`cmdhist`) o, con `lithist`, en varias líneas que no se pueden distinguir de comandos
  separados.
- **Node.js deja texto antiguo.** Node.js escribe su historial sobre el principio del archivo sin acortarlo, así que,
  cuando el historial se acorta, el final de una línea más antigua y más larga queda detrás de las nuevas: la última
  línea puede ser una mezcla de dos comandos (las pruebas de Juntei incluyen una).
- **ksh93 escribe dos veces un comando ejecutado con `r` o `hist -s`.** Escribe lo que se tecleó (`r print`), lo marca
  como cancelado y escribe el comando que realmente se ejecutó. Juntei conserva el comando cancelado como un registro
  sin `EntryNumber`.
- **El usuario es un nombre de carpeta.** `User` es la carpeta de perfil de Windows (`Users\<name>`) o la carpeta
  personal de Linux (`home\<name>`, o `root`), que en WSL corresponde a la cuenta de Linux, no a la de Windows. El
  nombre de una carpeta de perfil puede ser distinto del nombre de la cuenta.

## Análisis con Juntei { #parse-with-juntei }

```text
Usage: juntei parse-file shell-history <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find history files in profiles and WSL home folders
  -f, --file <FILE>      Parse one history file, with any name

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json, or jsonl
  -C, --clobber             Overwrite an existing output
```

```bash
juntei parse-file shell-history -d evidence/ -o shell-history.csv
juntei parse-file shell-history -d evidence/ -t jsonl | jq -r 'select(.Time != null) | [.Time, .User, .Command] | @tsv'
juntei parse-file shell-history -f copied/.zsh_history -o zsh-history.csv
```

CSV es el formato de archivo predeterminado. Con `-t csv`, `-t json` o `-t jsonl` y sin `-o`, los registros se escriben
en stdout. Sin ninguna de las dos opciones, solo se muestra un resumen: los archivos y las entradas de cada shell,
cuántas entradas tienen hora, las horas más antigua y más reciente, y los usuarios. Añada `-C` para sobrescribir una
salida existente. La salida nunca se escribe sobre uno de los archivos de entrada, ni siquiera con `-C`.

Juntei escribe un registro por cada entrada del historial, en el orden del archivo, y lee cada formato como lo vuelve a
leer el programa que lo escribe:

- **bash**: un comando por línea. Una línea que empieza por `#` seguido de un dígito es una marca de tiempo
  (`HIST_TIMESTAMP_START` de bash 5.3), y las líneas que la siguen forman un comando. Una marca de tiempo igual a 0,
  demasiado grande, anterior a 2004 (cuando bash empezó a escribirlas) o con algo más que dígitos después de `#` no da
  ninguna hora, ya que puede ser una línea de un comando, y `Problems` lo indica. Una marca de tiempo sin un comando
  detrás da un registro sin comando. Se elimina el CR que precede a un salto de línea. bash no lee una última línea sin
  salto de línea; Juntei la muestra y lo indica.
- **zsh**: una línea que termina en `\` continúa en la siguiente. `: <start>:<elapsed>;<command>` da la hora de inicio y
  la duración (una hora de finalización, que escribían las versiones antiguas, también da la duración). Se decodifican
  los bytes «metafied» de zsh, y `\:` al principio es un `:`. Una línea que empieza por `:` pero no tiene esta forma se
  muestra entera (zsh lee de ella un comando vacío).
- **fish**: cada elemento `- cmd:` con sus líneas `when`, `added_when` y `paths`; `\\` y `\n` son las únicas secuencias
  de escape. Las líneas que fish ignora se conservan como registros sin `EntryNumber`, con el motivo.
- **Python**: un comando por línea. El nuevo REPL termina con CR cada línea de un comando de varias líneas excepto la
  última; esas líneas forman un solo comando. Un archivo que empieza por `_HiStOrY_V2_` es de libedit, cuyas secuencias
  de escape (`\040`, `\M-`, `\^`) se decodifican.
- **Node.js**: un comando por línea, el más reciente primero: la primera línea tiene el `EntryNumber` más alto. Node.js
  24 y posteriores guardan un comando de varias líneas en una sola línea, con sus líneas en orden inverso y CR entre
  ellas; Juntei las muestra en el orden en que se teclearon.
- **ksh93**: un `.sh_history` que empieza por el byte 0x81 es el historial binario de ksh93: los comandos terminan en
  NUL, entre marcas de número de comando y de cancelación. Un `.sh_history` sin ese byte se lee como el de bash.

Con `-f`, un archivo cuyo nombre no es ninguno de estos se lee según su contenido: las líneas extendidas de zsh, las
marcas de tiempo de bash, los elementos de fish, la primera línea de libedit o el primer byte de ksh93. El resto del
texto se lee como un comando por línea, y `Problems` indica que no se reconoció el formato.

Los daños no detienen la ejecución. El UTF-8 no válido se convierte en U+FFFD, un comando de más de 1 MiB se trunca y un
archivo de más de 256 MiB se lee hasta ese tamaño, en cada caso con una nota en `Problems`. Un archivo sin entradas
(vacío o solo con un encabezado) se notifica y se omite.

## Campos de salida { #output-fields }

| Campo | Interpretación |
|---|---|
| `Time` | Cuándo registró el shell el comando (UTC): la marca de tiempo de bash, la hora de inicio de zsh o el `when` de fish (su última ejecución). Vacío cuando el archivo no tiene hora para la entrada. |
| `DurationSeconds` | Cuánto tiempo se ejecutó el comando, según el historial extendido de zsh. |
| `FirstRunTime` | El `added_when` de fish: cuándo se ejecutó el comando por primera vez, que se conserva cuando fish une ejecuciones repetidas en un solo elemento (UTC). |
| `Shell` | `bash`, `sh` (el `.sh_history` de texto de bash), `ksh`, `zsh`, `fish`, `python` o `node`. Vacío cuando un archivo leído con `-f` no tenía un formato reconocible. |
| `Command` | El comando tal como lo vuelve a leer el programa, con los saltos de línea de un comando de varias líneas. Vacío en una marca de tiempo sin comando. |
| `EntryNumber` | El número de la entrada tal como lo cuenta el programa, desde 1 para la más antigua. Vacío en los registros que el programa no cuenta: una marca de tiempo de bash sin comando, las líneas que fish ignora, un comando de ksh93 cancelado o truncado. |
| `LineNumber` | La primera línea de la entrada en el archivo. Vacío en el archivo binario de ksh93. |
| `Offset` | El desplazamiento en bytes de la primera línea de la entrada, o del comando de ksh93. |
| `User` | El usuario, según la carpeta de perfil (`Users\<name>`, `SYSTEM` para el perfil del sistema) o la carpeta personal de WSL (`home\<name>`, `root`). |
| `UserSource` | `ProfilePath` (una carpeta de perfil de Windows) o `HomePath` (una carpeta personal de Linux en una distribución de WSL). |
| `Profile` | La carpeta de perfil de Windows en la que está el archivo o la distribución de WSL. |
| `Distribution` | La distribución de WSL: el nombre del paquete (`CanonicalGroupLimited.Ubuntu_79rhkp1fndgsc`), la carpeta bajo `AppData\Local\wsl` o bajo otra carpeta `WSL`, o `lxss` para la primera versión de WSL. |
| `Paths` | Las rutas que fish guardó con el comando. Separadas por `; ` en CSV. |
| `SourceFile` | El archivo leído, relativo al directorio de entrada, o su nombre con `-f`. |
| `Problems` | Todo lo que no está como lo escribe el programa: una marca de tiempo extraña, una línea que el programa ignora, un comando cancelado o truncado, una línea sin salto de línea al final del archivo, texto no válido, un formato reconocido por el contenido. No lo suprima. |

JSON y JSONL conservan los mismos campos: `DurationSeconds`, `EntryNumber`, `LineNumber` y `Offset` son números, `Paths`
y `Problems` son listas, y los valores vacíos son `null`.

## Comportamiento en la línea de tiempo { #timeline-behavior }

`auto-parse` guarda los registros como `ShellHistory/ShellHistory.csv` (o `.json`/`.jsonl`) y los añade a la línea de
tiempo combinada de `-j`. `-Z` muestra las horas con su desfase. `super-timeline` genera un evento por cada entrada con
hora, `<shell> command (history)` (como `bash command (history)`), con el comando como ruta, y otro por cada
`FirstRunTime`, `<shell> command first run (history)`. Una marca de tiempo de bash sin comando genera un evento
`Shell history time stamp without a command`. Las entradas sin hora no generan ningún evento.

## Estrategia de investigación { #investigation-strategy }

1. Recopile los historiales de todos los perfiles, de los perfiles de servicio y del sistema y de todas las
   distribuciones de WSL, y cópielos desde los discos de WSL 2.
2. Busque descargas (`curl`, `wget`), accesos remotos (`ssh`, `scp`), archivos comprimidos, archivos de credenciales,
   cambios en la configuración del historial y archivos eliminados.
3. Sitúe los comandos sin hora entre los que tienen hora, la fecha de modificación del archivo y otros artefactos.
4. Corrobore con el [Historial de PowerShell](powershell-history.md), los eventos de creación de procesos,
   [Prefetch](prefetch.md) y [Amcache](amcache.md) para los programas ejecutados en Windows, y con los archivos que
   crearon los comandos.

## Versiones probadas { #tested-versions }

Las pruebas usan archivos públicos y archivos escritos para ellas:

- Las muestras de bash, zsh y fish de plaso, cotejadas con los valores que espera el propio plaso.
- Historiales que escribieron en Linux GNU bash 5.3 (con y sin marcas de tiempo, y en modo POSIX), zsh 5.9 (con y sin
  `EXTENDED_HISTORY`), fish 4.9, ksh 93u+m 1.0.10, Python 3.14 (el nuevo REPL y GNU readline), libedit 3.1 y Node.js 22
  y 24, cada uno releído por el programa que lo escribió, que da los mismos comandos y horas que Juntei.
- Archivos escritos para las pruebas: archivos dañados e inusuales en cada formato.

## Más información { #further-details }

- [Historial de PowerShell](powershell-history.md): el historial de PSReadLine de PowerShell
- [Manual de GNU Bash: Bash History
  Facilities](https://www.gnu.org/software/bash/manual/html_node/Bash-History-Facilities.html)
- [Manual de zsh: opciones del historial](https://zsh.sourceforge.io/Doc/Release/Options.html#History)
- [Documentación de fish: history](https://fishshell.com/docs/current/cmds/history.html)
- [Documentación de Python: el historial del intérprete
  interactivo](https://docs.python.org/3/library/site.html#rlcompleter-config)
- [Documentación de Node.js: historial persistente del REPL](https://nodejs.org/api/repl.html#persistent-history)
- [Microsoft: sistemas de archivos en WSL](https://learn.microsoft.com/en-us/windows/wsl/filesystems)
- [Analizador del historial de bash de
  plaso](https://github.com/log2timeline/plaso/blob/main/plaso/parsers/text_plugins/bash_history.py)
