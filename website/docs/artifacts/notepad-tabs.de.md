# Editor-Tabs (Notepad) { #notepad-tabs }

## Was die Dateien aufzeichnen { #what-the-files-record }

Der Editor (Notepad) von Windows 11, die Microsoft-Store-App, öffnet sich mit den Tabs, die beim letzten Schließen
geöffnet waren, einschließlich nicht gespeicherten Texts. Diese Sitzung legt er in zwei Ordnern seines Paketordners ab:

- **`TabState`**: eine `<GUID>.bin`-Datei pro Tab. Ein aus einer Datei geöffneter Tab enthält den Pfad der Datei, ihre
  Größe und letzte Schreibzeit, wie der Editor sie gelesen oder gespeichert hat, ihre Kodierung und ihre Zeilenenden.
  Jeder Tab enthält die Auswahl, die Einstellungen (Zeilenumbruch, Leserichtung von rechts nach links,
  Unicode-Steuerzeichen und, in Versionen mit Markdown-Unterstützung, die Formatierung) und den Text. Solange der
  Editor läuft, wird jede Änderung als Bearbeitungsblock hinter den Text angehängt: wo sie beginnt, wie viele Zeichen
  gelöscht wurden und welche Zeichen eingegeben oder eingefügt wurden. Beim Schließen schreibt der Editor den
  geänderten Text über den alten und verwirft die Blöcke. Neben einer Tab-Datei kann der Editor zwei kleine
  Zustandsdateien (`<GUID>.0.bin` und `<GUID>.1.bin`) mit einer neueren Auswahl und neueren Einstellungen für den Tab
  ablegen.
- **`WindowState`**: zwei Kopien pro Fenster, `<GUID>.0.bin` und `<GUID>.1.bin`. Jede listet die Tabs des Fensters in
  ihrer Reihenfolge anhand ihrer IDs auf, dazu den aktiven Tab sowie Position und Größe des Fensters. Der Editor
  schreibt die Kopien abwechselnd. Die ältere liegt daher eine Änderung zurück und kann einen gerade geschlossenen Tab
  noch auflisten.

Nicht gespeicherten Text bewahrt der Editor nirgendwo sonst auf: Eine in einem unbenannten Tab eingegebene Notiz oder
nie gespeicherte Änderungen an einer Datei gibt es nur in diesen Dateien. Jeder Teil der Dateien endet mit einer
CRC32-Prüfsumme.

<span class="evidence-strength">Bestmögliche Schlussfolgerung:</span> Als der Editor seine Sitzung zuletzt schrieb,
hatte der Editor dieses Benutzers diese Tabs mit diesem Text geöffnet, und diese Dateien waren darin geöffnet. Wann ein
Tab geöffnet oder der Text eingegeben wurde, geht aus den Dateien nicht hervor.

## Speicherort und Sicherung { #location-and-collection }

```text
C:\Users\<user>\AppData\Local\Packages\Microsoft.WindowsNotepad_8wekyb3d8bbwe\LocalState\TabState\
C:\Users\<user>\AppData\Local\Packages\Microsoft.WindowsNotepad_8wekyb3d8bbwe\LocalState\WindowState\
```

Sichern Sie beide Ordner für jedes Profil. Bei Verzeichniseingabe und mit `auto-parse` wird jede nach einer GUID
benannte Datei (`<GUID>.bin`, `<GUID>.0.bin` und `<GUID>.1.bin`) in einem Ordner namens `TabState` oder `WindowState`
gelesen, und die beiden Ordner unter demselben `LocalState`-Ordner werden zusammen gelesen. Der Benutzer ist der
Profilordner, in dem der Paketordner liegt.

