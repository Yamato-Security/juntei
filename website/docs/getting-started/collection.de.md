# Beweise sichern { #collecting-evidence }

Juntei parst bereits von Windows gesicherte Dateien. Verwenden Sie ein vertrauenswürdiges Erfassungswerkzeug und bewahren Sie nach Möglichkeit die ursprünglichen Metadaten.

[auto-parse --vhdx](../commands/auto-parse.md#vhdx-disk-images): Linux / macOS / Windows.

[auto-parse --e01](../commands/auto-parse.md#e01-and-ex01-disk-images): Linux / macOS / Windows.

## Gängige Speicherorte { #common-locations }

| Artefakt | Typischer Speicherort |
|---|---|
| Amcache | `C:\Windows\AppCompat\Programs\Amcache.hve` |
| `$MFT` | NTFS-Metadatendatei des Volumes `C:\$MFT` |
| `$LogFile` | NTFS-Metadatendatei des Volumes `C:\$LogFile` |
| Prefetch | `C:\Windows\Prefetch\*.pf` |
| USN-Journal | NTFS-Metadaten-Stream `C:\$Extend\$UsnJrnl:$J` |
| SRUM | `C:\Windows\System32\sru\SRUDB.dat` |
| Benutzerzugriffsprotokollierung (Windows Server) | `C:\Windows\System32\LogFiles\Sum\` |
| Internet Explorer und Edge Legacy (WebCache) | `%LOCALAPPDATA%\Microsoft\Windows\WebCache\` |
| Windows-Search-Index | `C:\ProgramData\Microsoft\Search\Data\Applications\Windows\Windows.edb` (Windows 7 bis 11 21H2; `Windows.db` und `Windows-gather.db` ab 22H2) |
| Windows-Zeitachse | `%LOCALAPPDATA%\ConnectedDevicesPlatform\<account folder>\ActivitiesCache.db` mit den zugehörigen `-wal`- und `-shm`-Dateien |
| Windows-Benachrichtigungen | `%LOCALAPPDATA%\Microsoft\Windows\Notifications\wpndatabase.db` mit den zugehörigen `-wal`- und `-shm`-Dateien |
| Outlook | `%LOCALAPPDATA%\Microsoft\Outlook\*.ost`, `%USERPROFILE%\Documents\Outlook Files\*.pst` (`%LOCALAPPDATA%\Microsoft\Outlook\*.pst` vor Outlook 2010), `%APPDATA%\Microsoft\Templates\*.oft` sowie `.msg`-Dateien, wo immer sie gespeichert wurden |
| Webbrowser | `%LOCALAPPDATA%\Google\Chrome\User Data\`, `%LOCALAPPDATA%\Microsoft\Edge\User Data\`, `%APPDATA%\Mozilla\Firefox\Profiles\` und die Profilordner der anderen Browser |
| LNK / Recent | `%APPDATA%\Microsoft\Windows\Recent\*.lnk` und weitere Benutzer-/Systemspeicherorte |
| Jump Lists | `%APPDATA%\Microsoft\Windows\Recent\AutomaticDestinations` und `CustomDestinations` |
| RDP-Bitmap-Cache | `%LOCALAPPDATA%\Microsoft\Terminal Server Client\Cache\` |
| Papierkorb | `$Recycle.Bin\<SID>\$I*` und `$R*` auf jedem Volume |
| ShimCache | `SYSTEM`-Hive: `...\Session Manager\AppCompatCache\AppCompatCache` |
| Defender-Quarantäne | `C:\ProgramData\Microsoft\Windows Defender\Quarantine` |
| Active-Directory-Datenbank (Domänencontroller) | `C:\Windows\NTDS\ntds.dit` mit `edb*.log` und `edb.chk` |
| SYSVOL (Domänencontroller) | `C:\Windows\SYSVOL\domain\Policies\` (`SYSVOL_DFSR` in migrierten Domänen) |
| Gruppenrichtliniencache und lokale Richtlinie | `C:\Windows\System32\GroupPolicy\` |
| Maschinen-Registry | `C:\Windows\System32\config\SYSTEM`, `SOFTWARE`, `SAM`, `SECURITY` |
| Benutzer-Registry | `%USERPROFILE%\NTUSER.DAT`, `%LOCALAPPDATA%\Microsoft\Windows\UsrClass.dat` |

## Dateien, die zusammen gesichert werden müssen { #files-that-must-travel-together }

Bei den folgenden ESE-Datenbanken versucht Juntei standardmäßig, die Transaktionsprotokolle im Arbeitsspeicher wiederzugeben. Erfassen Sie zu jeder Datenbank die vollständige zugehörige Protokollfolge und die Prüfpunktdatei. Ist die Wiedergabe nicht möglich, nennt Juntei den Grund und liest die ursprüngliche Datenbank. Prüfen Sie den Wiedergabestatus, bevor Sie die neuesten Änderungen als erfasst betrachten.

- Sichern Sie Registry-Hives zusammen mit den benachbarten Dateien `.LOG`, `.LOG1` und `.LOG2`. Juntei kann bei „dirty“ Hives
  die Protokolle für Registry-Befehle und ShimCache einspielen.
- Sichern Sie `SRUDB.dat` von SRUM zusammen mit den Transaktionsprotokollen `SRU*.log` und `SRU.chk` daneben. Ist
  die Datenbank „dirty“, spielt Juntei die Protokolle im Arbeitsspeicher ein; ohne sie sind Datensätze, die nur in
  den Protokollen existieren, nicht verfügbar.
- Sichern Sie `$MFT` nach Möglichkeit zusammen mit `$Extend/$J`. Der USN-Datensatz speichert Dateireferenzen auf das übergeordnete Verzeichnis,
  keinen vollständigen Pfad; die MFT verbessert die Pfadauflösung.
- Sichern Sie `$LogFile` zeitlich möglichst nah zusammen mit der `$MFT` desselben Volumes. `$LogFile` wird
  schnell überschrieben; bei einer späteren Sicherung können die früheren Redo/Undo-Datensätze vollständig verloren gehen.
- Sichern Sie SRUM zusammen mit dem passenden `SOFTWARE`-Hive, um Konto- und WLAN-Profilnamen aufzulösen.
- Sichern Sie das gesamte Verzeichnis `Sum` der Benutzerzugriffsprotokollierung: `SystemIdentity.mdb` benennt die Rollen
  und die jährlichen `{GUID}.mdb`-Datenbanken. Wie bei SRUM spielt Juntei die Transaktionsprotokolle `Svc*.log` und `Svc.chk` neben einer
  „dirty“ Datenbank ein.
- Sichern Sie Browserdatenbanken zusammen mit den `-wal`-Dateien daneben (`places.sqlite-wal`,
  `cookies.sqlite-wal`): Die neuesten Änderungen und die älteren Seitenversionen, aus denen gelöschte Einträge
  wiederhergestellt werden, sind nur dort vorhanden, bis der Browser einen Checkpoint ausführt.
- Sichern Sie `ActivitiesCache.db` zusammen mit der Datei `ActivitiesCache.db-wal` daneben. Der Dienst hält die
  neuesten Aktivitäten in der `-wal`-Datei, und unter Windows 11 können alle Tabellen dort stehen, während die
  Datenbankdatei eine leere Seite ist.
- Sichern Sie `wpndatabase.db` zusammen mit der Datei `wpndatabase.db-wal` daneben: Die neuesten Benachrichtigungen
  und die älteren Seitenversionen, aus denen gelöschte Benachrichtigungen wiederhergestellt werden, bleiben in der
  `-wal`-Datei, bis SQLite das Log in die Datenbank übernimmt, standardmäßig sobald es etwa 1.000 Seiten enthält.
- Sichern Sie den gesamten Ordner `WebCache`: Windows hält `WebCacheV01.dat` geöffnet, solange der Benutzer
  angemeldet ist, und die neuesten Änderungen stehen nur in den Transaktionsprotokollen `V01*.log`, die Juntei im
  Arbeitsspeicher einspielt.
- Sichern Sie den gesamten Ordner `Applications\Windows` von Windows Search aus einem Abbild, einer
  Volumeschattenkopie oder nach dem Beenden des Dienstes `WSearch`: `Windows.edb` ist geöffnet, solange der Dienst
  läuft, und die neuesten Änderungen stehen nur in den Transaktionsprotokollen `MSS*.log`, die Juntei im Arbeitsspeicher einspielt.
  Unter Windows 11 22H2 und neuer stehen die neuesten Änderungen von `Windows.db` und `Windows-gather.db` in ihren
  `-wal`-Dateien, die Juntei liest: Sichern Sie diese ebenfalls.
- Sichern Sie die OST- und PST-Dateien von Outlook bei geschlossenem Outlook oder aus einem Datenträgerabbild bzw. einer
  Volumeschattenkopie: Outlook hält sie geöffnet, solange es läuft. Suchen Sie PSTs auch außerhalb der Standardordner:
  Benutzer verschieben Archive in andere Ordner, auf andere Laufwerke und auf Dateifreigaben.
- Sichern Sie den gesamten Defender-Verzeichnisbaum `Quarantine`, damit Entries, ResourceData und Resources einander zugeordnet werden können.
- Sichern Sie den gesamten NTDS-Ordner eines Domänencontrollers (`ntds.dit`, jede `edb*.log` und `edb.chk`) zu
  einem einzigen Zeitpunkt, zusammen mit SYSVOL vom selben Domänencontroller. Die neuesten Änderungen der Datenbank
  können nur in den Protokollen stehen, die Juntei im Arbeitsspeicher einspielt: siehe
  [Eine „dirty“ Datenbank](../commands/gpo-analysis.md#a-dirty-database).

## Hinweise zu Live-Systemen { #live-system-cautions }

Geöffnete Dateien können sich während eines Kopiervorgangs ändern. Registry-Hives und ESE-Datenbanken können intern „dirty“ sein.
ShimCache schreibt seine neuesten Einträge aus dem Arbeitsspeicher möglicherweise erst beim Herunterfahren. Ein forensisches Sicherungswerkzeug,
das Volume-Snapshots oder Rohzugriff verwendet, ist einer gewöhnlichen Dateikopie vorzuziehen.

## Sicherheit { #safety }

Beweise können Malware, Exploit-Samples, bösartige LNK-Dateien und Tabellenkalkulationsformeln als Text enthalten.
Analysieren Sie auf einem isolierten System, führen Sie wiederhergestellte Streams nicht aus und verwenden Sie `--extract` nur, wenn Sie
bewusst mit gefährlichen Inhalten umgehen wollen. Bewahren Sie die unveränderte Quelle separat auf.
