# Agradecimientos { #acknowledgements }

Juntei existe porque las comunidades DFIR y de código abierto han publicado analizadores,
investigaciones sobre formatos, salidas de referencia, especificaciones y evidencias de prueba. Los
proyectos que se indican a continuación han servido de base para la implementación, la validación,
la denominación de campos o la salida esperada por los analistas. Figurar en esta lista no significa
que su código esté incluido en Juntei; consulte la licencia de cada proyecto.

## Bases de los analizadores mantenidas por Yamato Security { #parser-foundations-maintained-by-yamato-security }

| Área de Juntei | Analizador mantenido | Proyecto original/base |
|---|---|---|
| Amcache | [ys-amcache-parser](https://github.com/Yamato-Security/ys-amcache-parser) | [Security Ronin amcache-forensic](https://github.com/SecurityRonin/amcache-forensic) |
| `$MFT` | [ys-ntfs-parser](https://github.com/Yamato-Security/ys-ntfs-parser) (crate `mft`) | [Omer Ben-Amram mft](https://github.com/omerbenamram/mft) |
| Prefetch | [ys-prefetch-parser](https://github.com/Yamato-Security/ys-prefetch-parser) | [ForensicRS frnsc-prefetch](https://github.com/ForensicRS/frnsc-prefetch) |
| Diario USN | [ys-ntfs-parser](https://github.com/Yamato-Security/ys-ntfs-parser) (crate `usn`) | [Sootmark usn](https://github.com/Sootmark/usn) |
| `$LogFile` de NTFS | [ys-ntfs-parser](https://github.com/Yamato-Security/ys-ntfs-parser) (crate `logfile`) | [Sootmark ntfslog](https://github.com/Sootmark/ntfslog) |
| Índices de directorios (`$I30`) | [ys-ntfs-parser](https://github.com/Yamato-Security/ys-ntfs-parser) (crate `mft`, módulo `i30`) | Investigación sobre el espacio residual de índices citada más abajo |
| `$Boot`, `$Secure:$SDS` de NTFS | [ys-ntfs-parser](https://github.com/Yamato-Security/ys-ntfs-parser) (crates `boot` y `secure`) | MS-DTYP de Microsoft y la investigación sobre NTFS citada más abajo |
| SRUM, UAL / ESE | [ys-srum-parser](https://github.com/Yamato-Security/ys-srum-parser) | [Sootmark srum](https://github.com/Sootmark/srum) y [ese](https://github.com/Sootmark/ese) |
| Navegadores web / SQLite | [ys-browser-parser](https://github.com/Yamato-Security/ys-browser-parser) | [Sootmark browser](https://github.com/Sootmark/browser), [sqlite](https://github.com/Sootmark/sqlite) y [plist](https://github.com/Sootmark/plist) |
| LNK | [ys-lnk-parser](https://github.com/Yamato-Security/ys-lnk-parser) | [Sootmark shell](https://github.com/Sootmark/shell) |
| Jump Lists | [ys-jump-lists-parser](https://github.com/Yamato-Security/ys-jump-lists-parser) | Trabajo de Sootmark shell sobre archivos compuestos y Jump Lists |
| ShimCache | [ys-shimcache-parser](https://github.com/Yamato-Security/ys-shimcache-parser) | [Security Ronin shimcache-forensic](https://github.com/SecurityRonin/shimcache-forensic) |
| Defender | [ys-defender-history-parser](https://github.com/Yamato-Security/ys-defender-history-parser) | [Sootmark defender](https://github.com/Sootmark/defender) |
| Outlook | [ys-outlook-parser](https://github.com/Yamato-Security/ys-outlook-parser) | [Microsoft outlook-pst-rs](https://github.com/microsoft/outlook-pst-rs) |
| Imágenes de disco VHDX (`mount`, `auto-parse --vhdx`) | [ys-vhdx-parser](https://github.com/Yamato-Security/ys-vhdx-parser) (Security Ronin `vhdx-core`) y [ntfs-core](https://github.com/SecurityRonin/ntfs-forensic), expuestos mediante [fuser](https://github.com/cberner/fuser) | MS-VHDX de Microsoft |
| E01 / Ex01 (`mount`, `auto-parse --e01`) | [ys-e01-parser](https://github.com/Yamato-Security/ys-e01-parser) | [ewf-image](https://github.com/ebrig/ewf-image) (Apache-2.0); [libewf](https://github.com/libyal/libewf) (EWF1/EWF2) |
| Registro | [ys-registry-parser](https://github.com/Yamato-Security/ys-registry-parser) | Investigación sobre el formato y la recuperación del Registro citada más abajo |

## Herramientas de referencia y validación independiente { #reference-tools-and-independent-validation }

- [Repositorio WMI](artifacts/wmi-repository.md) — La implementación y las pruebas del decodificador sin conexión se basaron en descripciones del formato y resultados independientes. [Joachim Metz, dtformats](https://github.com/libyal/dtformats/blob/main/documentation/WMI%20repository%20file%20format.asciidoc) · [Mandiant FLARE, python-cim](https://github.com/mandiant/flare-wmi/tree/master/python-cim) · [Sootmark WMI](https://github.com/Sootmark/wmi/tree/68c85870619a2a081d96857ab4da584858ddf360/tests/oracle)
- [**PyrsistenceSniper**](https://github.com/hexastrike/PyrsistenceSniper), de Hexastrike,
  aportó el catálogo de comprobaciones de persistencia, la lista de permitidos predeterminada, la
  instantánea de LOLBAS y el comportamiento de referencia para el comando nativo en Rust
  `persistence-hunter`. Su licencia MIT y su aviso de copyright se conservan en
  `THIRD_PARTY_NOTICES/PyrsistenceSniper-LICENSE.txt`. El
  [PersistenceSniper](https://github.com/last-byte/PersistenceSniper) original inspiró el proyecto
  en Python; consulte los [agradecimientos de persistencia](persistence-hunter/acknowledgements.md)
  para conocer el linaje completo.

- [**Boreal**](https://github.com/vthib/boreal), de Vincent Thiberville, es el motor Rust compatible con YARA compilado en el comando `yara-scan` (MIT o Apache-2.0; su aviso está en `THIRD_PARTY_NOTICES/crates.txt`).
- [**YARA Forge**](https://github.com/YARAHQ/yara-forge), mantenido por Florian Roth dentro de YARAHQ, selecciona los paquetes de reglas Core, Extended y Full que `yara-scan` descarga a petición. Las reglas siguen siendo obra de sus autores bajo sus propias licencias; Juntei guarda la fuente descargada con cada conjunto de resultados.
- [**Sigma**](https://github.com/SigmaHQ/sigma), creado por Florian Roth y Thomas Patzke y mantenido por la comunidad SigmaHQ, es el formato de reglas de `parse-file iis --sigma` y `auto-parse --sigma`. Las [reglas de IIS](https://github.com/Yamato-Security/iis-sigma-rules) incluidas, compartidas con Kumade, contienen reglas de servidor web de SigmaHQ y trabajos adaptados de BLuef0x27, OffSeq, Lars Ostmann y Axon Consulting Services. Las [fuentes de las reglas de IIS](https://github.com/Yamato-Security/juntei/blob/main/THIRD_PARTY_NOTICES/iis/README.md) citan cada una. El [fork](https://github.com/Yamato-Security/sigma-rust) que mantiene Yamato Security de [**sigma-rust**](https://github.com/jopohl/sigma-rust), de Johannes Pohl, es el que evalúa estas reglas, incluidas las de correlación.
- [**evtx**](https://github.com/omerbenamram/evtx), de Omer Ben-Amram, lee los registros de eventos de los que proceden las horas de cambio de `persistence-hunter` y las entradas de los fragmentos que recupera `carve-evtx`.

- La **especificación regf** y **yarp** de Maxim Suhanov sirvieron de base para las estructuras del
  Registro, la reproducción de los registros de transacciones y la recuperación de registros
  eliminados; su **dfir_ntfs** fue la referencia para los registros INDX y la recuperación
  (carving) del espacio residual de índices.
- **INDXRipper**, de Harel Segev, es una referencia adicional para recuperar nombres de archivo del
  espacio residual de índices.
- **dfir_ntfs**, **LogFileParser** de Joakim Schicht y **ntfs-linker** de Stroz Friedberg sirvieron
  de base para la validación e interpretación de `$LogFile`; **go-ntfs** de Velocidex aportó
  evidencias de prueba públicas de NTFS.
- Los proyectos de Joachim Metz / libyal **libregf**, **libfsntfs**, **libscca**, **libfwsi**, **libesedb** y
  **libpff** ofrecen una investigación detallada de los formatos y referencias de análisis
  independientes.
- **dissect.esedb**, **dissect.ntfs** y **dissect.target** de Fox-IT aportaron interpretaciones
  independientes de SRUM, UAL, `$Secure:$SDS`, SAM y Defender que se utilizaron durante la validación.
- **SIDR** de Stroz Friedberg y `esedbexport` de libyal fueron las lecturas independientes del índice de
  Windows Search, junto con las notas **esedb-kb** de libyal sobre sus tablas y el código fuente de
  **Extensible Storage Engine** publicado por Microsoft para el formato de los registros. El módulo **sqlite3** de
  Python y el complemento `search` de **dissect.target** de Fox-IT fueron las lecturas independientes de su forma
  SQLite.
- `fsstat` de **The Sleuth Kit** fue la referencia para los sectores de arranque NTFS de volúmenes
  creados con `mkntfs`.
- Algunas de las herramientas de Eric Zimmerman establecieron los nombres de campo y las
  expectativas de los examinadores que se usaron en las comparaciones.
- **regipy**, **python-registry**, **Notatin** y **artemis** aportaron implementaciones del
  Registro, pruebas o interpretaciones de muestras.
- **LnkParse3**, **lnk_parser** y **jumplist_parser** de AbdulRhmanAlfaifi, y JLECmd aportaron
  comportamientos independientes de LNK/Jump Lists y casos de prueba públicos.
- **prefetch-forensic** de Security Ronin y el proyecto **forensicnomicon** sirvieron de base para
  las observaciones de alto valor de Juntei sobre Prefetch/Amcache/ShimCache.
- **defender-dump** y dissect.target ofrecen implementaciones independientes para comprender las
  estructuras de cuarentena de Defender y un comportamiento de extracción seguro.
- **wddh-parser** de Orange Cyberdefense describió el formato del historial de detecciones de Defender, y sus muestras
  incluyen los valores que WMI informó para ellas. El analizador `windefender_history` de Plaso y el artefacto
  `Windows.Applications.DefenderHistory` de Velociraptor sirvieron de referencias independientes.
- **mplog_parser** de Intrinsec fue la referencia para los registros de protección de Defender, junto con las
  descripciones de sus entradas de **CrowdStrike** y **artefacts.help**; el DFIR Artifact Museum aportó registros
  públicos.
- **Plaso**, **Chainsaw** y **Velociraptor** aportaron comparaciones de analizadores, evidencias de
  prueba o comportamientos de referencia orientados a la recopilación en varios artefactos.
- **Hindsight** de Obsidian Forensics y las definiciones de **SQLiteHunter** de Velocidex sirvieron de referencia
  para el historial, las descargas, las cookies y el historial de formularios de los navegadores.
- El analizador `windows_timeline` de **Plaso**, la definición de **SQLiteHunter** de Velocidex para
  ActivitiesCache y el plugin activitiescache de **dissect.target** sirvieron de referencia para la base de datos
  de la Escala de tiempo de Windows, con Plaso y dissect.database como lecturas independientes; el DFIR Artifact
  Museum aportó sus bases de datos de prueba públicas.
- El plugin `cam` de **dissect.target** y su base de datos de prueba sirvieron de referencia para las bases de datos
  del Capability Access Manager.
- El analizador EventTranscript de **Plaso** y su base de datos de prueba sirvieron de referencia para los datos de
  diagnóstico (`EventTranscript.db`); la base de datos de prueba de Plaso está en las pruebas de Juntei.
- El analizador `windows_push_notification` de **Plaso** y la definición del servicio de notificaciones de
  **SQLiteHunter** de Velocidex, junto con el artefacto `Windows.Forensics.NotificationsDatabase` de Zane Gittins
  para **Velociraptor**, sirvieron de referencia para la base de datos de notificaciones de Windows, con la
  documentación de Microsoft sobre los esquemas de notificaciones del sistema, iconos y distintivos; la base de datos
  de prueba de Plaso está en las pruebas de Juntei.
- **dissect.database** de Fox-IT fue la lectura independiente de las cuentas de Active Directory de `ntds.dit`,
  con el lector ESE de **impacket** de Fortra como segunda lectura de `link_table`. Las pruebas de dissect.database
  aportaron las bases de datos del controlador de dominio del laboratorio GOAD y de AD LDS.
- **impacket** de Fortra (su módulo `dpapi` y `secretsdump`) fue la lectura independiente de las claves maestras de
  DPAPI, CREDHIST, las credenciales, las bóvedas, las claves Wi-Fi y `DPAPI_SYSTEM`, con la documentación de
  Microsoft sobre DPAPI y las estructuras del Administrador de credenciales como referencia de los formatos. La
  investigación publicada sobre el cifrado vinculado a la aplicación de Chromium fue la referencia para sus
  indicadores de clave.
- La herramienta `certlog` de **dissect.database** de Fox-IT y la base de datos pública de una CA de William Billaud
  incluida en sus pruebas, [MS-CSRA](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-csra/) de
  Microsoft y los lectores de la base de datos de la CA de **Velociraptor** y **artemis** sirvieron de referencia para
  las bases de datos de entidades de certificación de AD CS; dissect.database con el paquete **cryptography** de Python
  fue la lectura independiente. La investigación *Certified Pre-Owned* de SpecterOps describió el abuso de plantillas
  de certificado que buscan las notas de identidad.
- La investigación de **bohops** sobre la manipulación de los registros de uso del CLR de .NET sirvió de referencia
  sobre cuándo escribe el runtime los registros de uso y sobre la opción `NGenAssemblyUsageLog`.
- El **CryptnetURLCacheParser** de AbdulRhman Alfaifi y la documentación de Microsoft sobre las estructuras de la
  caché de URL de `wincrypt.h` sirvieron de referencia para CryptnetUrlCache.
- El artículo de Andrew Rathbun en AboutDFIR y su **PCAParser**, la investigación de **Sygnia** y los analizadores
  de PCA de **Plaso** sirvieron de referencia para los registros del Asistente para la compatibilidad de programas; el
  DFIR Artifact Museum aportó archivos públicos.
- El analizador de transcripciones de PowerShell de **Plaso** y sus transcripciones de prueba en inglés y en alemán
  sirvieron de referencia para las transcripciones de PowerShell, junto con el código fuente de PowerShell que las
  escribe.
- Los analizadores de historial de bash, zsh y fish de **Plaso** y sus archivos de prueba sirvieron de referencia para
  los historiales de shell, junto con el código fuente de bash, zsh, fish, ksh93, CPython, libedit y Node.js, que los
  escriben y los leen.
- El analizador del Firewall de Windows de **Plaso** y su registro de prueba sirvieron de referencia para los registros
  del Firewall de Windows, junto con la documentación de Microsoft sobre los campos del registro; el registro de prueba
  de Plaso está en las pruebas de Juntei.
- La **Notepad-State-Library** (MIT) de ogmini y sus entradas de blog fueron la referencia para los archivos de
  pestañas y ventanas del Bloc de notas de Windows 11, junto con el artículo *Exploring Windows Artifacts: Notepad
  Files* de AbdulRhman Alfaifi, su **notepad_parser** (MIT o Apache-2.0) y el artefacto
  `Windows.Forensics.NotepadParser` de **Velociraptor**. Hay archivos de prueba públicos de Notepad-State-Library y
  de notepad_parser en las pruebas de Juntei, y notepad_parser sirvió de lectura independiente.
- El esquema del Programador de tareas de Microsoft sirvió de referencia para los archivos de tareas programadas; el
  DFIR Artifact Museum aportó archivos de tareas públicos de Windows 10 y Windows Server 2022. El formato de archivo
  .JOB de
  [MS-TSCH](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-tsch/96446df7-7683-40e0-a713-b01933b93b18)
  de Microsoft sirvió de referencia para los archivos `.job` del Programador de tareas 1.0, con el analizador `winjob`
  de **Plaso** como segunda referencia; el archivo de prueba `wintask.job` de Plaso está en las pruebas de Juntei.
- La documentación y el código fuente de **Apache httpd**, **Nginx** y **Apache Tomcat** sirvieron de referencia para
  los registros de acceso de servidores web, con el analizador de registros de acceso de Apache de **Plaso** como
  lectura independiente; el archivo de prueba `apache_access.log` de Plaso y un registro de Nginx del DFIR Artifact
  Museum están en las pruebas de Juntei.
- **rifiuti2** de Abel Cheung sirvió de referencia para los archivos `$I` de la Papelera de reciclaje, junto
  con la documentación **dtformats** de libyal sobre ese formato.
- **DLEAPP** de Alexis Brignoni aportó registros de laboratorio de AnyDesk con sus resultados esperados, además de
  codificaciones y relojes medidos. Los analizadores de TeamViewer y los archivos de prueba de **Plaso**, el artículo
  *Legitimate RATs* de Synacktiv, con los extractos de sus registros de laboratorio en el DFIR Artifact Museum, y los
  complementos de acceso remoto de **dissect.target** de Fox-IT sirvieron de referencia para los registros de
  AnyDesk, TeamViewer, Splashtop y RustDesk. El análisis de JPCERT/CC y Trend Micro presentado en la JSAC 2023 sobre
  herramientas legítimas utilizadas de forma indebida en ataques de ransomware mostró el registro de comandos de Atera
  en un equipo japonés.
- **BitsParser** de Mandiant (Apache-2.0) y **bits_parser** de la ANSSI (MIT) sirvieron de referencia para los registros
  de trabajos y de archivos de las colas de BITS. BitsParser fue además una lectura independiente de `qmgr.db`, y
  **dissect.esedb** de Fox-IT leyó las filas para una segunda decodificación escrita para la comparación.
- **bmc-tools** de la ANSSI y su boletín del CERT-FR sobre el formato, **RdpCacheStitcher** del BSI, el artefacto
  RDPCache de **Velociraptor** y el plugin de caché de RDP de **dissect.target** sirvieron de referencia para las
  cachés de mapas de bits de RDP, junto con la caché persistente de mapas de bits y el decodificador de RLE
  entrelazado de **FreeRDP**.
- La documentación de **libwtcdb** de Joachim Metz sobre el formato de la caché de miniaturas del Explorador de
  Windows, **Thumbcache Viewer** de Eric Kutcher y **dissect.thumbcache** de Fox-IT sirvieron de referencia para las
  cachés de miniaturas, y dissect.thumbcache fue además una lectura independiente. La investigación de Yogesh Khatri,
  publicada en su artefacto ThumbCache de **Velociraptor**, describió los identificadores de los archivos situados
  fuera de los discos del propio equipo. El DFIR Artifact Museum aportó cachés públicas de Windows 10 y 11, y los
  especímenes de Greendale de dfirlabs aportaron cachés de Windows 7 con su índice de Windows Search.

## Especificaciones e investigación { #specifications-and-research }

Agradecemos a Microsoft la publicación de las Open Specifications para Shell Links, Compound Binary
Files, los protocolos NTFS/SAM, las estructuras de Registro, servicios y tareas, el Remote Desktop Protocol y la documentación
de las API. También agradecemos a los autores de las investigaciones forenses sobre AppCompatCache,
Amcache, SRUM, Prefetch, el Registro y NTFS, que han hecho que estos artefactos resulten
comprensibles para los profesionales.

El análisis de directivas de grupo sigue las especificaciones
[MS-ADTS](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-adts/),
[MS-DRSR](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-drsr/),
[MS-GPOL](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-gpol/),
[MS-GPPREF](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-gppref/) y
[MS-GPREG](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-gpreg/) de Microsoft.

## Evidencias de prueba { #test-evidence }

Las evidencias públicas del
[DFIR Artifact Museum](https://github.com/AndrewRathbun/DFIRArtifactMuseum) de Andrew Rathbun, NIST
CFReDS, Plaso, rifiuti2, Regipy, Artemis, wddh-parser de Orange Cyberdefense, los repositorios de pruebas de analizadores y otras colecciones con
licencias adecuadas permiten realizar pruebas de regresión con datos reales de Windows. Juntei
conserva notas de atribución y licencia junto a los archivos de prueba incluidos. La base de datos del
controlador de dominio procede de
[The Case of the Stolen Szechuan Sauce](https://dfirmadness.com/the-stolen-szechuan-sauce/) de James
Smith, que el DFIR Artifact Museum redistribuye con su permiso.

## Colaboradores { #contributors }

Gracias a todos los colaboradores, revisores, personas que han informado de incidencias y usuarios
de Juntei y de los analizadores de Yamato Security que han aportado casos límite. GitHub muestra los
colaboradores actuales en la
[página de colaboradores de Juntei](https://github.com/Yamato-Security/juntei/graphs/contributors).

## Licencia { #license }

Juntei se publica bajo la
[Reciprocal Public License 1.5](https://github.com/Yamato-Security/juntei/blob/main/LICENSE)
(RPL-1.5) y su copyright pertenece a Shirofune Security Co., Ltd. Su código fuente se publicó bajo
la AGPLv3 antes de la versión 1.0.0. Las licencias de los crates y demás código y datos de terceros
con los que se compila se encuentran en
[`THIRD_PARTY_NOTICES`](https://github.com/Yamato-Security/juntei/tree/main/THIRD_PARTY_NOTICES).
