# Registros de herramientas de acceso remoto { #remote-access-tool-logs }

## Qué recogen los registros { #what-the-logs-record }

Las herramientas de acceso remoto escriben sus propios registros en el equipo en el que se ejecutan. Los atacantes
instalan estas herramientas para obtener acceso interactivo y transferir archivos porque están firmadas y a menudo
permitidas. Sus registros recogen el ID, el nombre y la dirección del otro extremo, cómo se aprobó una conexión, cuándo
empezó y terminó, qué archivos se enviaron y qué comandos se ejecutaron. `parse-file remote-access` lee:

- **AnyDesk:**
  - `connection_trace.txt`: una línea por solicitud de conexión, con su sentido, cómo terminó
    (`User` para una solicitud que aceptó el usuario local, `Passwd` para una contraseña, `Token` para un inicio de
    sesión guardado y `REJECTED`) y el ID de AnyDesk del otro extremo;
  - `file_transfer_trace.txt`: el inicio y el final de cada transferencia de archivo, con el nombre del archivo;
  - los registros de traza (`ad.trace`, `ad_svc.trace` y los registros de las compilaciones personalizadas): las
    solicitudes de sesión, el ID, la dirección, el sistema operativo y la versión del otro extremo, los resultados de
    autenticación, el final de cada sesión, las carpetas desde las que se enviaron archivos y las líneas de comandos con
    las que se inició AnyDesk.
- **TeamViewer:**
  - `Connections_incoming.txt`: cada conexión entrante que terminó, con el ID y el nombre del otro extremo, el inicio y
    el final, el usuario local y el tipo de conexión;
  - `Connections.txt`: cada conexión saliente, con los mismos campos salvo el nombre;
  - `TeamViewer<version>_Logfile.log`: las solicitudes de sesión entrantes y salientes, los participantes de cada
    sesión, la dirección del otro extremo, las transferencias de archivos y el final de cada sesión.
- **Splashtop Streamer:**
  - `SPLog.txt`: los clientes que se conectan, con sus nombres y direcciones, las sesiones, las transferencias de
    archivos y las desconexiones;
  - `FTCLog.txt`: una línea por transferencia de archivo, con el archivo, su tamaño, el sentido, el resultado y el
    nombre y la dirección del otro extremo.
- **RustDesk:** los registros de su carpeta `log`: la dirección desde la que llegó cada conexión, cómo se autenticó y
  por qué se cerró.
- **Atera:** el `log.txt` de cada paquete del agente. El terminal de la consola
  (`AgentPackageRunCommandInteractive`) escribe cada comando que ejecutó el técnico, la carpeta en la que se ejecutó y
  su salida.
- **ScreenConnect:** el `user.config` del cliente: los hosts de relé a los que se conectó el cliente, con la dirección
  a la que se resolvió cada uno (`HostToAddressMap`), y la carpeta desde la que se enviaron archivos por última vez
  (`SendFilesDirectory`). No contiene ninguna hora.

<span class="evidence-strength">Mejor conclusión:</span> la herramienta registró una conexión con el ID o la dirección
indicados a la hora registrada, así como las transferencias que anotó. Un registro de conexión no muestra quién estaba
en el otro extremo ni qué hizo durante la sesión. Corrobórelo con los inicios de sesión, la creación de procesos y las
evidencias del sistema de archivos.

## Ubicación y recopilación { #location-and-collection }

```text
C:\ProgramData\AnyDesk\connection_trace.txt
C:\ProgramData\AnyDesk\file_transfer_trace.txt
C:\ProgramData\AnyDesk\ad_svc.trace
C:\Users\<user>\AppData\Roaming\AnyDesk\ad.trace
C:\Users\<user>\AppData\Roaming\AnyDesk\connection_trace.txt
C:\Program Files\TeamViewer\Connections_incoming.txt
C:\Program Files\TeamViewer\TeamViewer15_Logfile.log
C:\Users\<user>\AppData\Roaming\TeamViewer\Connections.txt
C:\Program Files (x86)\Splashtop\Splashtop Remote\Server\log\SPLog.txt
C:\Program Files (x86)\Splashtop\Splashtop Remote\Server\log\FTCLog.txt
C:\Windows\ServiceProfiles\LocalService\AppData\Roaming\RustDesk\log\server\
C:\Users\<user>\AppData\Roaming\RustDesk\log\
C:\Program Files\ATERA Networks\AteraAgent\Packages\AgentPackageRunCommandInteractive\log.txt
C:\ProgramData\ScreenConnect Client (<id>)\user.config
C:\Windows\SysWOW64\config\systemprofile\AppData\Local\ScreenConnect Client (<id>)\user.config
```

