# Protokolle des Programmkompatibilitäts-Assistenten { #program-compatibility-assistant-logs }

## Was die Protokolle aufzeichnen { #what-the-logs-record }

Der Dienst des Programmkompatibilitäts-Assistenten (PCA) (`PcaSvc`) überwacht Programme auf Kompatibilitätsprobleme.
Seit Windows 11 22H2 führt er außerdem drei Textdateien. `parse-file pca` liest:

- **`PcaAppLaunchDic.txt`**: eine Zeile pro Programm, mit dem vollständigen Pfad und dem Zeitpunkt, zu dem das
  Programm zuletzt gestartet wurde (`LastLaunch`). Wird ein Programm erneut ausgeführt, wird seine Zeile aktualisiert.
  In den Tests von Sygnia wurden Starts vom Desktop und aus den Fenstern anderer Programme (Explorer, die Downloadseite
  eines Browsers, 7-Zip) erfasst, auch über RDP, nicht aber Starts von der Befehlszeile, durch eine geplante Aufgabe
  oder mit PsExec.
- **`PcaGeneralDb0.txt` und `PcaGeneralDb1.txt`**: eine Zeile pro Kompatibilitätsereignis, mit seiner Zeit, einem
  Datensatztyp, dem Pfad des Programms, Beschreibung, Hersteller und Version der Datei, ihrer Programm-ID und einer
  Meldung. Sygnia hat vier Datensatztypen identifiziert:
  - `0`, ein Installationsprogramm, das fehlgeschlagen ist oder während der Installation beendet wurde
    (`InstallerFailed`);
  - `1`, ein Treiber, den Windows blockiert hat (`DriverBlocked`), mit einem Grund wie `BlockReasonHvci`;
  - `2`, ein Programm, das mit einem Exit-Code ungleich null beendet wurde (`AbnormalExit`), mit dem Code;
  - `3`, ein Aufruf eines PCA-Resolvers (`PcaResolve`), mit seinem Namen und Ergebnis.

<span class="evidence-strength">Bestmögliche Schlussfolgerung:</span> Das Programm unter dem aufgezeichneten Pfad
wurde zur aufgezeichneten Zeit gestartet (`LastLaunch`) oder lief und wurde mit dem aufgezeichneten Code beendet
(`AbnormalExit`). Eine Startzeit ist nur der letzte Start, den die Startliste aufgezeichnet hat. Fehlende Einträge
zeigen nicht, dass ein Programm nie lief.

## Speicherort und Sicherung { #location-and-collection }

```text
C:\Windows\appcompat\pca\PcaAppLaunchDic.txt
C:\Windows\appcompat\pca\PcaGeneralDb0.txt
C:\Windows\appcompat\pca\PcaGeneralDb1.txt
```

Bei Verzeichniseingabe und mit `auto-parse` werden die Dateien anhand ihrer Namen gefunden, in jedem Ordner. Windows
schreibt in eine allgemeine Datenbank, bis sie etwa 2 MB erreicht, leert dann die andere und schreibt dort weiter,
sodass zwischen 2 und 4 MB an Ereignissen erhalten bleiben. Sichern Sie den gesamten Ordner `pca`. Kumade sammelt ihn
standardmäßig.

Die Registrierungsdaten des Programmkompatibilitäts-Assistenten (`Compatibility Assistant\Store`) sind ein eigenes
Artefakt: siehe [Anwendungskompatibilität](appcompat.md).

## Hinweise für die Analyse { #analyst-cautions }

- **Die Zeiten sind UTC.** Sygnia stellte fest, dass die Zeiten der Startliste UTC sind. Die allgemeinen Datenbanken
  verwenden dieselbe Uhr: Auf der öffentlichen Test-VM liegt der letzte Start von MusicBee bei 16:07:48.304 und der
  dadurch ausgelöste PCA-Resolve-Datensatz bei 16:07:48.536.
- **Nur manche Starts werden aufgezeichnet.** Ein Programm, das von der Befehlszeile, durch ein Skript, einen Dienst,
  eine geplante Aufgabe oder remote gestartet wird, hinterlässt keine Startzeile. Auf der öffentlichen Test-VM hat
  FreeFileSync abnormale Beendigungen nach seinem letzten aufgezeichneten Start: Es lief erneut auf eine Weise, die die
  Startliste nicht aufgezeichnet hat.
