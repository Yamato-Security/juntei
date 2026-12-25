# Unix-Shell- und REPL-Verlauf { #unix-shell-and-repl-history }

## Was die Verläufe aufzeichnen { #what-the-histories-record }

Unix-Shells und die Eingabeaufforderungen (REPLs) von Python und Node.js speichern die darin eingegebenen Befehle in
einer Datei im Home-Verzeichnis des Benutzers. Unter Windows stammen diese Dateien von Git Bash, von Python und Node.js,
die unter Windows laufen, und aus den Linux-Dateisystemen von WSL-Distributionen:

| Datei | Geschrieben von | Zeiten |
|---|---|---|
| `.bash_history` | bash (Git Bash, WSL, Cygwin und MSYS2) | Nur wenn `HISTTIMEFORMAT` gesetzt war: eine Zeile `#<seconds>` vor jedem Befehl |
| `.sh_history` | ksh93 (eine Binärdatei) oder bash im POSIX-Modus (Text) | Keine |
| `.zsh_history`, `.zhistory` | zsh | Nur mit `EXTENDED_HISTORY`: die Startzeit jedes Befehls und wie lange er lief |
| `.local\share\fish\fish_history` | fish | Die letzte Ausführung jedes Befehls (`when`) und ab fish 4.8 seine erste Ausführung (`added_when`), wenn er mehr als einmal ausgeführt wurde |
| `.python_history` | Die Eingabeaufforderung von Python: GNU readline, libedit (wie unter macOS) oder die neue REPL von Python 3.13 und neuer (auch unter Windows) | Keine |
| `.node_repl_history` | Die Eingabeaufforderung von Node.js (`node` ohne Skript) | Keine |

<span class="evidence-strength">Bestmögliche Schlussfolgerung:</span> Jemand hat den Befehl im Konto des Benutzers (oder
des WSL-Benutzers) an einer Eingabeaufforderung dieses Programms eingegeben, und zwar, falls eine Zeit vorhanden ist, zu
der Zeit, die die Shell aufgezeichnet hat. Ein Verlaufseintrag zeigt nicht, dass der Befehl erfolgreich war oder was er
bewirkt hat.

## Speicherorte und Sicherung { #locations-and-collection }

```text
C:\Users\<user>\.bash_history                      Git Bash; also .python_history, .node_repl_history and the others
C:\Users\<user>\.local\share\fish\fish_history
C:\Users\<user>\AppData\Local\Packages\<distribution package>\LocalState\rootfs\home\<user>\.bash_history
C:\Users\<user>\AppData\Local\Packages\<distribution package>\LocalState\rootfs\root\.bash_history
C:\Users\<user>\AppData\Local\lxss\home\<user>\.bash_history       the first WSL release
C:\Users\<user>\AppData\Local\lxss\root\.bash_history
C:\Users\<user>\AppData\Local\wsl\<distribution>\rootfs\home\<user>\.bash_history
C:\WSL\<distribution>\rootfs\home\<user>\.bash_history              a distribution imported to a folder
```

Dieselben Namen werden in jedem dieser Home-Verzeichnisse gelesen sowie in den Dienst- und Systemprofilen
(`C:\Windows\ServiceProfiles\<account>`, `C:\Windows\System32\config\systemprofile`). WSL 1 legt die Dateien jeder
Distribution in einem Ordner `rootfs` ab. WSL 2 legt sie auf einem Datenträger `ext4.vhdx` ab, den Juntei nicht liest:
Kopieren Sie die Verläufe heraus (etwa indem Sie ihn unter Linux einbinden), und parsen Sie sie mit `-d` oder `-f`.

Bei Verzeichniseingabe und mit `auto-parse` werden nur diese Namen gelesen, ohne Beachtung der Groß-/Kleinschreibung,
und nur in einem Profil- oder WSL-Home-Verzeichnis: Eine `.bash_history` in `Documents` wird zum Beispiel nicht gelesen.
Mit `HISTFILE`, `PYTHON_HISTORY`, `NODE_REPL_HISTORY` und der Variablen `fish_history` lässt sich ein Verlauf unter
einem anderen Namen oder an einem anderen Ort speichern, und Cygwin und MSYS2 haben eigene Home-Verzeichnisse
(`C:\cygwin64\home\<user>`, `C:\msys64\home\<user>`): Parsen Sie diese Dateien mit `-f`; damit wird jede Datei gelesen
und das Format am Inhalt erkannt, wenn der Name es nicht verrät. Kumade sammelt die Verläufe in Benutzerprofilen und
WSL-Distributionen.

