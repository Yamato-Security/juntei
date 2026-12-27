# Recopilación de evidencias { #collecting-evidence }

Juntei analiza archivos ya recopilados de Windows. Use una herramienta de adquisición fiable y preserve los metadatos originales cuando sea posible.

[auto-parse --vhdx](../commands/auto-parse.md#vhdx-disk-images): Linux / macOS / Windows.

[auto-parse --e01](../commands/auto-parse.md#e01-and-ex01-disk-images): Linux / macOS / Windows.

## Ubicaciones habituales { #common-locations }

| Artefacto | Ubicación típica |
|---|---|
| Amcache | `C:\Windows\AppCompat\Programs\Amcache.hve` |
| `$MFT` | Archivo de metadatos del volumen NTFS `C:\$MFT` |
| `$LogFile` | Archivo de metadatos del volumen NTFS `C:\$LogFile` |
| Prefetch | `C:\Windows\Prefetch\*.pf` |
| Diario USN | Flujo de metadatos NTFS `C:\$Extend\$UsnJrnl:$J` |
| SRUM | `C:\Windows\System32\sru\SRUDB.dat` |
| Registro de acceso de usuarios (Windows Server) | `C:\Windows\System32\LogFiles\Sum\` |
| Internet Explorer y Edge heredado (WebCache) | `%LOCALAPPDATA%\Microsoft\Windows\WebCache\` |
| Índice de Windows Search | `C:\ProgramData\Microsoft\Search\Data\Applications\Windows\Windows.edb` (de Windows 7 a 11 21H2; `Windows.db` y `Windows-gather.db` a partir de 22H2) |
| Escala de tiempo de Windows | `%LOCALAPPDATA%\ConnectedDevicesPlatform\<account folder>\ActivitiesCache.db` con sus archivos `-wal` y `-shm` |
| Notificaciones de Windows | `%LOCALAPPDATA%\Microsoft\Windows\Notifications\wpndatabase.db` con sus archivos `-wal` y `-shm` |
| Outlook | `%LOCALAPPDATA%\Microsoft\Outlook\*.ost`, `%USERPROFILE%\Documents\Outlook Files\*.pst` (`%LOCALAPPDATA%\Microsoft\Outlook\*.pst` antes de Outlook 2010), `%APPDATA%\Microsoft\Templates\*.oft`, y los archivos `.msg` dondequiera que se hayan guardado |
| Navegadores web | `%LOCALAPPDATA%\Google\Chrome\User Data\`, `%LOCALAPPDATA%\Microsoft\Edge\User Data\`, `%APPDATA%\Mozilla\Firefox\Profiles\` y las carpetas de perfil de los demás navegadores |
| LNK / Recent | `%APPDATA%\Microsoft\Windows\Recent\*.lnk` y otras ubicaciones de usuario/sistema |
| Jump Lists | `%APPDATA%\Microsoft\Windows\Recent\AutomaticDestinations` y `CustomDestinations` |
| Caché de mapas de bits de RDP | `%LOCALAPPDATA%\Microsoft\Terminal Server Client\Cache\` |
| Papelera de reciclaje | `$Recycle.Bin\<SID>\$I*` y `$R*` en cada volumen |
| ShimCache | Hive `SYSTEM`: `...\Session Manager\AppCompatCache\AppCompatCache` |
| Cuarentena de Defender | `C:\ProgramData\Microsoft\Windows Defender\Quarantine` |
| Base de datos de Active Directory (controladores de dominio) | `C:\Windows\NTDS\ntds.dit` con `edb*.log` y `edb.chk` |
| SYSVOL (controladores de dominio) | `C:\Windows\SYSVOL\domain\Policies\` (`SYSVOL_DFSR` en dominios migrados) |
| Caché de directiva de grupo y directiva local | `C:\Windows\System32\GroupPolicy\` |
| Registro del equipo | `C:\Windows\System32\config\SYSTEM`, `SOFTWARE`, `SAM`, `SECURITY` |
| Registro del usuario | `%USERPROFILE%\NTUSER.DAT`, `%LOCALAPPDATA%\Microsoft\Windows\UsrClass.dat` |

## Archivos que deben recopilarse juntos { #files-that-must-travel-together }

De forma predeterminada, Juntei intenta reproducir en memoria los registros de transacciones de las bases de datos ESE que se indican a continuación. Recopile con cada base de datos la secuencia completa de registros correspondiente y el punto de control. Si la reproducción no es posible, Juntei indica el motivo y lee la base de datos original. Compruebe el estado de la reproducción antes de dar por hecho que se incluyen los cambios más recientes.

- Recopile los hives del Registro junto con los archivos `.LOG`, `.LOG1` y `.LOG2` adyacentes.
  Juntei puede reproducir los registros de transacciones para los comandos del Registro y para
  ShimCache cuando el hive está sucio (dirty).
- Recopile el `SRUDB.dat` de SRUM junto con los registros de transacciones `SRU*.log` y el `SRU.chk` que están a su
  lado. Cuando la base de datos está sucia, Juntei reproduce los registros en memoria; sin ellos, los registros que
  solo existen en esos archivos de registro no están disponibles.
- Recopile `$MFT` junto con `$Extend/$J` siempre que sea posible. El registro USN almacena
  referencias al archivo principal, no una ruta completa; la MFT mejora la resolución de rutas.
- Recopile `$LogFile` con la `$MFT` del mismo volumen, lo más próximas en el tiempo que sea
  posible. `$LogFile` se sobrescribe rápidamente; una recopilación posterior puede perder por
  completo los registros redo/undo anteriores.
- Recopile SRUM con el hive `SOFTWARE` correspondiente para resolver los nombres de cuenta y de
  perfil Wi-Fi.
- Recopile todo el directorio `Sum` del registro de acceso de usuarios: `SystemIdentity.mdb` proporciona
  los nombres de los roles y enumera las bases de datos anuales `{GUID}.mdb`. Al igual que con SRUM,
  Juntei reproduce los registros de transacciones `Svc*.log` y el `Svc.chk` que están junto a una base de datos sucia.
- Recopile las bases de datos de los navegadores con los archivos `-wal` que están junto a ellas
  (`places.sqlite-wal`, `cookies.sqlite-wal`): los cambios más recientes, y las versiones anteriores de las páginas
  de las que se recuperan las entradas eliminadas, solo están ahí hasta que el navegador ejecuta un punto de
  control.
- Recopile `ActivitiesCache.db` junto con el archivo `ActivitiesCache.db-wal` que hay a su lado. El servicio
  mantiene las actividades más recientes en el archivo `-wal`, y en Windows 11 todas las tablas pueden estar ahí
  mientras el archivo de la base de datos es una página vacía.
- Recopile `wpndatabase.db` junto con el archivo `wpndatabase.db-wal` que hay a su lado: las notificaciones más
  recientes, y las versiones anteriores de las páginas de las que se recuperan las eliminadas, permanecen en el
  archivo `-wal` hasta que SQLite copia el registro a la base de datos, de forma predeterminada cuando alcanza unas
  1000 páginas.
- Recopile toda la carpeta `WebCache`: Windows mantiene abierto `WebCacheV01.dat` mientras el usuario tiene la
  sesión iniciada, y sus cambios más recientes solo están en los registros de transacciones `V01*.log`, que Juntei
  reproduce en memoria.
- Recopile toda la carpeta `Applications\Windows` de Windows Search desde una imagen, una instantánea de volumen
  o tras detener el servicio `WSearch`: `Windows.edb` está abierto mientras el servicio se ejecuta, y sus cambios
  más recientes solo están en los registros de transacciones `MSS*.log`, que Juntei reproduce en memoria. En Windows 11 22H2
  y posteriores, los cambios más recientes de `Windows.db` y `Windows-gather.db` están en sus archivos `-wal`, que
  Juntei lee: recopílelos también.
- Recopile los archivos OST y PST de Outlook con Outlook cerrado, o desde una imagen de disco o una instantánea de
  volumen: Outlook los mantiene abiertos mientras se ejecuta. Busque también archivos PST fuera de las carpetas
  predeterminadas: los usuarios mueven los PST archivados a otras carpetas, unidades y recursos compartidos de red.
- Recopile todo el árbol `Quarantine` de Defender para poder relacionar Entries, ResourceData y
  Resources.
- Recopile toda la carpeta NTDS de un controlador de dominio (`ntds.dit`, todos los `edb*.log` y `edb.chk`) en un
  mismo momento, junto con SYSVOL del mismo controlador de dominio. Los cambios más recientes de la base de datos
  pueden estar solo en los registros, que Juntei reproduce en memoria: consulte
  [Una base de datos sucia](../commands/gpo-analysis.md#a-dirty-database).

## Precauciones en sistemas en vivo { #live-system-cautions }

Los archivos abiertos pueden cambiar durante una copia. Los hives del Registro y las bases de datos
ESE pueden estar internamente sucios. Es posible que ShimCache no vuelque sus entradas más
recientes en memoria hasta el apagado. Es preferible una herramienta de recopilación forense que
utilice instantáneas de volumen o acceso sin procesar (raw) a una copia de archivos convencional.

## Seguridad { #safety }

Las evidencias pueden contener malware, muestras de exploits, archivos LNK maliciosos y texto con
fórmulas de hoja de cálculo. Realice el análisis en un sistema aislado, no ejecute los flujos
recuperados y utilice `--extract` solo cuando tenga intención de manipular contenido peligroso.
Conserve por separado la fuente original sin modificar.
