# Microsoft Defender-Schutzprotokolle { #microsoft-defender-protection-logs }

## Was die Protokolle aufzeichnen { #what-the-logs-record }

Microsoft Defender schreibt neben den Ereignisprotokollen eigene Textprotokolle zur Fehlerbehebung. Sie enthalten oft
noch, was ausgeführt und was gefunden wurde, wenn die Ereignisprotokolle bereits überschrieben oder gelöscht wurden.
`parse-file defender-logs` liest:

- **Schutzprotokolle** (`MPLog-<date>-<time>.log`):
  - die Programme, für die Defender Dateien gescannt hat, mit der Prozess-ID jedes Programms und der Datei, mit der
    Defender am längsten beschäftigt war (`EstimatedImpact`), sowie die Zählwerte eines Prozessscans (`ProcessCounts`);
  - Erkennungen (`DetectionAdd`, `DetectionEvent`), was dagegen unternommen wurde (`DetectionClean`,
    `ThreatAction`), und die Scans, die sie gefunden haben (`ResourceScan`);
  - Befehlszeilen, die Defender gemeldet hat (`Threat`, `Lowfi`), sowie Scans und Erkennungen im Prozessspeicher
    (`EmsScan`, `EmsDetection`);
  - in der Cloud abgefragte Dateien mit ihrem SHA-1 und SHA-256 (`SdnQuery`), Dateien, die der Dateisystemfilter
    blockiert hat oder nicht scannen konnte (`BlockedFile`, `UnsuccessfulScan`), Dateien, deren Urteil Defender nicht
    mehr zwischengespeichert hat (`FilterCachingDisabled`), und die ursprünglichen Namen von Dateien
    (`OriginalFileName`);
  - Telemetrie der Verhaltensüberwachung: ein Prozess mit seiner ID, seinem Image-Pfad, seinem SHA-256 und der
    Verhaltenssignatur, auf die er zutraf (`BmTelemetry`);
  - Pfad- und Prozessausschlüsse (`Exclusion`, `ProcessExclusion`), Einstellungen und Änderungen des Echtzeitschutzes
    (`RtpPerf`, `RtpConfigChange`) sowie die Header der Dienstprotokolle (`LogHeader`).
- **Erkennungsprotokolle** (`MPDetection-<date>-<time>.log`): Starts und Stopps des Dienstes sowie die Versionen von
  Produkt, Engine und Signaturen (`ServiceStarted`, `ServiceStopped`, `Version`).

Die meisten Zeilen dieser Protokolle sind Meldungen von Defender zur Fehlerbehebung. Juntei exportiert die oben
aufgeführten Einträge.

<span class="evidence-strength">Bestmögliche Schlussfolgerung:</span> Defender hat den Eintrag zur aufgezeichneten
Zeit aufgezeichnet. Ein Programm in einem `EstimatedImpact`- oder `BmTelemetry`-Eintrag lief, als Defender für dieses
Programm scannte. Eine Erkennung ist das Urteil des Produkts; sie zeigt nicht, dass die Bedrohung ausgeführt wurde, und
ein Bereinigungseintrag zeigt nicht, dass sie vollständig entfernt wurde.

## Speicherort und Sicherung { #location-and-collection }

```text
C:\ProgramData\Microsoft\Windows Defender\Support\MPLog-<date>-<time>.log
C:\ProgramData\Microsoft\Windows Defender\Support\MPDetection-<date>-<time>.log
```

Bei Verzeichniseingabe und mit `auto-parse` werden die Protokolle anhand ihrer Namen gefunden, in jedem beliebigen
Ordner. Die anderen Dateien von Defender in `Support`, etwa `MpCmdRun.log`, haben andere Formate und werden nicht
gelesen. Defender beginnt mit der Zeit neue Protokolle und behält nur einige davon, daher reichen sie unterschiedlich
weit zurück. Sichern Sie den gesamten Ordner `Support`. Kumade sichert ihn standardmäßig zusammen mit dem übrigen
Defender-Ordner.

Der Erkennungsverlauf und die Quarantäne sind separate Artefakte: siehe
[Defender-Erkennungsverlauf](defender-history.md) und [Defender-Quarantäne](defender-quarantine.md).

