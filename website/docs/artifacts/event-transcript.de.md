# Diagnosedaten (EventTranscript.db) { #diagnostic-data-eventtranscriptdb }

## Was die Datenbank aufzeichnet { #what-the-database-records }

Windows sendet Diagnosedaten über den Dienst „Benutzererfahrung und Telemetrie im verbundenen Modus“ (`DiagTrack`)
an Microsoft. Mit **Diagnosedaten-Viewer aktivieren** (Einstellungen > Datenschutz und Sicherheit > Diagnose und
Feedback, unter „Diagnosedaten anzeigen“) bewahrt der Dienst außerdem eine Kopie jedes Ereignisses in einer
SQLite-Datenbank auf, `EventTranscript.db`, damit die App Diagnosedaten-Viewer sie anzeigen kann. Die Einstellung
ist standardmäßig ausgeschaltet, daher haben die meisten Computer diese Datenbank nicht.

Jedes Ereignis hat einen Namen (etwa `Win32kTraceLogging.AppInteractivitySummary` oder
`Microsoft.NotepadApp.ProcessLaunchStart`), eine Zeit, die SID des Benutzers, den es betrifft (leer beim System),
die Binärdatei, die es protokolliert hat, den Erzeuger (Windows, Microsoft Edge und andere) und eine JSON-Payload:
`data` enthält die eigenen Felder des Ereignisses, `ext` das Gerät, das Betriebssystem, die App und den Benutzer,
von denen es stammt. Datenschutz-Tags ordnen die Ereignisse ein: „Browsing History“, „Product and Service Usage“,
„Product and Service Performance“, „Software Setup and Inventory“, „Device Connectivity and Configuration“ und
weitere. Für eine Untersuchung nützlich sind unter anderem diese Ereignisse:

- `Win32kTraceLogging.AppInteractivitySummary`: eine App im Vordergrund, mit ihrer `AggregationStartTime`, der
  Dauer, die sie den Fokus hatte, und den Sekunden mit Tastatur-, Maus- und anderen Eingaben, nach App-ID und
  Version;
- die `…HistoryJournal…`-Ereignisse von Microsoft Edge (mit dem Tag „Browsing History“): die aufgerufenen Seiten,
  mit `navigationUrl`, dem Seitentitel, dem Tab und dem Referrer;
- App-Starts (`Microsoft.NotepadApp.ProcessLaunchStart` und andere), Ereignisse zur Installation und Aktualisierung
  von Software sowie Geräte und ihre Treiber.

<span class="evidence-strength">Bestmögliche Schlussfolgerung:</span> Der Telemetrieclient hat dieses Ereignis mit
dieser Payload zur Ereigniszeit nach seiner eigenen Uhr aufgezeichnet. Was ein Ereignis zeigt, hängt von seinem
Erzeuger und seiner Payload ab: Viele Ereignisse sind periodische Zusammenfassungen oder Zustandsberichte, keine
Aktionen.

## Speicherort und Sicherung { #location-and-collection }

```text
C:\ProgramData\Microsoft\Diagnosis\EventTranscript\EventTranscript.db
C:\ProgramData\Microsoft\Diagnosis\EventTranscript\EventTranscript.db-wal
C:\ProgramData\Microsoft\Diagnosis\EventTranscript\EventTranscript.db-shm
```

Die Datenbank existiert nur, solange der Viewer aktiviert ist: Beim Deaktivieren wird sie gelöscht. Der Dienst hält
sie im Write-Ahead-Log-Modus (WAL) von SQLite geöffnet; ihre neuesten Ereignisse stehen daher nur in
`EventTranscript.db-wal`, bis SQLite sie in die Datenbankdatei übernimmt. Sichern Sie immer die `-wal`-Datei; die
`-shm`-Datei ist nur ein Index des Logs und wird nicht benötigt. Kopieren Sie die Dateien aus einer
Volumeschattenkopie oder mit einem Sicherungswerkzeug, das gesperrte Dateien liest. Bei Verzeichniseingabe und mit
`auto-parse` wird jede `EventTranscript.db` in beliebiger Tiefe zusammen mit den Dateien daneben gelesen; verwenden
Sie `-f` für eine einzelne Datenbank.

Die Einstellungen stehen in der Registry: `HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Diagnostics\DiagTrack\EventTranscriptKey`
(`EnableEventTranscript` 1, solange der Viewer aktiviert ist) und die Diagnosedatenstufe unter
`HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\DataCollection` (`AllowTelemetry` 3 für optionale
Diagnosedaten). Juntei liest sie nicht.

