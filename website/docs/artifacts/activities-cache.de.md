# Windows-Zeitachse (ActivitiesCache.db) { #windows-timeline-activitiescachedb }

## Was die Datenbank aufzeichnet { #what-the-database-records }

Mit Windows 10 Version 1803 kam die Zeitachse hinzu, der Aktivitätsverlauf, den die Taskansicht unter den
geöffneten Fenstern anzeigte. Der Benutzerdienst der Connected Devices Platform (`CDPUserSvc`) zeichnet
„Aktivitäten“ in einer SQLite-Datenbank auf, `ActivitiesCache.db`, und zwar eine je Konto, das sich am Computer
anmeldet:

- eine geöffnete Anwendung, Datei oder Webseite (`ActivityType` 5, `Open`), mit dem Pfad und dem Inhalts-URI des
  Dokuments, sofern die Anwendung sie meldet;
- eine im Vordergrund verwendete Anwendung (`ActivityType` 6, `AppInUse`), mit Beginn, Ende und den Sekunden, in
  denen der Benutzer in ihr aktiv war;
- ein Kopieren oder Einfügen (`ActivityType` 16, `CopyPaste`) und, mit der Cloud-Zwischenablage, der kopierte Text
  selbst (`ActivityType` 10, `Clipboard`);
- dort abgelegte Windows-Einstellungen (`ActivityType` 11, `Settings`), etwa Nachtmodus, Stift und
  Schnelleinstellungen, in einer binären Payload.

Die Tabelle `Activity` enthält die Aktivitäten. `ActivityOperation` enthält Änderungen, die zum Hochladen in die
Cloud des Kontos eingereiht sind: eine Zeile je eingereihtem Einfügen, Aktualisieren oder Löschen.
`Activity_PackageId` listet die Anwendungsnamen auf, unter denen sich jede Aktivität finden lässt.

War „Meinen Aktivitätsverlauf an Microsoft senden“ aktiviert, wurden Aktivitäten hochgeladen, und die Aktivitäten
der anderen Geräte des Kontos gelangten in diese Datenbank. Microsoft hat im Juli 2021 das Hochladen neuer
Aktivitäten von Microsoft-Konten eingestellt; Geschäfts-, Schul- oder Unikonten wurden weiterhin synchronisiert.
Windows 11 hat keine Zeitachsenansicht, und sein Update vom Januar 2024 (KB5034204) hat die Option zum Senden des
Aktivitätsverlaufs aus Windows 11 22H2 und 23H2 entfernt. Windows 11 schreibt die Datenbank weiterhin, mit weniger
und kurzlebigeren Datensätzen.

<span class="evidence-strength">Bestmögliche Schlussfolgerung:</span> Der Aktivitätsverlauf des Kontos hat die
Aktivität aufgezeichnet, mit der aufgezeichneten Anwendung, dem Dokument und den Zeiten. Eine von einem anderen
Gerät desselben Kontos synchronisierte Aktivität steht ebenfalls in der Datenbank: Ihr Vorhandensein allein zeigt
nicht, dass auf dem Computer, von dem die Datenbank stammt, irgendetwas ausgeführt wurde.

## Speicherort und Sicherung { #location-and-collection }

```text
C:\Users\<user>\AppData\Local\ConnectedDevicesPlatform\<account folder>\ActivitiesCache.db
C:\Users\<user>\AppData\Local\ConnectedDevicesPlatform\<account folder>\ActivitiesCache.db-wal
C:\Users\<user>\AppData\Local\ConnectedDevicesPlatform\<account folder>\ActivitiesCache.db-shm
```

Der Kontoordner benennt das Konto: `L.<name>` für ein lokales Konto, `AAD.<identifier>` für ein Geschäfts-, Schul-
oder Unikonto (Microsoft Entra ID) und eine Kennung für ein Microsoft-Konto. Ein Profil kann mehrere enthalten.

