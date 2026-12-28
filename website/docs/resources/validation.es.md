# Validación de analizadores { #parser-validation }

Los crates de analizadores que mantiene Juntei se prueban con evidencias públicas e
implementaciones independientes. Estas comparaciones ayudan a detectar regresiones y diferencias
de interpretación, pero no hacen infalible a ningún analizador. Conserve la evidencia de origen,
revise los campos de problemas o daños de cada registro y valide los hallazgos relevantes con otro
artefacto u otra implementación.

Las afirmaciones siguientes conservan la información de validación que antes figuraba en el README
principal de Juntei. Consulte los repositorios de analizadores enlazados para conocer los datos de
prueba y los detalles de implementación actuales.

## Amcache { #amcache }

Juntei utiliza [ys-amcache-parser](https://github.com/Yamato-Security/ys-amcache-parser), una
bifurcación con licencia Apache-2.0 de
[amcache-forensic](https://github.com/SecurityRonin/amcache-forensic) de Security Ronin. Su
[documentación de salida](https://github.com/Yamato-Security/ys-amcache-parser/blob/main/docs/output.md)
define todos los campos de ejecutables, dispositivos, hallazgos y resumen.

## Trabajos BITS { #bits-jobs }

`parse-ese bits` lee `qmgr.db` con el lector ESE de
[ys-srum-parser](https://github.com/Yamato-Security/ys-srum-parser) y decodifica por sí mismo los registros de
trabajos y de archivos, que Microsoft no documenta. Como no había ninguna cola pública disponible, las pruebas usan una
cola real de Windows 11 (compilación 26300) con 16 trabajos creados expresamente en un equipo de laboratorio y
saneada después. En esos trabajos, 568 valores coincidieron con lo que Windows indicó justo después de que BITS
cargara la cola copiada (`Get-BitsTransfer -AllUsers` y `bitsadmin /info /verbose`): nombres, descripciones, tipos,
estados, prioridades, propietarios con sus niveles de integridad, líneas de comandos y marcas de notificación, las
tres horas de los trabajos, proxies, marcas de ACL, errores, configuración de reintentos, directivas de transferencia,
métodos HTTP, archivos de respuesta y, de cada archivo, la URL, la ruta local, el tamaño y los bytes transferidos. Una
decodificación independiente en Python, que lee las filas con `dissect.esedb` de Fox-IT, dio los mismos 58 registros
con los 2552 valores, incluidos los registros recuperados (carving). [BitsParser](https://github.com/fireeye/BitsParser)
de Mandiant leyó los mismos nombres, descripciones, estados, prioridades, propietarios, comandos de notificación, horas
de creación, rutas, URL y tamaños hasta donde llega su estructura; no lee los trabajos ni los archivos de subida, ni
las horas de un trabajo con un error, y su `ModifiedTime` es otra hora guardada en el trabajo, no la hora de
modificación que indica Windows.

Una cola sucia creada con el propio ESE de Windows (cambios confirmados, una eliminación y una transacción abierta) se
lee con su registro reproducido tal como la recupera `esentutl /r` de Windows: los mismos 15 trabajos y 18 archivos.
Una copia sucia real, que no se publica porque su registro no se pudo sanear, dio las mismas filas que su recuperación
por parte de Windows. [bits_parser](https://github.com/ANSSI-FR/bits_parser) de la ANSSI lee las colas `qmgr0.dat` y
`qmgr1.dat` de Windows Vista a 8.1, que Juntei todavía no lee: no había ninguna muestra pública con la que validar un
lector con el mismo rigor.

## Base de datos de la entidad de certificación de AD CS { #ad-cs-certification-authority-database }

`parse-ese certlog` lee la base de datos de la CA con el lector ESE de
[ys-srum-parser](https://github.com/Yamato-Security/ys-srum-parser) y decodifica los certificados con su propio lector
de la codificación DER. Se comparó con una lectura independiente: el lector ESE de `dissect.database` para las filas,
el paquete `cryptography` de Python y `pyasn1` para los certificados y las extensiones de Microsoft, y las reglas
documentadas para los nombres, los códigos y las notas de identidad. En la base de datos pública de una CA de
Windows Server 2019 incluida en las pruebas de dissect.database, coincidieron los 528 campos de sus 11 solicitudes.
Una base de datos sintética escrita con el propio ESE de Windows 11 y con la misma estructura se dejó sucia junto con
sus registros de transacciones: la reproducción en memoria de Juntei dio los mismos 16 registros que su copia
recuperada con `esentutl /r`, y los 768 campos coincidieron con la lectura independiente de esa copia (para ello se
enseñó a dissect.database la compresión LZ4 del ESE de Windows 11 con el decodificador de `dissect.util`). Los
números de serie, los hashes y la validez que guarda la CA coincidieron con los certificados en ambas bases de datos.

## CryptnetUrlCache { #cryptneturlcache }

`parse-file cryptnet-url-cache` lee los archivos por sí mismo, siguiendo las estructuras que Microsoft
documenta en `wincrypt.h`. Ninguna colección pública contiene estos archivos, por lo que las pruebas usan cachés
sintéticas. El [CryptnetURLCacheParser](https://github.com/AbdulRhmanAlfaifi/CryptnetURLCacheParser) de AbdulRhman
Alfaifi obtiene los mismos valores de URL, hora de la última sincronización, hora Last-Modified, tamaño del
contenido, ETag y MD5 del archivo Content en todas las entradas que puede leer. La estructura también se cotejó con cachés reales que no son
públicas.

## DPAPI { #dpapi }

`parse-dpapi` lee los archivos y realiza la criptografía por sí mismo, con los crates de RustCrypto para los hashes
y los cifrados y `num-bigint` para el paso RSA de las claves de copia de seguridad del dominio (se evitó el crate
`rsa` por su aviso de seguridad abierto sobre un ataque de temporización, RUSTSEC-2023-0071). Cada secreto se
comparó con impacket 0.13.1 de Fortra: su módulo `dpapi` para las claves maestras, CREDHIST, las credenciales, las
bóvedas y las claves Wi-Fi, y `secretsdump` para `DPAPI_SYSTEM` a partir de los hives `SYSTEM` y `SECURITY`; los
pasos de las claves de navegador vinculadas a la aplicación (AES-GCM y ChaCha20-Poly1305) se hicieron por separado
con pycryptodome. La comparación solo ejecutó impacket; nada de su código está en Juntei.

| Archivos de prueba | Material de claves | Secretos comparados | Diferentes |
|---|---|---:|---:|
| Recopilación sintética (`synthetic/C`) | Contraseña local, dos hashes NT, `DPAPI_SYSTEM` de los hives | 29, y los dos valores de `DPAPI_SYSTEM` | 0 |
| Cuentas de dominio sintéticas (`synthetic/C/Users`) | Clave de copia de seguridad del dominio (`.pvk`) | 3 | 0 |
| Cuenta de Windows 11 26H2 tras un cambio de contraseña (`lab/after`) | La contraseña nueva, con la cadena de CREDHIST | 15 | 0 |
| La misma cuenta antes del cambio (`lab/before`) | La contraseña anterior | 1 | 0 |

Los secretos sintéticos son todos los de la recopilación, excepto una clave Wi-Fi almacenada en claro. Incluyen una
clave maestra al estilo de Windows Vista con HMAC-SHA-1 y 3DES, claves que solo se abren a través de CREDHIST, las
dos formas del hash NT de las cuentas de dominio y las claves de máquina y de usuario de SYSTEM con el
`DPAPI_SYSTEM` actual y con el anterior. En el equipo del laboratorio, una ejecución con sus propios hives `SYSTEM`
y `SECURITY` y sus claves de máquina abrió además una credencial de tarea programada que Windows guardó para la
cuenta, una clave Wi-Fi protegida con la clave de máquina y claves de navegador vinculadas a la aplicación cuyas dos
capas de DPAPI escribió Windows, como SYSTEM y como la cuenta, alrededor de contenidos creados para la prueba
(indicadores 1, 2 y 3 y una clave simple): impacket dio los mismos 24 secretos. Esos archivos contienen las claves
del equipo y no se publican. Las pruebas de Juntei también comprueban que ningún secreto llega a la salida CSV,
JSON o JSONL, al resumen, al registro de ejecución ni a la súper línea de tiempo sin `--reveal`, y que los archivos
dañados o truncados se notifican sin detener la ejecución. Los detalles y las sumas de comprobación están en
`test_files/dpapi/README.md`.

## Tabla maestra de archivos { #master-file-table }

El crate mft de [ys-ntfs-parser](https://github.com/Yamato-Security/ys-ntfs-parser) es una
bifurcación mantenida del crate [mft](https://github.com/omerbenamram/mft) de Omer Ben-Amram. En
ocho archivos `$MFT` (la muestra del crate, el caso de hacking del NIST y seis archivos del DFIR
Artifact Museum), 1 048 733 filas CSV y sus columnas coincidieron en orden con un analizador de
referencia. Las comparaciones abarcaron la salida predeterminada, `--all-times`, `--short-names` y
`--cutoff`; la presentación de las marcas de tiempo fue la diferencia intencionada.

## Registro de transacciones NTFS ($LogFile) { #ntfs-transaction-log-logfile }

El crate logfile de [ys-ntfs-parser](https://github.com/Yamato-Security/ys-ntfs-parser) se mantiene
a partir de [Sootmark ntfslog](https://github.com/Sootmark/ntfslog). Su validación abarca seis
registros completos del DFIR Artifact Museum, datos de prueba públicos de las versiones 1.1 y 2.0,
metadatos redo/undo decodificados y escrituras del diario comparadas con datos NTFS analizados de
forma independiente. Consulte el repositorio del analizador para conocer la cobertura detallada y
las diferencias conocidas.

Juntei añade pruebas de la CLI que comparan cada campo CSV con JSON y JSONL en el volumen de prueba
público de go-ntfs (2129 registros), verifican por separado los datos redo/undo y las longitudes de
las cargas útiles sin procesar, prueban registros dañados, rechazan sobrescribir evidencias y
evitan que las rutas actuales de la MFT sigan números de registro reutilizados. Los casos de
regresión distinguen los registros de la MFT afectados del atributo abierto a través del cual
escriben, comprueban los metadatos planos de entradas de directorio y atributos de datos, e impiden
emparejar MFT de volúmenes distintos. Las pruebas de `auto-parse` con varios volúmenes abarcan
archivos CSV separados y un único archivo JSONL con información de procedencia.

El comando también se comprobó con seis registros de Windows recopilados de forma privada: los
708 465 registros CSV exportados coincidieron campo por campo con JSONL, y las exportaciones de
`auto-parse` por host conservaron los mismos recuentos de registros. La evidencia de origen no se
distribuye con el repositorio. Estas comprobaciones verifican la coherencia de la salida, no que
cada transacción registrada represente una acción de usuario completada.

## Transcripciones de PowerShell { #powershell-transcripts }

`parse-file powershell-transcript` lee los archivos por sí mismo. Las transcripciones de Windows PowerShell 5.1 de
plaso, en inglés y en alemán, dan los valores del encabezado, los comandos y la salida que esperan las pruebas de
plaso. Las transcripciones que escribió PowerShell 7.6.6 (interactiva con encabezados de invocación, una ejecución con
`-Command`, un encabezado mínimo con una sesión anexada, una sesión cuyo proceso se mató y transcripción por directiva)
se leen sesión por sesión.

## Historiales de shells Unix y REPL { #unix-shell-and-repl-histories }

`parse-file shell-history` lee los archivos por sí mismo, siguiendo el código de cada programa que los escribe y los
lee: bash 5.3, zsh, fish, ksh93, CPython 3.14, libedit y Node.js 22 y 24. Las muestras de bash, zsh y fish de plaso dan
las entradas y las horas que esperan las pruebas de plaso. bash, zsh, fish, ksh93, Python, libedit y Node.js escribieron
historiales para las pruebas, y cada programa volvió a leer su archivo con los mismos comandos y horas que Juntei:
`history -r` (bash, con `HISTTIMEFORMAT`), `fc -R` (zsh), `history` (fish), `hist -l` (ksh93), `read_history_file` (el
nuevo REPL de Python), `read_history()` (libedit) y `setupHistory()` (Node.js 24). Una lectura independiente en Python
de cada archivo de prueba da las mismas filas, tanto en CSV como en JSON.

## Prefetch { #prefetch }

[ys-prefetch-parser](https://github.com/Yamato-Security/ys-prefetch-parser) es una bifurcación
mantenida de [frnsc-prefetch](https://github.com/ForensicRS/frnsc-prefetch) de ForensicRS. Su salida
decodificada se comparó con [libscca](https://github.com/libyal/libscca), la implementación
independiente de Prefetch de libyal.

## Registros del Asistente para la compatibilidad de programas { #program-compatibility-assistant-logs }

`parse-file pca` lee los archivos por sí mismo. Con los archivos de Windows 11 22H2 de DFIRArtifactMuseum, las 231
filas del [PCAParser](https://github.com/AndrewRathbun/PCAParser) de Andrew Rathbun coinciden campo por campo, y los
archivos de prueba de plaso dan los valores que esperan los analizadores de PCA de plaso.

## Registros de uso del CLR de .NET { #net-clr-usage-logs }

`parse-file clr-usage-logs` lee los archivos por sí mismo. Una lectura independiente escrita en Python para la
comparación, que no comparte código con Juntei (el módulo `csv` de Python para los valores y expresiones regulares
para los tres formatos de línea del runtime), encuentra el mismo valor en cada columna de los 31 archivos del
conjunto de prueba, por igual en la salida CSV, JSON y JSONL, y notifica problemas exactamente en los archivos en los
que Juntei los notifica. Los archivos son 19 que `clr.dll` 4.8.10011.0 escribió en una VM de laboratorio con Windows
11 versión 26H2 (ARM64) para programas de prueba y Windows PowerShell, ejecutados como un usuario, SYSTEM,
LocalService y NetworkService en los runtimes x64, x86 y ARM64, y 12 archivos sintéticos: vacío, lleno de NUL,
cortado, con relleno, UTF-16 y UTF-8 con marca de orden de bytes, saltos de línea LF, bytes que no son UTF-8, una
línea de 60 000 caracteres, líneas mal formadas, arquitecturas mezcladas y la carpeta de una aplicación empaquetada.
Las ejecuciones en la VM también establecieron cuándo escribe el runtime un registro: solo en un cierre normal, como
mucho una vez cada 24 horas, reemplazando el archivo, nunca por encima de 32 KiB y, en esa compilación, solo con
`AllowPotentiallyInsecureAutoNgenBehaviors` establecido.

## Diario USN { #usn-journal }

El crate usn de [ys-ntfs-parser](https://github.com/Yamato-Security/ys-ntfs-parser) es una
bifurcación mantenida de [Sootmark usn](https://github.com/Sootmark/usn). En seis diarios reales,
las rutas de directorio principal de Juntei, que tienen en cuenta el tiempo, coincidieron con las
de un analizador independiente siempre que este resolvió una ruta. Juntei también resolvió 4321
registros que la comparación dejó sin resolver. Su recuperación (carving) no produjo registros falsos al
probarse con 880 MB de datos de `$MFT`.

## Índices de directorios ($I30) { #directory-indexes-i30 }

El módulo `i30` del crate mft de [ys-ntfs-parser](https://github.com/Yamato-Security/ys-ntfs-parser)
lee los registros INDX y su espacio residual. En dos flujos `$I30` de un volumen creado con ntfs-3g
(`test_files/i30/` de Juntei) y en tres muestras públicas de `$I30` escritas por Windows, sus
entradas en uso y en el espacio residual coincidieron con las de
[dfir_ntfs](https://github.com/msuhanov/dfir_ntfs) de Maxim Suhanov, con los mismos nombres y horas.
Cuando dfir_ntfs informa de una referencia al directorio principal que supera los 32 bits (bytes
escritos encima de esa referencia), Juntei deja vacío el directorio principal.

## Sector de arranque ($Boot) { #boot-sector-boot }

El crate boot de [ys-ntfs-parser](https://github.com/Yamato-Security/ys-ntfs-parser) es propio de
Yamato Security. En los cinco archivos `$Boot` públicos del DFIR Artifact Museum (Windows 10, 11 y
Server 2012 R2), todos los campos coincidieron con un analizador de referencia. En volúmenes
creados con `mkntfs` con sectores de 512, 1024 y 4096 bytes y clústeres de 4 KiB a 64 KiB, los
tamaños, los clústeres de `$MFT` y `$MFTMirr` y los números de serie coincidieron con `fsstat` de
The Sleuth Kit. El `$Boot` de Windows 11 del Museum tiene el número de serie de volumen que registra
el archivo LNK del mismo host, y los cinco archivos tienen el mismo código de arranque.

## Descriptores de seguridad ($Secure:$SDS) { #security-descriptors-securesds }

El crate secure de [ys-ntfs-parser](https://github.com/Yamato-Security/ys-ntfs-parser) es propio de
Yamato Security. En los cinco flujos `$SDS` del Museum (7808 descriptores, 60 781 ACE), los ID de
seguridad, los hashes, los desplazamientos, los propietarios, los grupos, los indicadores de control
y los recuentos de ACE coincidieron con un analizador de referencia, y el tipo, los indicadores, la
máscara, el SID y los tipos de objeto de cada ACE coincidieron con `dissect.ntfs`. Cada hash
registrado corresponde a su descriptor, cada copia espejo coincide con su entrada y cada descriptor
tiene SDDL, incluidas las condiciones de sus 3384 ACE de devolución de llamada (callback).

## SRUM { #srum }

[ys-srum-parser](https://github.com/Yamato-Security/ys-srum-parser) se basa en los crates
[ese](https://github.com/Sootmark/ese) y [srum](https://github.com/Sootmark/srum) de Sootmark. En
11 bases de datos reales, todas las columnas de las 45 255 entradas generadas coincidieron con una
decodificación independiente de los valores que expone `dissect.esedb`.

## Registro de acceso de usuarios { #user-access-logging }

`parse-ese ual` lee las bases de datos de UAL con el mismo lector ESE. En 16 bases de datos reales
(308 filas, 145 de ellas filas de clientes), todos los valores coincidieron con una decodificación
independiente de los valores que expone `dissect.esedb`. En cada fila de cliente, el primer día con
recuento fue el día UTC de `InsertDate`, el último, el día UTC de `LastAccess`, y los recuentos sumaban
`TotalAccesses`.

## Cuentas de Active Directory { #active-directory-accounts }

`parse-ese ntds` lee `ntds.dit` con el mismo lector ESE y la misma reproducción de registros de transacciones que
`gpo-analysis`. Todas las columnas exportadas de todas las entidades de seguridad (todas salvo `SourceFile` y
`Problems`) se compararon con una lectura independiente: dissect.database 1.1 de Fox-IT para los objetos y sus
atributos, y el lector ESE de dissect para las filas de `link_table`, que el lector ESE de impacket (0.13.1) leyó
igual, fila por fila. El script de comparación decodificó por su cuenta, a partir de las especificaciones de
Microsoft, los metadatos de las pertenencias a grupos, los metadatos de replicación de las eliminaciones, las horas
LargeInteger y los indicadores de cuenta y de grupo.

| Base de datos | Entidades de seguridad | Valores comparados | Diferentes |
|---|---:|---:|---:|
| Controlador de dominio del DFIR Artifact Museum, tal cual (`--no-log-replay`) | 97 | 4365 | 0 |
| El mismo, con los registros reproducidos (dissect lee la copia que escribió `ese-recover`) | 97 | 4365 | 0 |
| Controlador de dominio de GOAD (pruebas de dissect.database) | 183 | 8235 | 0 |
| Muestra `fve` de dissect.database | 93 | 4185 | 0 |
| Muestra `large` de dissect.database | 41 346 | 1 860 570 | 0 |

Los dos lectores ESE coincidieron en todas las filas de `link_table` (84, 137, 90 y 29 063 filas). La base de
datos de GOAD tiene una pertenencia a un grupo quitada: los metadatos de su valor fechan su eliminación en el mismo
segundo que su `link_deltime`. Ninguna de las muestras contiene delegación restringida o basada en recursos, una
cuenta de servicio administrada de grupo, una cuenta con fecha de caducidad ni una pertenencia desactivada, por lo
que las pruebas unitarias cubren estos casos con valores sintéticos. Las pruebas también comprueban que ningún
valor de un atributo secreto (hashes de contraseñas, credenciales complementarias, valores de secretos de confianza
y de LSA, la clave PEK) llega a ningún formato de salida. Una base de datos de AD LDS se notifica y no se lee, y las
copias truncadas o dañadas conservan lo que se puede leer. Los detalles y las sumas de comprobación están en
`test_files/ntds/README.md`.

## Navegadores web { #web-browsers }

[ys-browser-parser](https://github.com/Yamato-Security/ys-browser-parser) es una bifurcación mantenida de los
crates browser, sqlite y plist de Sootmark, elegida tras compararla con otra biblioteca de Rust y con Plaso,
Velociraptor (SQLiteHunter) y Hindsight sobre las mismas bases de datos. `parse-sqlite browser` se comparó con la
biblioteca `sqlite3` leyendo una copia de cada base de datos con su archivo `-wal`, en 38 bases de datos públicas:
los archivos de prueba de Plaso (Chrome 8 a 68, Firefox 2 a 118), perfiles creados con Chromium 150 y Firefox 140,
y las bases de datos de prueba de historial de formularios de ys-browser-parser. Coincidieron las 293 visitas, las
21 descargas, las 692 cookies y las 41 entradas de formularios. Solo se recuperaron entradas eliminadas donde se
habían eliminado entradas: las dos páginas y las dos visitas eliminadas del historial de Firefox 140, con sus horas,
URL y títulos, y las entradas de formularios eliminadas de las bases de datos de prueba.

## Escala de tiempo de Windows { #windows-timeline }

`parse-sqlite activities-cache` lee `ActivitiesCache.db` con el lector SQLite de
[ys-browser-parser](https://github.com/Yamato-Security/ys-browser-parser), aplicando el archivo `-wal`. Se comparó
en las tres bases de datos públicas del DFIR Artifact Museum (dos de Windows 10 y una de Windows 11, cuyas tablas
están todas en el archivo `-wal`) y en bases de datos sintéticas:

- con la biblioteca `sqlite3` de Python leyendo una copia de cada base de datos con su archivo `-wal`, y los campos
  decodificados por separado: coincidieron los 2637 valores de las 84 actividades y los 285 valores de los
  registros sintéticos;
- con el lector propio de SQLite y WAL de `dissect.database`: coincidieron los 1255 valores comparados;
- con el analizador `windows_timeline` de Plaso: sus 33 eventos de aplicaciones en uso tienen las mismas horas de
  inicio, aplicaciones y duraciones, y sus 44 eventos restantes, las mismas horas de inicio, nombres para mostrar y
  descripciones (leídos de copias sin las actividades de configuración, cuyas cargas útiles en base64 hacen fallar
  la consulta de Plaso).

También se leyó con `sqlite3` cada estado confirmado de los archivos `-wal` de las bases de datos del museo (57 y
146 commits): en ellos no se eliminó ninguna actividad, y Juntei no recupera ninguna. Las versiones anteriores de
filas que conservan los WAL son estados anteriores de actividades que siguen en la tabla. En la base de datos
sintética, la actividad eliminada y la operación subida son las dos filas que recupera Juntei.

## Capability Access Manager { #capability-access-manager }

`parse-sqlite capability-access` lee `CapabilityAccessManager.db` y `CapabilityConsentStorage.db` con el lector de
SQLite de [ys-browser-parser](https://github.com/Yamato-Security/ys-browser-parser) y aplica los archivos `-wal`.
No se encontró ninguna base de datos pública con una licencia que permita incluirla en el repositorio, así que el
significado de las filas se comprobó en una máquina virtual de laboratorio con Windows 11 (compilación 26300):
PowerShell y un programa de prueba usaron la ubicación, como usuario y como SYSTEM, mientras unos scripts anotaban
las horas. Cada uso generó una fila al terminar, con horas de inicio y de fin a menos de 0,05 segundos de las
anotadas; las cadenas `FileID` son `0000` seguido del SHA-1 de los archivos de programa (comprobado con `sha1sum`);
las 14 configuraciones coinciden con el `Value` de las claves `ConsentStore` del Registro (1 `Allow`, 2 `Deny`,
3 `Prompt`).

- La biblioteca `sqlite3` de Python, leyendo una copia de cada base de datos con su archivo `-wal`, con las tablas
  de consulta, las horas, el SHA-1 y los nombres de las configuraciones decodificados por separado: coincidieron
  los 434 valores de los 44 registros actuales de las bases de datos de prueba, y también todos los valores de
  cuatro copias de las propias bases de datos de la máquina virtual tomadas durante la prueba (hasta 89 registros
  cada una).
- Se leyó con `sqlite3` cada estado confirmado de cada archivo `-wal`: las filas eliminadas que Juntei recupera de
  los frames del `-wal` están en un estado anterior y no en el último, y la fila sin confirmar no está en ninguno.
- La prueba del plugin `cam` de dissect.target y su base de datos de prueba (usada localmente, no incluida en el
  repositorio): el mismo uso del micrófono por Edge, el mismo uso de Grabadora de sonido y la misma fila de
  identidad, y los 38 valores de sus tres filas actuales.

## Datos de diagnóstico { #diagnostic-data }

`parse-sqlite event-transcript` lee `EventTranscript.db` con el mismo lector de SQLite. Se comparó con la base de
datos pública de Plaso (Windows 10, 2526 eventos), con la base de datos de una máquina virtual de laboratorio con
Windows 11 (22 eventos, con su archivo `-wal`) y con bases de datos sintéticas:

- con la prueba de Plaso: 2526 eventos, y el nombre, el hash, la hora, las palabras clave, los binarios que lo
  registraron, el productor, el grupo de proveedores, el tamaño de la carga útil, la iKey y la versión del primer
  evento;
- con la biblioteca `sqlite3` de Python leyendo una copia de cada base de datos con su archivo `-wal`, con las
  horas, las tablas de consulta, las etiquetas y las cargas útiles decodificadas por separado: coincidieron los
  50 860 valores de los 2543 eventos actuales de las bases de datos de prueba, y los 440 valores de los 22 eventos
  de la máquina virtual;
- se leyó con `sqlite3` cada estado confirmado del archivo `-wal` de la base de datos sintética: el evento eliminado
  que Juntei recupera de un frame del `-wal` está en un estado anterior y no en el último, y el evento sin confirmar
  no está en ninguno.

En la base de datos de Plaso, el `timestamp` de cada evento es el `time` de su carga útil. En la máquina virtual de
laboratorio, las horas de los eventos iban 4 días y 10 horas por detrás del reloj del sistema, con la misma
diferencia en todos los eventos; el `AggregationStartTime` de la carga útil de un evento `AppInteractivitySummary`
mostraba el reloj del sistema.

## Notificaciones de Windows { #windows-notifications }

`parse-sqlite notifications` lee `wpndatabase.db` con el lector SQLite de
[ys-browser-parser](https://github.com/Yamato-Security/ys-browser-parser), aplicando el archivo `-wal`. Se comparó
en la base de datos pública de Windows 10 de Plaso y en bases de datos creadas para las pruebas: dos que reproducen
lo que Windows 11, compilación 26300, almacenó en una máquina virtual del laboratorio para notificaciones del
sistema inventadas, mostradas desde PowerShell con tres identificadores de aplicación (una con todos los cambios
todavía en el archivo `-wal` y otra después de condensaciones, eliminaciones y un punto de control), y bases de
datos sintéticas con todos los tipos de notificación, valores atípicos y cargas útiles dañadas.

- Un script de Python que no comparte código con Juntei leyó una copia de cada base de datos con la biblioteca
  `sqlite3` de Python, convirtió las horas por su cuenta y leyó las cargas útiles con ElementTree: coincidieron
  los 1566 valores de los 122 registros vigentes, salvo uno, correspondiente a una entidad definida en la declaración de tipo de
  documento de una carga útil sintética, que ElementTree expande y Juntei conserva tal como está escrita. En cuatro
  copias de la propia base de datos de la máquina virtual del laboratorio, con notificaciones reales de otras
  aplicaciones (no publicadas), coincidieron entre 263 y 274 registros y hasta 2724 valores en cada una.
- Se leyó con `sqlite3` cada estado confirmado de cada archivo `-wal`: cada notificación eliminada que Juntei
  recupera sin problemas es una fila de un estado anterior, con el mismo identificador, tipo, orden, etiqueta, hora
  de llegada y carga útil (2 de 2 y 33 de 34 en las dos reproducciones, 77 de 79 en una copia de la máquina
  virtual). Las demás son formas que encajan con una fila pero no contienen ninguna hora válida, y lo indican en
  `Problems`.
- Los valores de prueba de Plaso para su base de datos (el primer controlador y la primera notificación del
  sistema, con sus horas) son iguales.
- En la máquina virtual del laboratorio, la hora de llegada de cada notificación del sistema quedó entre las horas
  que registró el script antes y después de mostrarla, el vencimiento fue el que fijó el script (o, si no, tres
  días después), la hora de arranque coincidió con la que informó WMI y la hora de creación de un controlador
  coincidió con la primera notificación del sistema de la aplicación.

## Internet Explorer y Edge heredado (WebCache) { #internet-explorer-and-legacy-edge-webcache }

`parse-ese webcache` lee `WebCacheV01.dat` con
[ys-browser-parser](https://github.com/Yamato-Security/ys-browser-parser). Se comparó con el lector ESE de
`dissect.database` en las dos bases de datos WebCache públicas de Plaso: una de Internet Explorer 11 y otra sucia de
Windows 10 con el historial, las descargas y las cookies del Edge heredado. Coincidieron las 4156 filas, valor por
valor: 44 contenedores, 182 entradas del historial, 6 descargas, 170 cookies y 3754 entradas más. La comparación
decodificó por su cuenta los registros de descarga. Los registros que las bases de datos marcan como eliminados se
excluyeron de ambos lados.

## Índice de Windows Search { #windows-search-index }

`parse-ese windows-search` lee `Windows.edb` con el lector ESE de
[ys-srum-parser](https://github.com/Yamato-Security/ys-srum-parser). Se comparó con `esedbexport` de libyal y con
SIDR de Stroz Friedberg en tres índices públicos, todos dejados sucios: el índice de Windows 7 de Plaso
(`SystemIndex_0A`) y los índices de Windows 10 y Windows 11 del DFIR Artifact Museum (`SystemIndex_PropertyStore`,
revisiones 110 y 200 del formato ESE). Coincidieron todas las rutas, propietarios, tipos, nombres de equipo,
tamaños y horas: 6691 valores del almacén de propiedades de Windows 11 frente a `esedbexport`, 6332 del de
Windows 10 frente a SIDR, y las cadenas de Windows 7 en sus tres codificaciones frente a `esedbexport`. Parte del
índice de Windows 10 solo está en páginas hoja a las que sus páginas de rama no llegan; ambas herramientas las
leen, y Juntei también. Una columna del recopilador difiere por diseño: ESE marca `Priority` como NULL en cuanto
se rastrea un elemento, que ambas herramientas imprimen a partir de los bytes que quedan en el registro.

`parse-sqlite windows-search` lee el índice SQLite de Windows 11 22H2 y posteriores con el lector SQLite de
[ys-browser-parser](https://github.com/Yamato-Security/ys-browser-parser). En el par 22H2 del DFIR Artifact Museum se
comparó con el módulo `sqlite3` de Python, que necesita registrar la intercalación lingüística del recopilador para
abrir `Windows-gather.db`, y con una decodificación independiente de cada valor según el tipo de variante que nombra
su fila de metadatos. Coincidieron los 572 elementos, con los 20 646 valores de propiedades y las 572 filas del
recopilador: 13 536 valores CSV y 25 954 valores JSON. El complemento `search` de dissect.target de Fox-IT, que lee
solo `Windows.db`, coincidió en 3736 rutas, tamaños, tipos, resúmenes y horas (dentro de los 2 microsegundos que
pierde su conversión de coma flotante). Su propio lector SQLite omite los 227 valores almacenados en celdas
interiores del árbol B, que SQLite y Juntei leen. Un par sintético cuyas filas más recientes solo están en sus
registros de escritura anticipada se leyó como lo lee SQLite, sin modificar ningún archivo.

## Outlook { #outlook }

`parse-file outlook` lee archivos PST, OST, `.msg` y `.oft` con
[ys-outlook-parser](https://github.com/Yamato-Security/ys-outlook-parser), cuyo lector de PST y OST es un fork de
[outlook-pst-rs](https://github.com/microsoft/outlook-pst-rs) de Microsoft y cuyo lector de `.msg` está escrito a partir
de las especificaciones abiertas de Microsoft.

- **PST y OST**: 66 archivos PST y OST públicos (Apache Tika, artemis, los ejemplos de Aspose.Email, el DFIR Artifact
  Museum, Enron, los ejemplos de GroupDocs, java-libpst, los datos de prueba de libyal, outlook-pst-rs y pst-extractor)
  se compararon con libpff, propiedad por propiedad: cada propiedad de cada almacén, carpeta, mensaje, destinatario y
  adjunto, y los datos de cada adjunto. 324 175 valores coincidieron y ninguno difirió sin una explicación. Los demás
  son lo que solo lee ys-outlook-parser (15 846 valores de mensajes, destinatarios y adjuntos en los que falla libpff,
  y de un almacén que no puede abrir; 8223 de elementos ocultos), celdas de destinatarios que libpff da como vacías o
  cero aunque sus filas indican que no existen (49 077), identificadores de entrada y tipos de carpetas calculados como
  lo hace MAPI (2004), y objetos y mensajes incrustados que libpff da como sus datos sin procesar (480). Ninguno de
  los dos lectores puede leer en absoluto dos de los archivos.
- **`.msg` y `.oft`**: 214 archivos públicos, con 2404 mensajes, destinatarios y adjuntos y 41 002 propiedades, se
  compararon con extract-msg: 110 114 valores coincidieron, y cada uno de los 791 que difieren tiene explicación: 601
  son errores de extract-msg con las horas, 35 proceden de archivos ANSI que decodifica con la página de códigos
  equivocada, y los demás son lo que omite o añade.
- **Entradas dañadas**: más de 260 000 archivos `.msg` mutados y 160 000 PST mutados, además de archivos diseñados
  expresamente, se leyeron sin un fallo, sin un bloqueo y sin un uso de memoria ilimitado.

## Accesos directos LNK { #lnk-shortcuts }

[ys-lnk-parser](https://github.com/Yamato-Security/ys-lnk-parser) es una bifurcación mantenida del
crate [shell](https://github.com/Sootmark/shell) de Sootmark. Se comparó con 1118 accesos directos
públicos. De las 30 columnas CSV compartidas con el analizador de referencia, 16 valores
individuales difirieron: 13 rutas de destino con elementos dañados, truncados, de marcador de
posición, MTP o del Panel de control; dos listas de bloques de datos adicionales con bloques
desconocidos o truncados; y una referencia de la MFT que el analizador de referencia leyó de bytes
distintos. Juntei informa de las estructuras dañadas en lugar de normalizarlas de forma silenciosa.

## Jump Lists { #jump-lists }

[ys-jump-lists-parser](https://github.com/Yamato-Security/ys-jump-lists-parser) utiliza el trabajo
de Sootmark sobre archivos compuestos y Jump Lists, con los vínculos incrustados decodificados por
`ys-lnk-parser`. En 77 Jump Lists públicas, las 13 057 celdas de comparación compartidas, incluidas
las marcas de tiempo con precisión de 100 ns, coincidieron con el analizador de referencia. Seis
archivos que la referencia rechazó (listas personalizadas vacías, un pie ausente o un archivo que
no era una Jump List) fueron decodificados o notificados explícitamente por Juntei.

## Pestañas del Bloc de notas { #notepad-tabs }

`parse-file notepad-tabs` lee los archivos por sí mismo. Un lector independiente en Python, escrito para la
comparación a partir de las descripciones del formato de ogmini y AbdulRhman Alfaifi y que no comparte código con
Juntei, da el mismo valor en los 1449 campos de los 63 registros de los archivos de prueba del laboratorio, de ogmini
y sintéticos, y en otras cuatro instantáneas de la sesión de laboratorio. Las únicas diferencias están en los archivos
sintéticos dañados, donde Juntei conserva lo que se puede leer y el lector más estricto no: un texto cortado, la parte
legible de un fragmento de edición cortado, los registros de archivos de estado sin archivo de pestaña y de una copia
de ventana cortada, y la pestaña que coloca la única copia de ventana con una lista de pestañas completa (que no supera
su comprobación CRC32). Una hora de archivo posterior al año 9999 queda vacía en Juntei, con un problema notificado.

[notepad_parser](https://github.com/AbdulRhmanAlfaifi/notepad_parser) 0.2.0 de Alfaifi, compilado desde el código
fuente, lee 125 archivos de pestaña: los archivos del laboratorio en ocho momentos de la sesión, los archivos de
ogmini, los archivos sintéticos y las muestras propias de notepad_parser, de las que las grandes no están en las
pruebas de Juntei. Los 1541 valores comparados coinciden con los de Juntei: el tipo de pestaña, la ruta, el tamaño, la
hora del archivo (al segundo, tal como la muestra notepad_parser), el SHA-256, la codificación, los finales de línea,
el texto con los fragmentos de edición aplicados, el número de fragmentos y, en las pestañas sin archivo de estado, la
selección y la configuración.

Los archivos del laboratorio proceden del Bloc de notas 11.2609 en Windows 11, manejado con pulsaciones de teclado en
una VM. La hora almacenada de cada pestaña de archivo es igual, con precisión de 100 nanosegundos, a la hora de última
escritura del archivo, tal como estaba antes de que el Bloc de notas lo abriera o tal como la dejó el propio guardado
del Bloc de notas, y el texto reproducido de cada pestaña coincide con lo que se escribió.

## Papelera de reciclaje { #recycle-bin }

`parse-file recycle-bin` es un analizador propio de Juntei. En las muestras públicas de
[rifiuti2](https://github.com/abelcheung/rifiuti2), cada registro que lee rifiuti2 tuvo la misma hora de eliminación
(al segundo, tal como la muestra rifiuti2), el mismo tamaño y la misma ruta: 25 registros en tres carpetas de archivos
`$I` de Windows Vista y Windows 10. Juntei también lee lo que rifiuti2 rechaza: una carpeta que mezcla ambas versiones
de `$I`, un encabezado `$I` sin ruta y registros truncados, cada uno con sus daños notificados. Los archivos `$I` de los
datos de prueba de Plaso dan las horas, tamaños y rutas que esperan las pruebas de Plaso.

## Caché de mapas de bits de RDP { #rdp-bitmap-cache }

`parse-file rdp-cache` es un analizador propio de Juntei. En kofu, uno de los seis hosts de la colección del
CODE BLUE 2026 CTF, cada una de las 1911 teselas de sus tres archivos `Cache????.bin` es, píxel a píxel, la imagen que
genera [bmc-tools](https://github.com/ANSSI-FR/bmc-tools). Lo mismo ocurre con las 1980 teselas del `Cache0000.bin`
público del reto «Phantom Connection» de ApoorvCTF 2025, 105 de ellas de 64 × 48 píxeles. bmc-tools lee todas las
teselas como si tuvieran 64 píxeles de ancho, por lo que las teselas más estrechas del borde derecho de una pantalla
salen deformadas; Juntei lee cada tesela con su propio ancho.

No se encontró ninguna caché `.bmc` pública con teselas: las muestras anteriores, como las de otros clientes de
Windows 10 y posteriores, solo tienen un `bcache24.bmc` vacío. Por ello, la lectura de `.bmc` se probó con archivos
creados según el formato: teselas sin comprimir de las cuatro profundidades de color, teselas pequeñas seguidas del
final de una tesela anterior, ranuras dañadas y 3000 teselas aleatorias de 16 bits comprimidas con RLE que usan todas
las órdenes de MS-RDPBCGR 3.1.9, sin que ninguna orden pase del final de la primera fila de una tesela. Juntei y
bmc-tools decodifican las 3000 en píxeles idénticos. Cuando una orden empieza en la primera fila y continúa más allá
de ella, ambos difieren: Juntei sigue la especificación y el decodificador de FreeRDP, que mantienen las reglas de la
primera fila durante toda la orden, mientras que bmc-tools cambia de reglas a mitad de ella.

## Cachés de miniaturas { #thumbnail-caches }

`parse-file thumbcache` es el analizador propio de Juntei. Una lectura independiente escrita en Python para la
comparación, que no comparte código con Juntei, obtiene el mismo valor en todos los campos de 830 entradas y entradas
de índice (18 234 campos) de cachés de todas las versiones del formato: las cachés de Windows 10 y Windows 11 del DFIR
Artifact Museum, las cachés de prueba de Windows Vista, 7, 8.1, 10 y 11 de
[dissect.thumbcache](https://github.com/fox-it/dissect.thumbcache), las cachés de Windows 7 de los
[especímenes de Greendale](https://github.com/dfirlabs/greendale-specimens) de dfirlabs, cachés que Windows 11
versión 26H2 escribió en una VM de laboratorio antes y después de generar miniaturas de imágenes creadas para las
pruebas, y cachés sintéticas de Windows Vista a 11. Coinciden todas las sumas de comprobación de encabezado y de datos
de las cachés que escribió Windows, y no se recuperó en ellas ninguna entrada mediante carving. Las pruebas de Juntei
incluyen las cachés de Windows 11 del museo, las entradas de las tres imágenes de prueba de la VM de laboratorio y las
cachés sintéticas, con archivos dañados.

dissect.thumbcache, ejecutado como programa aparte, lee las mismas 820 entradas, con los mismos ID de caché,
identificadores, extensiones y SHA-256 de imagen; no lee las cachés de Windows 8 (versión 30 del formato). También lee
las mismas entradas de índice, salvo en los índices de Windows 8.1, donde lee cada ranura 4 bytes más adelante de su
posición: allí sus ID de caché contienen bytes de indicadores, y ninguno de los 51 ID de caché que lee de su propio
índice de prueba de Windows 8.1 es el ID de una entrada de las cachés que lo acompañan. Juntei lee las ranuras a partir del byte 120, donde
las sitúan el número de ranuras y el tamaño del archivo, y donde sus desplazamientos apuntan a entradas con los mismos
ID de caché. No había disponible ninguna caché escrita por Windows 8; las sintéticas siguen la descripción de
libwtcdb.

Los ID de caché son los que conserva Windows Search. En la VM de laboratorio, los ID de miniatura que devolvió Windows
mediante su API de miniaturas (`IThumbnailCache`) y el `System.ThumbnailCacheId` de los archivos eran los valores
`CacheID` de sus entradas, y 13 elementos del `Windows.db` de la VM se vinculan con sus cachés. Los índices de
Windows 11 y Windows 10 del museo vinculan 7 y 8 elementos (este último tanto en su copia limpia como en la sucia), y
el índice de Windows 7 de Greendale, 5, como se describe en
[Vincular una miniatura con su archivo](../artifacts/thumbcache.md#link-a-thumbnail-to-its-file).

## ShimCache { #shimcache }

[ys-shimcache-parser](https://github.com/Yamato-Security/ys-shimcache-parser) es una bifurcación
mantenida de
[shimcache-forensic](https://github.com/SecurityRonin/shimcache-forensic) de Security Ronin, con
compatibilidad con hives del Registro y registros de transacciones. En 20 hives `SYSTEM` públicos
(24 conjuntos de control y 7290 entradas) más 17 valores AppCompatCache independientes, cada
entrada coincidió en ruta, hora, indicador de ejecución, indicadores y posición con lo generado por
el analizador de referencia.

## Cuarentena de Microsoft Defender { #microsoft-defender-quarantine }

[ys-defender-history-parser](https://github.com/Yamato-Security/ys-defender-history-parser) es una
bifurcación mantenida del crate [defender](https://github.com/Sootmark/defender) de Sootmark. Una
carpeta de cuarentena escrita en el formato de Defender por las herramientas de prueba del
analizador se decodifica de forma coherente con el lector de cuarentena independiente de
`dissect.target`.

## Registros de protección de Microsoft Defender { #microsoft-defender-protection-logs }

`parse-file defender-logs` lee los registros con `read_mplog` del mismo analizador. En los tres registros de
protección públicos de DFIRArtifactMuseum, el analizador lee todas las filas que lee el
[mplog_parser](https://github.com/Intrinsec/mplog_parser) de Intrinsec, y también las entradas que este pasa por
alto. Las pruebas de Juntei cuentan las entradas de cada tipo en el propio texto de los registros y comprueban que
cada valor que lee el analizador está en una columna o en `Details`.

## Registros de herramientas de acceso remoto { #remote-access-tool-logs }

`parse-file remote-access` lee por sí mismo los registros de texto de las herramientas. AnyDesk 9.8.3 en Windows 11 y
AnyDesk 8.1.0 en Ubuntu, de los datos de laboratorio de DLEAPP, produjeron todas las filas de conexión, filas de
transferencia y eventos de traza que DLEAPP espera, en las mismas líneas y con las mismas horas; solo dos líneas de
comandos difieren, por el espacio final que Juntei elimina. Las listas de conexiones de TeamViewer 15.50.5, de los
archivos de prueba de plaso, dieron los valores de plaso, y su registro dio las 1013 entradas de plaso; convertida con el
desfase de sus líneas `Start:`, la sesión del registro coincide con el inicio y el final de la conexión entrante. Las
pruebas también cotejan la lista de conexiones de AnyDesk con sus trazas para las mismas solicitudes. No se encontraron
archivos reales de Atera ni de ScreenConnect que se puedan publicar: sus pruebas usan archivos escritos a partir de las
líneas que publicaron Synacktiv, JPCERT/CC y Trend Micro (Atera) y del formato de configuración de .NET (ScreenConnect).

## Archivos de tareas programadas { #scheduled-task-files }

`parse-file scheduled-tasks` lee el XML por sí mismo, siguiendo el esquema del Programador de tareas de Microsoft.
Una lectura independiente escrita con ElementTree de Python para la comparación encuentra los mismos valores de
registro, configuración, desencadenadores (con la referencia horaria de cada límite), entidad de seguridad y acciones
en los 204 archivos de tareas de los equipos con Windows 10 y Windows Server 2022 del DFIR Artifact Museum, 5976
campos en total, y la salida CSV contiene los mismos valores que la JSONL. Los archivos de prueba sintéticos cubren
todos los tipos de desencadenador y de acción, todas las opciones de configuración, UTF-16 en ambos órdenes de bytes,
UTF-8, relleno, elementos desconocidos y archivos dañados; ElementTree rechaza los dañados, por lo que las pruebas
comprueban lo que Juntei conserva de ellos.

Los archivos `.job` del Programador de tareas 1.0 se leen según la sección 2.4 de
[MS-TSCH](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-tsch/96446df7-7683-40e0-a713-b01933b93b18)
de Microsoft, con el analizador `winjob` de plaso como segunda referencia. Una lectura independiente, escrita para la
comparación con el módulo `struct` de Python a partir de la especificación únicamente, lee todos los campos de la
sección de longitud fija, la última hora de ejecución, las cadenas, los datos de usuario y reservados, todos los
valores de los desencadenadores (con los días, semanas y meses de cada tipo de desencadenador) y la firma de la tarea.
Toma los nombres `SCHED_*` de la lista de constantes de error y de éxito del Programador de tareas de Microsoft, que
tiene los mismos 43 nombres que la tabla de Juntei. En el archivo de prueba de Windows 7 de plaso, `wintask.job`, y en
los 17 archivos sintéticos con contenido `.job`, encuentra los mismos valores en los 3181 campos, y la salida CSV
contiene los mismos valores que la JSONL (792 celdas). `wintask.job` también da los valores que esperan las pruebas de
plaso: la última ejecución el 2013-08-24 12:42:00.112, un desencadenador diario desde el 2013-07-12 15:42 sin fecha de
fin, el programa, los parámetros y el autor `Brian`. Los archivos sintéticos cubren las versiones de producto de
Windows Vista, 7, 8, 8.1 y 10, todos los campos y tipos de desencadenador, los códigos de estado, la firma de
la tarea, versiones y valores desconocidos, desplazamientos fuera del archivo, cadenas más largas que el archivo,
números de desencadenadores que exceden el tamaño del archivo, 300 desencadenadores y archivos truncados. En 3000
copias de estos archivos con bytes aleatorios modificados, insertados o recortados, las dos lecturas coinciden en los
280 413 campos de las 2952 copias que aún contienen una tarea, y Juntei lee todas las copias sin detenerse. Juntei lee
el campo que la especificación llama tamaño de la matriz de desencadenadores como un número de desencadenadores, tal
como lo escribe Windows y lo lee plaso. No se encontraron otros archivos `.job` públicos con una licencia compatible
(el DFIR Artifact Museum solo tiene XML de tareas).

## Registros del Firewall de Windows { #windows-firewall-logs }

`parse-file firewall` lee los archivos por sí mismo, según el encabezado `#Fields` de cada archivo. Una lectura
independiente escrita en Python para la comparación, que no comparte código con Juntei, encuentra el mismo valor en
cada campo de los 530 registros de los 16 archivos de prueba (11 660 campos), por igual en la salida CSV, JSON y JSONL,
y el mismo número de problemas en cada registro. Los archivos son tres que escribió Windows 11 versión 26H2 en una VM
de laboratorio (el archivo actual, con una línea `INFO-EVENTS-LOST`, y dos archivos
`pfirewall.log.old` de rotaciones distintas, uno de ellos con relleno de NUL, con todas las direcciones sustituidas), el registro de prueba público de plaso con la estructura de
17 campos y archivos sintéticos con la estructura de Windows Vista a Windows 10, otros órdenes de campos y formatos de
hora, encabezados repetidos y ausentes y líneas dañadas. El archivo de plaso da las 15 entradas que esperan las pruebas
de plaso, y los diez valores que comprueban en una de ellas: la hora, las dos direcciones y los dos puertos, el tamaño,
los indicadores TCP y los números de secuencia, de confirmación y de ventana. Las pruebas de Juntei también comparan
cada registro de los archivos de Windows 11 con los campos de su línea.

## Registros de acceso de servidores web { #web-server-access-logs }

`parse-file web-access-logs` lee los registros por sí mismo, siguiendo los formatos documentados de mod_log_config de
Apache httpd, del módulo de registro de Nginx y de AccessLogValve de Tomcat. Los registros de prueba son el registro de
prueba de Apache de plaso, un registro de Nginx del DFIR Artifact Museum, registros que Apache httpd 2.4.71, Nginx
1.30.6 y Apache Tomcat 10.1.63 escribieron para las pruebas (diez registros en los formatos common y combined,
`vhost_common` de Apache, `vhost_combined` de Debian, `main` de Nginx y formatos con campos adicionales) con las mismas
29 solicitudes, entre ellas ataques y las secuencias de escape que escribe cada servidor, y archivos sintéticos con
variantes poco comunes, líneas dañadas, copias rotadas y comprimidas con gzip y archivos que no son registros de acceso.

Una lectura independiente escrita en Python para la comparación analiza cada línea con expresiones regulares
construidas a partir de los formatos documentados y decodifica las secuencias de escape con las reglas de cada
servidor, tomadas de su código fuente. En los 23 registros de acceso, con 391 líneas, encuentra las mismas 11 líneas
que no son líneas de registro de acceso y los mismos 18 valores en cada una de las otras 380 líneas (6840 valores), y
la salida CSV contiene los mismos valores que la JSONL (9384 celdas). El registro de prueba de Apache de plaso da las
14 entradas y los valores que esperan las pruebas de plaso; Juntei también conserva la línea 8, que plaso omite con
una advertencia, y decodifica el `\"` que plaso mantiene sin decodificar.

Para el análisis Sigma, las solicitudes de cada archivo se escribieron en un registro de IIS W3C con los mismos campos
y se analizaron con `parse-file iis --sigma`. Las 20 reglas de detección incluidas que se aplican a ambos dieron las
mismas 148 alertas en las mismas 362 solicitudes. En 3000 copias de los archivos de prueba con bytes aleatorios
modificados, insertados o recortados, Juntei leyó todos los archivos sin detenerse.

## Artefactos derivados del Registro { #registry-derived-artifacts }

[ys-registry-parser](https://github.com/Yamato-Security/ys-registry-parser) se compara con
[yarp](https://github.com/msuhanov/yarp) en cuanto a claves y valores asignados, reproducción de
transacciones en hives sucios, recuperación de celdas libres, espacio residual de celdas, datos más
allá de los bins del hive y registros eliminados o sustituidos por la reproducción. Las
comparaciones específicas de cada artefacto incluyen:

- servicios, valores y acciones en caso de error de hives `SYSTEM` de Windows 7 y de Windows 11
  sucios;
- RecentDocs decodificado con yarp y libfwsi en nueve hives `NTUSER.DAT` públicos;
- tareas programadas decodificadas de forma independiente con yarp en siete hives `SOFTWARE`
  públicos que abarcan Windows 7–11, Server 2012 R2 y Server 2022; y
- estructuras de cuentas SAM comparadas con `dissect.target` en siete hives `SAM` públicos.

Consulte [Agradecimientos](../acknowledgements.md) para ver la lista completa de herramientas de
referencia, investigaciones sobre formatos, especificaciones y fuentes de evidencias públicas.

## Repositorio WMI { #wmi-repository }

Probado con datos de Windows 7, Windows 10 22H2, Windows 11 y Windows Server 2016 y 2019.

Las 5936 instancias indexadas de tres repositorios públicos de Windows 7 coincidieron con la referencia corregida de python-cim. Se compararon espacios de nombres, clases, 24 356 valores de propiedades y las dos horas del encabezado al microsegundo. Los objetos incrustados se compararon por desplazamiento.

[Mandiant FLARE, Windows 7](https://github.com/mandiant/flare-wmi/tree/b0a5a094ff9ca7d7a1c4fc711dc00c74dec4b6b1/python-cim/tests/repos/win7) · [Sootmark WMI, python-cim](https://github.com/Sootmark/wmi/tree/68c85870619a2a081d96857ab4da584858ddf360/tests/oracle)

```bash
cargo test --locked --test wmi_repository_cli
```
