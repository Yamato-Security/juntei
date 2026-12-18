# Reproducción de registros de ESE { #ese-log-replay }

SRUM (`SRUDB.dat`), la WebCache de Internet Explorer y del Edge heredado (`WebCacheV01.dat`), el índice de
Windows Search (`Windows.edb`) y el registro de acceso de usuarios (`Current.mdb` y los demás archivos `.mdb`) son
bases de datos de Extensible Storage Engine (ESE). ESE escribe cada cambio primero en sus registros de transacciones
y más tarde en el archivo de la base de datos. Por eso, una base de datos copiada mientras Windows la tenía abierta
suele estar *sucia* (dirty): su encabezado indica Dirty Shutdown, y los cambios más recientes de las transacciones
confirmadas todavía solo están en los registros.

Juntei lee esos registros y los reproduce en memoria, como hace la recuperación suave (soft recovery) del propio
Windows (`esentutl /r`), sin modificar la base de datos ni los registros.

## Archivos de un flujo de registros { #files-of-a-log-stream }

Los registros están junto a la base de datos y comparten un nombre base de tres caracteres:

| Archivo | Contenido |
|---|---|
| `<base>.log` | La generación de registro actual |
| `<base>XXXXX.log`, `<base>XXXXXXXX.log` | Generaciones terminadas, numeradas en hexadecimal |
| `<base>.chk` | El punto de control: dónde empieza la reproducción |
| `<base>res00001.jrs`, `<base>tmp.log` | Registros de reserva, que no se necesitan para la reproducción |