Die Datenbank läuft im Write-Ahead-Log-Modus (WAL) von SQLite, und der Dienst hält sie geöffnet, solange der
Benutzer angemeldet ist. Ihre neuesten Änderungen stehen nur in `ActivitiesCache.db-wal`, bis SQLite sie in die
Datenbankdatei übernimmt, und unter Windows 11 kann die Datei selbst eine einzige leere Seite sein, während alle
Tabellen in der `-wal`-Datei stehen. Sichern Sie immer die `-wal`-Datei neben der Datenbank; die `-shm`-Datei ist
nur ein Index des Logs und wird zum Lesen nicht benötigt. Bei Verzeichniseingabe und mit `auto-parse` wird jede
`ActivitiesCache.db` in beliebiger Tiefe zusammen mit den Dateien daneben gelesen; verwenden Sie `-f` für eine
einzelne Datenbank.

## Hinweise für die Analyse { #analyst-cautions }

- Eine synchronisierte Aktivität kann von einem anderen Gerät des Kontos stammen. `PlatformDeviceID` identifiziert
  das Gerät, das eine Aktivität aufgezeichnet hat: Auf einem Computer, der nie synchronisiert hat, tragen alle
  Aktivitäten denselben Wert. Eine gesetzte Zeit in `CreatedInCloud` bedeutet, dass der Datensatz über die Cloud
  des Kontos gelaufen ist. `IsLocalOnly` 1 kennzeichnet eine Aktivität, die auf diesem Gerät verblieben ist und nie
  hochgeladen wurde.
- `StartTime` einer `Open`-Aktivität ist der Zeitpunkt, zu dem die Anwendung die Aktivität gemeldet hat, meist das
  Öffnen der Datei oder Seite. `EndTime` einer `AppInUse`-Aktivität schließt einen Zeitraum im Vordergrund ab, der
  kurze Pausen enthalten kann (`MergedGap` der Payload, in den Beispieldaten 600 Sekunden). `ActiveDurationSeconds`
  zählt die Sekunden, in denen der Benutzer darin aktiv war, und kann kürzer sein als `EndTime` minus `StartTime`.
- `LastModifiedTime` und `LastModifiedOnClient` geben an, wann der Datensatz zuletzt vom Dienst bzw. auf dem
  aufzeichnenden Gerät geändert wurde. Eine Nutzungsaktivität wird aktualisiert, solange sie andauert; diese Zeiten
  liegen daher nahe an ihrem Ende, nicht an ihrem Beginn.
- `ExpirationTime` ist der Zeitpunkt, zu dem Windows den Datensatz löscht. Er liegt meist nach den übrigen Zeiten:
  30 Tage nach der Aktivität bei geöffneten Dateien und verwendeten Anwendungen, 7 Tage bei Kopieren und Einfügen,
  in den Beispieldaten Jahre bei Einstellungen. Abgelaufene Datensätze werden gelöscht, daher decken geöffnete
  Dateien und verwendete Anwendungen etwa die letzten 30 Tage ab.
- Die Shell zeichnet jedes gestartete und verwendete Programm auf. Die geöffneten Dateien und Seiten erscheinen nur
  bei Anwendungen, die sie melden, etwa Editor, Office und Edge Legacy.
- `Clipboard`-Aktivitäten enthalten kopierten Text, der ein Kennwort oder andere sensible Daten sein kann.
- `App` ist die Anwendungskennung, wie aufgezeichnet. Ein Pfad, der mit der GUID eines bekannten Ordners beginnt
  (`{1AC14E77-…}\notepad.exe`), wird in `AppPath` zum Standardpfad dieses Ordners aufgelöst
  (`%windir%\system32\notepad.exe`); der tatsächliche Ordner kann abweichen.
- `ActivityStatus` 3 und ein ausstehender `OperationType` 3 (`Deleted`) zeichnen eine Löschung auf, die noch nicht
  abgeschlossen war.