## Hinweise für die Analyse { #analyst-cautions }

- `Time` ist die Spalte `timestamp` des Ereignisses, ein FILETIME in UTC. In jeder getesteten Datenbank ist das
  derselbe Zeitpunkt wie `time` der Payload. Er stammt jedoch von der Uhr des Telemetrieclients, die von der
  Systemuhr abweichen kann: Auf einer Lab-VM, die angehalten und fortgesetzt worden war, lag jede Ereigniszeit
  4 Tage und 10 Stunden hinter der Systemuhr, weil Windows die Systemuhr nach jedem Fortsetzen vorstellte und die
  Uhr des Telemetrieclients nicht folgte. Vergleichen Sie einige Ereignisse mit anderen Quellen, bevor Sie sich auf
  die Zeiten verlassen. Ein `AppInteractivitySummary`-Ereignis hilft dabei: Seine Zeit ist das Ende seiner
  Aggregation, daher sollte seine `AggregationStartTime` plus `AggregationDurationMS` nahe an der Ereigniszeit
  liegen, und seine `AggregationStartTime` stammte in der Datenbank der Lab-VM von der Systemuhr.
- Standardmäßig bewahrt die Datenbank bis zu 1 GB oder 30 Tage an Ereignissen auf, je nachdem, was zuerst eintritt;
  ältere Ereignisse werden entfernt (laut der Dokumentation von Microsoft zum Diagnosedaten-Viewer; die App kann
  die Grenzen ändern). `TelClientSynthetic.EventTranscriptEnabled_0` zeichnet auf, wann der Viewer aktiviert wurde:
  Auf der Lab-VM war es das erste Ereignis.
- `UserSID` ist bei Systemereignissen leer. Bekannte SIDs werden in `User` benannt; die SID eines lokalen oder
  Domänenkontos wird nicht in einen Namen aufgelöst, weil die Datenbank keinen enthält. `ext.user.localId` und
  `ext.device.localId` der Payload sind Kennungen des Benutzers und des Geräts für die Telemetrie, keine Namen.
- `LoggingBinary` ist das Programm oder die DLL, die das Ereignis protokolliert hat (`svchost_?<dll>?` für einen
  Dienst in `svchost.exe`, ein vollständiger Paketname für eine paketierte App, `?unknown?`, wenn Windows es nicht
  wusste). Es ist nicht immer das Programm, um das es im Ereignis geht: Lesen Sie die Payload.
- Die Tags stammen aus den eigenen Tabellen der Datenbank (`event_tags` und `tag_descriptions`), auf Englisch,
  sofern die Datenbank einen englischen Namen hat.
- Eine Payload wird als das JSON-Objekt beibehalten, das sie ist. Eine Payload, die kein JSON-Objekt oder länger
  als 1 MiB ist, wird als Text beibehalten (bei 1 MiB abgeschnitten) und in `Problems` genannt.
- Die `-wal`-Datei bewahrt ältere Versionen von Seiten auf. Gelöschte Ereignisse, die dort oder im freien
  Speicherplatz erhalten sind, werden mit `Status` `Deleted`, einer Konfidenz und ihrem Fundort wiederhergestellt.
  Kopien von Ereignissen, die noch in der Tabelle stehen, werden nicht ausgegeben; durch Carving gewonnene
  Datensätze ohne Zeit (anhand der Struktur der Tabelle rekonstruiert) werden weggelassen und in den Problemen der
  Datenbank gezählt.

## Mit Juntei parsen { #parse-with-juntei }

```text
Usage: juntei parse-sqlite event-transcript <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Directory to search recursively for EventTranscript.db
  -f, --file <FILE>      File path to EventTranscript.db (its -wal file next to it is read too)

Output:
  -o, --output <FILE>       Save every record to this file
  -t, --output-type <TYPE>  csv (default), json or jsonl
  -C, --clobber             Overwrite the output file when saving
```

```bash
juntei parse-sqlite event-transcript -d EventTranscript -o event-transcript.csv
juntei parse-sqlite event-transcript -f EventTranscript.db -t jsonl \
  | jq 'select(.EventName | test("HistoryJournal")) | {Time, url: .Payload.data.navigationUrl}'
```

CSV ist das Standarddateiformat. Mit `-t csv`, `-t json` oder `-t jsonl` ohne `-o` werden Datensätze auf stdout
ausgegeben. Ohne beide Optionen erscheint nur eine Zusammenfassung. Mit `-C` überschreiben Sie eine vorhandene
Ausgabe. Die Ausgabe wird niemals über die Datenbank oder ihre `-wal`- oder `-shm`-Datei geschrieben, auch nicht
mit `-C`.

