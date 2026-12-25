# Protokolle von Fernzugriffstools { #remote-access-tool-logs }

## Was die Protokolle aufzeichnen { #what-the-logs-record }

Fernzugriffstools schreiben eigene Protokolle auf dem Computer, auf dem sie laufen. Angreifer installieren diese Tools
für interaktiven Zugriff und Dateiübertragungen, weil sie signiert und oft zugelassen sind. Ihre Protokolle halten ID,
Namen und Adresse der Gegenstelle fest, wie eine Verbindung genehmigt wurde, wann sie begann und endete, welche
Dateien übertragen und welche Befehle ausgeführt wurden. `parse-file remote-access` liest:

- **AnyDesk:**
  - `connection_trace.txt`: eine Zeile pro Verbindungsanfrage, mit ihrer Richtung, ihrem Ausgang
    (`User` für eine vom lokalen Benutzer angenommene Anfrage, `Passwd` für ein Kennwort, `Token` für eine gespeicherte
    Anmeldung und `REJECTED`) und der AnyDesk-ID der Gegenstelle;
  - `file_transfer_trace.txt`: Beginn und Abschluss jeder Dateiübertragung, mit dem Dateinamen;
  - die Trace-Protokolle (`ad.trace`, `ad_svc.trace` und die Protokolle angepasster Builds): Sitzungsanfragen, ID,
    Adresse, Betriebssystem und Version der Gegenstelle, Authentifizierungsergebnisse, das Ende jeder Sitzung, die
    Ordner, aus denen Dateien gesendet wurden, und die Befehlszeilen, mit denen AnyDesk gestartet wurde.
- **TeamViewer:**
  - `Connections_incoming.txt`: jede beendete eingehende Verbindung, mit ID und Namen der Gegenstelle, Beginn und
    Ende, dem lokalen Benutzer und dem Verbindungstyp;
  - `Connections.txt`: jede ausgehende Verbindung, mit denselben Feldern außer dem Namen;
  - `TeamViewer<version>_Logfile.log`: eingehende und ausgehende Sitzungsanfragen, die Teilnehmer jeder Sitzung, die
    Adresse der Gegenstelle, Dateiübertragungen und das Ende jeder Sitzung.
- **Splashtop Streamer:**
  - `SPLog.txt`: sich verbindende Clients mit ihren Namen und Adressen, Sitzungen, Dateiübertragungen und
    Verbindungstrennungen;
  - `FTCLog.txt`: eine Zeile pro Dateiübertragung, mit der Datei, ihrer Größe, der Richtung, dem Ergebnis sowie Namen
    und Adresse der Gegenstelle.
- **RustDesk:** die Protokolle in seinem Ordner `log`: die Adresse, von der jede Verbindung kam, wie sie
  authentifiziert wurde und warum sie geschlossen wurde.
- **Atera:** die `log.txt` jedes Agent-Pakets. Das Terminal der Konsole
  (`AgentPackageRunCommandInteractive`) schreibt jeden Befehl, den der Techniker ausgeführt hat, den Ordner, in dem er
  lief, und seine Ausgabe.
- **ScreenConnect:** die `user.config` des Clients: die Relay-Hosts, mit denen sich der Client verbunden hat, samt der
  Adresse, in die jeder aufgelöst wurde (`HostToAddressMap`), und der Ordner, aus dem zuletzt Dateien gesendet wurden
  (`SendFilesDirectory`). Sie enthält keine Zeiten.

<span class="evidence-strength">Bestmögliche Schlussfolgerung:</span> Das Tool hat zur aufgezeichneten Zeit eine
Verbindung mit der aufgeführten ID oder Adresse aufgezeichnet, ebenso die protokollierten Übertragungen. Ein
Verbindungsdatensatz zeigt nicht, wer an der Gegenstelle saß oder was während der Sitzung geschah. Gleichen Sie ihn mit
Anmeldungen, Prozesserstellung und Spuren im Dateisystem ab.

## Speicherort und Sicherung { #location-and-collection }