- Die `-wal`-Datei bewahrt ältere Versionen von Seiten auf. Gelöschte Zeilen aus `Activity` und
  `ActivityOperation`, die dort oder im freien Speicherplatz erhalten sind, werden mit `Status` `Deleted`, einer
  Konfidenz und ihrem Fundort wiederhergestellt. Frühere Versionen von Aktivitäten, die noch in der Tabelle stehen
  (ein Nutzungszeitraum, bevor er länger wurde), werden nicht ausgegeben. Die Konfidenz der Wiederherstellung ist
  meist `Low`, weil die GUID-Spalten Bytes enthalten, die SQLite in einer als `GUID` deklarierten Spalte nicht
  erwartet.

## Mit Juntei parsen { #parse-with-juntei }

```text
Usage: juntei parse-sqlite activities-cache <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Directory to search recursively for Windows Timeline databases
                         (ActivitiesCache.db)
  -f, --file <FILE>      File path to one ActivitiesCache.db (its -wal file next to it is read too)

Output:
  -o, --output <FILE>       Save every record to this file
  -t, --output-type <TYPE>  csv (default), json or jsonl
  -C, --clobber             Overwrite the output file when saving
```

```bash
juntei parse-sqlite activities-cache -d Users -o timeline-activities.csv
juntei parse-sqlite activities-cache -f ActivitiesCache.db -t jsonl \
  | jq 'select(.ActivityTypeName == "Open") | {StartTime, App, DisplayText, Description}'
```

CSV ist das Standarddateiformat. Mit `-t csv`, `-t json` oder `-t jsonl` ohne `-o` werden Datensätze auf stdout
ausgegeben. Ohne beide Optionen erscheint nur eine Zusammenfassung. Mit `-C` überschreiben Sie eine vorhandene
Ausgabe. Die Ausgabe wird niemals über die Datenbank oder ihre `-wal`- oder `-shm`-Datei geschrieben, auch nicht
mit `-C`.

Juntei liest die Datenbank ohne SQLite und ohne sie zu verändern und wendet dabei die festgeschriebenen Frames
ihrer `-wal`-Datei so an, wie SQLite es tun würde. Es schreibt einen Datensatz je `Activity`-Zeile und je
`ActivityOperation`-Zeile, mit den `Activity_PackageId`-Zeilen derselben Aktivität, danach die wiederhergestellten
gelöschten Zeilen. Die Tabellen und ihre Spalten werden anhand ihres Namens gefunden, sodass sowohl die älteren
Schemas von Windows 10 mit weniger Spalten als auch neuere mit mehr Spalten gelesen werden; Spalten, die Juntei
nicht interpretiert, behalten ihre Werte in `OtherColumns`.

Die Zusammenfassung zählt die Datenbanken (und bei wie vielen eine `-wal`-Datei angewendet wurde), die Konten, die
Aktivitäten, die ausstehenden Vorgänge und die wiederhergestellten gelöschten Zeilen, die Aktivitäten nach Typ, die
nur lokalen Aktivitäten, die in der Cloud erstellten, die Gerätekennungen, den Bereich der Startzeiten, die
Datensätze ohne jede Zeit und die Probleme. Eine Datenbank, deren `-wal`-Datei fehlt, nicht lesbar oder beschädigt
ist, wird gemeldet und so weit wie möglich gelesen. Eine Datei namens `ActivitiesCache.db`, die keine Datenbank der
Zeitachse ist, wird gemeldet und übersprungen; die übrigen Datenbanken werden weiterhin gelesen.

## Ausgabefelder { #output-fields }

