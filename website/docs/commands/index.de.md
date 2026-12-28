# Befehlsliste { #command-list }

Die einzelnen Parser sind nach ihrem Quelltyp gruppiert. Führen Sie `juntei --help`,
`juntei <SOURCE> --help` oder `juntei <SOURCE> <ARTIFACT> --help` aus, um sie zu erkunden:

```bash
juntei parse-ntfs --help
juntei parse-registry amcache --help
juntei parse-file prefetch -d evidence/ -o prefetch.csv
```

Für eine Windows-Beweissammlung von mehreren Computern verwenden Sie
[`juntei auto-parse -d <EVIDENCE> -o <OUTPUT>`](auto-parse.md). Der Befehl ruft dieselben gruppierten Befehle auf
und organisiert Ergebnisse und Protokolle nach Computer und Untersuchungskategorie.

[`juntei super-timeline -d <PARSED> -o SuperTimeline.csv`](super-timeline.md) erzeugt eine Timeline aus geparsten Artefakten und kennzeichnet die Bedeutung der Zeiten. Die Ausgabe ist standardmäßig unsortiert; `--sort` sortiert chronologisch und führt Duplikate zusammen. `auto-parse -j` behält weiterhin die nativen Datensätze bei.

## [Disk-Images](mount.md) { #disk-images }

| Befehl | Eingabe | Ausführlicher Leitfaden |
|---|---|---|
| `mount` | VHDX / E01 / Ex01-Disk-Image | [Disk-Images einbinden](mount.md) |

## [ESE-Befehle](user-activity.md) { #ese-commands }

| Befehl | Eingabeartefakt | Ausführlicher Leitfaden |
|---|---|---|
| `parse-ese bits` | ESE `qmgr.db` (Windows 10 und neuer) | [BITS-Jobs](../artifacts/bits.md) |
| `parse-ese certlog` | ESE `<CA name>.edb` in `Windows\System32\CertLog` | [Datenbank der AD CS-Zertifizierungsstelle](../artifacts/certlog.md) |
| `parse-ese ntds` | ESE `ntds.dit` (die Active-Directory-Datenbank eines Domänencontrollers) | [Active-Directory-Konten](../artifacts/ntds.md) |
| `parse-ese srum` | ESE `SRUDB.dat` | [SRUM](../artifacts/srum.md) |
| `parse-ese ual` | ESE `Current.mdb`, `{GUID}.mdb`, `SystemIdentity.mdb` | [Benutzerzugriffsprotokollierung (UAL)](../artifacts/ual.md) |
| `parse-ese webcache` | ESE `WebCacheV01.dat` | [Internet Explorer und Edge Legacy](../artifacts/webcache.md) |
| `parse-ese windows-search` | ESE `Windows.edb` (Windows 7 bis Windows 11 21H2) | [Windows-Search-Index](../artifacts/windows-search.md) |

Die `parse-ese`-Befehle spielen die Transaktionsprotokolle neben einer „dirty“ Datenbank im Arbeitsspeicher ein.
`juntei ese-recover -f <FILE> -o <FILE>` schreibt eine wiederhergestellte Kopie einer „dirty“ Datenbank für andere
Werkzeuge. Siehe [ESE-Log-Wiedergabe](ese-recover.md).

## [Dateibefehle](execution.md) { #file-commands }