- **Eine Startzeile kann ihre Zeit verlieren.** Windows schreibt die Startliste in der ANSI-Codepage (CP-1252) und
  schneidet eine Zeile am ersten Zeichen ab, das darin nicht vorkommt, etwa einem kyrillischen oder japanischen
  Buchstaben. Der Teilpfad bleibt ohne `Time` erhalten, und `Problems` nennt den Grund. Sygnia stellte außerdem fest,
  dass Windows danach keine neuen Programme mehr in die Datei aufnimmt.
- **Die allgemeinen Datenbanken verändern Pfade.** Ihre Pfade sind kleingeschrieben, der Laufwerksbuchstabe ist
  entfernt, Ordner sind oft durch Variablen wie `%programfiles%` und `%USERPROFILE%` ersetzt, und der Benutzername ist
  ersetzt (`%USERNAME%` oder `x`-Zeichen nach `\users\`). Gleichen Sie sie anhand ihrer Enden mit der Startliste und
  anderen Artefakten ab.
- **`ProgramID` ist die Amcache-Programm-ID.** Suchen Sie in `InventoryApplication` und `InventoryApplicationFile` von
  Amcache danach.

## Mit Juntei parsen { #parse-with-juntei }

```text
Usage: juntei parse-file pca <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find PcaAppLaunchDic.txt and PcaGeneralDb<n>.txt
  -f, --file <FILE>      Parse one file

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json, or jsonl
  -C, --clobber             Overwrite an existing output
```

```bash
juntei parse-file pca -d evidence/ -o pca.csv
juntei parse-file pca -d evidence/ -t jsonl | jq 'select(.EventType == "LastLaunch")'
juntei parse-file pca -f PcaGeneralDb0.txt -o pca-db0.csv
```

CSV ist das Standarddateiformat. Mit `-t csv`, `-t json` oder `-t jsonl` ohne `-o` werden Datensätze auf stdout
ausgegeben. Ohne beide Optionen erscheint nur eine Zusammenfassung: die gezählten Dateien und Datensätze, die
jüngsten Starts und die Programme mit den meisten abnormalen Beendigungen. Mit `-C` überschreiben Sie eine vorhandene
Ausgabe. Die Ausgabe wird niemals über eine der Eingabedateien geschrieben, auch nicht mit `-C`.

Juntei schreibt einen Datensatz pro Zeile, in Dateireihenfolge. Beschädigungen brechen den Lauf nicht ab. Eine leere
Datei oder eine Datei mit dem passenden Namen, aber ohne eine Zeile in ihrem Format, wird gemeldet und übersprungen.
Eine abgeschnittene Zeile oder eine Zeile mit einem nicht existierenden Datum behält ihren Datensatz, und `Problems`
nennt, was nicht stimmte.

## Ausgabefelder { #output-fields }

| Feld | Interpretation |
|---|---|
| `Time` | Die geschriebene Zeit als UTC (RFC 3339, endet auf `Z`), auf die Millisekunde genau. Leer, wenn die Zeile keine gültige Zeit hat. |
| `TimeZone` | `UTC`, wenn eine `Time` vorhanden ist. |
| `Log` | `PcaAppLaunchDic`, `PcaGeneralDb0` oder `PcaGeneralDb1`. |
| `EventType` | `LastLaunch`, `InstallerFailed`, `DriverBlocked`, `AbnormalExit`, `PcaResolve` oder `Other` für einen anderen Datensatztyp. |
| `RecordType` | Der Datensatztyp der allgemeinen Datenbank, wie geschrieben (`0` bis `4`). Andere Tools nennen ihn den Ausführungsstatus (run status). |
| `Path` | Der Pfad des Programms, wie geschrieben. |
| `PathUser` | Profilordner unter `Users` im Stammverzeichnis des Volumes. Leer bei maskierten Namen, Netzwerkfreigaben und gleichnamigen Unterordnern an anderen Stellen. Der Pfad allein belegt nicht, wer das Programm gestartet hat. |
| `Description` | Die Beschreibung der Datei, aus der allgemeinen Datenbank. |
| `Vendor` | Der Hersteller (das Unternehmen) der Datei, aus der allgemeinen Datenbank. |
| `Version` | Die Version der Datei, aus der allgemeinen Datenbank. |
| `ProgramID` | Die Amcache-Programm-ID, aus der allgemeinen Datenbank. |
| `ExitCode` | Der Exit-Code einer abnormalen Beendigung, aus der Meldung (`0xc0000005`). |
| `Message` | Die Meldung der allgemeinen Datenbank, wie geschrieben. |
| `SourceFile` | Die gelesene Datei, relativ zum Eingabeverzeichnis, oder ihr Name bei `-f`. |
| `Line` | Die Nummer der Zeile in der Datei. |
| `Problems` | Eine abgeschnittene oder beschädigte Zeile, ungültiger Text oder ein Nicht-Unicode-Pfad. Nicht unterdrücken. |

JSON und JSONL behalten dieselben Felder: `Line` ist eine Zahl, `Problems` eine Liste, und leere Werte sind
`null`.

## Verhalten in der Zeitleiste { #timeline-behavior }

`auto-parse` speichert die Datensätze als `ProcessExecution/PCA.csv` (bzw. `.json`/`.jsonl`) und fügt sie der
kombinierten Zeitleiste `-j` hinzu. Mit `-Z` werden die Zeiten in diesem Offset angezeigt. `super-timeline` erzeugt
aus der `Time` jedes Datensatzes ein Ereignis: `PCA last launch`, `PCA abnormal process exit`,
`PCA installer failed`, `PCA driver blocked` oder `PCA resolve called`.

## Untersuchungsstrategie { #investigation-strategy }

1. Listen Sie die `LastLaunch`-Datensätze in für Benutzer beschreibbaren Ordnern (`Downloads`, `AppData`, `Temp`)
   und auf Wechsel- oder Netzlaufwerken mit ihren Zeiten auf.
2. Suchen Sie nach Programmen, die auf dem Datenträger nicht mehr vorhanden sind: Die Startzeile bleibt bestehen,
   nachdem die Datei gelöscht wurde.
3. Lesen Sie die `AbnormalExit`-Datensätze, um Tools zu finden, die abgestürzt sind oder beendet wurden, und die
   `DriverBlocked`-Datensätze, um anfällige Treiber zu finden, die ein Angreifer zu laden versuchte.
4. Verknüpfen Sie `ProgramID` mit Amcache, um die Hashes der Datei zu erhalten, und vergleichen Sie die Zeiten mit
   Prefetch, BAM und Ereignisprotokollen.

## Getestete Versionen { #tested-versions }

Die Tests verwenden öffentliche Dateien, deren Ergebnisse andere Tools unabhängig gelesen haben:

- Dateien von Windows 11 Pro 22H2 aus dem DFIRArtifactMuseum, von der VM aus dem Fachbeitrag von Andrew Rathbun,
  abgeglichen mit seinem PCAParser: alle 231 Zeilen, jedes Feld gleich.
- Die Testdateien von plaso, abgeglichen mit den PCA-Parsern von plaso.
- Für die Tests geschriebene Dateien auf Grundlage der Forschung von Sygnia: ein CP-1252-Pfad, eine an einem Zeichen
  außerhalb von CP-1252 abgeschnittene Zeile, CRLF-Zeilenenden, ein Datensatz der allgemeinen Datenbank von jedem Typ,
  verkürzte Zeilen, nicht existierende Datumsangaben und eine leere Datei.

## Weitere Informationen { #further-details }

- [Anwendungskompatibilität](appcompat.md): die Registrierungsdaten des Programmkompatibilitäts-Assistenten
- [Amcache](amcache.md): die Programm-IDs, mit Hashes
- [Sygnia: Diving into the new Windows 11 PCA artifact](https://www.sygnia.co/blog/new-windows-11-pca-artifact/)
- [AboutDFIR: New Windows 11 Pro (22H2) Evidence of Execution Artifact](https://aboutdfir.com/new-windows-11-pro-22h2-evidence-of-execution-artifact/)
- [PCAParser](https://github.com/AndrewRathbun/PCAParser)
- [PCA-Parser von plaso](https://github.com/log2timeline/plaso/blob/main/plaso/parsers/winpca.py)