| Feld | Interpretation |
|---|---|
| `SourceFile` | Die gelesene Datenbank, relativ zum Eingabeverzeichnis, oder bei `-f` ihr Name. |
| `User`, `UserSource` | Der Benutzer: der Profilordner im Pfad der Datenbank (`ProfilePath`), andernfalls der Name in einem Kontoordner `L.<name>` (`AccountFolder`). |
| `AccountFolder` | Der Ordner in `ConnectedDevicesPlatform`, der die Datenbank enthält: `L.<name>`, `AAD.<identifier>` oder die Kennung eines Microsoft-Kontos. |
| `RecordType` | `Activity` oder `ActivityOperation` (eine zum Hochladen eingereihte Änderung). |
| `Status` | `Live` bezeichnet vorhandene Zeilen und `Deleted` wiederhergestellte gelöschte Zeilen. `Uncommitted` stammt aus einer Transaktion ohne Commit, `InvalidWAL` aus einem ungültigen Log-Frame. Beide bleiben im Export, zählen aber weder als Löschungen noch als Ereignisse in `super-timeline`. |
| `StartTime`, `EndTime` | Wann die Aktivität begann und endete (UTC). `EndTime` ist leer, wenn nicht gesetzt. |
| `ActiveDurationSeconds` | `activeDurationSeconds` der Payload: die Sekunden, in denen der Benutzer in einer verwendeten Anwendung aktiv war. |
| `ActivityType`, `ActivityTypeName` | Die Typnummer und, soweit bekannt, ihr Name: 5 `Open`, 6 `AppInUse`, 10 `Clipboard`, 11 `Settings`, 16 `CopyPaste`. Andere Nummern haben keinen Namen. |
| `App`, `AppPlatform` | Die Anwendung aus `AppId`: der erste nicht leere Eintrag nach Plattform (`packageId`, `x_exe_path`, `windows_win32`, `windows_universal`, `alternateId`, dann jede andere) und diese Plattform. |
| `AppPath` | `App`, wobei eine führende GUID eines bekannten Ordners zum Standardpfad des Ordners aufgelöst wird; ein vollständiger Pfad unverändert; leer bei einem Anwendungsnamen wie `Microsoft.Windows.Explorer`. |
| `AppDisplayName`, `DisplayText`, `Description`, `ContentURI` | `appDisplayName`, `displayText`, `description` (oft der Pfad des Dokuments) und `contentUri` der Payload (die Datei oder Seite, bei einer Datei mit den Volume- und Objektkennungen). |
| `PayloadType`, `UserTimezone` | `type` der Payload (`UserEngaged` bei einer verwendeten Anwendung) und `userTimezone`, die Zeitzoneneinstellung zum Zeitpunkt der Aufzeichnung. |
| `ClipboardText` | Der Text aus `ClipboardPayload`, aus Base64 dekodiert. |
| `Group`, `Tag` | `Group` (`Copy` oder `Paste` bei Kopieren oder Einfügen) und `Tag`, wie gespeichert. |
| `ActivityStatus`, `ActivityStatusName` | 1 `Active`, 2 `Updated`, 3 `Deleted`, 4 `Ignored`. |
| `OperationType`, `OperationTypeName` | Bei einem ausstehenden Vorgang, mit denselben Namen: was das Hochladen bewirkt. |
| `OperationOrder` | Die Position eines ausstehenden Vorgangs in der Upload-Warteschlange. SQLite verwendet die Nummern wieder, sobald die Warteschlange leer ist. |
| `IsLocalOnly` | 1 bei einer Aktivität, die nur auf diesem Gerät verbleibt. |
| `CreatedInCloud` | Wann der Clouddienst den Datensatz erstellt hat (UTC); leer bei einem Datensatz, der nie über ihn gelaufen ist. |
| `PlatformDeviceID` | Die Kennung des Geräts, das die Aktivität aufgezeichnet hat. |
| `LastModifiedTime` | Wann der Dienst den Datensatz zuletzt geändert hat (UTC). |
| `LastModifiedOnClient`, `OriginalLastModifiedOnClient` | Wann der Datensatz zuletzt auf dem aufzeichnenden Gerät geändert wurde, und die frühere solche Zeit, die mit ihm aufbewahrt wird (UTC). |
| `ExpirationTime`, `LocalExpirationTime` | Wann Windows den Datensatz löscht, überall bzw. nur auf diesem Gerät (UTC). |
| `CreatedTime`, `OperationExpirationTime` | Wann ein ausstehender Vorgang eingereiht wurde und wann er abläuft (UTC). |
| `ID` | Die Kennung der Aktivität, eine GUID, so gelesen, wie Windows sie speichert (die ersten drei Gruppen Little-Endian). Werkzeuge, die die Bytes in Dateireihenfolge ausgeben, zeigen diese Gruppen umgekehrt. |
| `ParentActivityID` | Die Aktivität, zu der diese gehört, etwa der Nutzungszeitraum eines Kopiervorgangs; leer, wenn es keine gibt. |
| `AppActivityID`, `GroupAppActivityID`, `MatchID`, `EnterpriseID` | Kennungen, die die Anwendung oder der Dienst der Aktivität gegeben hat, wie gespeichert. |
| `PackageID-Hash` | `PackageIdHash`, ein Hash der Anwendungsidentität. |
| `Priority`, `ETag`, `UserActionState`, `IsRead` | Wie gespeichert. `ETag` wächst mit jeder Änderung in der Datenbank: Lücken zeigen Zeilen, die seitdem geändert oder gelöscht wurden. |
| `AppID` | Das JSON aus `AppId`, wie gespeichert. |
| `PackageIDs` | Die `Activity_PackageId`-Zeilen der Aktivität als `platform: name`, in CSV verbunden mit ` \| `. |
| `Payload`, `ClipboardPayload`, `OriginalPayload` | Die Payloads, wie gespeichert (JSON oder der Base64-Text einer Einstellungsaktivität). |
| `OtherColumns` | Nicht interpretierte Spalten der Zeile mit ihren Werten (zum Beispiel `DdsDeviceId`, `CorrelationVector`, `ThrottleReleaseTime`). |
| `Confidence`, `RecoveredFrom`, `LostColumns` | Bei einer wiederhergestellten Zeile: wie sicher die Zuordnung zu ihrer Tabelle ist, wo ihr Datensatz gefunden wurde (Seite, Offset, freier Speicherplatz oder ein älterer `-wal`-Frame) und die Spalten, deren Werte verloren gingen. |
| `Problems` | Werte, die sich nicht dekodieren ließen, Zeiten, die keine Zeiten sind, und Beschädigungen. Nicht unterdrücken. |

