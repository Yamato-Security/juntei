# YARA-Scan { #yara-scan }

Juntei untersucht gesammelte Dateien mit der portablen Rust-Engine. Windows, macOS und Linux werden unterstützt. Dateien werden nur als Daten gelesen, niemals ausgeführt. Der Befehl ist unabhängig von der automatischen Artefaktanalyse.

## Regeln auswählen { #choose-rules }

Core ist die Voreinstellung und priorisiert Genauigkeit und Leistung. Extended erweitert die Suche. Full bietet die größte Abdeckung, kann aber mehr Fehlalarme erzeugen.

```bash
juntei yara-scan -d evidence/ -o yara-core/
juntei yara-scan -d evidence/ --ruleset extended -o yara-extended/
juntei yara-scan -d evidence/ --ruleset full -o yara-full/ -t jsonl
juntei yara-scan -d evidence/ --rules local-rules/ -o yara-offline/
```

`--rules <FILE_OR_DIRECTORY>`: Lokale UTF-8-Regeldatei oder lokales Regelverzeichnis; kein Download. Verzeichnisse werden rekursiv durchsucht. Includes bleiben im gewählten Regelverzeichnis und werden einmal in Abhängigkeitsreihenfolge aufgelöst. Ungültige oder nicht unterstützte Regeln beenden die Kompilierung, statt stillschweigend verworfen zu werden.

## Grenzen und Umfang { #limits-and-scope }

Alle regulären Dateien sind geeignet, auch wiederhergestellte Quarantäneinhalte. Symbolische Links und Spezialdateien werden übersprungen. Archive und Datenträgerabbilder werden nicht entpackt; laufender Arbeitsspeicher wird nicht untersucht. Verwenden Sie stabile extrahierte Dateien und ein neues Ausgabeverzeichnis außerhalb der Beweise.

- `-T, --threads <N>`: Parallele Scans; standardmäßig CPU-Anzahl, höchstens 8.
- `--timeout <SECONDS>`: Zeitlimit für die Auswertung jeder Datei in Sekunden; Standard: 60.
- `--max-file-mib <MIB>`: Optionale maximale Dateigröße in MiB; standardmäßig unbegrenzt. Gilt auch für MFTs, sofern nicht überschrieben. Dateien über einer ausdrücklich gesetzten Grenze werden als übersprungen gemeldet.
- `--rules-release YYYYMMDD`: Forge-Veröffentlichungsdatum oder standardmäßig latest. Heruntergeladene Quellen und Hashwerte werden zur Reproduzierbarkeit gespeichert.

## Ergebnisse { #results }

- `YaraDetections.csv` / `YaraDetections.jsonl`: Treffer je Regel und Datei, mit relativen Pfaden, den Computernamen aus den Beweisen, Hashwerten, Metadaten und begrenzten Trefferpositionen. Getroffene Bytes werden nicht exportiert.
- `YaraFiles.csv` / `YaraFiles.jsonl`: Abdeckung je Datei, einschließlich übersprungener Dateien, Lesefehler, Zeitüberschreitungen und Teilergebnisse.
- `Summary.json`: Abschlussstatus, Einstellungen, Anzahlen, Engine-Version und Quellhashwerte.
- `Rules.yar`: Exakte heruntergeladene Regeln oder ein aufgelöster Schnappschuss lokaler Regeln.
- `CompilationWarnings.txt` / `CompilationError.txt`: Kompilierungswarnungen oder Fehler bei fehlgeschlagener Kompilierung.

Exit-Codes: 0 bedeutet vollständig, 3 unvollständige Abdeckung, 2 Einrichtungs-/Ausgabefehler und 130 Abbruch. Ein Treffer ist ein Ermittlungsansatz, kein Nachweis einer Kompromittierung; fehlende Treffer beweisen nicht, dass das System sauber ist. Prüfen Sie Regeltitel und Artefaktkontext. Die Quarantäne muss dekodiert werden, bevor sich ihre Inhalte identifizieren lassen.

## MFT-Treffer und Wiederherstellung { #mft-recovery }

MFTs werden einzeln und ohne standardmäßige Größenbegrenzung in zwei Durchgängen verarbeitet: Zuerst werden die Rohbytes wie jede andere Datei in den Speicher eingeblendet und geprüft, dann wird jeder FILE-Datensatz einzeln aus der Datei gelesen und jeder residente DATA-Stream als eigene Datei geprüft, unabhängig vom Ergebnis des Rohdurchgangs. Nur eigenständig passende Streams werden wiederhergestellt. Nichtresidente Inhalte werden gezählt, nicht exportiert, weil ihre Bytes nicht in der MFT liegen; beschädigte Datensätze werden gemeldet und machen die Abdeckung unvollständig.

`--max-file-mib <MIB>` → `--max-mft-mib <MIB>` · `--max-mft-recoveries <N>`

Standardmäßig werden höchstens 1000 Streams pro Lauf wiederhergestellt. Grenzen, beschädigte Datensätze und Zeitüberschreitungen bleiben sichtbar. Gespeicherte Namen erhalten die Quarantäne-Endung; Beweisverzeichnisse werden nicht nachgebildet.

`YaraMFTResults.csv` / `YaraMFTResults.jsonl` · `RecoveredMFT/` · `.quarantined`

## Weitere Informationen { #further-details }

- [Engine: Boreal](https://github.com/vthib/boreal)
- [Regelpakete: YARA Forge](https://github.com/YARAHQ/yara-forge)
- [Ausführliche Nutzung und Feldreferenz (Englisch)](https://github.com/Yamato-Security/juntei/blob/main/docs/yara-scan.md)
- [Ausführliche Nutzung und Feldreferenz (Japanisch)](https://github.com/Yamato-Security/juntei/blob/main/docs/yara-scan.ja.md)