Wird ein Tab geschlossen, löscht der Editor seine Dateien, nachdem er gefragt hat, ob nicht gespeicherter Text
gespeichert werden soll. Die Datei eines geschlossenen Tabs kann als gelöschte Datei im `$MFT`, im USN-Journal oder im
nicht zugeordneten Speicherplatz erhalten bleiben, und die ältere WindowState-Kopie kann den Tab noch nennen. Die
Einstellungen des Editors stehen in der Datei `Settings\settings.dat` des Pakets, die dieser Befehl nicht liest. Der
klassische Editor von Windows 10 und früher speichert keine Sitzung, und andere Editoren wie Notepad++ speichern ihre
an anderer Stelle.

## Hinweise für die Analyse { #analyst-cautions }

- **Nur die letzte Sitzung.** Gespeicherter, verworfener oder geschlossener Text ist aus diesen Dateien verschwunden,
  ebenso die Bearbeitungen, die der Editor beim letzten Schließen in den Text geschrieben hat. In Tests standen
  Bearbeitungsblöcke nur in den Dateien, solange der Editor lief. Von einem laufenden Computer gesicherte Dateien
  können sie also enthalten. Juntei wendet sie an, sodass `Text` zeigt, was im Tab zu sehen war.
- **Ein Tab einer gespeicherten Datei ohne Änderungen enthält keinen Text.** Neuere Versionen des Editors speichern für
  einen solchen Tab weder Text noch Größe noch Zeit: Der Text steht in der Datei. Versionen von 2024
  speicherten den Text und zusätzlich einen SHA-256-Hash der Datei. Bei einem Tab mit nicht gespeicherten Änderungen
  enthält `Text` die Änderungen, und die Datei auf dem Datenträger kann davon abweichen.
- **`FileModified` ist die Zeit der Datei, nicht die des Benutzers.** Es ist die letzte Schreibzeit der Datei, als der
  Editor sie gelesen oder zuletzt gespeichert hat, auf 100 Nanosekunden genau. Der Editor bewahrt sie auf, um zu
  bemerken, wenn sich die Datei auf dem Datenträger ändert. Neuere Versionen bewahren sie nur auf, solange der Tab nicht
  gespeicherte Änderungen hat. Weicht die letzte Schreibzeit der Datei im `$MFT` ab, wurde die Datei geändert, nachdem
  der Editor sie gelesen hatte.
- **Gelöschter Text ist eine Rekonstruktion.** `DeletedText` listet die Zeichen, die die Bearbeitungsblöcke entfernt
  haben, in ihrer Reihenfolge auf: Eine Folge von Anschlägen der Rücktaste oder der Entf-Taste ist ein Eintrag,
  markierter und überschriebener Text ein weiterer. Die Liste enthält jeden Tippfehler und umfasst nur die
  Bearbeitungen seit dem letzten Schließen des Editors. Markdown-Tabs haben keine Bearbeitungsblöcke: Der Editor
  schreibt ihren gesamten Text neu.
- **Zeilenumbrüche und Positionen.** Der Editor speichert Zeilenumbrüche innerhalb des Tabs als CR; Juntei zeigt sie als
  LF an. Die eigenen Zeilenenden der Datei stehen in `LineEndings`. Auswahlen zählen UTF-16-Codeeinheiten, wobei ein
  Zeilenumbruch als eine Einheit zählt. In Tests war `LineEndings` bei einer Datei, deren Zeilenumbrüche nur aus CR
  bestanden, CRLF.
- **Das Fenster kann eine Änderung zurückliegen.** Die aktuelle WindowState-Kopie ist die neuere, die vollständig ist
  und ihre CRC32-Prüfung besteht. Ein Tab, den kein Fenster auflistet, hat keine Position. Prüfen Sie, ob alle
  WindowState-Dateien gesichert wurden.
- **Bei Beschädigung bleibt erhalten, was lesbar ist.** Eine abgeschnittene Tab-Datei oder eine, die eine
  CRC32-Prüfung nicht besteht, behält die vor der Beschädigung gelesenen Werte, und `Problems` nennt, was nicht stimmt.
  Ein beschädigter Bearbeitungsblock wird so angewendet, wie er gelesen wurde. Prüfen Sie solchen Text anhand anderer
  Quellen.
