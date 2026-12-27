# Papierkorb { #recycle-bin }

## Was der Papierkorb aufzeichnet { #what-the-recycle-bin-records }

Wenn ein Benutzer im Datei-Explorer eine Datei oder einen Ordner löscht, verschiebt Windows das Element in den Papierkorb
seines Volumes und legt daneben einen kleinen Indexdatensatz an: den bisherigen Pfad, die Größe und den Zeitpunkt der
Löschung. Jeder Benutzer hat auf jedem Volume einen eigenen Papierkorbordner, der nach seiner SID benannt ist; der Ordner
gibt also auch an, welches Konto das Element gelöscht hat.

| Windows-Version | Index | Gelöschter Inhalt |
|---|---|---|
| Vista und neuer | Eine `$I…`-Datei pro Element (Formatversion 1 unter Vista bis 8.1, Version 2 ab Windows 10) | `$R…` mit demselben Namen nach `$R`: die Datei bzw. der Ordner mit seinem Inhalt |

<span class="evidence-strength">Bestmögliche Schlussfolgerung:</span> Das Konto, in dessen Papierkorb der Datensatz liegt,
hat das Element unter dem ursprünglichen Pfad zum aufgezeichneten Zeitpunkt in den Papierkorb verschoben. Wer mit
Umschalt+Entf, über die Befehlszeile oder aus den meisten Programmen heraus löscht, umgeht den Papierkorb, und es entsteht kein
Datensatz.

## Speicherorte und Sicherung { #locations-and-collection }

```text
C:\$Recycle.Bin\<SID>\$I…        Windows Vista and later (each volume has its own bin)
C:\$Recycle.Bin\<SID>\$R…        the deleted file or folder
```

Sichern Sie die `$I`-Dateien aus dem Papierkorb jedes Volumes. Werden auch die `$R`-Dateien
gesichert, ist erkennbar, welche gelöschten Elemente noch vorhanden sind; ohne sie ist `RecycledFileFound` für jedes
Element `false`. Der gelöschte Inhalt ist ein eigenständiges Beweismittel und kann Schadsoftware sein: Behandeln Sie ihn
entsprechend.

## Hinweise für die Analyse { #analyst-cautions }

- `DeletedTime` ist der Zeitpunkt, zu dem das Element in den Papierkorb verschoben wurde, gemessen an der Systemuhr und
  gespeichert als UTC-FILETIME. Es ist nicht der Zeitpunkt, zu dem der Papierkorb geleert wurde. Die eigenen Erstellungs-
  und Änderungszeiten des Elements stehen in `$MFT` und in der `$R`-Datei.
- Die SID bezeichnet das Konto, das das Element gelöscht hat, nicht unbedingt den Besitzer der Datei. Eine SID ohne Profil
  in der `ProfileList` des SOFTWARE-Hives (ein gelöschtes Konto oder ein Domänenkonto, das sich nie angemeldet hat) hat
  keinen `User`.
- Wird der Papierkorb geleert oder ein Element wiederhergestellt oder aus dem Papierkorb gelöscht, löscht Windows
  dessen `$I`- und `$R`-Datei. Ihre Namen können im USN-Journal, in `$MFT` und im `$I30`-Slack verbleiben; Juntei stellt
  daraus keine gelöschten `$I`-Datensätze wieder her.
- `FileSize` ist in einer `$I`-Datei die Größe des Elements, bei einem Ordner die Gesamtgröße seines Inhalts.
- Einige Systeme mit Windows Vista schrieben 543 Byte große `$I`-Dateien, deren Größenfeld ein Byte zu kurz ist. Juntei
  liest daraus Zeit und Pfad, lässt `FileSize` leer und meldet ein Problem.
- `RecycledFileFound` beschreibt die Sicherung, nicht den Endpunkt: `false` kann bedeuten, dass das Sicherungswerkzeug
  keine `$R`-Dateien erfasst hat oder dass sich das Element nicht mehr im Papierkorb befindet.
- Papierkörbe auf Nicht-Systemvolumes verwenden Profile nur desselben erfassten Computers, erkennbar an Erfassungsmetadaten oder bekannten Laufwerks-/Volumeordnern. Bei mehrdeutiger Zuordnung bleibt der Benutzer unbekannt; Profile eines anderen Hosts werden nicht übernommen.

## Mit Juntei parsen { #parse-with-juntei }

```text
Usage: juntei parse-file recycle-bin <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find $I files
  -f, --file <FILE>      Parse one $I file (told apart by its contents if renamed)

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json, or jsonl
```