Un AnyDesk instalado escribe sus archivos de servicio en `ProgramData`; una copia portable escribe en el `AppData` del
usuario. Las compilaciones personalizadas de AnyDesk usan subcarpetas `ad_<name>`. TeamViewer escribe
`TeamViewer<version>_Logfile.log` junto al programa, y también en el `AppData` del usuario cuando se ejecuta sin
instalarse. La entrada de directorio y `auto-parse` encuentran estos registros por su nombre: `Connections.txt` solo en
una carpeta `TeamViewer` y los registros de RustDesk solo en una carpeta `RustDesk`, ya que otros programas usan los
mismos nombres. El `log.txt` de Atera solo se lee en una carpeta `AgentPackage<name>` y `user.config` solo en una
carpeta `ScreenConnect Client`. Utilice `-f` para un solo archivo; aun así, son su nombre y sus carpetas los que deciden
cómo se lee.

Las herramientas rotan sus registros (`ad.trace.old`, `TeamViewer15_Logfile_OLD.log`) y solo conservan los más
recientes. Recopile las carpetas completas, con las copias rotadas. Kumade recopila de forma predeterminada los
registros de AnyDesk, TeamViewer, Splashtop y RustDesk. Su grupo opcional `--remote-logs` añade los registros de
paquetes de Atera, y `--remote-profiles` añade el `user.config` de ScreenConnect, también desde los perfiles de
usuario y del sistema.

El cliente de ScreenConnect escribe sus conexiones, comandos y transferencias de archivos en el registro de eventos
Application, no en archivos; léalos con Hayabusa. Un servidor de ScreenConnect autoalojado guarda sus sesiones en
`App_Data\Session.db`, que este comando aún no lee.

## Precauciones para el analista { #analyst-cautions }

- **Los relojes difieren entre herramientas y registros.** `TimeZone` indica cómo se obtuvo cada `Time`:
  - `UTC`: la herramienta escribe en UTC. Así lo hacen los registros de traza de AnyDesk y, en Windows, también las dos
    listas de AnyDesk. Las dos listas de conexiones de TeamViewer también escriben en UTC.
  - Un desfase como `+09:00`: el registro lo escribe. RustDesk lo escribe en cada línea. TeamViewer escribe el desfase
    del equipo en las líneas `Start:` de su registro: cada línea toma el desfase de la línea `Start:` anterior, o el de
    la primera si está por encima de todas ellas. Un cambio de hora durante una ejecución (horario de verano) desplaza
    las horas una hora hasta la siguiente línea `Start:`.
  - `Local`: la hora local del equipo, sin desfase escrito (el `FTCLog.txt` de Splashtop, los registros de Atera, las
    listas de AnyDesk en Linux y macOS, un registro de TeamViewer sin línea `Start:`). Entonces `Time` tampoco tiene
    desfase: `super-timeline` solo lo usa con `--assume-offset`.
  - `Local (no year)`: el `SPLog.txt` de Splashtop escribe el mes y el día sin el año, por lo que `Time` queda vacío.
    `TimeWritten` conserva la hora tal como está escrita.

  Juntei nunca toma una hora de las horas propias del archivo.
- **Atera escribe las fechas en el formato regional del equipo**, como `2022/12/27` en un equipo japonés y `01/09/2022`
  en uno francés. Juntei deduce el orden del día y el mes a partir de todo el archivo: un día posterior al 12 lo
  revela. Cuando ninguna fecha lo revela, `Time` queda vacío y `Problems` indica el motivo; lea `TimeWritten` con la
  configuración regional del equipo.
- **Las listas de AnyDesk tienen precisión de minutos y omiten los intentos fallidos.** En Windows, los intentos de
  contraseña que no se aceptaron no tienen línea propia. Consulte los registros de traza para ver los intentos
  (`AuthenticationFailed`) y el segundo en que empezó y terminó cada sesión.