Zeiten werden so ausgegeben, wie sie gespeichert sind: als Unix-Sekunden in UTC. Null bedeutet nicht gesetzt und
ergibt ein leeres Feld. Ein Wert, der keine Zeit ist (negativ oder zu groß für Sekunden), wird in seinem Feld
weggelassen und in `Problems` genannt.

JSON und JSONL haben dieselben Felder in derselben Reihenfolge mit typisierten Werten: Zahlen bleiben Zahlen,
fehlende Werte sind `null`. `PackageIDs` ist eine Liste von Objekten mit `Platform`, `PackageName` und
`ExpirationTime`, `OtherColumns` ein Objekt und `LostColumns` eine Liste.

## Verhalten in der Zeitleiste { #timeline-behavior }

`auto-parse` speichert die Datensätze als `ProcessExecution/ActivitiesCache.csv` (bzw. `.json`/`.jsonl`) und fügt
sie der kombinierten Zeitleiste `-j` hinzu. `super-timeline` erzeugt ein Ereignis je gesetzter Zeit:

| Feld | Ereignis |
|---|---|
| `StartTime` | `Windows Timeline activity start (<type>)` |
| `EndTime` | `Windows Timeline activity end (<type>)` |
| `LastModifiedTime` | `Windows Timeline activity last modified` |
| `LastModifiedOnClient` | `Windows Timeline activity last modified on the client device` |
| `OriginalLastModifiedOnClient` | `Windows Timeline activity originally last modified on the client device` |
| `CreatedInCloud` | `Windows Timeline activity created in the cloud` |
| `ExpirationTime`, `LocalExpirationTime` | `Windows Timeline activity expiration (scheduled removal)`, `… local expiration (scheduled removal)` |
| `CreatedTime` | `Windows Timeline pending operation created` |
| `OperationExpirationTime` | `Windows Timeline pending operation expiration (scheduled removal)` |

`<type>` ist der Typname oder `type <number>`. Die Aktivitätszeiten eines ausstehenden Vorgangs werden als
`Windows Timeline pending operation: activity start (<type>)` usw. bezeichnet. Beginn und Ende sind
`recorded_activity`, die Änderungs- und Cloudzeiten `activity_metadata`, die Ablaufzeiten `configuration_metadata`:
geplante Zeitpunkte, die nichts Geschehenes beschreiben. Der Pfad des Ereignisses ist der Inhalts-URI, sonst die
Anwendung. Ein Datensatz ohne jede Zeit bleibt in der geparsten Ausgabe und wird als Datensatz ohne Zeitangabe
gezählt.

