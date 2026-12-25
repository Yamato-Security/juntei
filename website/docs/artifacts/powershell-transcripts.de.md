# PowerShell-Transkripte { #powershell-transcripts }

## Was die Transkripte aufzeichnen { #what-the-transcripts-record }

PowerShell schreibt ein Transkript, wenn ein Benutzer `Start-Transcript` ausführt, und für jede Sitzung, wenn die
Transkription per Richtlinie aktiviert ist (die Gruppenrichtlinieneinstellung **Turn on PowerShell Transcription** oder
`powershell.config.json` für PowerShell 7). Ein Transkript ist eine Textdatei mit:

- einem Header für jede Sitzung: Startzeit, Benutzer und RunAs-Benutzer, Sitzungskonfiguration, Computer und
  Betriebssystemversion, Hostanwendung mit ihrer vollständigen Befehlszeile, Prozess-ID und PowerShell-Versionstabelle;
- jedem Befehl als Eingabeaufforderung, gefolgt vom Befehlstext, und seiner Ausgabe so, wie die Konsole sie angezeigt
  hat, einschließlich Fehlern;
- mit Aufrufheadern (`Start-Transcript -IncludeInvocationHeader` oder **Include invocation headers** in der Richtlinie)
  der Zeit, zu der jeder Befehl gestartet wurde;
- einem Footer mit der Endzeit, wenn das Transkript beendet wird.

<span class="evidence-strength">Bestmögliche Schlussfolgerung:</span> Der Benutzer im Header hat ab der Startzeit eine
PowerShell-Sitzung auf dem Computer ausgeführt, und die aufgezeichneten Befehle liefen darin mit der gezeigten Ausgabe.
Mit Aufrufheadern wurde jeder Befehl zu seiner aufgezeichneten Zeit gestartet.

## Speicherorte und Sicherung { #locations-and-collection }

```text
C:\Users\<user>\Documents\PowerShell_transcript.<computer>.<id>.<time>.txt
C:\Users\<user>\Documents\<yyyyMMdd>\PowerShell_transcript.<computer>.<id>.<time>.txt
<OutputDirectory>\<yyyyMMdd>\PowerShell_transcript.<computer>.<id>.<time>.txt
```

`Start-Transcript` ohne `-Path` schreibt in den Ordner „Dokumente“ des Benutzers (`$HOME` unter Linux und macOS). Die
Transkription per Richtlinie schreibt in einen Ordner pro Tag (`yyyyMMdd`) unterhalb des Ausgabeverzeichnisses der
Richtlinie. Ist keines festgelegt, schreibt sie in den Ordner „Dokumente“ des Benutzers, direkt oder in einen Ordner pro
Tag. Das Ausgabeverzeichnis ist oft eine Netzwerkfreigabe: Seinen Pfad enthält der Wert `OutputDirectory` unter
`HKLM\SOFTWARE\Policies\Microsoft\Windows\PowerShell\Transcription` (`PowerShellCore` für PowerShell 7). Sichern Sie
dieses Verzeichnis ebenfalls. Windows PowerShell 2.0 bis 4.0 benannte die Datei `PowerShell_transcript.<time>.txt`.

Bei Verzeichniseingabe und mit `auto-parse` werden Dateien namens `PowerShell_transcript.*.txt` in jedem Ordner
gefunden, ohne Beachtung der Groß-/Kleinschreibung. Ein mit `-Path` gespeichertes Transkript kann einen beliebigen
Namen haben: Parsen Sie es mit `-f`; damit wird jede Datei gelesen, die einen Transkript-Header, einen Footer oder eine
Befehlsstartzeit enthält. Kumade sammelt Transkripte mit `--command-output`.

## Hinweise für die Analyse { #analyst-cautions }

- **Die Zeiten sind Ortszeiten ohne Offset.** PowerShell schreibt die Ortszeit des Computers auf die Sekunde genau.
  Ermitteln Sie die Zeitzone des Computers (`TimeZoneInformation` im `SYSTEM`-Hive), bevor Sie mit UTC-Artefakten
  vergleichen.
- **Ohne Aufrufheader haben Befehle keine Zeit.** Nur Beginn und Ende der Sitzung haben eine Zeitangabe, und die Befehle
  stehen in der Reihenfolge, in der sie ausgeführt wurden.
