# Registros del Firewall de Windows { #windows-firewall-logs }

## Qué recoge el registro { #what-the-log-records }

Cuando el registro está activado, el Firewall de Windows escribe un archivo de texto: una línea por cada conexión que
permitió o cada paquete que descartó. Cada línea indica el protocolo, las direcciones y los puertos de origen y
destino, el sentido, el tamaño del paquete y detalles de TCP o ICMP. Las versiones recientes de Windows 11 añaden el
ID del proceso propietario del socket. El registro es independiente de los registros de eventos Security y Sysmon,
por lo que puede mostrar actividad de red en un equipo en el que estos estaban desactivados, se borraron o nunca se
recopilaron.

El archivo empieza con un encabezado de estilo W3C, y la línea `#Fields` nombra los campos de cada línea que la sigue:

```text
#Version: 1.5
#Software: Microsoft Windows Firewall
#Time Format: Local
#Fields: date time action protocol src-ip dst-ip src-port dst-port size tcpflags tcpsyn tcpack tcpwin icmptype icmpcode info path pid

2026-12-26 22:59:39 ALLOW TCP 192.0.2.8 192.0.2.10 50438 5985 0 - 0 0 0 - - - RECEIVE 4
2026-12-26 22:59:47 INFO-EVENTS-LOST - - - - - - - - - - - - 495 -
```

Windows Vista a Windows 10 escriben la misma lista sin `pid`. Juntei lee cada línea según la línea `#Fields` que tiene
encima, por lo que lee ambas estructuras, una lista de campos en otro orden y campos que Windows no escribe.

- **`ALLOW`**: el firewall permitió una conexión. Windows la registra una sola vez, cuando se establece la conexión, no
  cada paquete. `SEND` es saliente y `RECEIVE`, entrante.
- **`DROP`**: el firewall descartó un paquete, como un intento de conexión entrante que bloqueó una regla.
- **`INFO-EVENTS-LOST`**: Windows no pudo escribir todas las líneas. `Info` indica cuántas líneas se perdieron.

<span class="evidence-strength">Mejor conclusión:</span> el firewall del equipo permitió una conexión entre estas
direcciones y puertos, o descartó un paquete, a la hora registrada. El registro no indica si la conexión llegó a
funcionar, qué usuario estaba detrás ni qué se envió.

## Ubicación y recopilación { #location-and-collection }

```text
C:\Windows\System32\LogFiles\Firewall\pfirewall.log
C:\Windows\System32\LogFiles\Firewall\pfirewall.log.old
```

El registro está desactivado de forma predeterminada. Se configura para cada perfil (Dominio, Privado y Público), por
separado para las conexiones permitidas y para los paquetes descartados, y solo escribe líneas un perfil cuyo firewall
esté activado. Un administrador o una directiva de grupo puede establecer otra ruta y otro nombre de archivo, y cada
perfil puede tener su propio archivo. Cuando el archivo alcanza su tamaño máximo (4096 KB de forma predeterminada y
32 767 KB como máximo), Windows le cambia el nombre a `pfirewall.log.old`, con lo que sustituye el archivo `.old`
anterior, y empieza uno nuevo. En un equipo con mucho tráfico, los dos archivos pueden llenarse en unas horas.

La configuración está en el hive `SYSTEM`, bajo
`ControlSet00n\Services\SharedAccess\Parameters\FirewallPolicy\<profile>\Logging`
(`LogFilePath`, `LogFileSize`, `LogDroppedPackets` y `LogSuccessfulConnections`; los perfiles son
`DomainProfile`, `StandardProfile` para Privado y `PublicProfile`), y la directiva de grupo la escribe bajo
`SOFTWARE\Policies\Microsoft\WindowsFirewall\<profile>\Logging`. Revísela para saber si la falta de un archivo, o la
falta de conexiones permitidas, significa que el registro estaba desactivado. En un equipo en funcionamiento,
`Get-NetFirewallProfile` la muestra.