| Base de datos | Carpeta | Nombre base |
|---|---|---|
| `SRUDB.dat` | `C:\Windows\System32\sru\` | `SRU` |
| `WebCacheV01.dat` | `%LOCALAPPDATA%\Microsoft\Windows\WebCache\` | `V01` |
| `Windows.edb` | `C:\ProgramData\Microsoft\Search\Data\Applications\Windows\` | `MSS`, `edb` (`*.jtx`, `*.jcp`) |
| `ntds.dit` | `C:\Windows\NTDS\`, `C:\Windows\Logs\` | `edb` |
| `Current.mdb`, `{GUID}.mdb`, `SystemIdentity.mdb` | `C:\Windows\System32\LogFiles\Sum\` | `Svc` |

`auto-parse --no-log-replay` usa las páginas originales para las tablas y la cronología JSONL. Con `-l`, `ese-recover` solo busca en el directorio indicado. Ni siquiera con `-C` se pueden sobrescribir la base de datos de origen ni sus registros.

Un controlador de dominio puede guardar sus registros y su punto de control lejos de `ntds.dit`. Su hive `SYSTEM` indica sus carpetas en `Services\NTDS\Parameters` (`Database log files path` y `DSA Working Directory`). Si la colección contiene ese hive y `ntds.dit` está en la ruta que indica, Juntei busca en esas carpetas, en cualquier volumen de la misma colección, y solo usa una carpeta si contiene el flujo de registros de la base de datos. Juntei considera volumen una carpeta con el nombre de una letra de unidad (`C`, `C:`, `C%3A` o `%5C%5C.%5CC%3A` de Velociraptor) o numerada (`Volume2` o `Volume-2`). Sin el hive, Juntei busca en `Windows\Logs`.

Recopile toda la carpeta. Juntei usa el flujo de registros cuyos archivos llevan la firma de registro de la base de
datos, sea cual sea su nombre base, y descarta los archivos de cualquier otro flujo.

## En los parsers { #in-the-parsers }

`parse-ese srum`, `parse-ese ual`, `parse-ese webcache` y `parse-ese windows-search` reproducen los registros de
forma predeterminada cuando una base de datos está sucia y sus registros y su punto de control están junto a ella.
La consola indica lo que se ha reproducido:

```text
SRUDB.dat: recovered the dirty database in memory with its transaction logs (SRU.chk and 12 log files): generations 0x7 to 0xC (2026-12-17 06:55:05.642 UTC to 2026-12-17 06:55:05.811 UTC), 3356 log records, 237 page changes redone (1415 already in the file), 61 transactions committed, 0 left open and rolled back.
```

El resumen de resultados cuenta las bases de datos recuperadas de esta forma
(`Recovered with transaction logs (in memory)`) y las que siguen sucias. Con
[`auto-parse`](auto-parse.md), la entrada de cada tarea en `manifest.json` enumera las bases de datos sucias en
`EseLogReplay`: los archivos usados, las generaciones, los recuentos de entradas de registro y de transacciones, o el motivo por
el que se rechazó la reproducción. Con `--vhdx` o `--e01`, los archivos del flujo de registros que están junto a una
base de datos copiada se copian con ella.

`--no-log-replay` lee una base de datos sucia tal como está, como hacían las versiones anteriores de Juntei. Úselo
para ver lo que contiene el archivo por sí solo, por ejemplo para compararlo con el resultado reproducido.

## Cuándo se rechaza la reproducción { #when-replay-is-refused }

Juntei prefiere rechazar antes que adivinar. En ese caso, lee la base de datos tal como está, muestra el motivo, lo
notifica como un problema y cuenta la base de datos como sucia. Rechaza la reproducción cuando:

- falta una generación de registro, está dañada o procede de otro flujo de registros (cada generación debe seguir a
  la anterior, con horas de creación y sumas de comprobación coincidentes);
- la base de datos necesita una generación de registro más reciente que el registro más reciente encontrado;
- una entrada de registro es de un tipo que Juntei no reproduce: reducción de la base de datos, movimientos de páginas,
  borrado seguro (scrubbing) o el formato de registro de Windows 7;
- una página no está como esperan los registros;
- la reproducción mantendría más de 1 GiB de páginas modificadas, leería más de 50 millones de entradas de registro
  o leería más de 4 GiB de registros.

Una base de datos sucia que no tiene junto a ella un flujo de registros propio se lee tal como está y se cuenta como
sucia, como antes.

## `ese-recover` { #ese-recover }

`juntei ese-recover` escribe una copia recuperada de una base de datos sucia: con sus registros reproducidos y su
encabezado marcado como Clean Shutdown, para las herramientas que solo leen bases de datos coherentes. La base de
datos y los registros solo se leen, y la copia nunca es uno de ellos, ni siquiera con `-C`.

```text
Version: 1.3.1 (IIS Armageddon Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei ese-recover -f <FILE> -o <FILE> [OPTIONS]

Input:
  -f, --file <FILE>  The dirty ESE database (SRUDB.dat, WebCacheV01.dat, Windows.edb, Current.mdb, ntds.dit, ...)
  -l, --logs <DIR>   Override log discovery with this folder (.log/.chk or .jtx/.jcp)

Output:
  -o, --output <FILE>  The recovered copy to write (never one of the inputs, which are only read)
  -C, --clobber        Overwrite the output file

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei ese-recover -f SRUDB.dat -o SRUDB-recovered.dat
juntei ese-recover -f evidence/WebCacheV01.dat -l evidence/WebCache -o WebCacheV01-recovered.dat
```

La consola enumera los archivos reproducidos, las generaciones y sus horas, los recuentos y el SHA-256 de la base de
datos y de la copia. Una base de datos que ya se cerró correctamente se copia sin cambios. Cuando no se encuentra
ningún registro de la base de datos o se rechaza la reproducción, `ese-recover` termina con el código de salida 1 y
no escribe nada.

## Comparación con `esentutl /r` { #comparison-with-esentutl-r }

| | Juntei | `esentutl /r` |
|---|---|---|
| Archivos de evidencia | Solo se leen: la reproducción se hace en memoria, o `ese-recover` la escribe en un archivo nuevo | Modifica la base de datos y los registros in situ, así que ejecútelo en una copia |
| Plataforma | Linux, macOS y Windows | Solo Windows |
| Versiones de la base de datos | Registros a partir de Windows 8 y Windows Server 2012 | Las que admite su propia versión de ESE: un Windows más antiguo puede rechazar una base de datos más reciente |
| Registros ausentes o dañados | Se rechaza indicando el motivo; la base de datos se lee tal como está | Se detiene con un error |
| Transacciones que quedaron abiertas | Se revierten | Se revierten |
| Registros de Windows 7 | Se rechazan | Los reproduce una versión de Windows que los admita |

## Validación { #validation }

La reproducción es una adaptación del código de recuperación del Extensible Storage Engine de Microsoft (licencia
MIT), en [ys-srum-parser](https://github.com/Yamato-Security/ys-srum-parser). Cada tabla, índice y valor largo que
produce es igual al de la propia recuperación de Windows en 19 escenarios generados con el ESE de Windows 11
(inserciones, divisiones de páginas, actualizaciones, eliminaciones y fusiones, valores largos, índices
secundarios, actualizaciones de tipo escrow, transacciones que quedaron abiertas, páginas de 4, 8 y 32 KB y formatos
de base de datos más antiguos) y en un `SRUDB.dat` sucio de Windows 11 procedente de un sistema real. Los registros
de Windows 7 se rechazan porque no había muestras disponibles para probarlos.