## Untersuchungsstrategie { #investigation-strategy }

1. Prüfen Sie zuerst `AccountFolder` und `PlatformDeviceID`: Zählen Sie die Gerätekennungen, und legen Sie
   Aktivitäten anderer Geräte sowie solche mit `CreatedInCloud` beiseite, bevor Sie den Rest als Aktivität auf
   diesem Computer lesen.
2. Filtern Sie `ActivityTypeName` auf `Open` und lesen Sie `Description` und `ContentURI`, um die geöffneten
   Dateien zu sehen, mit der Anwendung in `App` oder `AppPath`.
3. Ermitteln Sie anhand der `AppInUse`-Zeiträume, von `ActiveDurationSeconds` und ihrem `EndTime`, wie lange ein
   Programm verwendet wurde, und ordnen Sie dann `ParentActivityID` von `CopyPaste`-Aktivitäten dem Zeitraum zu, zu
   dem sie gehören.
4. Sehen Sie sich Zeilen mit `Status` `Deleted` und mit `ActivityStatusName` `Deleted` an: Aktivitäten, die aus der
   Zeitachse oder vom Dienst entfernt wurden.
5. Bestätigen Sie die Ergebnisse mit [Prefetch](prefetch.md), [UserAssist](userassist.md), [Jump
   Lists](jump-lists.md), [LNK](lnk.md) und der `$MFT`. Die Volume- und Objektkennungen des Inhalts-URI lassen sich
   mit den Objektkennungen vergleichen, die LNK-Dateien aufzeichnen.

## Getestete Versionen { #tested-versions }

Die Tests verwenden öffentliche Datenbanken des DFIR Artifact Museum, deren Ergebnisse unabhängig mit dem
Python-Modul `sqlite3`, dissect.database und Plaso gelesen wurden:

- Windows 10 (Schemaversion 29) mit allem in der Datenbankdatei und Windows 10 (Schemaversion 28) mit den meisten
  Aktivitäten in der `-wal`-Datei.
- Windows 11 (Schemaversion 29), dessen Datenbankdatei eine leere Seite ist und dessen Tabellen alle in der
  `-wal`-Datei stehen.
- Synthetische Datenbanken: das Schema von Windows 10 1803, ausstehende Vorgänge, Text aus der Zwischenablage,
  gelöschte Aktivitäten und Vorgänge, unbekannte Spalten und Typen sowie beschädigte, fehlende und fremde Dateien.

## Weitere Informationen { #further-details }

- [Microsoft — Windows-Aktivitätsverlauf und Datenschutz](https://support.microsoft.com/en-us/windows/windows-activity-history-and-your-privacy-2b279964-44ec-8c2f-e0c2-6779b07d2cbd)
- [Microsoft — KNOWNFOLDERID](https://learn.microsoft.com/en-us/windows/win32/shell/knownfolderid)
- [SQLite — Write-Ahead-Logging](https://www.sqlite.org/wal.html)
- [Plaso — Parser für die Windows-Zeitachse](https://github.com/log2timeline/plaso/blob/main/plaso/parsers/sqlite_plugins/windows_timeline.py)
- [Velociraptor — ActivitiesCache-Definition von SQLiteHunter](https://github.com/Velocidex/SQLiteHunter/blob/master/definitions/Windows_ActivitiesCache.yaml)
- [artifacts-kb — ActivitiesCache-Datenbank](https://artifacts-kb.readthedocs.io/en/latest/sources/windows/ActivitiesCacheDatabase.html)
- [Salt4n6 — Forensische Artefakte der Zeitachse von Windows 10](https://salt4n6.com/2018/05/03/windows-10-timeline-forensic-artefacts/)
- [kacos2000 — WindowsTimeline](https://github.com/kacos2000/WindowsTimeline)