Recopile la carpeta `Firewall` y cualquier archivo de registro que esté en una ruta indicada por la configuración. La
entrada de directorio y `auto-parse` leen todos los archivos `pfirewall.log` y `pfirewall.log.old`, y cualquier otro
archivo `.log` u `.old` que empiece con el encabezado del firewall (`#Software: Microsoft Windows Firewall`), como
`domainfw.log` en una ruta establecida por una directiva.

## Precauciones para el analista { #analyst-cautions }

- **Las horas son locales.** Windows escribe la hora local del equipo sin desfase, y el encabezado indica
  `#Time Format: Local`. `TimeZone` es `Local`, o `UTC` cuando el encabezado lo indica, o `Unknown` cuando el
  encabezado no lo indica o el archivo no tiene encabezado. Juntei conserva la hora tal como está escrita. Averigüe la
  zona horaria del equipo con `parse-registry system-info` y pase su desfase a `super-timeline` con
  `--assume-offset`. Si el archivo abarca un cambio al horario de verano o desde él, un único desfase es incorrecto para
  parte del archivo.
- **Solo se registra lo que se configuró.** Sin el registro de paquetes descartados no hay líneas `DROP`, y sin el
  registro de conexiones permitidas no hay líneas `ALLOW`. Un perfil con el firewall desactivado no registra nada. En
  pruebas con Windows 11, los intentos de conexión a un puerto en el que no escuchaba ningún programa no dejaron
  ninguna línea, mientras que los intentos a un puerto en escucha que bloqueó una regla se registraron como `DROP`. Un
  escaneo de puertos puede dejar muchas menos líneas que los paquetes que envió.
- **Una línea `ALLOW` no es una sesión con éxito.** El firewall permitió que se estableciera la conexión. El servicio
  aún podía rechazarla, y el archivo no recoge la duración de la sesión ni los bytes enviados. `Size` es el tamaño de un
  paquete descartado; Windows escribe 0 para las conexiones permitidas.
- **El sentido es el del equipo.** En `SEND`, el origen es el propio equipo; en `RECEIVE`, lo es el destino. Un equipo
  con varias direcciones puede aparecer con cada una de ellas.
- **El ID de proceso identifica un proceso, no un programa ni un usuario.** `ProcessID` solo está en los archivos que
  tienen el campo `pid`. Los ID de proceso se reutilizan, así que relaciónelos con eventos de creación de procesos de
  la misma hora (Security 4688 o Sysmon 1). El ID de proceso 4 es el proceso System: el servidor SMB del kernel,
  HTTP.sys (que atiende WinRM e IIS) e ICMP se registran con él.
- **Las líneas pueden estar desordenadas y perderse.** Windows escribe el archivo por lotes. Una línea
  `INFO-EVENTS-LOST` lleva la hora en que Windows la escribió, que puede ser posterior a la de las líneas que la
  siguen, y las líneas perdidas no se pueden recuperar.
- **El archivo se puede modificar.** Es un archivo de texto: cualquiera con derechos de administrador puede desactivar
  el registro, modificar el archivo o eliminarlo. Un hueco no demuestra una manipulación, pero revise la configuración
  y, para los archivos, el `$MFT` y el Diario USN.

## Análisis con Juntei { #parse-with-juntei }

```text
Usage: juntei parse-file firewall <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find Windows Firewall logs
  -f, --file <FILE>      Parse one log

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json, or jsonl
  -C, --clobber             Overwrite an existing output
```

```bash
juntei parse-file firewall -d evidence/ -o firewall.csv
juntei parse-file firewall -d evidence/ -t jsonl | jq 'select(.Action == "DROP")'
juntei parse-file firewall -f Windows/System32/LogFiles/Firewall/pfirewall.log
```