```text
C:\ProgramData\AnyDesk\connection_trace.txt
C:\ProgramData\AnyDesk\file_transfer_trace.txt
C:\ProgramData\AnyDesk\ad_svc.trace
C:\Users\<user>\AppData\Roaming\AnyDesk\ad.trace
C:\Users\<user>\AppData\Roaming\AnyDesk\connection_trace.txt
C:\Program Files\TeamViewer\Connections_incoming.txt
C:\Program Files\TeamViewer\TeamViewer15_Logfile.log
C:\Users\<user>\AppData\Roaming\TeamViewer\Connections.txt
C:\Program Files (x86)\Splashtop\Splashtop Remote\Server\log\SPLog.txt
C:\Program Files (x86)\Splashtop\Splashtop Remote\Server\log\FTCLog.txt
C:\Windows\ServiceProfiles\LocalService\AppData\Roaming\RustDesk\log\server\
C:\Users\<user>\AppData\Roaming\RustDesk\log\
C:\Program Files\ATERA Networks\AteraAgent\Packages\AgentPackageRunCommandInteractive\log.txt
C:\ProgramData\ScreenConnect Client (<id>)\user.config
C:\Windows\SysWOW64\config\systemprofile\AppData\Local\ScreenConnect Client (<id>)\user.config
```

Ein installiertes AnyDesk schreibt seine Dienstdateien in `ProgramData`, eine portable Kopie in das `AppData` des
Benutzers. Angepasste AnyDesk-Builds verwenden Unterordner `ad_<name>`. TeamViewer schreibt
`TeamViewer<version>_Logfile.log` neben das Programm und zusätzlich in das `AppData` des Benutzers, wenn es ohne
Installation läuft. Bei Verzeichniseingabe und mit `auto-parse` werden diese Protokolle anhand ihrer Namen gefunden:
`Connections.txt` nur in einem Ordner `TeamViewer` und die Protokolle von RustDesk nur in einem Ordner `RustDesk`, da
andere Programme dieselben Namen verwenden. Die `log.txt` von Atera wird nur in einem Ordner `AgentPackage<name>`
gelesen und `user.config` nur in einem Ordner `ScreenConnect Client`. Verwenden Sie `-f` für eine einzelne Datei; auch
dann entscheiden ihr Name und ihre Ordner, wie sie gelesen wird.

Die Tools rotieren ihre Protokolle (`ad.trace.old`, `TeamViewer15_Logfile_OLD.log`) und behalten nur die jüngsten.
Sichern Sie die vollständigen Ordner mitsamt den rotierten Kopien. Kumade sammelt die Protokolle von AnyDesk,
TeamViewer, Splashtop und RustDesk standardmäßig. Die optionale Gruppe `--remote-logs` fügt die Paketprotokolle von
Atera hinzu, `--remote-profiles` die `user.config` von ScreenConnect, auch aus Benutzer- und Systemprofilen.

Der Client von ScreenConnect schreibt seine Verbindungen, Befehle und Dateiübertragungen in das
Application-Ereignisprotokoll, nicht in Dateien; lesen Sie sie mit Hayabusa. Ein selbst gehosteter ScreenConnect-Server
speichert seine Sitzungen in `App_Data\Session.db`, die dieser Befehl noch nicht liest.

## Hinweise für die Analyse { #analyst-cautions }

- **Die Uhren unterscheiden sich zwischen Tools und Protokollen.** `TimeZone` gibt an, wie jede `Time` gebildet wurde:
  - `UTC`: Das Tool schreibt UTC. Das tun die Trace-Protokolle von AnyDesk und unter Windows auch die beiden Listen
    von AnyDesk. Die beiden Verbindungslisten von TeamViewer schreiben ebenfalls UTC.
  - Ein Offset wie `+09:00`: Das Protokoll schreibt ihn. RustDesk schreibt ihn in jede Zeile. TeamViewer schreibt den
    Offset des Computers in die `Start:`-Zeilen seines Protokolls: Jede Zeile übernimmt den Offset der vorangehenden
    `Start:`-Zeile; Zeilen, die vor allen diesen Zeilen stehen, übernehmen den Offset der ersten. Eine Zeitumstellung während eines Laufs
    (Sommerzeit) verschiebt die Zeiten bis zur nächsten `Start:`-Zeile um eine Stunde.
  - `Local`: die Ortszeit des Computers, ohne geschriebenen Offset (`FTCLog.txt` von Splashtop, die Protokolle von
    Atera, die Listen von AnyDesk unter Linux und macOS, ein TeamViewer-Protokoll ohne `Start:`-Zeile). `Time` hat
    dann ebenfalls keinen Offset: `super-timeline` verwendet sie nur mit `--assume-offset`.
  - `Local (no year)`: `SPLog.txt` von Splashtop schreibt Monat und Tag ohne Jahr, daher ist `Time` leer.
    `TimeWritten` bewahrt die Zeit wie geschrieben.

  Juntei übernimmt nie eine Zeit aus den eigenen Zeiten der Datei.