- **¿De quién es la dirección?** La línea `Logged in from` de AnyDesk (`RemoteAddress` con `relay` en `Detail`) da la
  dirección desde la que el otro extremo se conectó a través del relé de AnyDesk. Cuando ambos equipos comparten una
  dirección pública, es la misma en los dos lados. `External address` (`LocalAddress`) es la propia dirección pública
  de este equipo. `[address] Incoming connection` es la dirección del otro extremo en una conexión directa, a menudo
  una dirección privada.
- **El sentido es el del lado que escribió el registro.** En `file_transfer_trace.txt`, un archivo enviado a este
  equipo es `download` y uno enviado desde él es `upload`. En TeamViewer, `Send file` envía desde este equipo;
  `Write file` escribe aquí un archivo recibido.
- **El ID del otro extremo no es una persona.** Identifica una instalación. Un atacante puede instalar la herramienta
  en cualquier equipo, y algunas versiones permiten al usuario definir un alias.
- **Los participantes de TeamViewer incluyen este equipo.** Un `Participant` cuyo ID es aquel con el que TeamViewer
  inició sesión lo tiene en `LocalID`, no en `RemoteID`.
- **Las conexiones de Splashtop desde `127.0.0.1`** proceden de sus propios procesos y se excluyen de los eventos. Con
  `--all-lines` siguen estando todas las líneas.
- **No todos los mensajes son eventos.** Juntei informa de los mensajes enumerados en `EventType`. Las herramientas
  cambian sus mensajes de una versión a otra: añada `--all-lines` para conservar todas las líneas y busque en
  `Message`.

## Análisis con Juntei { #parse-with-juntei }

```text
Usage: juntei parse-file remote-access <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find AnyDesk, TeamViewer, Splashtop and RustDesk logs
  -f, --file <FILE>      Parse one log
  -a, --all-lines        Keep every log line, not only the events

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json, or jsonl
  -C, --clobber             Overwrite an existing output
```

```bash
juntei parse-file remote-access -d evidence/ -o remote-access-logs.csv
juntei parse-file remote-access -d evidence/ -t jsonl \
  | jq 'select(.EventType == "Connection" or .EventType == "FileTransfer")'
juntei parse-file remote-access -f TeamViewer15_Logfile.log --all-lines -o teamviewer.csv
```

CSV es el formato de archivo predeterminado. Con `-t csv`, `-t json` o `-t jsonl` y sin `-o`, los registros se
escriben en stdout. Sin ninguna de las dos opciones, solo se muestra un resumen: los archivos de registro y los eventos
contados, y los ID remotos, las direcciones remotas y los archivos que aparecen con más frecuencia. Añada `-C` para
sobrescribir una salida existente. La salida nunca se escribe sobre uno de los archivos de entrada, ni siquiera con
`-C`.

Juntei escribe un registro por evento, en el orden de archivo y de línea. Con `--all-lines`, todas las demás líneas
también son registros, con `Line` como `EventType`. Una línea sin hora propia, como el bloque que TeamViewer escribe
tras cada línea `Start:` o el resto de un mensaje que ocupa varias líneas, se añade al `Message` de la línea anterior.

Los daños no detienen la ejecución. Un archivo sin ninguna línea en el formato de su registro, como un registro vacío,
se notifica y se omite. Una línea cuya fecha no existe conserva su registro sin `Time`, y `Problems` indica el motivo.
Un archivo que no es UTF-8 ni UTF-16 válido se lee con sus bytes no válidos reemplazados, y `Problems` lo indica.

## Campos de salida { #output-fields }