CSV es el formato de archivo predeterminado. Con `-t csv`, `-t json` o `-t jsonl` y sin `-o`, los registros se
escriben en stdout. Sin ninguna de las dos opciones, solo se muestra un resumen: los archivos y las versiones de su
encabezado, los registros por acción y sentido, la primera y la última hora tal como están escritas, las líneas que
Windows no pudo registrar, los orígenes de los paquetes descartados y las conexiones entrantes permitidas por
protocolo y puerto local. Añada `-C` para sobrescribir una salida existente. La salida nunca se escribe sobre uno de
los archivos de entrada, ni siquiera con `-C`.

Juntei escribe un registro por línea, archivo por archivo en el orden de las rutas, y lee cada archivo línea a línea.
Con `-f`, se lee cualquier nombre de archivo si el archivo empieza con el encabezado del firewall. Un archivo al que le
falta el encabezado, por ejemplo porque se cortó el principio del archivo, solo se lee con los nombres de Windows
(`pfirewall.log` y `pfirewall.log.old`), en el orden de campos de Windows, y `Problems` lo indica. Los daños no detienen
la ejecución: una línea cortada, con valores después de su último campo, con un valor que no corresponde a su campo,
con bytes NUL o de más de 8192 bytes conserva lo que se pudo leer, y `Problems` indica qué estaba mal.

## Campos de salida { #output-fields }

| Campo | Interpretación |
|---|---|
| `Time` | Los campos `date` y `time` de la línea tal como están escritos (`YYYY-MM-DD HH:MM:SS`), o con una `Z` cuando el encabezado indica que el archivo está en UTC. Vacío cuando la línea no tiene una fecha o una hora válidas. |
| `TimeZone` | `Local`, `UTC` o `Unknown`, según la línea `#Time Format` del archivo. Consulte las precauciones anteriores. |
| `Action` | `ALLOW`, `DROP` o `INFO-EVENTS-LOST`. Cualquier otra acción se conserva tal como está escrita. |
| `Protocol` | `TCP`, `UDP`, `ICMP` (también ICMPv6) o un número de protocolo, como `2` para IGMP. |
| `SourceIP`, `SourcePort` | De dónde vino la conexión o el paquete. |
| `DestinationIP`, `DestinationPort` | Adónde fue. |
| `Direction` | El campo `path`: `SEND` (saliente), `RECEIVE` (entrante), `FORWARD` o `UNKNOWN`. |
| `ProcessID` | El proceso propietario del socket (`pid`, solo en las versiones recientes de Windows 11). |
| `Size` | El tamaño del paquete en bytes. 0 para las conexiones permitidas. |
| `TcpFlags` | Los indicadores de un paquete TCP descartado: `A` (ACK), `F` (FIN), `P` (PSH), `R` (RST), `S` (SYN) y `U` (URG). |
| `TcpSyn`, `TcpAck` | Los números de secuencia y de confirmación de TCP. |
| `TcpWin` | El tamaño de la ventana de TCP. |
| `IcmpType`, `IcmpCode` | El tipo y el código de un paquete ICMP. |
| `Info` | En `INFO-EVENTS-LOST`, cuántas líneas se perdieron. |
| `Details` | Los campos que Windows no escribe y los valores después del último campo (`Extra1`, `Extra2`, etc.), como pares `name: value`. |
| `SourceFile` | El archivo de registro, relativo al directorio de entrada. |
| `Line` | El número de línea en el archivo. |
| `LinePart` | Posición a partir de 1 cuando los bytes NUL dividen una línea en varias partes. Se deja en blanco si la línea está intacta. |
| `Problems` | Una línea cortada o dañada, un valor que no corresponde a su campo, un archivo sin encabezado o un encabezado sin formato de hora. No lo suprima. |

Cada `-` del archivo es un valor vacío. JSON y JSONL conservan los mismos campos: `Line` es un número, `Details` un
objeto, `Problems` una lista y los valores vacíos son `null`. El archivo no nombra ningún equipo ni usuario: el equipo
es aquel en cuyo disco estaba el archivo.

## Comportamiento en la línea de tiempo { #timeline-behavior }