## Hinweise für die Analyse { #analyst-cautions }

- **Zeiten.** `TimeZone` gibt an, wie jede `Time` geschrieben wurde:
  - `UTC`: Die Zeile schreibt eine Zeit, die auf `Z` endet, oder eine Zeit mit Offset, die Juntei in UTC umrechnet.
    Neuere Protokolle schreiben Zeiten auch ohne das `Z`: Sie werden als UTC gelesen, wenn sie in einem
    Dienstprotokoll stehen, dessen Header (`Current time: … UTC`) höchstens 60 Sekunden von seiner ersten Zeile mit
    Zeitangabe entfernt ist.
  - `Local`: Die Blöcke für Ressourcenscans und Bedrohungsaktionen schreiben die Ortszeit des Computers, mit dem Monat
    zuerst (`03-10-2022 14:49:22`). `Time` hat dann keinen Offset: `super-timeline` verwendet sie nur mit
    `--assume-offset`.
  - `Unknown`: eine andere Zeit, die ohne ihre Zone geschrieben wurde, etwa die eines Erkennungsprotokolls oder die
    einer Zeile in einem Protokoll, dessen Header nicht zeigt, dass es UTC verwendet.

  Juntei übernimmt nie eine Zeit aus den eigenen Zeiten der Datei.
- **Ein Eintrag der Verhaltensüberwachung wird nach der Erstellung seines Prozesses datiert**, anhand der FILETIME, die
  Defender schreibt (`ProcessCreationTime`). Der Block behält außerdem die Ortszeit, die Defender geschrieben hat
  (`CreationTime` in `Details`).
- **Die Zählwerte eines Prozessscans haben keine eigene Zeit.** `ProcessCounts` übernimmt die Zeit der vorangehenden
  Zeile mit Zeitangabe, also den Beginn des Scans.
- **Ausschlusszeilen führen auch die eigenen Ausschlüsse von Defender auf.** Bei jedem Start des Echtzeitschutzes
  schreibt Defender seine Ausschlüsse, einschließlich der integrierten für seine eigenen Programme und für die
  Windows-Fehlerberichterstattung. Die Zeit einer Ausschlusszeile ist der Zeitpunkt, zu dem Defender sie geschrieben
  hat, nicht der, zu dem der Ausschluss hinzugefügt wurde.
- **Pfade stehen so da, wie Defender sie geschrieben hat**: ein Pfad mit Laufwerksbuchstaben, ein
  `\Device\HarddiskVolume<n>`-Pfad oder ein `\\?\`-Pfad, manchmal mit einem Archivmitglied (`->`).

## Mit Juntei parsen { #parse-with-juntei }

```text
Usage: juntei parse-file defender-logs <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find MPLog-*.log and MPDetection-*.log
  -f, --file <FILE>      Parse one log

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json, or jsonl
  -C, --clobber             Overwrite an existing output
```

```bash
juntei parse-file defender-logs -d evidence/ -o defender-logs.csv
juntei parse-file defender-logs -d evidence/ -t jsonl \
  | jq 'select(.EntryType == "DetectionAdd" or .EntryType == "Threat")'