| Campo | Interpretación |
|---|---|
| `Time` | La hora del evento: UTC (RFC 3339, terminada en `Z`) cuando la herramienta escribe UTC o un desfase, una hora local sin desfase cuando no escribe ninguno de los dos, o vacío cuando no hay una fecha completa (el `SPLog.txt` de Splashtop), no hay ninguna hora (el `user.config` de ScreenConnect) o no hay forma de distinguir el día del mes (Atera). La precisión es la escrita. |
| `EndTime` | El final de la conexión, en las listas de conexiones de TeamViewer (UTC). |
| `TimeWritten` | La fecha y la hora exactamente como las escribe el registro. |
| `TimeZone` | Cómo se obtuvo `Time`: `UTC`, un desfase escrito como `+09:00`, `Local` o `Local (no year)`. Si el desfase no es válido, `Time` queda vacío. Consulta `Problems`. |
| `Tool` | `AnyDesk`, `TeamViewer`, `Splashtop`, `RustDesk`, `Atera` o `ScreenConnect`. |
| `EventType` | `Connection`, `ConnectionRequest`, `ConnectionAccepted`, `SessionRequest`, `SessionStart`, `SessionEnd`, `Participant`, `ParticipantRemoved`, `RemoteID`, `RemoteAddress`, `RemoteInfo`, `LocalID`, `LocalAddress`, `Authentication`, `AuthenticationFailed`, `FileTransfer`, `CommandLine`, `Command`, `CommandOutput`, `WorkingDirectory`, `Setting`, o `Line` con `--all-lines`. |
| `Direction` | `Incoming` o `Outgoing`, desde el lado que escribió el registro, cuando el registro lo indica. |
| `RemoteID` | El ID de AnyDesk o TeamViewer del equipo remoto. Para `RemoteAddress` de AnyDesk, Juntei usa una sola vez el ID inmediatamente anterior del mismo proceso e hilo. Si se registra la fibra, también debe coincidir. |
| `RemoteName` | El nombre del otro extremo, tal como lo dio: un nombre de equipo, un nombre de cuenta de TeamViewer o un nombre para mostrar de Splashtop. En ScreenConnect, el host de relé. |
| `RemoteAddress` | La dirección y el puerto del otro extremo, tal como están escritos. |
| `LocalID` | El ID de AnyDesk o TeamViewer de este equipo, de las líneas anteriores del mismo registro. |
| `LocalAddress` | La dirección pública de este equipo, tal como la vio AnyDesk (`External address`). |
| `LocalUser` | El usuario de Windows que TeamViewer registró para una conexión. |
| `ProfileUser` | El perfil en el que está el registro: la carpeta por encima de `AppData`, como `LocalService` para el servicio de RustDesk. Vacío para los registros fuera de un perfil. |
| `Authentication` | Cómo se aprobó una conexión, tal como está escrito: `User`, `Passwd`, `Token` o `REJECTED` de AnyDesk, `Authenticated by local user`, `Passphrase not accepted`, `ok` de Splashtop. |
| `ConnectionType` | El tipo de conexión de TeamViewer, como `RemoteControl` o `FileTransfer`. |
| `ConnectionID` | El GUID de conexión de TeamViewer, el ID de sesión de Splashtop o el número de conexión de RustDesk (`#7`). |
| `File` | El archivo o la carpeta de una transferencia, la carpeta de trabajo de Atera o el `SendFilesDirectory` de ScreenConnect, tal como está escrito. |
| `FileAction` | Qué le ocurrió, como `download start`, `upload finish`, `prepare`, `send`, `write` o `upload completed`. |
| `Detail` | El resto del evento: el relé, una huella digital, el sistema operativo o la versión, por qué se cerró una sesión, el método y el tamaño de la transferencia, la línea de comandos, un comando de Atera o su salida, un ajuste de ScreenConnect. |
| `Message` | La entrada original con sus líneas de continuación. Si hay varios relés de ScreenConnect, `Setting` conserva la entrada XML completa y cada `RemoteAddress` conserva su propia correspondencia entre host y dirección. |
| `Log` | Cuál de los registros de la herramienta: `connection_trace`, `file_transfer_trace`, `trace`, `Connections_incoming`, `Connections`, `Logfile`, `SPLog`, `FTCLog`, `log`, `package log` o `user.config`. |
| `SourceFile` | El archivo leído, relativo al directorio de entrada, o su nombre con `-f`. |
| `Line` | El número de la línea en el archivo; para `user.config`, la línea en la que empieza el ajuste. |
| `Problems` | Una fecha que no existe, texto no válido o una ruta que no es Unicode. No lo suprima. |

JSON y JSONL conservan los mismos campos: `Line` es un número, `Problems` una lista y los valores vacíos son
`null`.

## Comportamiento en la línea de tiempo { #timeline-behavior }

`auto-parse` guarda los registros como `LateralMovement/RemoteAccessLogs.csv` (o `.json`/`.jsonl`) y los añade a la
línea de tiempo combinada de `-j`. Con `-Z`, las horas UTC se muestran con ese desfase; `TimeWritten` y las horas
locales se dejan como están. `super-timeline` genera un evento a partir del `Time` de cada registro, etiquetado con la
herramienta y el evento, como `AnyDesk session request`, y un segundo evento a partir del `EndTime` de una conexión.
Una hora local sin desfase solo se convierte en evento con `--assume-offset`, y un registro sin fecha completa se
cuenta como sin hora.

