# ESE-Log-Wiedergabe { #ese-log-replay }

SRUM (`SRUDB.dat`), der WebCache von Internet Explorer und Edge Legacy (`WebCacheV01.dat`), der
Windows-Search-Index (`Windows.edb`) und die Benutzerzugriffsprotokollierung (`Current.mdb` und die anderen
`.mdb`-Dateien) sind Datenbanken der Extensible Storage Engine (ESE). ESE schreibt jede Änderung zuerst in seine
Transaktionsprotokolle und erst später in die Datenbankdatei. Eine Datenbank, die kopiert wurde, während Windows
sie geöffnet hatte, ist daher meist „dirty“: Ihr Header meldet Dirty Shutdown, und die neuesten Änderungen
festgeschriebener Transaktionen stehen noch nur in den Protokollen.

Juntei liest diese Protokolle und spielt sie im Arbeitsspeicher ein, so wie es die Soft Recovery von Windows
(`esentutl /r`) tut, ohne die Datenbank oder die Protokolle zu verändern.

## Dateien eines Protokollstroms { #files-of-a-log-stream }

Die Protokolle liegen neben der Datenbank und haben einen gemeinsamen Basisnamen aus drei Zeichen:

| Datei | Inhalt |
|---|---|
| `<base>.log` | Die aktuelle Protokollgeneration |
| `<base>XXXXX.log`, `<base>XXXXXXXX.log` | Abgeschlossene Generationen, hexadezimal nummeriert |
| `<base>.chk` | Der Checkpoint: Hier beginnt das Einspielen |
| `<base>res00001.jrs`, `<base>tmp.log` | Reserveprotokolle, für das Einspielen nicht nötig |