## Hinweise für die Analyse { #analyst-cautions }

- **Die meisten Einträge haben keine Zeit.** bash schreibt Zeitstempel nur, wenn `HISTTIMEFORMAT` in der Shell gesetzt
  war, die die Datei gespeichert hat (die meisten Distributionen setzen es nicht), zsh nur mit `EXTENDED_HISTORY`, und
  Python, Node.js und ksh93 nie. Einträge ohne Zeit stehen in der Reihenfolge, in der sie gespeichert wurden. Ordnen Sie
  sie anhand der Änderungszeit der Datei und anderer Artefakte ein.
- **Eine Zeit gibt an, wann die Shell den Befehl aufgezeichnet hat.** bash und fish notieren die Zeit, zu der ein Befehl
  eingegeben wird, also bevor er läuft, zsh seine Startzeit und wie lange er lief. Bei einem fish-Element, das mehrmals
  ausgeführt wurde, steht in `when` die Zeit seiner letzten Ausführung, sobald fish die Datei neu schreibt, was etwa
  alle 25 Befehle geschieht. fish 4.8 und neuer bewahren außerdem die erste Ausführung, in `added_when` des Elements.
- **Verläufe werden beim Beenden der Shell gespeichert.** bash, Python, Node.js und zsh (sofern weder
  `INC_APPEND_HISTORY` noch `SHARE_HISTORY` gesetzt ist) schreiben ihren Verlauf am Ende der Sitzung, fish nach jedem
  Befehl. Wird ein Fenster geschlossen oder ein Prozess beendet, kann eine Sitzung fehlen, und die Befehle einer
  Sitzung, die bei der Sicherung noch lief, stehen nicht in der Datei.
- **Nicht jeder Befehl wird gespeichert.** Benutzer können den Verlauf abschalten oder leeren (`unset HISTFILE`,
  `history -c`, `HISTFILE=/dev/null`, `fish --private`), Befehle, die mit einem Leerzeichen beginnen (`HISTCONTROL` von
  bash, `HIST_IGNORE_SPACE` von zsh, fish standardmäßig), oder wiederholte Befehle auslassen und die Datei bearbeiten
  oder löschen. Außerdem behalten die Shells nur die neuesten Einträge (bash standardmäßig 500, Node.js 1000). Ein
  fehlender Befehl beweist nichts.
- **Mehrzeilige Befehle in bash.** Mit Zeitstempeln bilden die Zeilen nach einer Zeitstempelzeile bis zur nächsten einen
  Eintrag, so wie bash sie liest, wenn `HISTTIMEFORMAT` gesetzt ist. Befehle, die eine Shell ohne `HISTTIMEFORMAT`
  später an eine solche Datei angehängt hat, sehen genauso aus und werden Teil des Eintrags davor; lesen Sie lange
  Einträge daher Zeile für Zeile. Ohne Zeitstempel speichert bash einen mehrzeiligen Befehl in einer Zeile (`cmdhist`)
  oder mit `lithist` in mehreren Zeilen, die sich nicht von einzelnen Befehlen unterscheiden lassen.
- **Node.js hinterlässt alten Text.** Node.js schreibt seinen Verlauf über den Anfang der Datei, ohne sie zu kürzen.
  Wird der Verlauf kürzer, bleibt daher das Ende einer älteren, längeren Zeile hinter den neuen stehen: Die letzte Zeile
  kann eine Mischung aus zwei Befehlen sein (die Tests von Juntei enthalten eine solche Zeile).
- **ksh93 schreibt einen mit `r` oder `hist -s` ausgeführten Befehl zweimal.** Es schreibt, was eingegeben wurde
  (`r print`), markiert es als verworfen und schreibt den Befehl, der tatsächlich ausgeführt wurde. Juntei behält den
  verworfenen Befehl als Datensatz ohne `EntryNumber`.