## Estrategia de investigación { #investigation-strategy }

1. Enumere los registros `Connection`: los ID del otro extremo, cómo se aprobó cada solicitud (`Authentication`) y
   cuándo. Una conexión `Passwd` o `Token` no necesitaba a nadie delante del teclado.
2. Busque esos ID en los registros de traza y en el registro de TeamViewer para obtener las direcciones desde las que
   se conectaron (`RemoteAddress`) y el inicio y el final exactos de la sesión.
3. Enumere los registros `FileTransfer` para localizar las herramientas introducidas o los datos extraídos, y pivote
   con los nombres de archivo hacia `$MFT`, el Diario USN y Defender.
4. Revise los registros `CommandLine` en busca de `--install`, `--set-password` o `--start-with-win`: indican una
   instalación desatendida. Lea los registros `Command` y `CommandOutput` de Atera para ver qué se ejecutó y qué
   devolvió.
5. Tome los hosts de relé y las direcciones de ScreenConnect como indicadores: la misma instancia en otros equipos
   apunta al mismo operador.
6. Corrobore con los eventos de creación de servicios e inicio de sesión, con Prefetch y Amcache para la primera
   ejecución de la herramienta, y con los registros del cortafuegos o del proxy para las direcciones.

## Versiones probadas { #tested-versions }

Las pruebas usan archivos públicos con resultados que otras herramientas leyeron de forma independiente:

- AnyDesk 9.8.3 en Windows 11 y AnyDesk 8.1.0 en Ubuntu, de los datos de laboratorio de DLEAPP, cotejados con los
  resultados esperados de DLEAPP.
- TeamViewer 15.50.5 en Windows 10, de los archivos de prueba de plaso, cotejado con los analizadores de TeamViewer de
  plaso. La sesión del registro, en UTC, coincide con el inicio y el final de la conexión entrante.
- Extractos de registros de AnyDesk 7.0 y Splashtop 3.52 de DFIRArtifactMuseum, procedentes del laboratorio de
  Synacktiv.
- Un registro de RustDesk escrito para las pruebas en el formato de RustDesk.
- Registros de comandos de Atera escritos para las pruebas a partir de las líneas que publicaron Synacktiv (un equipo
  francés) y JPCERT/CC y Trend Micro (un equipo japonés), leídos con el día primero y con el año primero.
- Un `user.config` de ScreenConnect escrito para las pruebas; no se encontró ninguno público con el que compararlo.
- Archivos vacíos, archivos con otro contenido, texto que no es UTF-8 ni UTF-16 válido y fechas que no existen.

El formato más reciente del registro de Splashtop y TeamViewer 10 se comprobaron con líneas de artículos públicos.
La base de datos del servidor de ScreenConnect (`Session.db`) aún no se lee: ninguna muestra pública indica cómo guarda
sus horas.

## Más información { #further-details }

- [Acceso remoto (lado del usuario)](remote-access.md): las conexiones que un usuario estableció desde este equipo
- [Synacktiv: Legitimate RATs: a comprehensive forensic analysis of the usual suspects](https://www.synacktiv.com/en/publications/legitimate-rats-a-comprehensive-forensic-analysis-of-the-usual-suspects)
- [AnyDesk: ¿Qué son los archivos de traza?](https://support.anydesk.com/docs/what-are-trace-files)
- [TeamViewer: Encontrar los archivos de registro](https://www.teamviewer.com/en/global/support/knowledge-base/teamviewer-classic/contact-support/find-your-log-files/)
- [Artefactos de AnyDesk en DLEAPP](https://github.com/abrignoni/DLEAPP/blob/main/scripts/artifacts/anyDesk.py)
- [Analizadores de TeamViewer de plaso](https://github.com/log2timeline/plaso/blob/main/plaso/parsers/text_plugins/teamviewer.py)
- [RustDesk](https://github.com/rustdesk/rustdesk)
- [JPCERT/CC y Trend Micro: Analysis on legit tools abused in human operated ransomware (JSAC 2023)](https://jsac.jpcert.or.jp/archive/2023/pdf/JSAC2023_1_1_yamashige-nakatani-tanaka_en.pdf)