| Datenbank | Ordner | Basisname |
|---|---|---|
| `SRUDB.dat` | `C:\Windows\System32\sru\` | `SRU` |
| `WebCacheV01.dat` | `%LOCALAPPDATA%\Microsoft\Windows\WebCache\` | `V01` |
| `Windows.edb` | `C:\ProgramData\Microsoft\Search\Data\Applications\Windows\` | `MSS`, `edb` (`*.jtx`, `*.jcp`) |
| `qmgr.db` | `C:\ProgramData\Microsoft\Network\Downloader\` | `edb` |
| `<CA name>.edb` | `C:\Windows\System32\CertLog\` | `edb` |
| `ntds.dit` | `C:\Windows\NTDS\`, `C:\Windows\Logs\` | `edb` |
| `Current.mdb`, `{GUID}.mdb`, `SystemIdentity.mdb` | `C:\Windows\System32\LogFiles\Sum\` | `Svc` |

Sichern Sie jede Datenbank mit ihrem gesamten Ordner, damit ihre Protokolldateien mitgesichert werden. Liegen im Ordner auch die Protokolle einer anderen Datenbank, erkennt Juntei die Protokolldateien dieser Datenbank an einer Signatur in den Dateien, unabhängig von ihrem Namen, und ignoriert die übrigen.

Um eine Datenbankdatei ohne ihre Protokolle zu lesen, verwenden Sie `auto-parse --no-log-replay`. Die Tabellen und die JSONL-Zeitleiste zeigen dann nur, was die Datei selbst enthält. Bei `ese-recover` legt `-l` den einzigen Ordner fest, in dem nach Protokollen gesucht wird. Die wiederhergestellte Kopie ersetzt nie die Originaldatenbank oder ihre Protokolle, auch nicht mit `-C`.

### Protokolle eines Domänencontrollers in einem anderen Ordner { #domain-controller-logs-in-another-folder }

Ein Domänencontroller speichert seine Active-Directory-Datenbank in `ntds.dit`, meist zusammen mit ihren Protokolldateien in `C:\Windows\NTDS`. Ein Administrator kann die Protokolldateien und den Checkpoint in einen anderen Ordner verschieben, oft auf ein anderes Laufwerk, etwa nach `D:\NTDS\Logs`. Juntei muss sie dann erst finden, bevor es sie einspielen kann.

Wo diese Dateien liegen, steht im `SYSTEM`-Registrierungshive des Domänencontrollers, in drei Werten unter `Services\NTDS\Parameters`:

| Registrierungswert | Speicherort von |
|---|---|
| `DSA Database file` | `ntds.dit` |
| `Database log files path` | den Protokolldateien (`edb.log`, `edb00001.log` usw.) |
| `DSA Working Directory` | dem Checkpoint (`edb.chk`) |

Enthält die Sammlung diesen Hive und wurde `ntds.dit` an dem Ort gesichert, den der Hive nennt, sucht Juntei die Protokolle und den Checkpoint in den Ordnern, die der Hive nennt. Diese Ordner können auf einem anderen Laufwerk derselben Sammlung liegen. Juntei erkennt die Laufwerke an ihren Ordnernamen: einem Laufwerksbuchstaben wie `C` oder `D` oder einer Nummer wie `Volume2` oder `Volume-2`. Es verwendet einen Ordner nur, wenn die Protokolldateien darin zu dieser Datenbank gehören.

Ohne den Hive sucht Juntei auch im Ordner `Windows\Logs` neben `Windows\NTDS`, in dem manche Domänencontroller ihre Protokolle ablegen.

## In den Parsern { #in-the-parsers }

`parse-ese bits`, `parse-ese certlog`, `parse-ese ntds`, `parse-ese srum`, `parse-ese ual`, `parse-ese webcache` und `parse-ese windows-search` spielen die Protokolle
standardmäßig ein, wenn eine Datenbank „dirty“ ist und ihre Protokolle und ihr Checkpoint daneben liegen. Die
Konsole zeigt, was eingespielt wurde:

```text
SRUDB.dat: recovered the dirty database in memory with its transaction logs (SRU.chk and 12 log files): generations 0x7 to 0xC (2026-12-17 06:55:05.642 UTC to 2026-12-17 06:55:05.811 UTC), 3356 log records, 237 page changes redone (1415 already in the file), 61 transactions committed, 0 left open and rolled back.
```

Die Zusammenfassung der Ergebnisse zählt die auf diese Weise wiederhergestellten Datenbanken
(`Recovered with transaction logs (in memory)`) und die weiterhin „dirty“ Datenbanken. Unter
[`auto-parse`](auto-parse.md) führt der Eintrag jeder Aufgabe in `manifest.json` die „dirty“ Datenbanken in
`EseLogReplay` auf: die verwendeten Dateien, die Generationen, die Anzahl der Datensätze und Transaktionen oder den
Grund, aus dem das Einspielen abgelehnt wurde. Mit `--vhdx` oder `--e01` werden die Dateien des Protokollstroms
neben einer kopierten Datenbank mitkopiert.

`--no-log-replay` liest eine „dirty“ Datenbank so, wie sie ist, wie es frühere Versionen von Juntei getan haben.
Verwenden Sie diese Option, um zu sehen, was die Datei allein enthält, etwa um sie mit dem eingespielten Ergebnis
zu vergleichen.

## Wann das Einspielen abgelehnt wird { #when-replay-is-refused }

Juntei lehnt lieber ab, als zu raten. Es liest die Datenbank dann so, wie sie ist, gibt den Grund aus, meldet dies
als Problem und zählt die Datenbank als weiterhin „dirty“. Es lehnt ab, wenn:

- eine Protokollgeneration fehlt, beschädigt ist oder aus einem anderen Protokollstrom stammt (jede Generation
  muss auf die vorherige folgen, mit passenden Erstellungszeiten und Prüfsummen);
- die Datenbank eine Protokollgeneration benötigt, die neuer ist als das neueste gefundene Protokoll;
- ein Protokolldatensatz einen Typ hat, den Juntei nicht einspielt: Verkleinern der Datenbank, Verschieben von
  Seiten, Scrubbing oder das Protokollformat von Windows 7;
- eine Seite nicht so ist, wie die Protokolle es erwarten;
- das Einspielen mehr als 1 GiB geänderter Seiten vorhalten, mehr als 50 Millionen Protokolldatensätze lesen
  oder mehr als 4 GiB an Protokollen lesen würde.

Eine „dirty“ Datenbank ohne eigenen Protokollstrom daneben wird wie bisher so gelesen, wie sie ist, und als
weiterhin „dirty“ gezählt.

## `ese-recover` { #ese-recover }

`juntei ese-recover` schreibt eine wiederhergestellte Kopie einer „dirty“ Datenbank: mit eingespielten
Protokollen und einem Header, der Clean Shutdown meldet, für Werkzeuge, die nur konsistente Datenbanken lesen.
Die Datenbank und die Protokolle werden nur gelesen, und die Kopie ist niemals eine dieser Dateien, auch nicht
mit `-C`.

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei ese-recover -f <FILE> -o <FILE> [OPTIONS]

Input:
  -f, --file <FILE>  The dirty ESE database (SRUDB.dat, WebCacheV01.dat, Windows.edb, Current.mdb, ntds.dit, ...)
  -l, --logs <DIR>   Override log discovery with this folder (.log/.chk or .jtx/.jcp)

Output:
  -o, --output <FILE>  The recovered copy to write (never one of the inputs, which are only read)
  -C, --clobber        Overwrite the output file

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei ese-recover -f SRUDB.dat -o SRUDB-recovered.dat
juntei ese-recover -f evidence/WebCacheV01.dat -l evidence/WebCache -o WebCacheV01-recovered.dat
```