Juntei liest die Datenbank ohne SQLite und ohne sie zu verändern und wendet dabei die festgeschriebenen Frames
ihrer `-wal`-Datei so an, wie SQLite es tun würde. Es schreibt einen Datensatz je Zeile von `events_persisted`, mit
Erzeuger, Providergruppe, Tags und Kategorien aus deren Tabellen, danach die wiederhergestellten gelöschten
Ereignisse. Spalten werden anhand ihres Namens gefunden, sodass die Erzeugernamen sowohl von `user_version` 11
(`producer_id_text`) als auch von 12 (`producer_id_name`) gelesen werden und eine Datenbank ohne die
Nachschlagetabellen ihre IDs behält. Aus einer Datenbank werden bis zu 5.000.000 Ereignisse gelesen.

Die Zusammenfassung zählt die Datenbanken (und bei wie vielen eine `-wal`-Datei angewendet wurde), die Ereignisse,
die Ereignisnamen, die Ereignisse je Erzeuger, die Benutzer-SIDs, den Bereich der Ereigniszeiten, die Ereignisse
ohne Zeit, die wiederhergestellten gelöschten Ereignisse, die Zeilen aus nicht festgeschriebenen oder ungültigen
Log-Frames und die Probleme. Eine Datenbank, deren `-wal`-Datei fehlt, nicht lesbar oder beschädigt ist, wird
gemeldet und so weit wie möglich gelesen. Eine Datei namens `EventTranscript.db`, die nicht diese Datenbank ist,
wird gemeldet und übersprungen; die übrigen Datenbanken werden weiterhin gelesen.

## Ausgabefelder { #output-fields }

| Feld | Interpretation |
|---|---|
| `SourceFile` | Die gelesene Datenbank, relativ zum Eingabeverzeichnis, oder bei `-f` ihr Name. |
| `Status` | `Live` bezeichnet vorhandene Zeilen und `Deleted` wiederhergestellte gelöschte Zeilen. `Uncommitted` stammt aus einer Transaktion ohne Commit, `InvalidWAL` aus einem ungültigen Log-Frame. Beide bleiben im Export, zählen aber weder als Löschungen noch als Ereignisse in `super-timeline`. |
| `Time` | Die Zeit des Ereignisses (UTC), aus `timestamp`, nach der Uhr des Telemetrieclients. |
| `EventName`, `EventNameHash` | `full_event_name` (der Name des Providers und der des Ereignisses) und sein Hash, den die Tag-Tabellen verwenden. |
| `Producer`, `ProducerID` | Der Name des Erzeugers aus `producers` (Windows, Microsoft Edge und andere) und seine ID. |
| `ProviderGroupGUID`, `ProviderGroupID` | Die GUID der Providergruppe aus `provider_groups` und ihre ID. |
| `LoggingBinary`, `FriendlyLoggingBinary` | Die Binärdatei, die das Ereignis protokolliert hat, und ihr Anzeigename, ohne die NUL-Zeichen, mit denen manche Zeilen enden. |
| `UserSID`, `User`, `UserSource` | Die SID, die das Ereignis betrifft, wie gespeichert. `User` benennt nur bekannte SIDs (`UserSource` `WellKnownSID`); leer bei jeder anderen SID. |
| `Tags` | Die Datenschutz-Tags des Ereignisses, aus `event_tags` und `tag_descriptions` (in CSV durch `, ` getrennt). Ein Tag ohne Beschreibung behält seine Nummer. |
| `Categories` | Die Kategorien des Ereignisses, aus `event_categories` und `categories`, sofern die Datenbank welche hat. |
| `EventKeywords`, `IsCore`, `CompressedPayloadSize` | Wie gespeichert: die Schlüsselwort-Bits des Ereignisses, ob es ein Kernereignis ist, und die komprimierte Größe der Payload beim Senden. |
| `Payload` | Die JSON-Payload: kompakter JSON-Text in CSV, das Objekt selbst in JSON und JSONL. Text, wenn sie kein JSON-Objekt oder zu lang ist (siehe `Problems`). |
| `RowID` | Die Zeilen-ID des Ereignisses. |
| `OtherColumns` | Nicht interpretierte Spalten der Zeile, die einen Wert haben (`extra1` bis `extra3`). |
| `Confidence`, `RecoveredFrom`, `LostColumns` | Bei einer wiederhergestellten Zeile: wie sicher die Zuordnung zu ihrer Tabelle ist, wo ihr Datensatz gefunden wurde (Seite, Offset, freier Speicherplatz oder ein älterer `-wal`-Frame) und die Spalten, deren Werte verloren gingen. |
| `Problems` | Zeiten, die keine Zeiten sind, IDs, die nicht in ihrer Tabelle stehen, Payloads, die keine JSON-Objekte sind oder abgeschnitten wurden, und Beschädigungen. Nicht unterdrücken. |