- **Nicht jeder Befehl wird geschrieben.** Ein Skript, das mit `-Command`, `-File` oder `-EncodedCommand` ausgeführt
  wird, schreibt seine Ausgabe, aber nicht seine Befehle. Bei `-Command` steht das Skript in `HostApplication`, bei
  `-EncodedCommand` als Base64-kodierter UTF-16LE-Text. In `Enter-PSSession` eingegebene Befehle werden mit der
  Remote-Eingabeaufforderung geschrieben (`[SRV01]: PS C:\>`); was `Invoke-Command` auf dem anderen Computer ausgeführt
  hat, dagegen nicht.
- **Eine Sitzung kann ohne Footer enden.** Wird das Fenster geschlossen oder der Prozess beendet, fehlt die Endzeit, und
  die Ausgabe des letzten Befehls kann unvollständig sein.
- **Transkripte können verändert oder entfernt werden.** Sie sind reiner Text in einem Ordner, in den der Benutzer
  schreiben kann, sofern das Ausgabeverzeichnis nicht geschützt ist. Windows PowerShell 2.0
  (`powershell.exe -Version 2`, sofern installiert) ignoriert die Richtlinie. Ein fehlendes Transkript zeigt nicht, dass
  PowerShell nicht lief.
- **Juntei erkennt die Standard-Eingabeaufforderung von PowerShell** (`PS <location>>`). Nach einer Befehlsstartzeit ist
  die nächste Zeile der Befehl, unabhängig von der Eingabeaufforderung. Ohne Aufrufheader bleiben die Befehle hinter einer
  benutzerdefinierten Eingabeaufforderung in der Ausgabe, und Ausgabe, die mit einer Standard-Eingabeaufforderung
  beginnt (etwa ein Beispiel in der Ausgabe von `Get-Help`), wird als Befehl gelesen.

## Mit Juntei parsen { #parse-with-juntei }

```text
Usage: juntei parse-file powershell-transcript <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find PowerShell_transcript.*.txt
  -f, --file <FILE>      Parse one transcript, with any name

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json, or jsonl
  -C, --clobber             Overwrite an existing output
```

```bash
juntei parse-file powershell-transcript -d evidence/ -o transcripts.csv
juntei parse-file powershell-transcript -d evidence/ -t jsonl | jq -r 'select(.EntryType == "Command") | .Command'
juntei parse-file powershell-transcript -f transcript-copy.txt -o transcript.csv
```

CSV ist das Standarddateiformat. Mit `-t csv`, `-t json` oder `-t jsonl` ohne `-o` werden Datensätze auf stdout
ausgegeben. Ohne beide Optionen erscheint nur eine Zusammenfassung: die gezählten Dateien, Sitzungen und Datensätze, die
Sitzungen ohne Ende sowie die Benutzer, Computer und Hostanwendungen. Mit `-C` überschreiben Sie eine vorhandene
Ausgabe. Die Ausgabe wird niemals über eine der Eingabedateien geschrieben, auch nicht mit `-C`.

Juntei schreibt einen Datensatz für jeden Sitzungsbeginn, jeden Befehl, jedes Sitzungsende und jeden Textblock
außerhalb einer Sitzung, in Dateireihenfolge:

- **Header werden nach Position gelesen.** Windows PowerShell 5.1 schreibt Titel und Bezeichnungen in der Systemsprache
  (die deutsche Version schreibt `Startzeit` und `Befehlsstartzeit`), daher werden die Werte anhand ihrer Stelle im
  Header übernommen. Auch der kürzere Header von Windows PowerShell 2.0 bis 4.0 und `-UseMinimalHeader` werden gelesen.
- **Ein Befehl bleibt mit seinen Fortsetzungszeilen zusammen.** Ist der Befehlstext unvollständig (eine offene Klammer,
  Zeichenfolge, Here-String oder ein offener Kommentar, oder eine Zeile, die mit einem Backtick oder einer Pipe endet),
  gehören die folgenden Zeilen dazu, bis er vollständig ist. Text, der nie vollständig wird, behält nur seine erste
  Zeile. Zeilen, die nach einem Befehl mit `>> ` beginnen und die PowerShell vor der Ausgabe für weitere Befehle
  schreibt, gehören ebenfalls dazu.
- **Die Ausgabe vor dem ersten Befehl gehört zum Sitzungsbeginn**: die Zeile, die die Transkriptdatei nennt, oder die
  gesamte Ausgabe eines Skripts.
- **Eine Datei kann mehrere Header haben.** Mit `-Append` werden derselben Datei weitere Sitzungen hinzugefügt, und
  ein Prozess kann seinen Header erneut schreiben (PowerShell 7 tat dies in den Tests mit Transkription per Richtlinie):
  Jeder Header beginnt eine neue Sitzungsnummer.