- **Atera schreibt Datumsangaben im regionalen Format des Computers**, etwa `2022/12/27` auf einem japanischen und
  `01/09/2022` auf einem französischen Computer. Juntei ermittelt die Reihenfolge von Tag und Monat aus der ganzen
  Datei: Ein Tag größer als 12 macht sie eindeutig. Macht kein Datum sie eindeutig, ist `Time` leer, und `Problems`
  nennt den Grund; lesen Sie `TimeWritten` dann mit den Regionaleinstellungen des Computers.
- **Die Listen von AnyDesk sind minutengenau und lassen fehlgeschlagene Versuche aus.** Unter Windows haben nicht
  akzeptierte Kennwortversuche keine eigene Zeile. Die Versuche (`AuthenticationFailed`) und die Sekunde, in der jede
  Sitzung begann und endete, finden Sie in den Trace-Protokollen.
- **Wessen Adresse ist das?** Die Zeile `Logged in from` von AnyDesk (`RemoteAddress` mit `relay` in `Detail`) gibt
  die Adresse an, von der aus sich die Gegenstelle über das Relay von AnyDesk verbunden hat. Teilen sich beide Computer
  eine öffentliche Adresse, ist sie auf beiden Seiten dieselbe. `External address` (`LocalAddress`) ist die eigene
  öffentliche Adresse dieses Computers. `[address] Incoming connection` ist bei einer direkten Verbindung die Adresse
  der Gegenstelle, oft eine private.
- **Die Richtung gilt aus Sicht der Seite, die das Protokoll geschrieben hat.** In `file_transfer_trace.txt` ist eine
  an diesen Computer gesendete Datei `download` und eine von ihm gesendete Datei `upload`. `Send file` von TeamViewer
  sendet von diesem Computer aus; `Write file` schreibt hier eine empfangene Datei.
- **Die ID der Gegenstelle ist keine Person.** Sie identifiziert eine Installation. Ein Angreifer kann das Tool auf
  jedem beliebigen Computer installieren, und manche Versionen erlauben einem Benutzer, einen Alias festzulegen.
- **Zu den TeamViewer-Teilnehmern gehört auch dieser Computer.** Ein `Participant`, dessen ID diejenige ist, mit der
  TeamViewer angemeldet war, hat sie in `LocalID`, nicht in `RemoteID`.
- **Splashtops Verbindungen von `127.0.0.1`** stammen von seinen eigenen Prozessen und werden bei den Ereignissen
  ausgelassen. Mit `--all-lines` ist trotzdem jede Zeile vorhanden.
- **Nicht jede Meldung ist ein Ereignis.** Juntei meldet die unter `EventType` aufgeführten Meldungen. Die Tools ändern
  ihre Meldungen von Version zu Version: Fügen Sie `--all-lines` hinzu, um jede Zeile zu behalten, und durchsuchen Sie
  `Message`.

## Mit Juntei parsen { #parse-with-juntei }

```text
Usage: juntei parse-file remote-access <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find AnyDesk, TeamViewer, Splashtop and RustDesk logs
  -f, --file <FILE>      Parse one log
  -a, --all-lines        Keep every log line, not only the events

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json, or jsonl
  -C, --clobber             Overwrite an existing output
```

```bash
juntei parse-file remote-access -d evidence/ -o remote-access-logs.csv
juntei parse-file remote-access -d evidence/ -t jsonl \
  | jq 'select(.EventType == "Connection" or .EventType == "FileTransfer")'
juntei parse-file remote-access -f TeamViewer15_Logfile.log --all-lines -o teamviewer.csv
```