- **Der Benutzer ist ein Ordnername.** `User` ist der Windows-Profilordner (`Users\<name>`) oder das
  Linux-Home-Verzeichnis (`home\<name>` oder `root`), das in WSL dem Linux-Konto entspricht, nicht dem Windows-Konto.
  Der Name eines Profilordners kann vom Kontonamen abweichen.

## Mit Juntei parsen { #parse-with-juntei }

```text
Usage: juntei parse-file shell-history <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find history files in profiles and WSL home folders
  -f, --file <FILE>      Parse one history file, with any name

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json, or jsonl
  -C, --clobber             Overwrite an existing output
```

```bash
juntei parse-file shell-history -d evidence/ -o shell-history.csv
juntei parse-file shell-history -d evidence/ -t jsonl | jq -r 'select(.Time != null) | [.Time, .User, .Command] | @tsv'
juntei parse-file shell-history -f copied/.zsh_history -o zsh-history.csv
```

CSV ist das Standarddateiformat. Mit `-t csv`, `-t json` oder `-t jsonl` ohne `-o` werden Datensätze auf stdout
ausgegeben. Ohne beide Optionen erscheint nur eine Zusammenfassung: die Dateien und Einträge je Shell, wie viele
Einträge eine Zeit haben, die früheste und die späteste Zeit sowie die Benutzer. Mit `-C` überschreiben Sie eine
vorhandene Ausgabe. Die Ausgabe wird niemals über eine der Eingabedateien geschrieben, auch nicht mit `-C`.

Juntei schreibt einen Datensatz für jeden Verlaufseintrag, in Dateireihenfolge, und liest jedes Format so, wie das
Programm, das es schreibt, es zurückliest:

- **bash**: ein Befehl pro Zeile. Eine Zeile, die mit `#` und einer Ziffer beginnt, ist ein Zeitstempel
  (`HIST_TIMESTAMP_START` von bash 5.3), und die Zeilen danach bilden einen Befehl. Ein Zeitstempel, der 0 ist, zu groß
  ist, vor 2004 liegt (als bash begann, Zeitstempel zu schreiben) oder nach `#` noch anderes als Ziffern enthält, ergibt
  keine Zeit, da es sich um eine Zeile eines Befehls handeln kann, und `Problems` vermerkt das. Ein Zeitstempel ohne
  nachfolgenden Befehl ergibt einen Datensatz ohne Befehl. Ein CR vor einem Zeilenvorschub wird entfernt. bash liest
  eine letzte Zeile ohne Zeilenvorschub nicht; Juntei zeigt sie an und vermerkt das.