```bash
juntei parse-file recycle-bin -d evidence/ -o recycle-bin.csv
juntei parse-file recycle-bin -f '$IABC123.docx' -t jsonl | jq .
```

Mit `-d` liest Juntei Dateien, deren Name aus `$I` und sechs Buchstaben oder Ziffern besteht (mit beliebiger
Erweiterung). Mit `-f` liest es die Datei unabhängig von ihrem Namen.

## CSV-Ausgabefelder { #csv-output-fields }

| Feld | Bedeutung |
|---|---|
| `SourceFile` | Die `$I`-Datei. |
| `DeletedTime` | Zeitpunkt, zu dem das Element in den Papierkorb verschoben wurde (UTC). |
| `OriginalPath` | Wo sich das Element befand. |
| `FileSize` | Die Größe des Elements in Byte (bei einem Ordner die Gesamtgröße). Leer, wenn sie nicht lesbar ist. |
| `User`, `SID` | Die SID des Papierkorbordners und der Benutzer, nach dem das zugehörige Profil in `ProfileList` benannt ist. |
| `RecycledFile`, `RecycledFileFound` | Der Pfad des gelöschten Inhalts neben dem Index (`$R…`) und ob er in der Sicherung enthalten ist. |
| `Format`, `FormatVersion` | `$I` und 1 (Vista bis 8.1) oder 2 (ab Windows 10). |
| `Problems` | Beschädigungen: eine abgeschnittene oder überlange Datei, ein Pfad, der kein gültiges UTF-16 ist, eine Löschzeit, die keine gültige Zeitangabe ist. |

JSON und JSONL haben dieselben Felder, mit typisierten Zahlen und booleschen Werten, `null` für Werte, die ein Datensatz
nicht hat, und `Problems` als Liste.

Kann ein Papierkorbverzeichnis nicht aufgelistet werden oder ist ein Inhaltsname mehrdeutig, bleibt `RecycledFileFound` unbekannt (leere CSV-Zelle oder JSON `null`); die Ursache steht in `Problems`. Die Ausgabe kann Inhalte im Papierkorb nicht ersetzen, auch nicht über Hardlinks, und kann nicht in einen Ordner im Papierkorb geschrieben werden. Ist kein Index lesbar, bleiben vorhandene Ergebnisse erhalten.

## Automatisches Parsen { #automatic-parsing }

`auto-parse` schreibt `FileExistence/RecycleBin.csv` (`RecycleBin.json` bzw. `RecycleBin.jsonl` mit
`-t json` bzw. `-t jsonl`), zusammen mit `FileExistence/RecycleBin-logs.txt`. Aus Datenträgerabbildern werden
`$I`-Dateien kopiert; `$R`-Dateien sind leere Platzhalter, sodass `RecycledFileFound` trotzdem gefüllt wird.
Die kombinierte Zeitleiste `-j` enthält jede Zeile mit
dem `Artifact`-Bezeichner `recycle-bin`, `-Z` konvertiert `DeletedTime`, und
[`super-timeline`](../commands/super-timeline.md) erzeugt pro Element ein Ereignis `Recycle Bin deletion (moved to the bin)`.

## Untersuchungsstrategie { #investigation-strategy }

1. Sortieren Sie pro Benutzer nach `DeletedTime`, und vergleichen Sie mit den Zeiten der untersuchten Aktivität.
2. Suchen Sie `OriginalPath` in LNK, Jump Lists, ShellBags und RecentDocs, um festzustellen, ob das Element vor dem
   Löschen verwendet wurde.
3. Im USN-Journal erscheint die Löschung als Umbenennung nach `$Recycle.Bin` ungefähr zum Zeitpunkt `DeletedTime`;
   `$MFT` liefert die eigenen Zeiten des Elements.
4. Wenn `RecycledFileFound` `true` ist, hashen und untersuchen Sie den Inhalt von `$R`.
5. Wurde der Papierkorb geleert, durchsuchen Sie das USN-Journal und `$MFT` nach `$I`- und `$R`-Namen.

## Weitere Informationen { #further-details }

- [libyal dtformats — Windows Recycle.Bin file formats](https://github.com/libyal/dtformats/blob/main/documentation/Windows%20Recycle.Bin%20file%20formats.asciidoc)
- [Plaso — Recycle Bin parser](https://github.com/log2timeline/plaso/blob/main/plaso/parsers/recycler.py)
- [Velociraptor — Windows.Forensics.RecycleBin](https://github.com/Velocidex/velociraptor/blob/master/artifacts/definitions/Windows/Forensics/RecycleBin.yaml)
- [rifiuti2](https://github.com/abelcheung/rifiuti2)
