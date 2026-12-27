# Disk-Images einbinden { #mounting-disk-images }

`juntei mount` stellt die Dateien eines VHDX / E01 / Ex01-Disk-Images während seiner Laufzeit schreibgeschützt in einem Verzeichnis bereit. Werkzeuge wie Hayabusa und Juntei können sie ohne Extraktion und ohne root-Rechte untersuchen. Die Funktion verwendet FUSE und läuft unter Linux. Reader und Mount-Bibliothek werden in [ys-vhdx-parser](https://github.com/Yamato-Security/ys-vhdx-parser) gepflegt.

```bash
mkdir /mnt/host1
juntei mount host1-triage.vhdx /mnt/host1
```

In einem zweiten Terminal:

```bash
hayabusa dfir-timeline -d /mnt/host1 -o host1-hayabusa.csv
juntei auto-parse -d /mnt/host1 -o host1-juntei
```

Drücken Sie im ersten Terminal Strg+C, um die Einbindung aufzuheben, oder führen Sie
`fusermount3 -u /mnt/host1` aus.

## Was die Einbindung zeigt { #what-the-mount-shows }

- Am Einhängepunkt erscheinen die Dateien des NTFS-Volumes. Ein gesichertes Image kann Verzeichnisse wie `C` und `LongFileNames` sowie Volume-Metadaten wie `$MFT` enthalten. Mehrere NTFS-Volumes erscheinen als `Volume1`, `Volume2` usw.
- Jede Datei ist schreibgeschützt und gehört dem Besitzer des Einhängepunkts. Die Dateizeiten sind die
  NTFS-Zeiten aus `$STANDARD_INFORMATION`.
- Namen werden so aufgelistet, wie NTFS sie speichert, und exakt nachgeschlagen. DOS-8.3-Namen und
  alternative Datenströme werden nicht angezeigt.
- Lokale WOF-Dateien (XPRESS4K, XPRESS8K, XPRESS16K und LZX) werden bei Bedarf dekomprimiert. Das Limit von 1 GiB pro Datei gilt für die normale LZNT1-Dekomprimierung. EFS-Dateien und App-Ausführungsaliase lassen sich nicht als reguläre Dateien öffnen. Heruntergeladene OneDrive-Dateien lassen sich normal öffnen. Symbolische Links und nur online verfügbare Dateien haben keine lokalen Daten und lassen sich nicht öffnen.

## Die Beweise werden nicht verändert { #the-evidence-is-not-changed }

Das Image wird schreibgeschützt geöffnet; der Mount verweigert Schreibzugriffe. Bei einem nicht sauber geschlossenen VHDX wird das ausstehende Protokoll nur im Arbeitsspeicher angewendet und nie zurückgeschrieben. Manche DiscUtils-Writer lassen die Sprunganweisung und die Signatur `55 AA` im NTFS-Bootsektor auf null; Juntei liest solche Volumes unverändert.

## Verwendung { #usage }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei mount <IMAGE> <MOUNTPOINT> [OPTIONS]

Input:
  <IMAGE>       The disk image (VHDX or E01; a split E01 image from its first segment)
  <MOUNTPOINT>  An existing directory to mount its NTFS volumes at, read-only, until Ctrl+C

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

## Abbilder nativ mit auto-parse parsen { #parsing-every-image-with-auto-parse }

Mit `--vhdx` liest `auto-parse` VHDX nativ unter **Linux, macOS und Windows**, über [ys-vhdx-parser](https://github.com/Yamato-Security/ys-vhdx-parser). OS-Mount, FUSE und Administratorrechte sind nicht erforderlich.

```bash
# A directory of images, searched recursively
juntei auto-parse -d /cases/vhdx --vhdx -o parsed
# One image
juntei auto-parse -d host1.vhdx --vhdx -o parsed -j timeline.jsonl
```

Bei `--image-layout auto` wird ein Volume mit `Windows` im Stammverzeichnis und ohne Merkmale einer Sammlung für die Wiederherstellung von Verzeichnisindizes als Datenträger behandelt. Verwenden Sie `--image-layout collection` für eine logische Sammlung, besonders wenn sie in das Stammverzeichnis des Volumes abgeflacht wurde; damit werden nur exportierte Indizes gelesen. Verwenden Sie `--image-layout disk`, um ausdrücklich die nativen Indizes wiederherzustellen. Native Quellen enden auf `:$INDEX_ALLOCATION:$I30`.

Die Parser benötigen Dateipfade. Daher kopiert Juntei die Dateien, die die Parser lesen, mit begrenzten Puffern in ein privates temporäres Verzeichnis: Registry-Hives und ihre Transaktionsprotokolle, NTFS-Metadatendateien, Datenbanken, Prefetch-Dateien, Verknüpfungen, Jump Lists, Outlook-Dateien, PSReadLine-Verlaufsdateien, Indexdateien des Papierkorbs, RDP-Bitmap-Caches, Protokolle von Fernzugriffstools, Dateien des Defender-Erkennungsverlaufs und Defender-Quarantäneordner. Die Transaktionsprotokolle und Checkpoint-Dateien neben einer ESE-Datenbank werden mit ihr kopiert, sodass eine „dirty“ Datenbank mit eingespielten Protokollen gelesen wird (siehe [ESE-Log-Wiedergabe](ese-recover.md)). Jede andere Datei wird ein leerer Platzhalter mit ihrer ursprünglichen Änderungszeit, sodass Verzeichnisse und Pfade wie auf dem Datenträger aussehen. persistence-hunter liest den Inhalt eines Platzhalters nur bei Bedarf aus dem Abbild, etwa eine ausführbare Datei, auf die ein Persistenzeintrag verweist. **Es muss Platz für die kopierten Dateien vorhanden sein**, zusätzlich zu den Ergebnissen. Nullbereiche werden, soweit unterstützt, als Löcher geschrieben. Namen, Struktur, Hardlinks und Änderungszeiten bleiben erhalten. Die Änderungszeiten der PowerShell-Verlaufsdateien sowie die Erstellungs-, Änderungs- und Zugriffszeiten der LNK- und Jump-List-Quelldateien stammen aus einem Snapshot der ursprünglichen NTFS-Metadaten, niemals aus den temporären Dateien. Regulärer Abschluss, auch mit Parserfehlern, entfernt die Kopien; erzwungene Beendigung kann sie zurücklassen. Die Quelle bleibt schreibgeschützt; ausstehende VHDX-Logs werden nur im Speicher angewendet.

Hosterkennung, CSV/JSON/JSONL und `-j` nutzen dieselbe Verarbeitung wie normale Beweisverzeichnisse. `Image` in `manifest.json` bezeichnet das Originalabbild, `EvidenceRoot` den relativen Pfad innerhalb des vorbereiteten Abbildbaums. Nicht lesbare Abbilder, Volumes und Dateien sowie Dateinamen, die sich nicht sicher darstellen lassen, erscheinen in `ImageErrors` und in den Fehlerzeilen von `manifest.csv`. Lesbare Beweise werden trotzdem geparst, und der Prozess endet mit dem Exitstatus 1, wenn eine Abbildeingabe unvollständig war. Unsichere oder mehrdeutige Namen werden abgewiesen, statt stillschweigend umbenannt zu werden. Außer den oben genannten Verzeichnisindizes werden benannte NTFS-Streams wie der alternative Datenstrom `Zone.Identifier` nicht extrahiert; als normale Dateien gesammelte Artefakte bleiben verfügbar.

Der separate `mount`-Befehl stellt anderen Programmen ein Dateisystem bereit und benötigt weiterhin Linux FUSE. `auto-parse --vhdx` verwendet ihn nicht.

Das Staging verwendet standardmäßig ein privates Verzeichnis im Dateisystem der Ausgabe. Mit `--temp-dir` wählen Sie ein vorhandenes Verzeichnis auf einem anderen Datenträger. Quellmetadaten bleiben separat im Ausgabedateisystem, damit bereits lesbare Dateien auch bei vollem Staging-Datenträger analysiert werden können. Planen Sie Platz für die Kopien und die Ergebnisse ein; ist das Ausgabedateisystem selbst voll, können keine Ergebnisse gespeichert werden. Ctrl+C stoppt die Parserprozesse, entfernt den privaten Arbeitsbereich und beendet den Lauf mit Code 130. Eine erzwungene Beendigung wie SIGKILL oder ein Stromausfall kann dennoch Kopien hinterlassen. Nicht lesbare Unterverzeichnisse werden bei der Imagesuche übersprungen; ein nicht lesbares Eingabewurzelverzeichnis bleibt ein Fehler.

Das Staging-Verzeichnis muss außerhalb des Ausgabeverzeichnisses liegen. Unter Linux und macOS stoppen auch SIGTERM und SIGHUP die Parserprozesse und bereinigen den Arbeitsbereich.

```bash
juntei auto-parse --vhdx -d evidence.vhdx -o parsed --temp-dir /large-disk/work
```

## E01- und Ex01-Datenträgerabbilder { #e01-and-ex01-disk-images }

`--e01` liest physische EWF1- (`.E01`) und EWF2-Abbilder (`.Ex01`) nativ unter **Linux, macOS und Windows**, ohne FUSE, Betriebssystem-Mount oder Administratorrechte. Es verwendet [ys-e01-parser](https://github.com/Yamato-Security/ys-e01-parser) und dieselbe oben beschriebene NTFS-Verarbeitung.

Geben Sie bei geteilten Abbildern das erste Segment an. Alle zugehörigen Dateien einschließlich `.E02` müssen mit ihren ursprünglichen Namen daneben liegen. Ganze Datenträger (MBR/GPT) und einzelne NTFS-Volumes werden unterstützt. Verwenden Sie `--vhdx --e01` für ein Verzeichnis, das beide Formate enthält.

Dieselben Anforderungen an temporären Speicher und Quellmetadaten gelten. E01-Abbilder enthalten meist ganze Datenträger, und alle Abbilder werden vor Beginn der Analyse bereitgestellt; kopiert werden aber nur die Dateien, die die Parser lesen, meist ein kleiner Teil des belegten Speichers. Abbilder werden nur gelesen. Erfassungslücken und beim Öffnen oder Lesen erkannte Schäden erscheinen in `ImageErrors` und `manifest.csv`; lesbare Ergebnisse bleiben erhalten, der Exit-Code ist 1. Geprüft werden gelesene Daten, nicht alle Chunks oder der Hash des gesamten Mediums. Logische Dateien `.L01` und `.Lx01` werden abgewiesen; eine Passwortoption gibt es nicht.

Der separate Befehl `mount` benötigt weiterhin Linux FUSE, die native automatische Verarbeitung nicht.

```bash
juntei auto-parse --e01 -d evidence -o parsed
juntei auto-parse --e01 -d disk.E01 -o parsed
juntei auto-parse --vhdx --e01 -d evidence -o parsed -j timeline.jsonl
```

## Anforderungen für OS-sichtbare Mounts { #os-visible-mount-requirements }

`juntei mount` benötigt Linux FUSE 3 (`fusermount3`) und Zugriff auf `/dev/fuse`. Unter Windows und macOS steht die oben beschriebene native Analyse bereit.