- **Der Benutzer ergibt sich aus dem Ordner.** Eine Kopie außerhalb des Paketordners eines Profils hat keinen Benutzer.

## Mit Juntei parsen { #parse-with-juntei }

```text
Usage: juntei parse-file notepad-tabs <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find Notepad's TabState and WindowState folders
  -f, --file <FILE>      Parse one tab or WindowState file and the files of the same tab or window

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json or jsonl
  -C, --clobber             Overwrite an existing output
```

```bash
juntei parse-file notepad-tabs -d evidence/ -o notepad-tabs.csv
juntei parse-file notepad-tabs -d evidence/ -t jsonl | jq 'select(.TabStatus == "Unsaved" or .TabStatus == "Modified")'
juntei parse-file notepad-tabs -f LocalState/TabState/a5fe7595-b7c3-4a7a-9c86-a14c41a5812d.bin -t json
```

CSV ist das Standarddateiformat. Mit `-t csv`, `-t json` oder `-t jsonl` ohne `-o` werden Datensätze auf stdout
ausgegeben. Ohne beide Optionen erscheint nur eine Zusammenfassung: die Ordner des Editors nach Benutzer, die Tabs nach
Typ und Status, die WindowState-Dateien und jeder Tab mit nicht gespeichertem Text, mit dem Anfang seines Texts und der
Anzahl seiner nicht gespeicherten Bearbeitungen. Mit `-C` überschreiben Sie eine vorhandene Ausgabe. Die Ausgabe wird
niemals über eine der Eingabedateien geschrieben, auch nicht mit `-C`.

Mit `-f` liest Juntei auch die Dateien desselben Tabs (oder die andere Kopie desselben Fensters) im selben Ordner:
Eine Tab-Datei bringt ihre Zustandsdateien mit, eine Zustandsdatei ihre Tab-Datei. Eine Datei unter einem anderen
Namen, etwa eine exportierte Kopie, wird an ihrem Inhalt erkannt. Dateien über 128 MiB werden nicht gelesen.
Beschädigungen brechen den Lauf nicht ab: Eine Datei, die nicht vom Editor stammt oder leer ist, wird als nicht gelesen
aufgeführt, und alles andere behält, was gelesen werden konnte.

## Ausgabefelder { #output-fields }

Jede Tab-Datei (oder Zustandsdatei ohne Tab-Datei) ergibt eine `Tab`-Zeile, jede WindowState-Kopie eine
`Window`-Zeile. Tab-Zeilen folgen der Tab-Reihenfolge ihres Fensters; die Window-Zeilen stehen danach, die aktuelle
Kopie zuerst.