juntei parse-file defender-logs -f MPLog-20220310-113238.log -o mplog.csv
```

CSV ist das Standarddateiformat. Mit `-t csv`, `-t json` oder `-t jsonl` ohne `-o` werden Datensätze auf stdout
ausgegeben. Ohne beide Optionen erscheint nur eine Zusammenfassung: die gezählten Protokolle und Einträge, die am
häufigsten genannten Bedrohungen und die protokollierten Ausschlüsse. Mit `-C` überschreiben Sie eine vorhandene
Ausgabe. Die Ausgabe wird niemals über eine der Eingabedateien geschrieben, auch nicht mit `-C`.

Juntei schreibt einen Datensatz pro Eintrag, in Datei- und Zeilenreihenfolge. Beschädigungen brechen den Lauf nicht ab.
Ein leeres Protokoll, etwa ein Erkennungsprotokoll, das nur seine Byte Order Mark enthält, wird gemeldet und
übersprungen. Ein abgeschnittener Block oder Text, der kein gültiges UTF-16 oder UTF-8 ist, behält seine Datensätze,
und `Problems` gibt an, was nicht stimmte.

## Ausgabefelder { #output-fields }

| Feld | Interpretation |
|---|---|
| `Time` | Die Zeit des Eintrags: UTC (RFC 3339, endet auf `Z`) oder eine Zeit ohne Offset (`YYYY-MM-DD HH:MM:SS`), wenn das Protokoll seine Zone nicht schreibt. Die Genauigkeit ist die geschriebene. Leer, wenn der Eintrag keine Zeit hat, etwa ein Protokoll des Echtzeitschutzes, das vor dem Start des Schutzes geschrieben wurde (`RTP Start:N/A`). |
| `TimeZone` | `UTC`, `Local` oder `Unknown`. Siehe die Hinweise oben. |
| `Log` | `MPLog` oder `MPDetection`. |
| `EntryType` | `EstimatedImpact`, `ProcessCounts`, `DetectionAdd`, `DetectionEvent`, `DetectionClean`, `ThreatAction`, `ResourceScan`, `Threat`, `Lowfi`, `EmsScan`, `EmsDetection`, `SdnQuery`, `BlockedFile`, `UnsuccessfulScan`, `FilterCachingDisabled`, `OriginalFileName`, `BmTelemetry`, `Exclusion`, `ProcessExclusion`, `RtpPerf`, `RtpConfigChange`, `LogHeader`, `ServiceStarted`, `ServiceStopped` oder `Version`. |
| `ThreatName` | Der Bedrohungs- oder Signaturname, etwa `Trojan:BAT/Vigorf.A`. |
| `Process` | Der Prozess: das Programm, für das Defender gescannt hat, der Prozess, der eine blockierte Datei geöffnet hat, der im Speicher gescannte Prozess oder der Image-Pfad eines Eintrags der Verhaltensüberwachung. |
| `ProcessID` | Die Prozess-ID, die Defender geschrieben hat. |
| `Path` | Die Datei, um die es im Eintrag geht: die erkannte, gescannte, blockierte, abgefragte oder ausgeschlossene Datei. |
| `CommandLine` | Die Befehlszeile eines `Threat`- oder `Lowfi`-Eintrags. Bei einem Erkennungsziel mit `CmdLine:` steht hier auch der Befehl bis zur optionalen Markierung `;internalCmdLine:`. Das vollständige Ziel bleibt in `Details` erhalten. |
| `SHA1` | Der SHA-1 einer Datei: der einer Cloud-Abfrage oder der Datei, auf die eine Bedrohungsaktion angewendet wurde. |
| `SHA256` | Der SHA-256 einer Datei: der einer Cloud-Abfrage oder des Images eines Eintrags der Verhaltensüberwachung. |
| `Action` | Was unternommen wurde, etwa `MP_THREAT_ACTION_QUARANTINE` oder `quarantine`. |
| `Details` | Jeder andere Wert, unter der Bezeichnung, die Defender geschrieben hat, in der geschriebenen Reihenfolge (`Label: value; …` in CSV). In JSON ein Objekt dieser Werte; eine mehrfach geschriebene Bezeichnung, etwa die Ressourcen eines Blocks, hat alle ihre Werte in einer Liste. |
| `SourceFile` | Die gelesene Datei, relativ zum Eingabeverzeichnis, oder ihr Name bei `-f`. |
| `Line` | Die Zeile, in der der Eintrag beginnt. |
| `Problems` | Ein abgeschnittener Block, ungültiger Text oder ein Nicht-Unicode-Pfad. Nicht unterdrücken. |

Ein Wert, der eine eigene Spalte hat, wird in `Details` nicht wiederholt. Schreibt ein Eintrag eine Bezeichnung
mehrmals, steht der erste Wert in der Spalte, und die anderen bleiben in `Details`. JSON und JSONL behalten dieselben
Felder: `Line` ist eine Zahl, `Problems` eine Liste, und leere Werte sind `null`.

## Verhalten in der Zeitleiste { #timeline-behavior }

`auto-parse` speichert die Datensätze als `SecurityProducts/DefenderLogs.csv` (bzw. `.json`/`.jsonl`) und fügt sie
der kombinierten Zeitleiste `-j` hinzu. Mit `-Z` werden UTC-Zeiten in diesem Offset angezeigt; Ortszeiten und
unbekannte Zeiten bleiben unverändert. `super-timeline` erzeugt aus der `Time` jedes Datensatzes ein Ereignis,
beschriftet mit dem, was Defender aufgezeichnet hat, etwa `Defender detection added`,
`Defender scanned files for a process` oder `Process created (Defender behavior monitoring)`. Eine Zeit ohne Offset
wird nur mit `--assume-offset` zu einem Ereignis.

## Untersuchungsstrategie { #investigation-strategy }

1. Listen Sie die Erkennungen (`DetectionAdd`, `DetectionEvent`), ihre Bedrohungen und Pfade sowie das, was dagegen
   unternommen wurde (`DetectionClean`, `ThreatAction`), auf. Vergleichen Sie sie mit dem
   [Erkennungsverlauf](defender-history.md): Die Protokolle können Erkennungen bewahren, deren Verlaufsdateien
   verschwunden sind.
2. Lesen Sie die Befehlszeilen von `Threat` und `Lowfi`: Defender meldet verdächtige Befehlszeilen, etwa zum Auslesen
   von Anmeldeinformationen oder zum Einrichten einer geplanten Aufgabe. Eine Meldung mit geringer Zuverlässigkeit
   (`Lowfi`) blockiert nichts.
3. Listen Sie die Programme in `EstimatedImpact`- und `BmTelemetry`-Einträgen auf: Jedes lief zu diesem Zeitpunkt, mit
   seiner Prozess-ID. Suchen Sie nach Tools, die keine anderen Spuren hinterlassen haben.
4. Verwenden Sie die SHA-1- und SHA-256-Werte von `SdnQuery`- und `BmTelemetry`-Einträgen als Indikatoren, und
   durchsuchen Sie die Protokolle anderer Computer danach.
5. Prüfen Sie `Exclusion`- und `ProcessExclusion`-Einträge auf Pfade, die nicht zu Defender selbst gehören: Ein
   Ausschluss, den ein Angreifer hinzugefügt hat, verhindert, dass seine Tools gescannt werden.
6. Gleichen Sie die Ergebnisse mit den Ereignisprotokollen von Defender, Prefetch, Amcache und dem USN-Journal ab.

## Getestete Versionen { #tested-versions }

Die Tests verwenden öffentliche Dateien und zählen die Einträge im eigenen Text der Protokolle:

- Schutzprotokolle von Windows 10 und Windows Server 2022 nach Läufen von APT Simulator sowie die Protokolle des CTF
  von Belkasoft, aus dem DFIRArtifactMuseum. Der Parser liest aus den drei Schutzprotokollen jede Zeile, die
  `mplog_parser` von Intrinsec liest, und dazu die Einträge, die dieser auslässt (nummerierte `DETECTION_ADD#1`-Zeilen,
  Erkennungsereignisse anderer Quellen, weitere fehlgeschlagene Scans und EMS-Scans).
- Ein Erkennungsprotokoll aus demselben CTF und ein leeres.
- Ein für die Tests des Parsers geschriebenes Schutzprotokoll in den Zeilenformen, die CrowdStrike, Intrinsec und
  artefacts.help dokumentieren, mit den Einträgen, die den öffentlichen Protokollen fehlen.
- Abgeschnittene Blöcke, ein überzähliges letztes Byte in UTF-16 und andere Dateien im Ordner `Support`.

## Weitere Informationen { #further-details }

- [Defender-Erkennungsverlauf](defender-history.md): eine Datei für jede Erkennung
- [Defender-Quarantäne](defender-quarantine.md): die unter Quarantäne gestellten Dateien
- [CrowdStrike: How to Use Microsoft Protection Logging for Forensic Investigations](https://www.crowdstrike.com/en-us/blog/how-to-use-microsoft-protection-logging-for-forensic-investigations/)
- [mplog_parser von Intrinsec](https://github.com/Intrinsec/mplog_parser)
- [ys-defender-history-parser](https://github.com/Yamato-Security/ys-defender-history-parser)
