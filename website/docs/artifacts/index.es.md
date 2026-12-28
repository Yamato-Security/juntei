# Guía de artefactos { #artifact-guide }

[**295 artefactos individuales en 72 familias**](../overview/supported-evidence.md#individual-artifacts)

Windows conserva rastros que se solapan en el sistema de archivos, el Registro, las bases de datos de compatibilidad,
el historial de la interfaz de usuario, la contabilidad de recursos y los productos de seguridad. Juntei analiza estas fuentes,
pero el investigador sigue teniendo que interpretar lo que significa cada una.

## Elegir un artefacto según la pregunta { #choose-an-artifact-by-question }

| Pregunta de la investigación | Empiece aquí | Corrobore con |
|---|---|---|
| ¿Qué directiva pudo distribuir un script de inicio a este equipo? | [Estado de las directivas en el Registro](group-policy.md#registry) | [Archivos de directiva de grupo](group-policy.md#files), [Prefetch](prefetch.md) |
| ¿Qué líneas de comandos de PowerShell se guardaron? | [Historial de PowerShell](powershell-history.md) | Registros de eventos de PowerShell, telemetría de procesos, Prefetch |
| ¿Qué ejecutó una sesión de PowerShell y qué mostró? | [Transcripciones de PowerShell](powershell-transcripts.md) | [Historial de PowerShell](powershell-history.md), registros de eventos de PowerShell, telemetría de procesos |
| ¿Qué se tecleó en Git Bash, en una distribución de WSL o en los prompts de Python y Node.js? | [Historial de shells Unix y REPL](shell-history.md) | [Historial de PowerShell](powershell-history.md), eventos de creación de procesos, [Prefetch](prefetch.md), `$MFT` y Diario USN |
| ¿Se ejecutó este ejecutable? | [Prefetch](prefetch.md) | [ShimCache](shimcache.md), [SRUM](srum.md), registros de eventos |
| ¿Cuándo inició un usuario un programa por última vez en Windows 11, y se cerró de forma inesperada? | [Registros del Asistente para la compatibilidad de programas](pca.md) | [Amcache](amcache.md), [Prefetch](prefetch.md), [BAM](bam.md) |
| ¿Qué programas de .NET Framework se ejecutaron con cada cuenta y qué bibliotecas cargaron? | [Registros de uso del CLR de .NET](clr-usage-logs.md) | [Prefetch](prefetch.md), [Amcache](amcache.md), eventos de creación de procesos, `$MFT` y Diario USN |
| ¿Estuvo presente alguna vez este archivo? | [Amcache](amcache.md), [$MFT](mft.md) | [Diario USN](usn-journal.md), [$I30](i30.md), [Índice de Windows Search](windows-search.md), ShimCache |
| ¿Qué archivos, correos electrónicos y páginas había en este equipo, y qué decía un documento? | [Índice de Windows Search](windows-search.md) | [$MFT](mft.md), [Diario USN](usn-journal.md), [Outlook](outlook.md), [Navegadores web](browser.md) |
| ¿Qué aspecto tenían las imágenes, los vídeos y los documentos que examinó un usuario, aunque ya se hayan eliminado? | [Caché de miniaturas](thumbcache.md) | [Índice de Windows Search](windows-search.md), [Papelera de reciclaje](recycle-bin.md), [$MFT](mft.md), [Diario USN](usn-journal.md) |
| ¿Cuándo se creó, renombró o eliminó un archivo? | [Diario USN](usn-journal.md) | [$MFT](mft.md), [$I30](i30.md), cuarentena de Defender |
| ¿Qué envió un usuario a la Papelera de reciclaje y cuándo? | [Papelera de reciclaje](recycle-bin.md) | [Diario USN](usn-journal.md), [$MFT](mft.md), [LNK](lnk.md), [Jump Lists](jump-lists.md) |
| ¿Qué nombre o marca de tiempo existía antes de un cambio de metadatos? | [$LogFile](logfile.md) | [$MFT](mft.md), [Diario USN](usn-journal.md), [$I30](i30.md) |
| ¿Quién es el propietario de un archivo y quién puede modificarlo? | [$Secure:$SDS](secure-sds.md) con [$MFT](mft.md) | [SAM](sam.md), registros de eventos Security |
| ¿En qué volumen estaba el destino de un acceso directo o de un archivo Prefetch? | [$Boot](boot.md) | [LNK](lnk.md), [Prefetch](prefetch.md), [dispositivos USB](usb.md) |
| ¿Qué se escribió en el Bloc de notas sin guardarlo nunca, y qué archivos estaban abiertos en él? | [Pestañas del Bloc de notas](notepad-tabs.md) | [Jump Lists](jump-lists.md), [LNK](lnk.md), [RecentDocs](recentdocs.md), `$MFT` y Diario USN |
| ¿Qué abrió un usuario? | [Jump Lists](jump-lists.md), [LNK](lnk.md), [RecentDocs](recentdocs.md) | [Escala de tiempo de Windows](activities-cache.md), SRUM, Prefetch |
| ¿Qué programas y archivos abrió un usuario y cuánto tiempo se usaron los programas? | [Escala de tiempo de Windows](activities-cache.md) | [Prefetch](prefetch.md), [UserAssist](userassist.md), [Jump Lists](jump-lists.md), [LNK](lnk.md) |
| ¿Qué programas usaron la cámara, el micrófono o la ubicación, y cuándo? | [Capability Access Manager](capability-access.md) | [Prefetch](prefetch.md), [Amcache](amcache.md), [BAM](bam.md), eventos de creación de procesos |
| ¿Qué registraron los datos de diagnóstico de Windows sobre las aplicaciones, los dispositivos y las páginas que se usaron? | [Datos de diagnóstico](event-transcript.md) | [Navegadores web](browser.md), [Escala de tiempo de Windows](activities-cache.md), [SRUM](srum.md), registros de eventos |
| ¿Transfirió un programa una gran cantidad de datos? | [SRUM](srum.md) | Telemetría de cortafuegos, proxy, DNS, paquetes o EDR |
| ¿Qué sitios web visitó un usuario y qué descargó? | [Navegadores web](browser.md), [Internet Explorer y Edge heredado](webcache.md) | Registros de proxy y DNS, `$MFT` y Diario USN, Defender, SRUM |
| ¿Qué conexiones permitió o bloqueó el firewall, desde qué direcciones y hacia qué puertos? | [Registros del Firewall de Windows](firewall.md) | Eventos Security 5156 y 5157, [SRUM](srum.md), [Redes](networks.md), registros de proxy y DNS y registros de los equipos remotos |
| ¿Qué descargaron `certutil` o Windows por URL, y sigue el archivo en la caché? | [CryptnetUrlCache](cryptnet-url-cache.md) | [Prefetch](prefetch.md), eventos de creación de procesos, registros de proxy y DNS, `$MFT` y Diario USN |
| ¿Qué puso un programa en cola para descargar o subir con BITS, y qué se ejecuta cuando termina el trabajo? | [Trabajos BITS](bits.md) | Registro de eventos BITS-Client, eventos de creación de procesos, [Prefetch](prefetch.md), `$MFT` y Diario USN, registros de proxy |
| ¿Con quién intercambió correos electrónicos un usuario y qué se adjuntó? | [Outlook](outlook.md) | Registros de servidores y pasarelas de correo, `$MFT` y Diario USN, Defender, LNK y Jump Lists |
| ¿Qué aplicaciones mostraron notificaciones y qué decían los mensajes, las alertas y los recordatorios? | [Notificaciones de Windows](notifications.md) | Los datos propios de las aplicaciones, [SRUM](srum.md), [Outlook](outlook.md), [Navegadores web](browser.md) |
| ¿Qué solicitudes web llegaron a IIS y cuáles rechazó HTTP.sys? | [Registros W3C de IIS y HTTPERR](../commands/execution.md#parse-file-iis) | Registros de aplicaciones web y eventos de creación de procesos |
| ¿Qué solicitudes llegaron a un servidor Apache, Nginx o Tomcat, y alguna parecía un ataque? | [Registros de acceso web](web-access-logs.md) | Registros de aplicaciones web, archivos en la raíz web (`$MFT` y Diario USN), eventos de creación de procesos |
| ¿Qué clientes y cuentas usaron este servidor, y en qué días? | [Registro de acceso de usuarios (UAL)](ual.md) | Registros de eventos Security, registros de SMB y RDP, registros del cortafuegos |
| ¿Quién se conectó con AnyDesk, TeamViewer, Splashtop, RustDesk, Atera o ScreenConnect, desde dónde y qué transfirió o ejecutó? | [Registros de herramientas de acceso remoto](remote-access-logs.md) | Eventos de creación de servicios e inicio de sesión, [Prefetch](prefetch.md), [Amcache](amcache.md), registros del cortafuegos y del proxy |
| ¿Qué vio un usuario en los equipos a los que accedió con Escritorio remoto? | [Caché de mapas de bits de RDP](rdp-cache.md) | [Acceso remoto (lado del usuario)](remote-access.md), [Jump Lists](jump-lists.md), los eventos de inicio de sesión de los equipos remotos y [UAL](ual.md) |
| ¿Qué cuentas del dominio se crearon, se eliminaron o se añadieron a grupos privilegiados, y cuáles pueden delegar? | [Cuentas de Active Directory](ntds.md) | Registros de eventos Security de los controladores de dominio (4720, 4726, 4728, 4732, 4756), [Directivas de grupo en Active Directory](group-policy-ad.md) |
| ¿Distribuyó un GPO tareas, scripts o administradores a muchos equipos, y a cuáles? | [Directivas de grupo en Active Directory](group-policy-ad.md) | Los registros de eventos de directiva de grupo de los equipos, [Caché del Programador de tareas](taskcache.md), [Servicios](services.md), [SAM](sam.md) |
| ¿Se configuró persistencia? | [Servicios](services.md), [TaskCache](taskcache.md), [Registro](registry.md) | Registros de eventos, Prefetch, `$MFT` |
| ¿Qué tareas programadas están registradas, qué ejecutan, con qué cuenta y cuándo se inician? ¿Cuándo se ejecutó por última vez una tarea `.job`? | [Archivos de tareas programadas](scheduled-tasks.md) | [TaskCache](taskcache.md), registros de eventos del Programador de tareas y de Security, [Prefetch](prefetch.md) |
| ¿Qué evento activaría un comando o script guardado y qué se ejecutaría? | [Repositorio WMI](wmi-repository.md) | WMI-Activity, Sysmon 19–21, Security 4688 |
| ¿Qué detectó Defender y qué hizo al respecto? | [Historial de detecciones de Defender](defender-history.md) | [Cuarentena de Defender](defender-quarantine.md), registros de eventos |
| ¿Qué programas analizó Defender y qué líneas de comandos y archivos notificó? | [Registros de protección de Defender](defender-logs.md) | [Historial de detecciones de Defender](defender-history.md), [Prefetch](prefetch.md), registros de eventos |
| ¿Qué eliminó Defender? | [Cuarentena de Defender](defender-quarantine.md) | Registros de eventos, `$MFT`, Diario USN |
| ¿Se añadieron o modificaron cuentas locales? | [SAM](sam.md) | Registros de eventos Security e historial de transacciones del Registro |
| ¿Qué credenciales guardó un usuario y para qué servidores y sitios, y qué redes Wi-Fi conocía el equipo? | [Credenciales y claves de DPAPI](dpapi.md) | Eventos de inicio de sesión (4624, y 4648 con credenciales explícitas), [Acceso remoto (lado del usuario)](remote-access.md), [Redes](networks.md), [Secretos LSA](lsa-secrets.md) |
| ¿Quién obtuvo un certificado de la CA y para qué identidad? ¿Permite iniciar sesión como otra persona? | [Base de datos de la entidad de certificación de AD CS](certlog.md) | Registros Security de los controladores de dominio (evento 4768 con campos de certificado), eventos de auditoría de la CA, [UAL](ual.md) |

## Leer las advertencias antes que los campos { #read-warnings-before-fields }

Todas las páginas de artefactos siguen la misma secuencia:

1. **Qué es** y a qué preguntas puede responder.
2. **Dónde encontrarlo** y cómo le afecta la recopilación.
3. **Qué demuestra y qué no demuestra.**
4. **Cómo analizarlo** con Juntei.
5. **Cómo interpretar cada campo de salida.**
6. **Cómo correlacionarlo** con evidencias independientes.
7. **Más información** para la investigación a bajo nivel.

!!! danger "No considere los registros inusuales como prueba de actividad maliciosa"
    Juntei analiza evidencias que el analista debe interpretar. Las comprobaciones de Persistence Hunter siguen disponibles, pero una entrada de inicio configurada también puede corresponder a una administración legítima. Correlacione las observaciones con el contexto y evidencias independientes antes de considerarlas maliciosas.