CSV ist das Standarddateiformat. Mit `-t csv`, `-t json` oder `-t jsonl` ohne `-o` werden Datensätze auf stdout
ausgegeben. Ohne beide Optionen erscheint nur eine Zusammenfassung: die gezählten Protokolle und Ereignisse sowie die
am häufigsten gesehenen Remote-IDs, Remote-Adressen und Dateien. Mit `-C` überschreiben Sie eine vorhandene Ausgabe.
Die Ausgabe wird niemals über eine der Eingabedateien geschrieben, auch nicht mit `-C`.

Juntei schreibt einen Datensatz pro Ereignis, in Datei- und Zeilenreihenfolge. Mit `--all-lines` wird auch jede andere
Zeile zu einem Datensatz, mit `Line` als `EventType`. Eine Zeile ohne eigene Zeit, etwa der Block, den TeamViewer nach
jeder `Start:`-Zeile schreibt, oder der Rest einer Meldung, die sich über mehrere Zeilen erstreckt, wird an die
`Message` der vorangehenden Zeile angehängt.

Beschädigungen brechen den Lauf nicht ab. Eine Datei, die keine einzige Zeile im Format ihres Protokolls enthält, etwa
ein leeres Protokoll, wird gemeldet und übersprungen. Eine Zeile, deren Datum nicht existiert, behält ihren Datensatz
ohne `Time`, und `Problems` nennt den Grund. Eine Datei, die kein gültiges UTF-8 oder UTF-16 ist, wird mit ersetzten
ungültigen Bytes gelesen, und `Problems` vermerkt dies.

## Ausgabefelder { #output-fields }

| Feld | Interpretation |
|---|---|
| `Time` | Die Zeit des Ereignisses: UTC (RFC 3339, endet auf `Z`), wenn das Tool UTC oder einen Offset schreibt, eine Ortszeit ohne Offset, wenn es keines von beiden schreibt, oder leer, wenn kein vollständiges Datum (`SPLog.txt` von Splashtop) oder überhaupt keine Zeit (`user.config` von ScreenConnect) vorliegt oder sich Tag und Monat nicht unterscheiden lassen (Atera). Die Genauigkeit ist die geschriebene. |
| `EndTime` | Das Ende der Verbindung, bei den Verbindungslisten von TeamViewer (UTC). |
| `TimeWritten` | Datum und Uhrzeit genau so, wie das Protokoll sie schreibt. |
| `TimeZone` | Wie `Time` gebildet wurde: `UTC`, ein geschriebener Offset wie `+09:00`, `Local` oder `Local (no year)`. Bei ungültigem UTC-Versatz bleibt `Time` leer. Siehe `Problems`. |
| `Tool` | `AnyDesk`, `TeamViewer`, `Splashtop`, `RustDesk`, `Atera` oder `ScreenConnect`. |
| `EventType` | `Connection`, `ConnectionRequest`, `ConnectionAccepted`, `SessionRequest`, `SessionStart`, `SessionEnd`, `Participant`, `ParticipantRemoved`, `RemoteID`, `RemoteAddress`, `RemoteInfo`, `LocalID`, `LocalAddress`, `Authentication`, `AuthenticationFailed`, `FileTransfer`, `CommandLine`, `Command`, `CommandOutput`, `WorkingDirectory`, `Setting` oder `Line` mit `--all-lines`. |
| `Direction` | `Incoming` oder `Outgoing`, aus Sicht der Seite, die das Protokoll geschrieben hat, sofern das Protokoll es angibt. |
| `RemoteID` | Die AnyDesk- oder TeamViewer-ID der Gegenstelle. Für `RemoteAddress` verwendet Juntei die unmittelbar vorherige AnyDesk-ID desselben Prozesses und Threads nur einmal. Falls eine Fiber protokolliert wurde, muss auch sie übereinstimmen. |
| `RemoteName` | Der Name der Gegenstelle, wie sie ihn angegeben hat: ein Computername, ein TeamViewer-Kontoname oder ein Splashtop-Anzeigename. Bei ScreenConnect der Relay-Host. |
| `RemoteAddress` | Adresse und Port der Gegenstelle, wie geschrieben. |
| `LocalID` | Die AnyDesk- oder TeamViewer-ID dieses Computers, aus den vorangehenden Zeilen desselben Protokolls. |
| `LocalAddress` | Die öffentliche Adresse dieses Computers, wie AnyDesk sie gesehen hat (`External address`). |
| `LocalUser` | Der Windows-Benutzer, den TeamViewer für eine Verbindung aufgezeichnet hat. |
| `ProfileUser` | Das Profil, in dem das Protokoll liegt: der Ordner oberhalb von `AppData`, etwa `LocalService` für den Dienst von RustDesk. Leer bei Protokollen außerhalb eines Profils. |
| `Authentication` | Wie eine Verbindung genehmigt wurde, wie geschrieben: `User`, `Passwd`, `Token` oder `REJECTED` von AnyDesk, `Authenticated by local user`, `Passphrase not accepted`, `ok` von Splashtop. |
| `ConnectionType` | Der Verbindungstyp von TeamViewer, etwa `RemoteControl` oder `FileTransfer`. |
| `ConnectionID` | Die Verbindungs-GUID von TeamViewer, die Sitzungs-ID von Splashtop oder die Verbindungsnummer von RustDesk (`#7`). |
| `File` | Die Datei oder der Ordner einer Übertragung, der Arbeitsordner von Atera oder `SendFilesDirectory` von ScreenConnect, wie geschrieben. |
| `FileAction` | Was mit ihr geschah, etwa `download start`, `upload finish`, `prepare`, `send`, `write` oder `upload completed`. |
| `Detail` | Der Rest des Ereignisses: das Relay, ein Fingerabdruck, das Betriebssystem oder die Version, der Grund für das Schließen einer Sitzung, Übertragungsmethode und -größe, die Befehlszeile, ein Atera-Befehl oder seine Ausgabe, eine ScreenConnect-Einstellung. |
| `Message` | Der Originaleintrag mit Fortsetzungszeilen. Bei mehreren ScreenConnect-Relays enthält `Setting` den vollständigen XML-Eintrag und jede Zeile vom Typ `RemoteAddress` die jeweilige Zuordnung. |
| `Log` | Welches der Protokolle des Tools: `connection_trace`, `file_transfer_trace`, `trace`, `Connections_incoming`, `Connections`, `Logfile`, `SPLog`, `FTCLog`, `log`, `package log` oder `user.config`. |
| `SourceFile` | Die gelesene Datei, relativ zum Eingabeverzeichnis, oder ihr Name bei `-f`. |
| `Line` | Die Nummer der Zeile in der Datei; bei `user.config` die Zeile, in der die Einstellung beginnt. |
| `Problems` | Ein nicht existierendes Datum, ungültiger Text oder ein Nicht-Unicode-Pfad. Nicht unterdrücken. |