Beschädigungen brechen den Lauf nicht ab. Eine leere Datei oder eine Datei ohne Transkript-Header, Footer oder
Befehlsstartzeit wird gemeldet und übersprungen. Eine Datei, die größer als 256 MiB ist, wird nicht gelesen.

## Kodierung { #encoding }

PowerShell schreibt UTF-8 (Windows PowerShell mit Byte Order Mark) oder behält die Kodierung der Datei bei, an die es
anhängt. Juntei liest UTF-8 mit oder ohne Byte Order Mark, UTF-16LE und UTF-16BE mit Byte Order Mark sowie UTF-16LE
ohne. Ungültige Bytes werden zu U+FFFD, und `Problems` meldet dies. CRLF- und LF-Zeilenenden werden entfernt.

## Ausgabefelder { #output-fields }

| Feld | Interpretation |
|---|---|
| `Time` | Die geschriebene Zeit: die Startzeit der Sitzung, die Startzeit des Befehls (mit Aufrufheadern) oder die Endzeit, als `YYYY-MM-DD HH:MM:SS` in der Ortszeit des Computers. Leer bei einem Befehl ohne Startzeit und bei Text außerhalb einer Sitzung. |
| `TimeZone` | `Local`, wenn eine `Time` vorhanden ist. Das Transkript gibt den Offset nicht an. |
| `EntryType` | `TranscriptStart`, `Command`, `TranscriptEnd` oder `Output` für Text außerhalb jeder Sitzung. `InvocationHeader` steht für eine Startzeit ohne Befehlstext. |
| `Session` | Die Nummer der Sitzung in der Datei, ab 1. Leer außerhalb einer Sitzung. |
| `SessionStart` | Die Startzeit der Sitzung. |
| `Prompt` | Die Eingabeaufforderung vor dem Befehl, wie geschrieben: `PS C:\Users\alice>`, `PS>`, `PS C:\>>` (eine verschachtelte Eingabeaufforderung) oder `[SRV01]: PS C:\>`. |
| `Location` | Der aktuelle Ordner in der Eingabeaufforderung. |
| `RemoteComputer` | Der Computer einer Remotesitzung, aus der Eingabeaufforderung. |
| `Command` | Der Befehl, wie geschrieben, mit seinen Fortsetzungszeilen und den `>> `-Zeilen. |
| `Output` | Die nachfolgende Ausgabe bis zum nächsten Befehl, Header oder Footer, ohne die Leerzeilen davor und danach. Bei `TranscriptStart` die Ausgabe vor dem ersten Befehl. |
| `User` | Der Benutzer im Header (`Username`). |
| `RunAsUser` | Der RunAs-Benutzer im Header. |
| `ConfigurationName` | Die Sitzungskonfiguration, etwa ein JEA-Endpunkt. Meist leer. |
| `Machine` | Der Computername. |
| `OperatingSystem` | Die Betriebssystemversion nach dem Computernamen, etwa `Microsoft Windows NT 10.0.19045.0`. |
| `HostApplication` | Das Programm und seine Befehlszeile, über so viele Zeilen, wie sie hat. |
| `ProcessID` | Die Prozess-ID der Sitzung. |
| `PowerShellVersion` | `PSVersion` im Header. |
| `PowerShellEdition` | `Desktop` (Windows PowerShell) oder `Core` (PowerShell 7). |
| `Details` | Bei `TranscriptStart` der Titel und die übrigen Versionswerte (`BuildVersion`, `CLRVersion`, `GitCommitId`, `OS`, `Platform` und weitere); bei `TranscriptEnd` der Titel. In CSV `Label: value`-Paare, getrennt durch `; `, in JSON ein Objekt. |
| `SourceFile` | Die gelesene Datei, relativ zum Eingabeverzeichnis, oder ihr Name bei `-f`. |
| `FirstLine`, `LastLine` | Die erste und die letzte Zeile des Datensatzes in der Datei. |
| `Problems` | Eine Zeit, die kein Datum ist, ein abgeschnittener Header, Text vor dem ersten Header der Datei, eine Befehlsstartzeit ohne ihren Befehl, ungültiger Text oder ein Nicht-Unicode-Pfad. Nicht unterdrücken. |

