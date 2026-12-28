# Lista de comandos { #command-list }

Los analizadores individuales se agrupan según su tipo de origen. Ejecute `juntei --help`,
`juntei <SOURCE> --help` o `juntei <SOURCE> <ARTIFACT> --help` para explorarlos:

```bash
juntei parse-ntfs --help
juntei parse-registry amcache --help
juntei parse-file prefetch -d evidence/ -o prefetch.csv
```

Para una recopilación de evidencias de Windows de varios equipos, utilice
[`juntei auto-parse -d <EVIDENCE> -o <OUTPUT>`](auto-parse.md). Invoca los mismos comandos agrupados
y organiza los resultados y los registros por equipo y por categoría de investigación.

Para obtener una línea de tiempo que abarque los artefactos analizados, utilice
[`juntei super-timeline -d <PARSED> -o SuperTimeline.csv`](super-timeline.md). Expande las marcas
de tiempo y etiqueta su significado. La salida no se ordena de forma predeterminada; añada `--sort`
para obtener un orden cronológico y consolidar los duplicados. `auto-parse -j` sigue conservando los
registros nativos.

## [Imágenes de disco](mount.md) { #disk-images }

| Comando | Entrada | Guía detallada |
|---|---|---|
| `mount` | Imagen de disco VHDX / E01 / Ex01 | [Montar imágenes de disco](mount.md) |

## [Comandos ESE](user-activity.md) { #ese-commands }

| Comando | Artefacto de entrada | Guía detallada |
|---|---|---|
| `parse-ese bits` | ESE `qmgr.db` (Windows 10 y posteriores) | [Trabajos BITS](../artifacts/bits.md) |
| `parse-ese certlog` | ESE `<CA name>.edb` en `Windows\System32\CertLog` | [Base de datos de la entidad de certificación de AD CS](../artifacts/certlog.md) |
| `parse-ese ntds` | ESE `ntds.dit` (la base de datos de Active Directory de un controlador de dominio) | [Cuentas de Active Directory](../artifacts/ntds.md) |
| `parse-ese srum` | ESE `SRUDB.dat` | [SRUM](../artifacts/srum.md) |
| `parse-ese ual` | ESE `Current.mdb`, `{GUID}.mdb`, `SystemIdentity.mdb` | [Registro de acceso de usuarios (UAL)](../artifacts/ual.md) |
| `parse-ese webcache` | ESE `WebCacheV01.dat` | [Internet Explorer y Edge heredado](../artifacts/webcache.md) |
| `parse-ese windows-search` | ESE `Windows.edb` (de Windows 7 a Windows 11 21H2) | [Índice de Windows Search](../artifacts/windows-search.md) |

Los comandos `parse-ese` reproducen en memoria los registros de transacciones que están junto a una base de datos
sucia. `juntei ese-recover -f <FILE> -o <FILE>` escribe una copia recuperada de una base de datos sucia para otras
herramientas. Consulte [Reproducción de registros de ESE](ese-recover.md).

## [Comandos de archivos](execution.md) { #file-commands }

