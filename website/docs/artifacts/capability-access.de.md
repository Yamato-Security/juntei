# Capability Access Manager (CapabilityAccessManager.db) { #capability-access-manager-capabilityaccessmanagerdb }

## Was die Datenbanken aufzeichnen { #what-the-databases-record }

Die Datenschutzeinstellungen von Windows legen fest, welche Apps die Kamera, das Mikrofon, den Standort und andere
sensible Funktionen verwenden dürfen. Der Dienst Capability Access Manager (`camsvc`) setzt sie durch und zeichnet
in aktuellen Versionen von Windows 11 jede Verwendung in einer SQLite-Datenbank auf:

- **`CapabilityAccessManager.db`** enthält eine Zeile je Verwendung einer Funktion: durch eine paketierte App
  (`PackagedUsageHistory`, mit ihrem Paketfamiliennamen) oder durch ein Desktopprogramm
  (`NonPackagedUsageHistory`, mit seinem Pfad, seiner Dateibeschreibung und dem SHA-1 der Datei), jeweils mit der
  SID des Benutzers sowie der Start- und Stoppzeit. Außerdem enthält sie die Programme, die eine Funktion
  angefordert haben, während sie für alle ausgeschaltet war (`NonPackagedGlobalPromptHistory`,
  `PackagedGlobalPromptHistory`), und die Datei- und Programm-IDs, die zu jedem Programmpfad beobachtet wurden
  (`NonPackagedIdentityRelationship`). Alle übrigen Werte stehen in Nachschlagetabellen (`Capabilities`,
  `BinaryFullPaths`, `Users`, `AppNames` und weitere), und die Zeilen enthalten nur deren IDs.
- **`CapabilityConsentStorage.db`** enthält die Datenschutzeinstellungen: den Schalter für den gesamten Computer
  (`SystemGlobal`), den Schalter jedes Benutzers (`UserGlobal`), den Schalter jedes Benutzers für Desktop-Apps
  (`ClassicGlobal`) und die Einstellung jedes Benutzers für jede paketierte App (`App`).

Auf einer Lab-VM (Windows 11 Build 26300) schrieb Windows eine Nutzungszeile erst, als die Verwendung endete, und
zwar eine Zeile je Verwendung: Ein Programm, das den Standort zweimal verwendete, erhielt zwei Zeilen. Eine
Verwendung, die beim Kopieren der Datenbank noch andauerte, steht nicht darin.

<span class="evidence-strength">Bestmögliche Schlussfolgerung:</span> Das Programm unter diesem Pfad oder die
paketierte App hat die Funktion zwischen der Start- und der Stoppzeit unter der SID des Benutzers verwendet. Die
Zeile sagt nicht, was das Programm mit Kamera, Mikrofon oder Standort getan hat, und auch nicht, wer an der Tastatur
saß.

### Die ConsentStore-Schlüssel der Registry { #the-registrys-consentstore-keys }