Jeder Datensatz einer Sitzung wiederholt die Werte ihres Headers, von `User` bis `PowerShellEdition`. JSON und JSONL
behalten dieselben Felder: `Session`, `FirstLine` und `LastLine` sind Zahlen, `Problems` ist eine Liste, `Details` ein
Objekt, und leere Werte sind `null`.

## Verhalten in der Zeitleiste { #timeline-behavior }

`auto-parse` speichert die Datensätze als `ShellHistory/PowerShellTranscripts.csv` (bzw. `.json`/`.jsonl`) und fügt sie
der kombinierten Zeitleiste `-j` hinzu. `-Z` ändert diese Zeiten nicht: Sie haben keinen Offset, der umgerechnet werden
könnte. `super-timeline` mit `--assume-offset` erzeugt aus jeder `Time` ein Ereignis: `PowerShell transcript start`,
`PowerShell command (transcript)` und `PowerShell transcript end`. Befehle ohne Startzeit erzeugen kein Ereignis und
werden als Datensätze ohne Zeitangabe gezählt.

Ist nur die Aufrufkopfzeile erhalten, enthält `PowerShell invocation header (command missing)` deren Zeit. Daraus lässt sich weder der Befehl noch der Erfolg der Ausführung ableiten.

## Untersuchungsstrategie { #investigation-strategy }

1. Sichern Sie die Transkripte aus dem Ordner „Dokumente“ jedes Profils, aus dem Ausgabeverzeichnis der Richtlinie und
   aus den Ordnern, die `$Transcript` oder `-Path` angegeben haben.
2. Suchen Sie in `HostApplication` nach Skripten, die mit `-Command` ausgeführt wurden, und dekodieren Sie
   `-EncodedCommand`.
3. Durchsuchen Sie die Befehle nach Downloads, kodierten Befehlen, Änderungen an Defender und anderen
   Sicherheitseinstellungen, Zugriffen auf Anmeldeinformationen und Remotesitzungen, und lesen Sie in der Ausgabe nach,
   was gelungen und was fehlgeschlagen ist.
4. Gleichen Sie die Ergebnisse mit den PowerShell-Ereignisprotokollen (Skriptblockprotokollierung, Ereignis 4104), dem
   [PowerShell-Verlauf](powershell-history.md), Prozesserstellungsereignissen und Prefetch ab.

## Getestete Versionen { #tested-versions }

Die Tests verwenden öffentliche Dateien und eigens für sie geschriebene Transkripte:

- Die Transkripte von Windows PowerShell 5.1 aus plaso, auf Englisch und auf Deutsch, abgeglichen mit den Werten, die
  plaso selbst erwartet: den Header-Werten sowie den Befehlen und der Ausgabe.
- Transkripte, die PowerShell 7.6.6 unter Linux geschrieben hat: eine interaktive Sitzung mit Aufrufheadern, ein Lauf
  mit `-Command`, ein minimaler Header, gefolgt von einer angehängten Sitzung, eine durch Beenden des Prozesses
  abgebrochene Sitzung und Transkription per Richtlinie.
- Für die Tests geschriebene Dateien im Layout von Windows PowerShell: mehrzeilige Befehle, Remote- und verschachtelte
  Eingabeaufforderungen, eine angehängte Sitzung mit einem nicht existierenden Datum, ein UTF-16LE-Transkript der
  Richtlinie von einem als SYSTEM ausgeführten Skript, der Header von Windows PowerShell 2.0 bis 4.0, eine Datei ohne
  ihren Anfang und eine, die im Header abgeschnitten ist.

## Weitere Informationen { #further-details }

- [PowerShell-Verlauf](powershell-history.md): der PSReadLine-Verlauf eingetippter Befehle
- [Microsoft — Start-Transcript](https://learn.microsoft.com/en-us/powershell/module/microsoft.powershell.host/start-transcript)
- [Microsoft — about_Group_Policy_Settings: Turn on PowerShell Transcription](https://learn.microsoft.com/en-us/powershell/module/microsoft.powershell.core/about/about_group_policy_settings)
- [Microsoft — about_PowerShell_Config: Transkription](https://learn.microsoft.com/en-us/powershell/module/microsoft.powershell.core/about/about_powershell_config)
- [Microsoft — about_Logging_Windows: Skriptblockprotokollierung](https://learn.microsoft.com/en-us/powershell/module/microsoft.powershell.core/about/about_logging_windows)
- [PowerShell-Transkript-Parser von plaso](https://github.com/log2timeline/plaso/blob/main/plaso/parsers/text_plugins/powershell_transcript.py)