| Befehl | Eingabeartefakt | Ausführlicher Leitfaden |
|---|---|---|
| `parse-file clr-usage-logs` | `CLR_v4.0*\UsageLogs\<program>.log` | [.NET-CLR-Nutzungsprotokolle](../artifacts/clr-usage-logs.md) |
| `parse-file cryptnet-url-cache` | `CryptnetUrlCache\MetaData` und `Content` | [CryptnetUrlCache](../artifacts/cryptnet-url-cache.md) |
| `parse-file defender-history` | `DetectionHistory\<nn>\<GUID>` | [Defender-Erkennungsverlauf](../artifacts/defender-history.md) |
| `parse-file defender-logs` | `MPLog-*.log`, `MPDetection-*.log` | [Defender-Schutzprotokolle](../artifacts/defender-logs.md) |
| `parse-file defender-quarantine` | Defender-Quarantäneverzeichnis oder -eintrag | [Defender-Quarantäne](../artifacts/defender-quarantine.md) |
| `parse-file firewall` | `pfirewall.log`, `pfirewall.log.old` und Protokolle unter anderen Pfaden | [Windows-Firewall-Protokolle](../artifacts/firewall.md) |
| `parse-file group-policy` | `Registry.pol`, `GPT.ini`, `GptTmpl.inf`, `scripts.ini`, `psscripts.ini`, XML | [Gruppenrichtliniendateien](../artifacts/group-policy.md#files) |
| `parse-file iis` | IIS W3C / HTTPERR | [IIS-W3C- und HTTPERR-Protokolle](execution.md#parse-file-iis) |
| `parse-file jump-lists` | `*.automaticDestinations-ms`, `*.customDestinations-ms` | [Jump Lists](../artifacts/jump-lists.md) |
| `parse-file lnk` | `*.lnk` | [LNK-Verknüpfungen](../artifacts/lnk.md) |
| `parse-file notepad-tabs` | `TabState`- und `WindowState`-Dateien des Editors | [Editor-Tabs (Notepad)](../artifacts/notepad-tabs.md) |
| `parse-file outlook` | `*.pst`, `*.ost`, `*.msg`, `*.oft` | [Outlook](../artifacts/outlook.md) |
| `parse-file powershell-history` | `PSReadLine\*_history.txt` | [PowerShell-Verlauf](../artifacts/powershell-history.md) |
| `parse-file powershell-transcript` | `PowerShell_transcript.*.txt` | [PowerShell-Transkripte](../artifacts/powershell-transcripts.md) |
| `parse-file pca` | `PcaAppLaunchDic.txt`, `PcaGeneralDb*.txt` | [Protokolle des Programmkompatibilitäts-Assistenten](../artifacts/pca.md) |
| `parse-file prefetch` | `*.pf` | [Prefetch](../artifacts/prefetch.md) |
| `parse-file rdp-cache` | `Cache????.bin`, `bcache*.bmc` | [RDP-Bitmap-Cache](../artifacts/rdp-cache.md) |
| `parse-file recycle-bin` | `$Recycle.Bin\<SID>\$I*` | [Papierkorb](../artifacts/recycle-bin.md) |
| `parse-file remote-access` | `connection_trace.txt`, `file_transfer_trace.txt`, `*.trace`, `Connections_incoming.txt`, `Connections.txt`, `TeamViewer*_Logfile.log`, `SPLog.txt`, `FTCLog.txt`, RustDesk-Protokolle, `log.txt` von Atera, `user.config` von ScreenConnect | [Protokolle von Fernzugriffstools](../artifacts/remote-access-logs.md) |
| `parse-file scheduled-tasks` | `Windows\System32\Tasks\...`, `Windows\Tasks\*.job`, exportiertes Aufgaben-XML | [Dateien geplanter Aufgaben](../artifacts/scheduled-tasks.md) |
| `parse-file shell-history` | `.bash_history`, `.sh_history`, `.zsh_history`, `.zhistory`, `fish_history`, `.python_history`, `.node_repl_history` | [Unix-Shell- und REPL-Verlauf](../artifacts/shell-history.md) |
| `parse-file thumbcache` | `thumbcache_*.db`, `thumbcache_idx.db` | [Miniaturansichten-Cache](../artifacts/thumbcache.md) |
| `parse-file web-access-logs` | `access.log`, `access_log`, `localhost_access_log.*.txt` sowie rotierte oder Gzip-Kopien | [Webzugriffsprotokolle](../artifacts/web-access-logs.md) |
| `parse-file wmi-repository` | `OBJECTS.DATA`, `INDEX.BTR`, `MAPPING*.MAP` | [WMI-Repository](../artifacts/wmi-repository.md) |

## [NTFS-Befehle](filesystem.md) { #ntfs-commands }

| Befehl | Eingabeartefakt | Ausführlicher Leitfaden |
|---|---|---|
| `parse-ntfs boot` | `$Boot` oder ein NTFS-Volume-Image | [Bootsektor ($Boot)](../artifacts/boot.md) |
| `parse-ntfs i30` | `$I30` (`$INDEX_ALLOCATION`) oder ein Datenträger-Image | [Verzeichnisindizes ($I30)](../artifacts/i30.md) |
| `parse-ntfs logfile` | NTFS `$LogFile` | [NTFS-Transaktionsprotokoll](../artifacts/logfile.md) |
| `parse-ntfs mft` | NTFS `$MFT` | [Master File Table](../artifacts/mft.md) |
| `parse-ntfs secure-sds` | `$Secure:$SDS` (`$Secure_$SDS`) | [Sicherheitsbeschreibungen ($Secure:$SDS)](../artifacts/secure-sds.md) |
| `parse-ntfs usn-journal` | `$UsnJrnl:$J` | [USN-Journal](../artifacts/usn-journal.md) |

## [Registry-Befehle](security-registry.md) { #registry-commands }

| Befehl | Eingabeartefakt | Ausführlicher Leitfaden |
|---|---|---|
| `parse-registry amcache` | `Amcache.hve` | [Amcache](../artifacts/amcache.md) |
| `parse-registry networks` | `SOFTWARE`, `SYSTEM` | [Netzwerke](../artifacts/networks.md) |
| `parse-registry lsa-secrets` | `SECURITY` | [LSA-Secrets](../artifacts/lsa-secrets.md) |
| `parse-registry bcd` | `BCD` (und `BCD-Template`) | [Startkonfigurationsdaten (BCD)](../artifacts/bcd.md) |
| `parse-registry app-compat` | `SOFTWARE`, `NTUSER.DAT` | [Anwendungskompatibilität](../artifacts/appcompat.md) |
| `parse-registry auditpol` | `SECURITY` | [Überwachungsrichtlinie](../artifacts/auditpol.md) |
| `parse-registry office` | `NTUSER.DAT` | [Microsoft Office](../artifacts/office.md) |
| `parse-registry feature-usage` | `NTUSER.DAT` | [FeatureUsage, RecentApps und an die Taskleiste angeheftete Elemente](../artifacts/featureusage.md) |
| `parse-registry group-policy` | `SOFTWARE`, `NTUSER.DAT` | [Gruppenrichtlinien in der Registrierung](../artifacts/group-policy.md#registry) |
| `parse-registry app-history` | `NTUSER.DAT` | [Anwendungsverlauf](../artifacts/app-history.md) |
| `parse-registry mru` | `NTUSER.DAT` | [Listen zuletzt verwendeter Elemente (MRU)](../artifacts/mru.md) |
| `parse-registry bam` | `SYSTEM` (mit `SAM`, `SOFTWARE` für Benutzernamen) | [BAM / DAM](../artifacts/bam.md) |
| `parse-registry muicache` | `UsrClass.dat` | [MuiCache](../artifacts/muicache.md) |
| `parse-registry installed-programs` | `SOFTWARE`, `NTUSER.DAT` | [Installierte Programme](../artifacts/installed-programs.md) |
| `parse-registry open-save-mru` | `NTUSER.DAT` | [Dialoge zum Öffnen und Speichern unter](../artifacts/opensavemru.md) |
| `parse-registry persistence` | `SOFTWARE`, `SYSTEM`, `NTUSER.DAT`, `UsrClass.dat` | [Registry-Autostarts](../artifacts/persistence.md) |
| `parse-registry read` | Beliebiger primärer Registry-Hive | [Registry-Hives](../artifacts/registry.md) |
| `parse-registry recent-docs` | `NTUSER.DAT` | [RecentDocs](../artifacts/recentdocs.md) |
| `parse-registry remote-access` | `NTUSER.DAT` (mit `SOFTWARE` für Benutzer-SIDs) | [Fernzugriff (Benutzerseite)](../artifacts/remote-access.md) |
| `parse-registry sam` | `SAM` | [Lokale SAM-Konten](../artifacts/sam.md) |
| `parse-registry security-settings` | `SOFTWARE`, `SYSTEM`, `NTUSER.DAT` | [Sicherheitseinstellungen](../artifacts/security-settings.md) |
| `parse-registry services` | `SYSTEM` | [Windows-Dienste](../artifacts/services.md) |
| `parse-registry shimcache` | `SYSTEM` oder ein exportierter AppCompatCache-Wert | [ShimCache](../artifacts/shimcache.md) |
| `parse-registry system-info` | `SYSTEM`, `SOFTWARE`, `SAM`, `SECURITY` eines Systems | [Systeminformationen](../artifacts/system-info.md) |
| `parse-registry taskcache` | `SOFTWARE` | [Aufgabenplaner-Cache](../artifacts/taskcache.md) |
| `parse-registry usb` | `SYSTEM`, mit `SOFTWARE` und `NTUSER.DAT` | [USB-Geräte](../artifacts/usb.md) |
| `parse-registry user-assist` | `NTUSER.DAT` | [UserAssist](../artifacts/userassist.md) |
| `parse-registry shell-bags` | `UsrClass.dat`, `NTUSER.DAT` | [ShellBags](../artifacts/shellbags.md) |

## [SQLite-Befehle](sqlite.md) { #sqlite-commands }

| Befehl | Eingabeartefakt | Ausführlicher Leitfaden |
|---|---|---|
| `parse-sqlite activities-cache` | `ActivitiesCache.db` (mit seiner `-wal`-Datei) | [Windows-Zeitachse](../artifacts/activities-cache.md) |
| `parse-sqlite notifications` | `wpndatabase.db` (mit seiner `-wal`-Datei) | [Windows-Benachrichtigungen](../artifacts/notifications.md) |
| `parse-sqlite browser` | `History`, `Cookies`, `Web Data`, `places.sqlite`, `cookies.sqlite`, `formhistory.sqlite` | [Webbrowser](../artifacts/browser.md) |
| `parse-sqlite capability-access` | `CapabilityAccessManager.db`, `CapabilityConsentStorage.db` (mit ihren `-wal`-Dateien) | [Capability Access Manager](../artifacts/capability-access.md) |
| `parse-sqlite event-transcript` | `EventTranscript.db` (mit seiner `-wal`-Datei) | [Diagnosedaten](../artifacts/event-transcript.md) |
| `parse-sqlite windows-search` | `Windows.db`, `Windows-gather.db` (Windows 11 22H2 und neuer) | [Windows-Search-Index](../artifacts/windows-search.md) |

## Quelltypen und Formatänderungen { #source-types-and-format-changes }

Die Gruppen beschreiben die Formate, die Juntei derzeit unterstützt. `parse-registry amcache` liest
`Amcache.hve`; dies impliziert keine Unterstützung für SQLite-basierte Amcache-Inventardatenbanken. Die Parser-Crates
für Artefakte bleiben getrennt, sodass die Unterstützung für ein weiteres Speicherformat unabhängig hinzugefügt werden kann.

Die früheren flachen Parser-Namen wurden durch die oben genannten Pfade aus Quelle und Artefakt ersetzt. Behalten Sie
bestehende Parser-Optionen nach dem Artefaktnamen bei. `auto-parse` und die bestehenden Registry-Unterbefehle
behalten ihre Namen.

## [Persistence Hunter](persistence-hunter.md) { #persistence-hunter }

`juntei persistence-hunter` sucht über mehrere Quellformate hinweg und ist daher ein Analysebefehl
der obersten Ebene. Er ergänzt das vollständige Konfigurationsinventar aus `parse-registry persistence` um
131 Prüfungen, Allow-/Block-Klassifizierung, Payload-Metadaten, Abdeckung und Zeitstempelkorrelation.

## [Gruppenrichtlinienanalyse](gpo-analysis.md) { #group-policy-analysis }

`juntei gpo-analysis -f <NTDS.DIT> -o <DIR>` rekonstruiert Gruppenrichtlinien offline aus der Datenbank eines Domänencontrollers, zusammen mit SYSVOL und gesicherten Computern, sofern diese vorliegen: die GPOs und ihre Änderungen, Verknüpfungen, Berechtigungen und WMI-Filter, für wen jedes GPO gilt, die Einstellungen in seinem SYSVOL-Ordner und was jeder Computer als angewendet angibt.

## [DPAPI](../artifacts/dpapi.md) { #dpapi }

`juntei parse-dpapi -d <DIR>` liest DPAPI-Masterschlüssel, CREDHIST, Dateien der Anmeldeinformationsverwaltung, Tresore, WLAN-Profile und die Schlüssel in den `Local State`-Dateien von Chromium-Browsern gemeinsam in einem einzigen Befehl, denn jedes geschützte Element benötigt seinen Masterschlüssel. Ohne Schlüsselmaterial meldet es, was im Klartext gespeichert ist und was das gesicherte `DPAPI_SYSTEM` öffnet; `--password`, `--ntlm-hash`, `--pvk`, `--master-key` und `--dpapi-system` öffnen den Rest. Geheimnisse werden nur mit `--reveal` geschrieben.

## [Ereignisprotokoll-Carving](carve-evtx.md) { #event-log-carving }

`juntei carve-evtx -f <FILE> -o <RESULTS>` stellt Ereignisprotokoll-Chunks wieder her, die nach dem Leeren oder Löschen eines Protokolls in einem Disk-Image, im freien Speicherplatz, in einer Auslagerungsdatei oder in einem Arbeitsspeicherabbild zurückbleiben, und schreibt für Hayabusa ein `.evtx`-Protokoll pro Kanal. Bei NTFS-Disk-Images lässt der Befehl die Chunks der aktiven Protokolle aus und baut gelöschte Protokolle anhand von `$MFT` neu auf.

## [YARA-Scan](yara-scan.md) { #yara-scan }

`juntei yara-scan -d <EVIDENCE> -o <RESULTS>` prüft gesammelte Dateien, einschließlich wiederhergestellter Quarantäne-Nutzdaten und residenter `$MFT`-Daten, mit YARA-Regeln. Standardmäßig wird das Paket YARA Forge Core heruntergeladen; `--ruleset extended` oder `--ruleset full` wählen ein umfangreicheres Paket, und `--rules <FILE_OR_DIRECTORY>` prüft offline mit lokalen Regeln. Der Scan ist optional und von `auto-parse` getrennt.

## Verwendung auf oberster Ebene { #top-level-usage }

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

Die Quellseiten geben die Befehlsverwendung wieder und enthalten kurze Beispiele. Die Artefaktleitfäden erläutern
die Beweise, Ausgabefelder, Einschränkungen und die Untersuchungsstrategie.