Dieselben Einstellungen stehen in der Registry unter
`Software\Microsoft\Windows\CurrentVersion\CapabilityAccessManager\ConsentStore\<capability>`: in `HKLM` für den
gesamten Computer und in der `NTUSER.DAT` jedes Benutzers für dessen Schalter, mit einem Unterschlüssel `NonPackaged`
für Desktop-Apps und einem Unterschlüssel je Paketfamilie. Ihr `Value` ist `Allow`, `Deny` oder `Prompt`,
entsprechend den Werten 1, 2 und 3 der Datenbank. Bevor es die Datenbank gab, bewahrte Windows dort nur die letzte
Verwendung jeder App auf, als FILETIMEs in den Werten `LastUsedTimeStart` und `LastUsedTimeStop` eines
Unterschlüssels je Paketfamilie oder je Pfad eines Desktopprogramms (`#` statt `\`).

`parse-sqlite capability-access` liest die `ConsentStore`-Schlüssel nicht. Lesen Sie sie mit
[`parse-registry read`](registry.md):

```bash
juntei parse-registry read -f NTUSER.DAT --key-regex 'CapabilityAccessManager\\ConsentStore' \
  --qword-as-filetime -o consentstore.csv
```

## Speicherort und Sicherung { #location-and-collection }

```text
C:\ProgramData\Microsoft\Windows\CapabilityAccessManager\CapabilityAccessManager.db
C:\ProgramData\Microsoft\Windows\CapabilityAccessManager\CapabilityAccessManager.db-wal
C:\ProgramData\Microsoft\Windows\CapabilityAccessManager\CapabilityAccessManager.db-shm
C:\ProgramData\Microsoft\Windows\CapabilityAccessManager\CapabilityConsentStorage.db
C:\ProgramData\Microsoft\Windows\CapabilityAccessManager\CapabilityConsentStorage.db-wal
C:\ProgramData\Microsoft\Windows\CapabilityAccessManager\CapabilityConsentStorage.db-shm
```

Ein einziges Datenbankpaar enthält alle Benutzer des Computers. Beide Datenbanken laufen im Write-Ahead-Log-Modus
(WAL) von SQLite, und der Dienst hält sie geöffnet. Auf der Lab-VM stand jede Zeile des Tests nur in
`CapabilityAccessManager.db-wal`: Ohne diese Datei hatte die Datenbankdatei leere Tabellen. Sichern Sie immer die
`-wal`-Dateien; die `-shm`-Dateien sind nur ein Index des Logs und werden nicht benötigt. Weil der Dienst die Dateien
geöffnet hält, kopieren Sie sie aus einer Volumeschattenkopie oder mit einem Sicherungswerkzeug, das gesperrte
Dateien liest. Bei Verzeichniseingabe und mit `auto-parse` werden beide Datenbanken in beliebiger Tiefe zusammen mit
den Dateien daneben gelesen; verwenden Sie `-f` für eine einzelne Datenbank.

## Hinweise für die Analyse { #analyst-cautions }

- Die Zeiten sind FILETIMEs in UTC. `StartTime` ist der Beginn der Verwendung und `StopTime` ihr Ende;
  `DurationSeconds` ist die Differenz. Ein Ende vor dem Beginn wird beibehalten und in `Problems` genannt.
- Eine Zeile wird geschrieben, wenn die Verwendung endet. Ein Programm, das bei der Sicherung des Computers noch
  aufnahm, hat für diese Verwendung keine Zeile, und ein Programm, das abrupt beendet wurde, möglicherweise auch
  nicht.
- `AccessBlocked` 1 kennzeichnet eine Verwendung, die die Einstellungen blockiert haben: Eine solche Zeile hat in
  den Tests nur eine Stoppzeit und keine Dauer.
- Eine Verwendung als SYSTEM, etwa durch einen Dienst, hat in der Datenbank der Lab-VM `UserSid` 0; ihr Datensatz
  hat daher keine Benutzer-SID. Der Name eines Dienstes steht in `ServiceName`, sofern Windows einen geschrieben hat.
  Bekannte SIDs werden in `User` benannt; die SID eines lokalen oder Domänenkontos wird nicht in einen Namen
  aufgelöst, weil die Datenbank keinen enthält.
- `AppName` ist die Dateibeschreibung des Programms, wie Windows sie aus der Datei gelesen hat; in einer
  umbenannten oder gefälschten Datei kann sie verändert sein. `SHA1` (aus `FileID`) identifiziert die ausgeführte
  Datei.
- Eine globale Abfragezeile bedeutet, dass das Programm die Funktion angefordert hat, während sie für alle
  ausgeschaltet war. Auf der Lab-VM schrieb eine Anforderung, während der Standort für den gesamten Computer
  ausgeschaltet war, eine Zeile ohne `ShownTime`: Es wurde keine Abfrage angezeigt.
- Wurde Desktop-Apps der Zugriff verweigert, hielt das ein Programm nicht davon ab, die Funktion anzufordern: Auf
  der Lab-VM schrieb die Anforderung nur die Zeichenfolgen des Programms in die Nachschlagetabellen, ohne Nutzungs-
  oder Abfragezeile.
- `Label`, `Context`, `AccessGUID` und `ProgramID` werden so beibehalten, wie sie gespeichert sind. Ihre Bedeutung
  ist nicht dokumentiert; bei den Verwendungen auf der Lab-VM waren sie 0. `ProgramID` hat die Form der Programm-IDs
  von Amcache.
- Die Tabellen, deren Name auf `WithConsentID` und `ShowGlobalPrompts` endet, waren auf der Lab-VM leer: Ihre Werte
  werden als Zahlen beibehalten, ohne Geltungsbereich oder Einstellungsnamen.
- Die `-wal`-Datei bewahrt ältere Versionen von Seiten auf. Gelöschte Zeilen, die dort oder im freien Speicherplatz
  erhalten sind, werden mit `Status` `Deleted`, einer Konfidenz und ihrem Fundort wiederhergestellt. Frühere
  Versionen von Zeilen, die noch in den Tabellen stehen, etwa eine Einstellung vor ihrer Änderung, werden nicht
  ausgegeben. Durch Carving gewonnene Datensätze, deren Werte die Tabelle nicht aufnehmen kann (anhand der Struktur
  der Tabelle rekonstruiert), werden weggelassen und in den Problemen der Datenbank gezählt.

## Mit Juntei parsen { #parse-with-juntei }

```text
Usage: juntei parse-sqlite capability-access <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Directory to search recursively for CapabilityAccessManager.db and
                         CapabilityConsentStorage.db
  -f, --file <FILE>      File path to one of the databases (its -wal file next to it is read too)

Output:
  -o, --output <FILE>       Save every record to this file
  -t, --output-type <TYPE>  csv (default), json or jsonl
  -C, --clobber             Overwrite the output file when saving
```

```bash
juntei parse-sqlite capability-access -d CapabilityAccessManager -o capability-access.csv
juntei parse-sqlite capability-access -f CapabilityAccessManager.db -t jsonl \
  | jq 'select(.RecordType == "Usage") | {StartTime, StopTime, Capability, BinaryPath, PackageFamilyName, UserSID}'
```

CSV ist das Standarddateiformat. Mit `-t csv`, `-t json` oder `-t jsonl` ohne `-o` werden Datensätze auf stdout
ausgegeben. Ohne beide Optionen erscheint nur eine Zusammenfassung. Mit `-C` überschreiben Sie eine vorhandene
Ausgabe. Die Ausgabe wird niemals über die Datenbanken oder ihre `-wal`- oder `-shm`-Dateien geschrieben, auch
nicht mit `-C`.

Juntei liest die Datenbanken ohne SQLite und ohne sie zu verändern und wendet dabei die festgeschriebenen Frames
jeder `-wal`-Datei so an, wie SQLite es tun würde. Es schreibt einen Datensatz je Nutzungs-, Abfrage- und
Identitätszeile sowie je Einstellung, wobei jede ID durch den Wert aus ihrer Nachschlagetabelle ersetzt wird,
danach die wiederhergestellten gelöschten Zeilen. Tabellen und Spalten werden anhand ihres Namens gefunden, sodass
auch das ältere Schema (ohne die Spalten `Context` und `BinaryName` und ohne die Tabellen
`PackagedGlobalPromptHistory` und `BinaryNames`) gelesen wird; Spalten, die Juntei nicht interpretiert, behalten
ihre Werte in `OtherColumns`.

Die Zusammenfassung zählt die Datenbanken (und bei wie vielen eine `-wal`-Datei angewendet wurde), die
Verwendungen, die Verwendungen je Funktion, die Apps und Programme, die Benutzer-SIDs, die blockierten Verwendungen,
den Bereich der Nutzungszeiten, die Abfrage- und Identitätszeilen, die Einstellungen, die wiederhergestellten
gelöschten Zeilen, die Zeilen aus nicht festgeschriebenen oder ungültigen Log-Frames und die Probleme. Eine
Datenbank, deren `-wal`-Datei fehlt, nicht lesbar oder beschädigt ist, wird gemeldet und so weit wie möglich
gelesen. Eine Datei mit einem dieser Namen, die keine dieser Datenbanken ist, wird gemeldet und übersprungen; die
übrigen werden weiterhin gelesen.

## Ausgabefelder { #output-fields }

| Feld | Interpretation |
|---|---|
| `SourceFile` | Die gelesene Datenbank, relativ zum Eingabeverzeichnis, oder bei `-f` ihr Name. |
| `RecordType` | `Usage` (eine Verwendung einer Funktion), `GlobalPrompt` (eine Anforderung, während die Funktion für alle ausgeschaltet war), `Identity` (die Datei- und Programm-IDs eines Programmpfads) oder `Consent` (eine Datenschutzeinstellung). |
| `Table` | Die Tabelle, in der die Zeile steht. |
| `Status` | `Live` bezeichnet vorhandene Zeilen und `Deleted` wiederhergestellte gelöschte Zeilen. `Uncommitted` stammt aus einer Transaktion ohne Commit, `InvalidWAL` aus einem ungültigen Log-Frame. Beide bleiben im Export, zählen aber weder als Löschungen noch als Ereignisse in `super-timeline`. |
| `StartTime`, `StopTime` | Wann die Verwendung begann und endete (UTC), aus `LastUsedTimeStart` und `LastUsedTimeStop`. Leer bei 0. |
| `DurationSeconds` | `StopTime` minus `StartTime` in Sekunden, wenn beide gesetzt sind und das Ende nicht vor dem Beginn liegt. |
| `ShownTime` | `ShownTime` einer Abfragezeile (UTC): wann die Abfrage angezeigt wurde. Leer bei 0 (es wurde keine Abfrage angezeigt). |
| `LastObservedTime` | `LastObservedTime` einer Identitätszeile (UTC). |
| `Capability` | Die Funktion, wie Windows sie benennt: `webcam`, `microphone`, `location`, `humanPresence`, `systemAIModels` und weitere. |
| `AppType` | `Packaged` (eine paketierte App) oder `NonPackaged` (ein Desktopprogramm). |
| `PackageFamilyName` | Der Paketfamilienname einer paketierten App. |
| `BinaryPath`, `BinaryName` | Der vollständige Pfad eines Desktopprogramms; der Dateiname des Programms in einer Abfragezeile. |
| `AppName` | Der Name der App: die Dateibeschreibung eines Desktopprogramms, der Anzeigename einer paketierten App. |
| `ServiceName` | Der Dienst, der die Funktion verwendet hat, sofern Windows einen geschrieben hat. |
| `UserSID`, `User`, `UserSource` | Die SID des Benutzers, wie gespeichert. `User` benennt nur bekannte SIDs (`UserSource` `WellKnownSID`); leer bei jeder anderen SID. |
| `AccessBlocked` | 1, wenn die Einstellungen die Verwendung blockiert haben, sonst 0. |
| `Scope`, `Setting`, `SettingValue` | Der Geltungsbereich einer Einstellung (`System`, `User`, `DesktopApps` für alle Desktop-Apps des Benutzers, `App` für eine paketierte App), ihr Name (`Allow`, `Deny`, `Prompt`) und ihre Nummer. Andere Nummern haben keinen Namen. |
| `ConsentID` | Die Consent-ID einer Zeile der `WithConsentID`-Tabellen. |
| `FileID`, `SHA1` | Die ID der Programmdatei (`0000` gefolgt vom SHA-1 der Datei) und dieser SHA-1. |
| `ProgramID`, `AccessGUID`, `Label`, `Context` | Wie gespeichert; bei den ID-Spalten leer bei 0. |
| `RowID` | Die ID der Zeile in ihrer Tabelle. Die Einstellungstabellen haben keine Zeilen-ID. |
| `OtherColumns` | Nicht interpretierte Spalten der Zeile mit ihren Werten. |
| `Confidence`, `RecoveredFrom`, `LostColumns` | Bei einer wiederhergestellten Zeile: wie sicher die Zuordnung zu ihrer Tabelle ist, wo ihr Datensatz gefunden wurde (Seite, Offset, freier Speicherplatz oder ein älterer `-wal`-Frame) und die Spalten, deren Werte verloren gingen. |
| `Problems` | IDs, die nicht in ihrer Nachschlagetabelle stehen, Zeiten, die keine Zeiten sind, ein Ende vor dem Beginn und Beschädigungen. Nicht unterdrücken. |

Eine Zeit, die kein FILETIME nach 1980 ist, wird in ihrem Feld weggelassen und in `Problems` genannt. JSON und
JSONL haben dieselben Felder in derselben Reihenfolge mit typisierten Werten: Zahlen bleiben Zahlen, fehlende Werte
sind `null`. `OtherColumns` ist ein Objekt und `LostColumns` eine Liste.

## Verhalten in der Zeitleiste { #timeline-behavior }

`auto-parse` speichert die Datensätze als `ProcessExecution/CapabilityAccess.csv` (bzw. `.json`/`.jsonl`) und fügt
sie der kombinierten Zeitleiste `-j` hinzu. `super-timeline` erzeugt ein Ereignis je Zeit einer Verwendung:

| Feld | Ereignis |
|---|---|
| `StartTime` | `Capability use started (<capability>)` |
| `StopTime` | `Capability use stopped (<capability>)` |

Beide sind `recorded_activity`. Der Pfad des Ereignisses ist der Programmpfad, sonst der Paketfamilienname, und sein
Benutzer der Name der bekannten SID, sonst die SID. Abfrage-, Identitäts- und Einstellungsdatensätze bleiben nur in
der geparsten Ausgabe.

## Untersuchungsstrategie { #investigation-strategy }

1. Filtern Sie `RecordType` auf `Usage` und sortieren Sie nach `StartTime`: Welche Programme haben während des
   Vorfalls Kamera, Mikrofon oder Standort verwendet, wie lange und unter welcher SID?
2. Suchen Sie nach Desktopprogrammen in ungewöhnlichen Ordnern (`Users\<name>\AppData`, `ProgramData`, `Temp`) und
   nach Fernzugriffstools, die Mikrofon oder Kamera verwenden. Gleichen Sie `SHA1` mit Amcache und bekannten Dateien
   ab.
3. Lesen Sie die `Consent`-Datensätze für die Einstellungen zum Zeitpunkt der Sicherung und die
   `GlobalPrompt`-Datensätze für Programme, die eine Funktion angefordert haben, während der Zugriff ausgeschaltet
   war.
4. Sehen Sie sich Zeilen mit `Status` `Deleted` an: ältere Verwendungen, die Windows aus den Tabellen entfernt hat.
5. Bestätigen Sie die Ergebnisse mit [Prefetch](prefetch.md), [BAM](bam.md), [Amcache](amcache.md),
   [SRUM](srum.md) und Prozesserstellungsereignissen.

## Getestete Versionen { #tested-versions }

- Die Datenbanken einer Lab-VM mit Windows 11 Build 26300 (Schemaversionen 1538 und 257): Verwendungen des
  Standorts durch PowerShell und ein Testprogramm als Benutzer und als SYSTEM, eine Anforderung, während der
  Standort ausgeschaltet war, und 14 Einstellungen, die mit den `ConsentStore`-Schlüsseln der Registry abgeglichen
  wurden. Die Zeilen sind in den Tabellendefinitionen der VM nachgebildet und stehen, wie auf der VM, alle in den
  `-wal`-Dateien.
- Synthetische Datenbanken: jede Tabelle, paketierte Apps, Verweise ins Leere, eine blockierte Verwendung, die
  Verwendung durch einen Dienst, gelöschte und nicht festgeschriebene Zeilen, das ältere Schema (1537) sowie
  beschädigte, fehlende und fremde Dateien.
- Die Testdatenbank von dissect.target (Verwendungen durch Edge und den Audiorekorder), lokal verwendet: Die Werte
  stimmen mit seinem Test überein.

Die Ergebnisse wurden mit einer unabhängigen Lesung durch das Python-Modul `sqlite3` verglichen. Siehe
[Validierung](../resources/validation.md#capability-access-manager).

## Weitere Informationen { #further-details }

- [Microsoft — Richtlinien-CSP: Privacy (die App-Zugriffseinstellungen je Funktion)](https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-privacy)
- [SQLite — Write-Ahead-Logging](https://www.sqlite.org/wal.html)
- [dissect.target — Plugin für den Capability Access Manager](https://github.com/fox-it/dissect.target/blob/main/dissect/target/plugins/os/windows/cam.py)