| Comando | Artefacto de entrada | Guía detallada |
|---|---|---|
| `parse-file clr-usage-logs` | `CLR_v4.0*\UsageLogs\<program>.log` | [Registros de uso del CLR de .NET](../artifacts/clr-usage-logs.md) |
| `parse-file cryptnet-url-cache` | `CryptnetUrlCache\MetaData` y `Content` | [CryptnetUrlCache](../artifacts/cryptnet-url-cache.md) |
| `parse-file defender-history` | `DetectionHistory\<nn>\<GUID>` | [Historial de detecciones de Defender](../artifacts/defender-history.md) |
| `parse-file defender-logs` | `MPLog-*.log`, `MPDetection-*.log` | [Registros de protección de Defender](../artifacts/defender-logs.md) |
| `parse-file defender-quarantine` | Árbol o entrada de la cuarentena de Defender | [Cuarentena de Defender](../artifacts/defender-quarantine.md) |
| `parse-file firewall` | `pfirewall.log`, `pfirewall.log.old` y registros en otras rutas | [Registros del Firewall de Windows](../artifacts/firewall.md) |
| `parse-file group-policy` | `Registry.pol`, `GPT.ini`, `GptTmpl.inf`, `scripts.ini`, `psscripts.ini`, XML | [Archivos de directiva de grupo](../artifacts/group-policy.md#files) |
| `parse-file iis` | IIS W3C / HTTPERR | [Registros W3C de IIS y HTTPERR](execution.md#parse-file-iis) |
| `parse-file jump-lists` | `*.automaticDestinations-ms`, `*.customDestinations-ms` | [Jump Lists](../artifacts/jump-lists.md) |
| `parse-file lnk` | `*.lnk` | [Accesos directos LNK](../artifacts/lnk.md) |
| `parse-file notepad-tabs` | Archivos `TabState` y `WindowState` del Bloc de notas | [Pestañas del Bloc de notas](../artifacts/notepad-tabs.md) |
| `parse-file outlook` | `*.pst`, `*.ost`, `*.msg`, `*.oft` | [Outlook](../artifacts/outlook.md) |
| `parse-file powershell-history` | `PSReadLine\*_history.txt` | [Historial de PowerShell](../artifacts/powershell-history.md) |
| `parse-file powershell-transcript` | `PowerShell_transcript.*.txt` | [Transcripciones de PowerShell](../artifacts/powershell-transcripts.md) |
| `parse-file pca` | `PcaAppLaunchDic.txt`, `PcaGeneralDb*.txt` | [Registros del Asistente para la compatibilidad de programas](../artifacts/pca.md) |
| `parse-file prefetch` | `*.pf` | [Prefetch](../artifacts/prefetch.md) |
| `parse-file rdp-cache` | `Cache????.bin`, `bcache*.bmc` | [Caché de mapas de bits de RDP](../artifacts/rdp-cache.md) |
| `parse-file recycle-bin` | `$Recycle.Bin\<SID>\$I*` | [Papelera de reciclaje](../artifacts/recycle-bin.md) |
| `parse-file remote-access` | `connection_trace.txt`, `file_transfer_trace.txt`, `*.trace`, `Connections_incoming.txt`, `Connections.txt`, `TeamViewer*_Logfile.log`, `SPLog.txt`, `FTCLog.txt`, registros de RustDesk, `log.txt` de Atera, `user.config` de ScreenConnect | [Registros de herramientas de acceso remoto](../artifacts/remote-access-logs.md) |
| `parse-file scheduled-tasks` | `Windows\System32\Tasks\...`, `Windows\Tasks\*.job`, XML de tarea exportado | [Archivos de tareas programadas](../artifacts/scheduled-tasks.md) |
| `parse-file shell-history` | `.bash_history`, `.sh_history`, `.zsh_history`, `.zhistory`, `fish_history`, `.python_history`, `.node_repl_history` | [Historial de shells Unix y REPL](../artifacts/shell-history.md) |
| `parse-file thumbcache` | `thumbcache_*.db`, `thumbcache_idx.db` | [Caché de miniaturas](../artifacts/thumbcache.md) |
| `parse-file web-access-logs` | `access.log`, `access_log`, `localhost_access_log.*.txt` y sus copias rotadas o comprimidas con gzip | [Registros de acceso web](../artifacts/web-access-logs.md) |
| `parse-file wmi-repository` | `OBJECTS.DATA`, `INDEX.BTR`, `MAPPING*.MAP` | [Repositorio WMI](../artifacts/wmi-repository.md) |

## [Comandos NTFS](filesystem.md) { #ntfs-commands }

| Comando | Artefacto de entrada | Guía detallada |
|---|---|---|
| `parse-ntfs boot` | `$Boot` o una imagen de volumen NTFS | [Sector de arranque ($Boot)](../artifacts/boot.md) |
| `parse-ntfs i30` | `$I30` (`$INDEX_ALLOCATION`) o una imagen de disco | [Índices de directorios ($I30)](../artifacts/i30.md) |
| `parse-ntfs logfile` | `$LogFile` de NTFS | [Registro de transacciones NTFS](../artifacts/logfile.md) |
| `parse-ntfs mft` | `$MFT` de NTFS | [Tabla maestra de archivos](../artifacts/mft.md) |
| `parse-ntfs secure-sds` | `$Secure:$SDS` (`$Secure_$SDS`) | [Descriptores de seguridad ($Secure:$SDS)](../artifacts/secure-sds.md) |
| `parse-ntfs usn-journal` | `$UsnJrnl:$J` | [Diario USN](../artifacts/usn-journal.md) |

## [Comandos del Registro](security-registry.md) { #registry-commands }

| Comando | Artefacto de entrada | Guía detallada |
|---|---|---|
| `parse-registry amcache` | `Amcache.hve` | [Amcache](../artifacts/amcache.md) |
| `parse-registry networks` | `SOFTWARE`, `SYSTEM` | [Redes](../artifacts/networks.md) |
| `parse-registry lsa-secrets` | `SECURITY` | [Secretos LSA](../artifacts/lsa-secrets.md) |
| `parse-registry bcd` | `BCD` (y `BCD-Template`) | [Configuración de arranque (BCD)](../artifacts/bcd.md) |
| `parse-registry app-compat` | `SOFTWARE`, `NTUSER.DAT` | [Compatibilidad de aplicaciones](../artifacts/appcompat.md) |
| `parse-registry auditpol` | `SECURITY` | [Directiva de auditoría](../artifacts/auditpol.md) |
| `parse-registry office` | `NTUSER.DAT` | [Microsoft Office](../artifacts/office.md) |
| `parse-registry feature-usage` | `NTUSER.DAT` | [FeatureUsage, RecentApps y elementos anclados a la barra de tareas](../artifacts/featureusage.md) |
| `parse-registry group-policy` | `SOFTWARE`, `NTUSER.DAT` | [Estado de las directivas en el Registro](../artifacts/group-policy.md#registry) |
| `parse-registry app-history` | `NTUSER.DAT` | [Historial de aplicaciones](../artifacts/app-history.md) |
| `parse-registry mru` | `NTUSER.DAT` | [Listas de elementos usados recientemente](../artifacts/mru.md) |
| `parse-registry bam` | `SYSTEM` (con `SAM` y `SOFTWARE` para los nombres de usuario) | [BAM / DAM](../artifacts/bam.md) |
| `parse-registry muicache` | `UsrClass.dat` | [MuiCache](../artifacts/muicache.md) |
| `parse-registry installed-programs` | `SOFTWARE`, `NTUSER.DAT` | [Programas instalados](../artifacts/installed-programs.md) |
| `parse-registry open-save-mru` | `NTUSER.DAT` | [Cuadros de diálogo Abrir y Guardar como](../artifacts/opensavemru.md) |
| `parse-registry persistence` | `SOFTWARE`, `SYSTEM`, `NTUSER.DAT`, `UsrClass.dat` | [Inicio automático en el Registro](../artifacts/persistence.md) |
| `parse-registry read` | Cualquier hive principal del Registro | [Hives del Registro](../artifacts/registry.md) |
| `parse-registry recent-docs` | `NTUSER.DAT` | [RecentDocs](../artifacts/recentdocs.md) |
| `parse-registry remote-access` | `NTUSER.DAT` (con `SOFTWARE` para los SID de usuario) | [Acceso remoto (lado del usuario)](../artifacts/remote-access.md) |
| `parse-registry sam` | `SAM` | [Cuentas locales SAM](../artifacts/sam.md) |
| `parse-registry security-settings` | `SOFTWARE`, `SYSTEM`, `NTUSER.DAT` | [Configuración de seguridad](../artifacts/security-settings.md) |
| `parse-registry services` | `SYSTEM` | [Servicios de Windows](../artifacts/services.md) |
| `parse-registry shimcache` | `SYSTEM` o un valor AppCompatCache exportado | [ShimCache](../artifacts/shimcache.md) |
| `parse-registry system-info` | `SYSTEM`, `SOFTWARE`, `SAM`, `SECURITY` de un mismo sistema | [Información del sistema](../artifacts/system-info.md) |
| `parse-registry taskcache` | `SOFTWARE` | [Caché del Programador de tareas](../artifacts/taskcache.md) |
| `parse-registry usb` | `SYSTEM`, con `SOFTWARE` y `NTUSER.DAT` | [Dispositivos USB](../artifacts/usb.md) |
| `parse-registry user-assist` | `NTUSER.DAT` | [UserAssist](../artifacts/userassist.md) |
| `parse-registry shell-bags` | `UsrClass.dat`, `NTUSER.DAT` | [ShellBags](../artifacts/shellbags.md) |

## [Comandos SQLite](sqlite.md) { #sqlite-commands }

| Comando | Artefacto de entrada | Guía detallada |
|---|---|---|
| `parse-sqlite activities-cache` | `ActivitiesCache.db` (con su archivo `-wal`) | [Escala de tiempo de Windows](../artifacts/activities-cache.md) |
| `parse-sqlite notifications` | `wpndatabase.db` (con su archivo `-wal`) | [Notificaciones de Windows](../artifacts/notifications.md) |
| `parse-sqlite browser` | `History`, `Cookies`, `Web Data`, `places.sqlite`, `cookies.sqlite`, `formhistory.sqlite` | [Navegadores web](../artifacts/browser.md) |
| `parse-sqlite capability-access` | `CapabilityAccessManager.db`, `CapabilityConsentStorage.db` (con sus archivos `-wal`) | [Capability Access Manager](../artifacts/capability-access.md) |
| `parse-sqlite event-transcript` | `EventTranscript.db` (con su archivo `-wal`) | [Datos de diagnóstico](../artifacts/event-transcript.md) |
| `parse-sqlite windows-search` | `Windows.db`, `Windows-gather.db` (Windows 11 22H2 y posteriores) | [Índice de Windows Search](../artifacts/windows-search.md) |

## Tipos de origen y cambios de formato { #source-types-and-format-changes }

Los grupos describen los formatos que Juntei admite actualmente. `parse-registry amcache` lee
`Amcache.hve`; no implica compatibilidad con las bases de datos de inventario de Amcache en SQLite. Los crates de los analizadores
de artefactos se mantienen separados para que la compatibilidad con otro formato de almacenamiento pueda añadirse de forma independiente.

Los antiguos nombres planos de los analizadores se han sustituido por las rutas de origen y artefacto indicadas arriba. Mantenga las
opciones existentes del analizador después del nombre del artefacto. `auto-parse` y los subcomandos del Registro existentes
conservan sus nombres.

## [Persistence Hunter](persistence-hunter.md) { #persistence-hunter }

`juntei persistence-hunter` busca en varios formatos de origen, por lo que es un comando de análisis
de nivel superior. Complementa el inventario completo de la configuración de `parse-registry persistence` con
131 comprobaciones, clasificación de permitidos y bloqueados, metadatos de las cargas útiles, cobertura y correlación de marcas de tiempo.

## [Análisis de directivas de grupo](gpo-analysis.md) { #group-policy-analysis }

`juntei gpo-analysis -f <NTDS.DIT> -o <DIR>` reconstruye la directiva de grupo sin conexión a partir de la base de datos de un controlador de dominio, junto con SYSVOL y los equipos recopilados cuando están disponibles: los GPO y sus cambios, vínculos, permisos y filtros WMI, a quién se aplica cada GPO, la configuración de su carpeta de SYSVOL y lo que cada equipo indica que aplicó.

## [DPAPI](../artifacts/dpapi.md) { #dpapi }

`juntei parse-dpapi -d <DIR>` lee en conjunto, con un solo comando, las claves maestras de DPAPI, CREDHIST, los archivos del Administrador de credenciales, las bóvedas, los perfiles Wi-Fi y las claves de los archivos `Local State` de los navegadores Chromium, porque cada elemento protegido necesita su clave maestra. Sin material de claves, informa de lo que se almacena en claro y de lo que abre el `DPAPI_SYSTEM` recopilado; `--password`, `--ntlm-hash`, `--pvk`, `--master-key` y `--dpapi-system` abren el resto. Los secretos solo se escriben con `--reveal`.

## [Carving de registros de eventos](carve-evtx.md) { #event-log-carving }

`juntei carve-evtx -f <FILE> -o <RESULTS>` recupera los bloques (chunks) de registros de eventos que quedan después de vaciar o eliminar un registro, a partir de una imagen de disco, del espacio libre, de un archivo de paginación o de una imagen de memoria, y escribe un registro `.evtx` por canal para Hayabusa. En imágenes de disco NTFS, omite los bloques de los registros de eventos activos y reconstruye los archivos EVTX eliminados a partir de la `$MFT`.

## [Análisis YARA](yara-scan.md) { #yara-scan }

`juntei yara-scan -d <EVIDENCE> -o <RESULTS>` analiza los archivos recopilados, incluidas las cargas de cuarentena recuperadas y los datos residentes de la `$MFT`, con reglas YARA. De forma predeterminada descarga el paquete YARA Forge Core; `--ruleset extended` o `--ruleset full` seleccionan un paquete más amplio, y `--rules <FILE_OR_DIRECTORY>` analiza sin conexión con reglas locales. El análisis es opcional y está separado de `auto-parse`.

## Uso de nivel superior { #top-level-usage }

```text
Usage: juntei <COMMAND>

Commands:
  auto-parse          Discover and parse Windows evidence
  carve-evtx          Carve event-log chunks from disk images and memory
  ese-recover         Write a recovered copy of a dirty ESE database (its transaction logs replayed)
  gpo-analysis        Reconstruct Group Policy from ntds.dit, SYSVOL and collected computers
  help                Print this message or the help of the given subcommand(s)
  mount               Mount a VHDX or E01 disk image read-only (FUSE)
  parse-dpapi         Parse and decrypt DPAPI master keys, credentials, vaults, Wi-Fi profiles and browser keys
  parse-ese           Parse ESE databases
  parse-file          Parse file artifacts
  parse-ntfs          Parse NTFS artifacts
  parse-registry      Parse registry hives
  parse-sqlite        Parse SQLite databases
  persistence-hunter  Hunt offline Windows persistence
  super-timeline      Build a forensic timeline (optionally sorted)
  yara-scan           Scan collected files with local or YARA Forge rules

Options:
  -h, --help     Print help
  -V, --version  Print version
```

Las páginas de cada origen reproducen el uso de los comandos y ofrecen ejemplos breves. Las guías de artefactos explican
la evidencia, los campos de salida, las limitaciones y la estrategia de investigación.