JSON und JSONL behalten dieselben Felder: `Line` ist eine Zahl, `Problems` eine Liste, und leere Werte sind
`null`.

## Verhalten in der Zeitleiste { #timeline-behavior }

`auto-parse` speichert die Datensätze als `LateralMovement/RemoteAccessLogs.csv` (bzw. `.json`/`.jsonl`) und fügt sie
der kombinierten Zeitleiste `-j` hinzu. Mit `-Z` werden UTC-Zeiten in diesem Offset angezeigt; `TimeWritten` und
Ortszeiten bleiben unverändert. `super-timeline` erzeugt aus der `Time` jedes Datensatzes ein Ereignis, beschriftet
mit dem Tool und dem Ereignis, etwa `AnyDesk session request`, und ein zweites aus der `EndTime` einer Verbindung. Eine
Ortszeit ohne Offset wird nur mit `--assume-offset` zu einem Ereignis, und ein Datensatz ohne vollständiges Datum wird
als Datensatz ohne Zeitangabe gezählt.

## Untersuchungsstrategie { #investigation-strategy }

1. Listen Sie die `Connection`-Datensätze auf: die IDs der Gegenstellen, wie jede Anfrage genehmigt wurde
   (`Authentication`) und wann. Eine `Passwd`- oder `Token`-Verbindung brauchte niemanden an der Tastatur.
2. Suchen Sie diese IDs in den Trace-Protokollen und im Protokoll von TeamViewer, um die Adressen zu finden, von denen
   aus sie sich verbunden haben (`RemoteAddress`), sowie den genauen Beginn und das genaue Ende der Sitzung.