| Feld | Interpretation |
|---|---|
| `RecordType` | `Tab` oder `Window`. |
| `User`, `UserSource` | Das Profil, in dem die Ordner liegen, und `ProfilePath`. Leer bei einer Kopie außerhalb eines Profils. |
| `TabID` | Die GUID des Tabs, aus seinem Dateinamen. |
| `TabType` | `File` (aus einer Datei geöffnet oder in einer Datei gespeichert) oder `Untitled`. Leer bei einer Zustandsdatei ohne Tab-Datei. |
| `TabStatus` | `Saved` (ein Datei-Tab ohne nicht gespeicherte Änderungen), `Modified` (ein Datei-Tab mit nicht gespeicherten Änderungen), `Unsaved` (ein unbenannter Tab mit Text) oder `Empty` (ein unbenannter Tab ohne Text). Leer, wenn die Datei vor dem Flag des Editors für nicht gespeicherte Änderungen abgeschnitten ist. |
| `FilePath` | Die Datei eines `File`-Tabs, wie der Editor sie geschrieben hat. |
| `FileModified` | Die letzte Schreibzeit der Datei in UTC, als der Editor sie gelesen oder gespeichert hat. Siehe die Hinweise oben. |
| `SavedFileSize` | Die Größe der Datei in Byte, als der Editor sie gelesen oder gespeichert hat. Leer, wenn der Editor weder Größe noch Zeit gespeichert hat. |
| `FileSHA256` | Der SHA-256-Hash der Datei, in Versionen von 2024; neuere Versionen speichern keinen. |
| `Encoding` | `ANSI`, `UTF-16LE`, `UTF-16BE`, `UTF-8 with BOM` oder `UTF-8`. |
| `LineEndings` | `CRLF`, `CR` oder `LF`, wie der Editor sie für die Datei vermerkt hat. |
| `Text` | Der Text des Tabs mit angewendeten nicht gespeicherten Bearbeitungen und Zeilenumbrüchen als LF. Leer bei einem Tab einer gespeicherten Datei, der keinen Text enthält. |
| `UnsavedChunks` | Die Anzahl der Bearbeitungsblöcke hinter dem Text: die Bearbeitungen seit dem letzten Schließen des Editors. |
| `DeletedText` | Der von den Bearbeitungsblöcken entfernte Text, ein Eintrag pro Folge von Löschungen, bis zu 65.536 Zeichen. |
| `SelectionStart`, `SelectionEnd` | Die Auswahl oder Cursorposition, in UTF-16-Codeeinheiten. |
| `WordWrap`, `RightToLeft`, `ShowUnicode` | Die Einstellungen des Tabs für Zeilenumbruch, Leserichtung von rechts nach links und Unicode-Steuerzeichen. |
| `Formatting` | `Unformatted`, `Markdown` oder `Markdown syntax`, in Versionen mit Markdown-Unterstützung. |
| `Options` | Die Optionsbytes hinter den Einstellungen, hexadezimal, wie gespeichert. |
| `WindowID` | Die GUID des Fensters: in einer Tab-Zeile das Fenster, dessen aktuelle Kopie den Tab auflistet. |
| `TabPosition`, `IsActiveTab` | Die Position des Tabs in diesem Fenster, ab 1, und ob er der aktive Tab war. |
| `TabCount`, `TabOrder` | In einer Window-Zeile: wie viele Tabs sie auflistet und deren IDs in Reihenfolge. |
| `ActiveTabID`, `ActiveTabPosition` | Der aktive Tab und seine Position ab 1. |
| `MissingTabFiles` | Tabs, die das Fenster auflistet, für die es im mitgelesenen `TabState`-Ordner aber keine Tab-Datei gibt, etwa ein Tab, der nach dem Schreiben der älteren Kopie geschlossen wurde. |
| `WindowLeft`, `WindowTop`, `WindowRight`, `WindowBottom`, `WindowWidth`, `WindowHeight` | Position und Größe des Fensters in Pixeln, wie gespeichert. Ein maximiertes Fenster kann bei negativen Werten wie -8 beginnen. |
| `Sequence` | Die Sequenznummer der Zustandsdatei oder WindowState-Kopie: Die höchste ist die neueste. |
| `IsCurrent` | Ob diese WindowState-Kopie diejenige ist, nach der die Tabs eingeordnet werden. |
| `SlackBytes` | Bytes hinter der Prüfsumme einer WindowState-Kopie. Der Editor verkleinert die Dateien nicht, daher können sie Teile älterer Tab-Listen enthalten; Juntei zählt diese Bytes, dekodiert sie aber nicht. |
| `SourceFile` | Die Tab-Datei, Zustandsdatei oder WindowState-Kopie, relativ zum Eingabeverzeichnis. |
| `StateFile` | Die Zustandsdatei, deren Auswahl und Einstellungen angezeigt werden. Leer, wenn sie aus der Tab-Datei stammen. |
| `Problems` | Fehlgeschlagene CRC32-Prüfungen, abgeschnittene Dateien und Bearbeitungsblöcke, Werte außerhalb des gültigen Bereichs, Zustandsdateien, die zu einer anderen Version der Tab-Datei gehören, und Tabs, die ein Fenster auflistet, die aber keine Datei haben. Nicht unterdrücken. |