- **zsh**: Eine Zeile, die mit `\` endet, wird in der nächsten Zeile fortgesetzt. `: <start>:<elapsed>;<command>`
  liefert Startzeit und Dauer (eine Endzeit, wie ältere Versionen sie schrieben, liefert ebenfalls die Dauer). Die
  metafizierten Bytes von zsh werden dekodiert, und `\:` am Anfang ist ein `:`. Eine Zeile, die mit `:` beginnt, aber
  nicht diese Form hat, wird vollständig angezeigt (zsh liest daraus einen leeren Befehl).
- **fish**: jedes `- cmd:`-Element mit seinen Zeilen `when`, `added_when` und `paths`; `\\` und `\n` sind die einzigen
  Escape-Sequenzen. Zeilen, die fish ignoriert, bleiben als Datensätze ohne `EntryNumber` erhalten, zusammen mit dem
  Grund.
- **Python**: ein Befehl pro Zeile. Die neue REPL schließt jede Zeile eines mehrzeiligen Befehls außer der letzten mit
  CR ab; diese Zeilen bilden einen Befehl. Eine Datei, die mit `_HiStOrY_V2_` beginnt, stammt von libedit; deren
  Escape-Sequenzen (`\040`, `\M-`, `\^`) werden dekodiert.
- **Node.js**: ein Befehl pro Zeile, der neueste zuerst: Die erste Zeile hat die höchste `EntryNumber`. Node.js 24 und
  neuer speichern einen mehrzeiligen Befehl in einer Zeile, mit seinen Zeilen in umgekehrter Reihenfolge und CR
  dazwischen; Juntei zeigt sie in der eingegebenen Reihenfolge an.
- **ksh93**: Eine `.sh_history`, die mit dem Byte 0x81 beginnt, ist die binäre Verlaufsdatei von ksh93: Befehle enden
  mit NUL und stehen zwischen Markierungen für Befehlsnummern und verworfene Befehle. Eine `.sh_history` ohne dieses
  Byte wird wie die von bash gelesen.

Mit `-f` wird eine Datei, deren Name keiner dieser Namen ist, anhand ihres Inhalts gelesen: an den erweiterten Zeilen
von zsh, den Zeitstempeln von bash, den Elementen von fish, der ersten Zeile von libedit oder dem ersten Byte von ksh93.
Anderer Text wird als ein Befehl pro Zeile gelesen, und `Problems` vermerkt, dass das Format nicht erkannt wurde.

Beschädigungen brechen den Lauf nicht ab. Ungültiges UTF-8 wird zu U+FFFD, ein Befehl, der länger als 1 MiB ist, wird
gekürzt, und eine Datei, die größer als 256 MiB ist, wird bis zu dieser Größe gelesen, jeweils mit einem Hinweis in
`Problems`. Eine Datei ohne Einträge (leer oder nur mit einem Header) wird gemeldet und übersprungen.

## Ausgabefelder { #output-fields }

| Feld | Interpretation |
|---|---|
| `Time` | Wann die Shell den Befehl aufgezeichnet hat (UTC): der Zeitstempel von bash, die Startzeit von zsh oder `when` von fish (die letzte Ausführung). Leer, wenn die Datei für den Eintrag keine Zeit enthält. |
| `DurationSeconds` | Wie lange der Befehl lief, aus dem erweiterten Verlauf von zsh. |
| `FirstRunTime` | `added_when` von fish: wann der Befehl zum ersten Mal ausgeführt wurde; bleibt erhalten, wenn fish wiederholte Ausführungen zu einem Element zusammenfasst (UTC). |
| `Shell` | `bash`, `sh` (die Text-`.sh_history` von bash), `ksh`, `zsh`, `fish`, `python` oder `node`. Leer, wenn eine mit `-f` gelesene Datei kein erkennbares Format hatte. |
| `Command` | Der Befehl, wie das Programm ihn zurückliest, mit den Zeilenvorschüben eines mehrzeiligen Befehls. Leer bei einem Zeitstempel ohne Befehl. |
| `EntryNumber` | Die Nummer des Eintrags, wie das Programm zählt, ab 1 für den ältesten. Leer bei Datensätzen, die das Programm nicht zählt: ein bash-Zeitstempel ohne Befehl, Zeilen, die fish ignoriert, ein ksh93-Befehl, der verworfen oder abgeschnitten wurde. |
| `LineNumber` | Die erste Zeile des Eintrags in der Datei. Leer bei der Binärdatei von ksh93. |
| `Offset` | Der Byte-Offset der ersten Zeile des Eintrags oder des ksh93-Befehls. |
| `User` | Der Benutzer, aus dem Profilordner (`Users\<name>`, `SYSTEM` für das Systemprofil) oder dem WSL-Home-Verzeichnis (`home\<name>`, `root`). |
| `UserSource` | `ProfilePath` (ein Windows-Profilordner) oder `HomePath` (ein Linux-Home-Verzeichnis in einer WSL-Distribution). |
| `Profile` | Der Windows-Profilordner, in dem die Datei oder die WSL-Distribution liegt. |
| `Distribution` | Die WSL-Distribution: der Paketname (`CanonicalGroupLimited.Ubuntu_79rhkp1fndgsc`), der Ordner unter `AppData\Local\wsl` oder unter einem anderen `WSL`-Ordner oder `lxss` für die erste WSL-Version. |
| `Paths` | Die Pfade, die fish mit dem Befehl gespeichert hat. In CSV durch `; ` getrennt. |
| `SourceFile` | Die gelesene Datei, relativ zum Eingabeverzeichnis, oder ihr Name bei `-f`. |
| `Problems` | Alles, was nicht so ist, wie das Programm es schreibt: ein ungewöhnlicher Zeitstempel, eine Zeile, die das Programm ignoriert, ein verworfener oder abgeschnittener Befehl, eine Zeile ohne Zeilenvorschub am Dateiende, ungültiger Text, ein am Inhalt erkanntes Format. Nicht unterdrücken. |

JSON und JSONL behalten dieselben Felder: `DurationSeconds`, `EntryNumber`, `LineNumber` und `Offset` sind Zahlen,
`Paths` und `Problems` sind Listen, und leere Werte sind `null`.

## Verhalten in der Zeitleiste { #timeline-behavior }

`auto-parse` speichert die Datensätze als `ShellHistory/ShellHistory.csv` (bzw. `.json`/`.jsonl`) und fügt sie der
kombinierten Zeitleiste `-j` hinzu. `-Z` zeigt die Zeiten mit seinem Offset an. `super-timeline` erzeugt aus jedem
Eintrag mit Zeit ein Ereignis `<shell> command (history)` (etwa `bash command (history)`) mit dem Befehl als Pfad und
aus jeder `FirstRunTime` ein Ereignis `<shell> command first run (history)`. Ein bash-Zeitstempel ohne Befehl ergibt ein
Ereignis `Shell history time stamp without a command`. Einträge ohne Zeit erzeugen kein Ereignis.

## Untersuchungsstrategie { #investigation-strategy }

1. Sichern Sie die Verläufe aus jedem Profil, aus den Dienst- und Systemprofilen und aus jeder WSL-Distribution, und
   kopieren Sie sie aus den Datenträgern von WSL 2 heraus.
2. Suchen Sie nach Downloads (`curl`, `wget`), Fernzugriffen (`ssh`, `scp`), Archiven, Dateien mit Anmeldeinformationen,
   Änderungen an den Verlaufseinstellungen und gelöschten Dateien.
3. Ordnen Sie Befehle ohne Zeit zwischen Befehlen mit Zeit, der Änderungszeit der Datei und anderen Artefakten ein.
4. Gleichen Sie die Ergebnisse mit dem [PowerShell-Verlauf](powershell-history.md), Prozesserstellungsereignissen,
   [Prefetch](prefetch.md) und [Amcache](amcache.md) für unter Windows ausgeführte Programme sowie mit den Dateien ab,
   die die Befehle erstellt haben.

## Getestete Versionen { #tested-versions }

Die Tests verwenden öffentliche Dateien und eigens für sie geschriebene Dateien:

- Die bash-, zsh- und fish-Beispiele von plaso, abgeglichen mit den Werten, die plaso selbst erwartet.
- Verläufe, die GNU bash 5.3 (mit und ohne Zeitstempel sowie im POSIX-Modus), zsh 5.9 (mit und ohne `EXTENDED_HISTORY`),
  fish 4.9, ksh 93u+m 1.0.10, Python 3.14 (die neue REPL und GNU readline), libedit 3.1 sowie Node.js 22 und 24 unter
  Linux geschrieben haben, jeweils von dem Programm zurückgelesen, das sie geschrieben hat; es liefert dieselben Befehle
  und Zeiten wie Juntei.
- Für die Tests geschriebene Dateien: beschädigte und ungewöhnliche Dateien in jedem Format.

## Weitere Informationen { #further-details }

- [PowerShell-Verlauf](powershell-history.md): der PSReadLine-Verlauf von PowerShell
- [GNU-Bash-Handbuch: Bash History
  Facilities](https://www.gnu.org/software/bash/manual/html_node/Bash-History-Facilities.html)
- [zsh-Handbuch: Optionen für den Verlauf](https://zsh.sourceforge.io/Doc/Release/Options.html#History)
- [fish-Dokumentation: history](https://fishshell.com/docs/current/cmds/history.html)
- [Python-Dokumentation: der Verlauf des interaktiven
  Interpreters](https://docs.python.org/3/library/site.html#rlcompleter-config)
- [Node.js-Dokumentation: dauerhafter Verlauf der REPL](https://nodejs.org/api/repl.html#persistent-history)
- [Microsoft: Dateisysteme in WSL](https://learn.microsoft.com/en-us/windows/wsl/filesystems)
- [bash-Verlaufsparser von
  plaso](https://github.com/log2timeline/plaso/blob/main/plaso/parsers/text_plugins/bash_history.py)