Die Konsole listet die eingespielten Dateien, die Generationen und ihre Zeiten, die Zählwerte und den SHA-256
der Datenbank und der Kopie auf. Eine bereits sauber heruntergefahrene Datenbank wird unverändert kopiert.
Werden keine Protokolle der Datenbank gefunden oder wird das Einspielen abgelehnt, beendet sich `ese-recover`
mit Exit-Code 1 und schreibt nichts.

## Vergleich mit `esentutl /r` { #comparison-with-esentutl-r }

| | Juntei | `esentutl /r` |
|---|---|---|
| Beweisdateien | Nur gelesen: Das Einspielen erfolgt im Arbeitsspeicher oder wird von `ese-recover` in eine neue Datei geschrieben | Ändert die Datenbank und die Protokolle direkt, daher nur auf einer Kopie ausführen |
| Plattform | Linux, macOS und Windows | Nur Windows |
| Datenbankversionen | Protokolle ab Windows 8 und Windows Server 2012 | Die von der eigenen ESE-Version unterstützten: Ein älteres Windows kann eine neuere Datenbank ablehnen |
| Fehlende oder beschädigte Protokolle | Abgelehnt, mit Angabe des Grundes; die Datenbank wird so gelesen, wie sie ist | Bricht mit einem Fehler ab |
| Offen gebliebene Transaktionen | Zurückgesetzt | Zurückgesetzt |
| Protokolle von Windows 7 | Abgelehnt | Von einer Windows-Version eingespielt, die sie unterstützt |

## Validierung { #validation }

Das Einspielen ist eine Portierung des Wiederherstellungscodes der Extensible Storage Engine von Microsoft
(MIT-Lizenz) und befindet sich in [ys-srum-parser](https://github.com/Yamato-Security/ys-srum-parser). Jede
Tabelle, jeder Index und jeder Long Value, den es liefert, stimmt mit der Wiederherstellung durch Windows selbst
überein, und zwar in 19 Szenarien, die mit der ESE von Windows 11 erzeugt wurden (Einfügungen, Seitenteilungen,
Aktualisierungen, Löschungen und Zusammenführungen, Long Values, Sekundärindizes, Escrow-Aktualisierungen, offen
gebliebene Transaktionen, Seiten mit 4, 8 und 32 KB sowie ältere Datenbankformate) und bei einer „dirty“
`SRUDB.dat` von Windows 11 aus einem realen System. Protokolle von Windows 7 werden abgelehnt, weil keine Beispiele
zum Testen verfügbar waren.