`auto-parse` guarda los registros como `NetworkActivity/FirewallLogs.csv` (o `.json`/`.jsonl`) y los añade a la línea
de tiempo combinada de `-j`. Con `-Z`, las horas UTC se muestran con ese desfase; las horas locales y desconocidas se
dejan como están. `super-timeline` genera un evento a partir del `Time` de cada línea:
`Windows Firewall allowed outbound connection`, `Windows Firewall allowed inbound connection`,
`Windows Firewall dropped inbound packet`, `Windows Firewall dropped outbound packet` o
`Windows Firewall could not log every event`, con `TCP 192.0.2.8:50438 -> 192.0.2.10:5985` como ruta (una dirección
IPv6, entre corchetes). Una hora local solo se convierte en evento con `--assume-offset`.

Se incluyen todas las líneas. Windows conserva como máximo dos archivos de hasta 32 MB cada uno, con unos cientos de
miles de líneas cada uno, y los escaneos bloqueados y las conexiones inesperadas son justo lo que un investigador busca
en una línea de tiempo.

## Estrategia de investigación { #investigation-strategy }

1. Lea el resumen: los orígenes de los paquetes descartados y las conexiones entrantes permitidas por puerto local
   muestran de un vistazo los escaneos y los servicios expuestos.
2. Busque conexiones entrantes a puertos de acceso remoto (RDP 3389, SMB 445, WinRM 5985 y 5986, SSH 22) desde
   direcciones inesperadas, y conexiones salientes a direcciones desconocidas, sobre todo desde un ID de proceso que
   coincida con un proceso sospechoso.
3. Revise la configuración del registro y las líneas `INFO-EVENTS-LOST` antes de concluir que una conexión no se
   produjo.
4. Convierta las horas con el desfase del equipo y compárelas después con los eventos de inicio de sesión
   (Security 4624 con tipo de inicio de sesión 3 o 10), los eventos de creación de procesos, el uso de red de
   [SRUM](srum.md) y los registros del equipo remoto. Donde estaba activada la auditoría Filtering Platform Connection,
   los eventos Security 5156 (permitido) y 5157 (bloqueado) registran las mismas decisiones con la ruta del programa.

## Versiones probadas { #tested-versions }

Las pruebas usan archivos que Windows 11 versión 26H2 (compilación 26300) escribió en una VM de laboratorio, con
tráfico TCP, UDP e ICMP permitido y descartado sobre IPv4 e IPv6, una rotación a `pfirewall.log.old`, el relleno de
NUL que Windows escribió después del encabezado y una línea `INFO-EVENTS-LOST` real. Las direcciones se sustituyeron
por direcciones de documentación. El registro de prueba público de plaso y archivos sintéticos cubren la estructura de
17 campos de Windows Vista a Windows 10, y los archivos sintéticos cubren además archivos en otra ruta, encabezados
repetidos, otros órdenes de campos y formatos de hora, encabezados ausentes y líneas dañadas. Juntei da los valores que
espera la propia prueba de plaso, y un lector de Python independiente encuentra el mismo valor en cada campo de cada
línea. Consulte [Validación](../resources/validation.md#windows-firewall-logs).

## Más información { #further-details }

- [Configuración de seguridad](security-settings.md): si los perfiles del firewall están activados
- [Información del sistema](system-info.md): la zona horaria del equipo, para `--assume-offset`
- [SRUM](srum.md): uso de red por aplicación
- [Microsoft: configurar el registro del Firewall de Windows](https://learn.microsoft.com/en-us/windows/security/threat-protection/windows-firewall/configure-the-windows-firewall-log)
- [Microsoft: Set-NetFirewallProfile](https://learn.microsoft.com/en-us/powershell/module/netsecurity/set-netfirewallprofile)
- [Analizador del Firewall de Windows de plaso](https://github.com/log2timeline/plaso/blob/main/plaso/parsers/text_plugins/winfirewall.py)