JSON und JSONL behalten dieselben Felder: Anzahlen, Positionen und Fensterwerte sind Zahlen, Einstellungen sind `true`
oder `false`, `DeletedText`, `TabOrder`, `MissingTabFiles` und `Problems` sind Listen, und leere Werte sind `null`.

## Verhalten in der Zeitleiste { #timeline-behavior }

`auto-parse` speichert die Datensätze als `FileAndFolderOpening/NotepadTabs.csv` (bzw. `.json`/`.jsonl`) und fügt sie
der kombinierten Zeitleiste `-j` hinzu. `super-timeline` erzeugt aus dem `FileModified` jedes Tabs ein Ereignis,
`Notepad tab stored file modification`, mit `FilePath` als Pfad und dem Benutzer. Die Zeiten, zu denen die Tab-Dateien
selbst geschrieben wurden, stammen aus dem `$MFT` ([`parse-ntfs mft`](mft.md)), nicht aus diesem Befehl.

## Untersuchungsstrategie { #investigation-strategy }

1. Lesen Sie die Zusammenfassung: Die Tabs mit nicht gespeichertem Text sind mit dem Anfang des Texts nach Benutzer
   aufgelistet.
2. Lesen Sie den `Text` der Tabs mit `Unsaved` und `Modified`, dann `DeletedText` für das, was seit dem letzten
   Schließen des Editors entfernt wurde.
3. Verwenden Sie `FilePath` als Liste der Dateien, die der Benutzer im Editor geöffnet hatte, und vergleichen Sie sie mit
   [Jump Lists](jump-lists.md), [LNK-Verknüpfungen](lnk.md), [RecentDocs](recentdocs.md) und dem `$MFT`. Vergleichen
   Sie `FileModified` mit den eigenen Zeiten der Datei.
4. Suchen Sie in der älteren WindowState-Kopie und in `MissingTabFiles` nach einem kürzlich geschlossenen Tab, und im
   `$MFT` und im USN-Journal nach gelöschten `TabState`-Dateien und den Zeiten, zu denen der Editor die Dateien
   geschrieben hat.

## Getestete Versionen { #tested-versions }

Die Tests verwenden Dateien, die der Editor 11.2609 unter Windows 11 (Build 26300) in einer Labor-VM geschrieben hat:
Datei-Tabs in jeder Kodierung mit CRLF- und LF-Zeilenenden, gespeichert und ohne Speichern geändert, ein unbenannter Tab
mit Bearbeitungen per Rücktaste und Entf-Taste und einer japanischen Zeile, ein ohne Speichern geschlossener Tab, ein
Markdown-Tab und ein zweites Fenster, kopiert, während der Editor lief und nachdem er geschlossen worden war. Öffentliche
Testdateien decken den Editor 11.2504 (die Notepad-State-Library von ogmini), Versionen von 2024 mit arabischem Text von
rechts nach links und Build 26200 mit Markdown ab (notepad_parser von AbdulRhman Alfaifi). Synthetische und beschädigte
Dateien decken den Rest ab. Ein unabhängiger Python-Leser und notepad_parser liefern dieselben Werte. Siehe
[Validierung](../resources/validation.md#notepad-tabs).

## Weitere Informationen { #further-details }

- [Notepad-State-Library von ogmini](https://github.com/ogmini/Notepad-State-Library) und
  [Blogbeiträge zum Windows-Editor](https://ogmini.github.io/tags.html#Windows-Notepad)
- [AbdulRhman Alfaifi: Exploring Windows Artifacts: Notepad Files](https://u0041.co/posts/articals/exploring-windows-artifacts-notepad-files/)
  und [notepad_parser](https://github.com/AbdulRhmanAlfaifi/notepad_parser)
- [Jump Lists](jump-lists.md) und [LNK-Verknüpfungen](lnk.md): weitere Spuren von Dateien, die ein Benutzer geöffnet hat
- [$MFT](mft.md): die eigenen Zeiten der Tab-Dateien und gelöschte Tab-Dateien