3. Listen Sie die `FileTransfer`-Datensätze auf, um eingeschleuste Tools oder abgeflossene Daten zu finden, und
   pivotieren Sie mit den Dateinamen in `$MFT`, das USN-Journal und Defender.
4. Prüfen Sie `CommandLine`-Datensätze auf `--install`, `--set-password` oder `--start-with-win`: Sie deuten auf eine
   unbeaufsichtigte Installation hin. Lesen Sie die `Command`- und `CommandOutput`-Datensätze von Atera, um zu sehen, was
   ausgeführt wurde und was es zurückgab.
5. Verwenden Sie die Relay-Hosts und Adressen von ScreenConnect als Indikatoren: Dieselbe Instanz auf anderen Computern
   weist auf denselben Betreiber hin.
6. Gleichen Sie mit Ereignissen zur Diensterstellung und Anmeldung ab, mit Prefetch und Amcache für den ersten Start
   des Tools sowie mit Firewall- oder Proxyprotokollen für die Adressen.

## Getestete Versionen { #tested-versions }

Die Tests verwenden öffentliche Dateien, deren Ergebnisse andere Tools unabhängig gelesen haben:

- AnyDesk 9.8.3 unter Windows 11 und AnyDesk 8.1.0 unter Ubuntu aus den Labordaten von DLEAPP, abgeglichen mit den
  erwarteten Ergebnissen von DLEAPP.
- TeamViewer 15.50.5 unter Windows 10 aus den Testdateien von plaso, abgeglichen mit den TeamViewer-Parsern von plaso.
  Die Sitzung im Protokoll entspricht, in UTC, Beginn und Ende der eingehenden Verbindung.
- Auszüge aus Protokollen von AnyDesk 7.0 und Splashtop 3.52 aus dem DFIRArtifactMuseum, aus dem Labor von Synacktiv.
- Ein für die Tests im Format von RustDesk geschriebenes RustDesk-Protokoll.
- Für die Tests geschriebene Atera-Befehlsprotokolle aus den Zeilen, die Synacktiv (ein französischer Computer) sowie
  JPCERT/CC und Trend Micro (ein japanischer Computer) veröffentlicht haben, gelesen mit dem Tag bzw. dem Jahr an
  erster Stelle.
- Eine für die Tests geschriebene `user.config` von ScreenConnect; eine öffentliche zum Vergleich wurde nicht gefunden.
- Leere Dateien, Dateien mit anderem Inhalt, Text, der kein gültiges UTF-8 oder UTF-16 ist, und nicht existierende
  Datumsangaben.

Das neuere Protokolllayout von Splashtop und TeamViewer 10 wurden mit Zeilen aus öffentlichen Fachbeiträgen geprüft.
Die Serverdatenbank von ScreenConnect (`Session.db`) wird noch nicht gelesen: Kein öffentliches Beispiel zeigt, wie sie
ihre Zeiten speichert.

## Weitere Informationen { #further-details }

- [Fernzugriff (Benutzerseite)](remote-access.md): die Verbindungen, die ein Benutzer von diesem Computer aus
  hergestellt hat
- [Synacktiv: Legitimate RATs: a comprehensive forensic analysis of the usual suspects](https://www.synacktiv.com/en/publications/legitimate-rats-a-comprehensive-forensic-analysis-of-the-usual-suspects)
- [AnyDesk: Was sind Trace-Dateien?](https://support.anydesk.com/docs/what-are-trace-files)
- [TeamViewer: Protokolldateien finden](https://www.teamviewer.com/en/global/support/knowledge-base/teamviewer-classic/contact-support/find-your-log-files/)
- [AnyDesk-Artefakte in DLEAPP](https://github.com/abrignoni/DLEAPP/blob/main/scripts/artifacts/anyDesk.py)
- [TeamViewer-Parser von plaso](https://github.com/log2timeline/plaso/blob/main/plaso/parsers/text_plugins/teamviewer.py)
- [RustDesk](https://github.com/rustdesk/rustdesk)
- [JPCERT/CC und Trend Micro: Analysis on legit tools abused in human operated ransomware (JSAC 2023)](https://jsac.jpcert.or.jp/archive/2023/pdf/JSAC2023_1_1_yamashige-nakatani-tanaka_en.pdf)