Eine Zeit von 0 ergibt ein leeres Feld; eine Zeit, die kein FILETIME nach 1980 ist, wird in ihrem Feld weggelassen
und in `Problems` genannt. JSON und JSONL haben dieselben Felder in derselben Reihenfolge mit typisierten Werten:
Zahlen bleiben Zahlen, fehlende Werte sind `null`. `Tags`, `Categories` und `LostColumns` sind Listen, `Payload` und
`OtherColumns` Objekte. `auto-parse -Z` rechnet `Time` um und lässt die Payload so, wie sie gespeichert ist.

## Verhalten in der Zeitleiste { #timeline-behavior }

`auto-parse` speichert die Datensätze als `SystemInformation/EventTranscript.csv` (bzw. `.json`/`.jsonl`) und fügt
sie der kombinierten Zeitleiste `-j` hinzu. `super-timeline` erzeugt für jedes Ereignis mit Zeit ein
Zeitleistenereignis:

| Feld | Ereignis |
|---|---|
| `Time` | `Diagnostic data event (<event name>)` |

Es ist `recorded_activity`. Der Pfad des Ereignisses ist die protokollierende Binärdatei und sein Benutzer der Name
der bekannten SID, sonst die SID. Die Payload bleibt nur in der geparsten Ausgabe. Ein Ereignis ohne Zeit bleibt in
der geparsten Ausgabe und wird als Ereignis ohne Zeitangabe gezählt.

## Untersuchungsstrategie { #investigation-strategy }

1. Prüfen Sie zuerst die Uhr: Vergleichen Sie die erste und die letzte Ereigniszeit mit dem Zeitpunkt der
   Sicherung und die `AggregationStartTime` eines `AppInteractivitySummary`-Ereignisses mit seiner Ereigniszeit.
2. Filtern Sie `Tags` auf „Browsing History“ und lesen Sie `Payload.data.navigationUrl`, um die Seiten zu sehen,
   die Edge aufgerufen hat.
3. Lesen Sie die `AppInteractivitySummary`-Ereignisse für die Apps im Vordergrund, wie lange und mit wie viel
   Eingabe, und die App-Start-Ereignisse für gestartete Programme.
4. Sehen Sie sich `Tags` mit „Software Setup and Inventory“ an, um installierte, aktualisierte oder entfernte
   Software zu finden.
5. Bestätigen Sie die Ergebnisse mit [Webbrowser](browser.md), [Windows-Zeitachse](activities-cache.md),
   [SRUM](srum.md), [Prefetch](prefetch.md) und Ereignisprotokollen.

## Getestete Versionen { #tested-versions }

- Die öffentliche Datenbank von Plaso: Windows 10 Build 19041, `user_version` 11, 2.526 Ereignisse von Windows und
  Microsoft Edge; die Werte stimmen mit dem Test von Plaso überein.
- Die Datenbank einer Lab-VM: Windows 11 Build 26300, `user_version` 12, mit ihrer `-wal`-Datei. Sechs ihrer
  Ereignisse sind in den Tests enthalten, mit ersetzten Kennungen.
- Synthetische Datenbanken: Tags in zwei Sprachen, Kategorien, Erzeuger und Providergruppen, die ins Leere
  verweisen, Payloads, die kein JSON oder zu lang sind, fehlende Zeiten, gelöschte und nicht festgeschriebene
  Ereignisse, die Ereignistabelle ohne ihre Nachschlagetabellen sowie beschädigte, fehlende und fremde Dateien.

Die Ergebnisse wurden mit einer unabhängigen Lesung durch das Python-Modul `sqlite3` verglichen. Siehe
[Validierung](../resources/validation.md#diagnostic-data).

## Weitere Informationen { #further-details }

- [Microsoft — Übersicht über den Diagnosedaten-Viewer](https://learn.microsoft.com/en-us/windows/privacy/diagnostic-data-viewer-overview)
- [SQLite — Write-Ahead-Logging](https://www.sqlite.org/wal.html)
- [Plaso — EventTranscript-Parser](https://github.com/log2timeline/plaso/blob/main/plaso/parsers/sqlite_plugins/windows_eventtranscript.py)
