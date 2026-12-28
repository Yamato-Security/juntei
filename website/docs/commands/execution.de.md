# Dateibefehle { #file-commands }

`parse-file` verarbeitet artefaktspezifische Dateien: Prefetch, Verknüpfungen, Jump Lists, die Nutzungsprotokolle von .NET Framework, den URL-Cache von CryptoAPI, den Defender-Erkennungsverlauf, die Defender-Protokolle und die Defender-Quarantäne, die Protokolle der Windows-Firewall, die gespeicherten Tabs des Editors von Windows 11,
den PowerShell-Verlauf und die PowerShell-Transkripte,
die PST-, OST-, MSG- und OFT-Dateien von Outlook, die Indexdateien des Papierkorbs, die Aufgabendateien der Aufgabenplanung, die Protokolle von AnyDesk, TeamViewer, Splashtop, RustDesk, Atera und ScreenConnect, die Zugriffsprotokolle von IIS, Apache, Nginx und Tomcat die Verläufe von Unix-Shells und der Eingabeaufforderungen von Python und Node.js sowie die Miniaturansichten-Caches des Explorers. Automatische Jump Lists verwenden einen Compound-File-Container; benutzerdefinierte Jump Lists verwenden ein anderes
binäres Layout. Beide gehören zum selben Artefaktbefehl.

Windows 11 22H2+ · [Protokolle des Programmkompatibilitäts-Assistenten](../artifacts/pca.md) · `PcaAppLaunchDic.txt` · `PcaGeneralDb*.txt`

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file <COMMAND> [OPTIONS]

Commands:
  clr-usage-logs         Parse the .NET Framework's assembly usage logs (CLR_v4.0\UsageLogs\<program>.log)
  cryptnet-url-cache     Parse CryptoAPI's URL cache (certutil -urlcache downloads, CRLs and OCSP responses)
  defender-history       Parse Defender detection history
  defender-logs          Parse Defender MPLog and MPDetection logs
  defender-quarantine    Parse Defender quarantine
  firewall               Parse Windows Firewall logs (pfirewall.log and pfirewall.log.old)
  group-policy           Read cached, local and SYSVOL Group Policy files
  help                   Print this message or the help of the given subcommand(s)
  iis                    Parse IIS W3C and HTTPERR logs and optionally evaluate Sigma rules
  jump-lists             Parse Jump Lists
  lnk                    Parse shortcuts
  notepad-tabs           Parse Windows 11 Notepad's saved tabs and windows (TabState and WindowState)
  outlook                Parse Outlook PST, OST, MSG and OFT files
  pca                    Parse Windows 11 Program Compatibility Assistant logs
  powershell-history     Parse PowerShell command history (PSReadLine)
  powershell-transcript  Parse PowerShell transcripts (Start-Transcript and transcription policy)
  prefetch               Parse Prefetch files
  rdp-cache              Parse RDP bitmap caches (Cache????.bin and bcache*.bmc) and save their screen tiles as images
  recycle-bin            Parse Recycle Bin index files ($I files)
  remote-access          Parse AnyDesk, TeamViewer, Splashtop, RustDesk, Atera and ScreenConnect logs
  scheduled-tasks        Parse scheduled task definitions (Windows\System32\Tasks XML, Windows\Tasks .job files and exports)
  shell-history          Parse Unix shell, Python and Node.js command histories (Git Bash and WSL)
  thumbcache             Parse Windows thumbnail caches (thumbcache_*.db) and save their images
  web-access-logs        Parse Apache, Nginx and Tomcat access logs and optionally evaluate Sigma rules
  wmi-repository         Inventory WMI repository classes, instances and permanent event subscriptions

Options:
  -h, --help  Print help
```

## `parse-file clr-usage-logs` { #parse-file-clr-usage-logs }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file clr-usage-logs <INPUT> [OPTIONS]

Read the logs the .NET Framework 4 runtime writes for Auto NGen: UsageLogs\<program>.log in the
CLR_v4.0, CLR_v4.0_32 and CLR_v4.0_ARM64 folders of each profile's AppData\Local\Microsoft. One row
per log, with the program it is named after, the user from the profile path and the GAC assemblies
and native images the program loaded. The logs hold no times.

Input:
  -d, --directory <DIR>  Directory to search recursively for CLR usage logs (.log files in Microsoft\CLR_*\UsageLogs folders)
  -f, --file <FILE>      File path to one CLR usage log

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
  -C, --clobber             Overwrite files when saving

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file clr-usage-logs -d evidence/ -o clr-usage-logs.csv
juntei parse-file clr-usage-logs -f Users/analyst/AppData/Local/Microsoft/CLR_v4.0/UsageLogs/powershell.exe.log -t json
```

Ein Datensatz pro Protokoll: das Programm, nach dem es benannt ist, der Benutzer aus dem Profilpfad, die Architektur
der Laufzeitumgebung sowie die Bindungskontexte, GAC-Assemblys und nativen Images aus seinen Zeilen. Die Protokolle
enthalten keine Zeiten; lesen Sie stattdessen die `$MFT`-Zeiten der Dateien. Die Zusammenfassung listet die Benutzer
und Programme auf. Siehe [.NET-CLR-Nutzungsprotokolle](../artifacts/clr-usage-logs.md).

## `parse-file cryptnet-url-cache` { #parse-file-cryptnet-url-cache }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file cryptnet-url-cache <INPUT> [OPTIONS]

Read the MetaData and Content files of each CryptnetUrlCache folder: the URL, last sync time and HTTP
response details of everything CryptoAPI and certutil -urlcache downloaded, with the content's hashes.

Input:
  -d, --directory <DIR>  Directory to search recursively for CryptnetUrlCache folders
  -f, --file <FILE>      File path to one MetaData file (its Content file is read from ..\Content)

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
  -C, --clobber             Overwrite files when saving

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file cryptnet-url-cache -d evidence/ -o cryptnet-url-cache.csv
juntei parse-file cryptnet-url-cache -f CryptnetUrlCache/MetaData/42144B09D3FB4C625C8B9515846C4CD0 -t jsonl
```

Ein Datensatz pro Cache-Eintrag, mit der URL, ihrer letzten Synchronisierungszeit (UTC), den Details der
Serverantwort sowie der Art und den Hashes des Inhalts. Die Zusammenfassung listet Downloads auf, die keine
Zertifikatsdaten sind, etwa eine mit `certutil -urlcache` abgerufene Datei. Siehe
[CryptnetUrlCache](../artifacts/cryptnet-url-cache.md).

## `parse-file defender-history` { #parse-file-defender-history }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file defender-history <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Directory to search recursively for detection history files (Scans\History\Service\DetectionHistory\<nn>\<GUID>)
  -f, --file <FILE>      File path to one detection history file (DetectionHistory\<nn>\<GUID>)

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
  -C, --clobber             Overwrite files when saving

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file defender-history -d evidence/ -o defender-history.csv
juntei parse-file defender-history -f DetectionHistory/02/6AFE33A0-19BA-4FFF-892F-B700539D7D63 -t jsonl
```

Ein Datensatz je Ressource jeder Erkennung, einschließlich Bedrohungen, die Defender nie unter Quarantäne gestellt hat. Siehe
[Defender-Erkennungsverlauf](../artifacts/defender-history.md).

## `parse-file defender-logs` { #parse-file-defender-logs }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file defender-logs <INPUT> [OPTIONS]

Read the protection logs (MPLog-*.log) and detection logs (MPDetection-*.log) in
ProgramData\Microsoft\Windows Defender\Support.

Input:
  -d, --directory <DIR>  Directory to search recursively for Defender logs (MPLog-*.log and MPDetection-*.log)
  -f, --file <FILE>      File path to one Defender log (MPLog-*.log or MPDetection-*.log)

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
  -C, --clobber             Overwrite files when saving

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file defender-logs -d evidence/ -o defender-logs.csv
juntei parse-file defender-logs -f MPLog-20220310-113238.log -t jsonl
```

Ein Datensatz je Eintrag, den die Schutz- und Erkennungsprotokolle von Defender schreiben: gescannte Programme,
Erkennungen und was dagegen unternommen wurde, Befehlszeilen, Cloud-Abfragen mit Hashes, blockierte Dateien,
Verhaltensüberwachung, Ausschlüsse sowie Starts und Versionen des Dienstes. Siehe
[Defender-Schutzprotokolle](../artifacts/defender-logs.md).

## `parse-file defender-quarantine` { #parse-file-defender-quarantine }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file defender-quarantine <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Directory to search recursively for Defender quarantine folders (a volume, a Quarantine folder, a collection of hosts)
  -f, --file <FILE>      File path to one quarantine entry (Quarantine\Entries\{GUID})

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
      --extract <DIR>       Write quarantined files (likely malware, never run) with a .quarantined extension
  -C, --clobber             Overwrite files when saving or extracting

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file defender-quarantine -d evidence/ -o quarantine.csv
juntei parse-file defender-quarantine -d evidence/ -o quarantine.csv --extract isolated-output/
```

Die Extraktion bewahrt binäre Sicherheitsstreams und erstellt zusätzlich lesbare `.security_descriptor.txt`-Berichte mit
Besitzer, Berechtigungen und SDDL. Siehe [Defender-Quarantäne](../artifacts/defender-quarantine.md).

## `parse-file firewall` { #parse-file-firewall }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file firewall <INPUT> [OPTIONS]

Read Windows Firewall's text logs: pfirewall.log and pfirewall.log.old in
Windows\System32\LogFiles\Firewall, or a log at another path. One row per allowed connection,
dropped packet or lost-events line, each read by the log's #Fields header. Times stay as written, in
the computer's local time.

Input:
  -d, --directory <DIR>  Directory to search recursively for Windows Firewall logs (pfirewall.log, pfirewall.log.old and .log or .old files with the firewall's header)
  -f, --file <FILE>      File path to one Windows Firewall log

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
  -C, --clobber             Overwrite files when saving

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file firewall -d evidence/ -o firewall.csv
juntei parse-file firewall -f Windows/System32/LogFiles/Firewall/pfirewall.log -t jsonl
```

Ein Datensatz pro Zeile des Protokolls, gelesen anhand des eigenen `#Fields`-Headers des Protokolls: jede Verbindung,
die die Firewall zugelassen hat, jedes verworfene Paket und jede Zeile über verlorene Einträge. Die Zeit bleibt, wie sie
geschrieben wurde, in der Ortszeit des Computers. Die Zusammenfassung listet die Quellen verworfener Pakete und die
zugelassenen eingehenden Verbindungen nach lokalem Port auf. Siehe [Windows-Firewall-Protokolle](../artifacts/firewall.md).

## `parse-file group-policy` { #parse-file-group-policy }

[Gruppenrichtliniendateien](../artifacts/group-policy.md#files) — Lokale Richtlinien, zwischengespeicherte Vorlagen, Registrierungseinstellungen, Sicherheitsvorlagen, Einstellungen und Skriptzuweisungen

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file group-policy <INPUT> [OPTIONS]

Read GPT.ini, Registry.pol, GptTmpl.inf, preference XML, policy comments and script registrations.

Input:
  -d, --directory <DIR>  Directory to search recursively for Group Policy evidence
  -f, --file <FILE>      Path to one input file

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. With -t and without -o, the records are written to stdout
  -C, --clobber             Overwrite files when saving

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```shell
juntei parse-file group-policy -d evidence/ -o GroupPolicy.csv
juntei parse-file group-policy -f Registry.pol -t jsonl
```

## `parse-file iis` { #parse-file-iis }

Juntei parst IIS-W3C-Protokolle mit der Felddeklaration, die für die jeweilige Anfrage gilt. Die Zugriffszeit ist UTC. Pfad und Abfrage der Anfrage behalten ihre protokollierte Kodierung. Über Quelldatei und Zeilennummer finden Sie den ursprünglichen Beleg.

Verwenden Sie IIS-Dateien mit der Endung `.log` und einer `#Fields:`-Zeile mit `cs-uri-stem`. Juntei überspringt die Zeilen vor der ersten unterstützten Felddeklaration.

Juntei liest auch Fehlerprotokolle von HTTP.sys, deren `#Fields:`-Zeile `cs-uri` und `s-reason` deklariert. Sie liegen in `Windows/System32/LogFiles/HTTPERR`. Filtern Sie `LogType` nach `HTTPERR`, und prüfen Sie dann `ErrorReason` und `QueueName`. HTTP.sys kann einen Fehler protokollieren, bevor die Anfrage IIS erreicht. Ein fehlender Status lässt den Ausgang offen. Sigma-Regeln für einzelne Datensätze werden auch auf diese Fehler angewendet; IIS-Korrelationen schließen sie aus.

`LoggedURI` enthält den vollständigen von HTTP.sys protokollierten Wert von `cs-uri`. HTTP.sys kann ihn bereits dekodiert oder gekürzt haben. Die Aufteilung am ersten `?` in `URIStem` und `URIQuery` ist daher nur eine Annäherung.

Trifft eine Basisregel, die in einer eigenen Korrelation verwendet wird, auf einen HTTPERR-Eintrag zu, warnt der Scanner einmal pro Scan und zählt die unterdrückten Alarme. Mit `generate: true` im Sigma-Block `correlation` bleiben einzelne Alarme erhalten. HTTPERR-Einträge bleiben von der Korrelation ausgeschlossen.

Die IIS2heal-Regeln erkennen verdächtige User-Agents, Payload-Fragmente und mögliche Webshell-Pfade. Eine Korrelation sucht für denselben Client und dieselbe Website nach einer Umleitung oder Ablehnung, auf die weniger als 30 Minuten später eine `200` folgt. Der Pfad muss unterschiedlich geschrieben sein, nach der Normalisierung aber übereinstimmen. Die zweite Anfrage muss `-` in `cs-username` enthalten; eine fehlende Spalte genügt nicht.

```sh
juntei parse-file iis -d evidence -o iis-results --sigma
juntei parse-file iis -f httperr1.log -o http-errors --sigma
juntei parse-file iis -f u_ex261210.log -o json-results -t jsonl --sigma-rules local-rules
juntei auto-parse -d evidence -o parsed --sigma
```

Der Sigma-Scan ist optional. Die mitgelieferten Regeln enthalten Anfrageindikatoren für NemesIIS und IIS2Bleed. Ein Alarm kann auch auf eine Sondierung oder einen erfolglosen Versuch hinweisen. Prüfen Sie den HTTP-Status und Belege vom Endpunkt, bevor Sie darauf schließen, dass Code ausgeführt wurde. `--sigma-rules` lädt auch Sigma-Korrelationsregeln. Die mitgelieferte IIS2Bleed-Korrelation meldet eine Anfrage nach einem 8.3-Kurznamen, auf die derselbe Client eine Bereichsantwort erhält. Juntei verknüpft Anfragen nach Server und Website. Lässt IIS diese Felder weg, legen Sie die rotierten Protokolle jeder Website zusammen in einem eigenen Verzeichnis ab.

Die [gemeinsamen IIS-Regeln](https://github.com/Yamato-Security/iis-sigma-rules) suchen im dekodierten URI nach SQL-Injection, Cross-Site-Scripting, eingeschleusten Betriebssystembefehlen, Pfadtraversierung und serverseitiger Anfragefälschung (SSRF). Die sechs Regeln für Angriffsmuster im URI ignorieren gewöhnliche `404`-Antworten. Passt das Muster, melden sie dennoch `404.5`, `404.11`, `404.18` und `404.19`, da die IIS-Anforderungsfilterung den Versuch blockiert haben kann. Behalten Sie beim Export der Protokolle `sc-substatus` bei. W3C-Standardprotokolle enthalten den Inhalt von POST-Anfragen nicht.

Die Regeln erkennen in IIS-Protokollen auch für ProxyShell typische Exchange-Routen, ungewöhnliche POST-Anfragen an statische Exchange-Ressourcen, Hinweise auf SharePoint ToolShell, Sondierungen nach 8.3-Dateinamen mit Platzhaltern sowie POST-Anfragen an den Bash-Endpunkt von F5 iControl. Behalten Sie `cs-uri-query` und `cs(Referer)` bei, sofern vorhanden.

Weitere Regeln melden Zugriffe auf sensible Pfade, erzwungenes Browsen, Skripte in Upload-Ordnern und User-Agents von Scannern. Eine `304`-Antwort enthält keine Dateidaten. Ein erfolgreiches `PUT` auf einen Skriptpfad hat höhere Priorität als `MOVE` oder `COPY` über WebDAV. Prüfen Sie die Dateiaktivität, um das Ziel zu bestimmen. Die Regel für Passwortversuche meldet mindestens 20 fehlgeschlagene IIS-Anmeldungen eines Clients an derselben Website innerhalb von fünf Minuten.

Die Regel für CVE-2026-105519 prüft `cs-uri-stem` und `cs-uri-query` gemeinsam auf ein Traversal-Muster am Übergang vom Pfad zur Abfrage. Sie meldet Versuche auch bei einer Fehlerantwort des Servers. Eine Antwort mit `200` allein beweist keine Umgehung der Autorisierung.

Juntei überspringt IIS-Protokolleinträge, die es als FTP, SMTP oder NNTP erkennen kann. Da ein stark genutzter Server Millionen Anfragen protokollieren kann, fügt [`super-timeline`](super-timeline.md) nur die Sigma-Alarme hinzu, sofern Sie nicht `--include-iis-requests` angeben.

Für Apache, Nginx und Tomcat verwenden Sie [`parse-file web-access-logs`](#parse-file-web-access-logs). Der Befehl schreibt dieselben Anfragespalten und wendet die Regeln an, die nicht nur für IIS gelten.

[IIS W3C](https://learn.microsoft.com/en-us/iis/configuration/system.applicationhost/sites/site/logfile/) · [Sigma / NemesIIS](https://github.com/Yamato-Security/juntei/blob/dev/THIRD_PARTY_NOTICES/iis/README.md)

## `parse-file jump-lists` { #parse-file-jump-lists }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file jump-lists <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Directory to search recursively for jump lists (*.automaticDestinations-ms, *.customDestinations-ms)
  -f, --file <FILE>      File path to one jump list
      --code-page <CP>   Code page of text in links that isn't Unicode: the system's ANSI code page (932 for Japanese) [default: 1252]

Output:
  -o, --output <PATH>       Save every entry: a directory of CSV tables, or a file (json, jsonl)
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, json and jsonl are written to stdout
  -C, --clobber             Overwrite files when saving

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file jump-lists -d evidence/ -o jump-lists
juntei parse-file jump-lists -f sample.automaticDestinations-ms -t jsonl | jq .
```

Siehe [Jump Lists](../artifacts/jump-lists.md).

## `parse-file lnk` { #parse-file-lnk }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file lnk <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Directory to search recursively for shortcuts (*.lnk)
  -f, --file <FILE>      File path to one shortcut
      --code-page <CP>   Code page of text that isn't Unicode: the system's ANSI code page (932 for Japanese) [default: 1252]

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
  -C, --clobber             Overwrite files when saving

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file lnk -d evidence/ -o lnk.csv
juntei parse-file lnk -f suspicious.lnk -t jsonl | jq .
```

Siehe [LNK-Verknüpfungen](../artifacts/lnk.md).

## `parse-file notepad-tabs` { #parse-file-notepad-tabs }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file notepad-tabs <INPUT> [OPTIONS]

Read the files Windows 11 Notepad keeps its session in (LocalState\TabState and WindowState in its
package folder): each tab's file path, encoding, settings and text, with unsaved edits replayed, and
each window's tab order and position.

Input:
  -d, --directory <DIR>  Directory to search recursively for Notepad's TabState and WindowState folders
  -f, --file <FILE>      File path to one tab or WindowState file (the files of the same tab or window beside it are read too)

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
  -C, --clobber             Overwrite files when saving

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file notepad-tabs -d evidence/ -o notepad-tabs.csv
juntei parse-file notepad-tabs -f LocalState/TabState/a5fe7595-b7c3-4a7a-9c86-a14c41a5812d.bin -t jsonl
```

Ein Datensatz pro Tab und einer pro WindowState-Kopie. Ein Tab zeigt Pfad, Kodierung und Zeilenenden seiner
gespeicherten Datei, seine Einstellungen und seinen Text, wobei die nicht gespeicherten Bearbeitungen angewendet sind,
die der Editor hinter dem Text aufbewahrt. Ein Fenster zeigt seine Tabs in Reihenfolge, den aktiven Tab sowie seine
Position und Größe. Die Zusammenfassung listet jeden Tab mit nicht gespeichertem Text auf. Siehe
[Editor-Tabs (Notepad)](../artifacts/notepad-tabs.md).

## `parse-file outlook` { #parse-file-outlook }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file outlook <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Directory to search recursively for Outlook files (*.pst, *.ost, *.msg, *.oft)
  -f, --file <FILE>      File path to one PST, OST, MSG or OFT file (told apart by its contents, whatever its name)
      --code-page <CP>   Code page of text that isn't Unicode, for items that don't give theirs: the system's ANSI code page (932 for Japanese) [default: 1252]

Output:
  -o, --output <PATH>              Save every row: a directory of CSV tables, or a file (json, jsonl)
  -t, --output-type <TYPE>         Output type: csv (default), json, jsonl. Without -o, json and jsonl rows are written to stdout
      --properties                 Also write every property of the stores, folders, items, recipients and attachments (the Properties table)
      --extract-attachments <DIR>  Write each attachment's data once to DIR, named by its SHA-256 (attachments can be malware: never run them)
  -C, --clobber                    Overwrite files when saving or extracting

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file outlook -d Users -o outlook-csv
juntei parse-file outlook -f mailbox.ost -t jsonl | jq 'select(.Table == "Items")'
juntei parse-file outlook -f invoice.msg -o msg-csv --properties --extract-attachments isolated-output/
```

Die Tabellen sind die gelesenen Dateien, ihre Ordner, jedes Element (mit den versteckten Elementen der Ordner und
den in Anhängen eingebetteten Elementen), Empfänger, Anhänge, Kontakte, Kalenderelemente und Aufgaben sowie mit
`--properties` jede Eigenschaft, wie gespeichert. Siehe [Outlook](../artifacts/outlook.md).

## `parse-file pca` { #parse-file-pca }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file pca <INPUT> [OPTIONS]

Read PcaAppLaunchDic.txt (each program's last launch) and PcaGeneralDb0.txt and PcaGeneralDb1.txt
(abnormal exits and other compatibility events) in C:\Windows\appcompat\pca.

Input:
  -d, --directory <DIR>  Directory to search recursively for PcaAppLaunchDic.txt and PcaGeneralDb<n>.txt
  -f, --file <FILE>      File path to one PCA log (PcaAppLaunchDic.txt or PcaGeneralDb<n>.txt)

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
  -C, --clobber             Overwrite files when saving

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file pca -d evidence/ -o pca.csv
juntei parse-file pca -f PcaAppLaunchDic.txt -t jsonl
```

Ein Datensatz pro Zeile der Startliste (der letzte Start jedes Programms) und der allgemeinen Datenbanken
(abnormale Beendigungen, blockierte Treiber, fehlgeschlagene Installationsprogramme und Resolver-Aufrufe), mit seiner
UTC-Zeit wie geschrieben. Siehe [Protokolle des Programmkompatibilitäts-Assistenten](../artifacts/pca.md).

## `parse-file powershell-history` { #parse-file-powershell-history }

```text
Usage: juntei parse-file powershell-history <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find PSReadLine history files (PSReadLine\*_history.txt)
  -f, --file <FILE>      Parse one history file, including a renamed copy

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  csv (default), json, jsonl
  -C, --clobber             Overwrite files when saving

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file powershell-history -d evidence/ -o powershell-history.csv
juntei parse-file powershell-history -f copied-history.txt -t jsonl
```

Geben Sie ohne `-o` die Option `-t` an, um Datensätze auf stdout zu schreiben; ohne beide Optionen erscheint eine Zusammenfassung. `json` schreibt einzelne formatierte Objekte, `jsonl` ein Objekt pro Zeile. Der eigenständige Befehl hat keine `-Z`-Option. Kodierung und Interpretation erläutert [PowerShell-Verlauf](../artifacts/powershell-history.md).

## `parse-file powershell-transcript` { #parse-file-powershell-transcript }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file powershell-transcript <INPUT> [OPTIONS]

Read the transcripts that Start-Transcript and transcription policy write
(PowerShell_transcript.<computer>.<id>.<time>.txt): each session's header, commands, output and end.

Input:
  -d, --directory <DIR>  Directory to search recursively for PowerShell_transcript.*.txt
  -f, --file <FILE>      File path to one PowerShell transcript (any name)

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
  -C, --clobber             Overwrite files when saving

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file powershell-transcript -d evidence/ -o transcripts.csv
juntei parse-file powershell-transcript -f transcript-copy.txt -t jsonl
```

Ein Datensatz pro Sitzungsbeginn, Befehl (mit seiner Ausgabe) und Sitzungsende, mit den Zeiten, die PowerShell in
der Ortszeit des Computers geschrieben hat. Ein Befehl hat nur mit Aufrufheadern eine Zeit. Siehe
[PowerShell-Transkripte](../artifacts/powershell-transcripts.md).

## `parse-file prefetch` { #parse-file-prefetch }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file prefetch <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Directory to search recursively for prefetch files (*.pf)
  -f, --file <FILE>      File path to one prefetch file

Records:
  -T, --timeline  One record per execution (the last 8 run times of every file), sorted by time

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. With -t and without -o, records are written to stdout
  -C, --clobber             Overwrite files when saving

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file prefetch -d evidence/ -o prefetch.csv
juntei parse-file prefetch -d evidence/ -T -o prefetch-timeline.csv
```

Siehe [Prefetch](../artifacts/prefetch.md).

## `parse-file rdp-cache` { #parse-file-rdp-cache }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file rdp-cache <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Directory to search recursively for RDP bitmap caches (Cache????.bin, bcache*.bmc)
  -f, --file <FILE>      File path to one RDP bitmap cache file

Output:
  -o, --output <FILE>       Save every tile's record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
  -x, --extract <DIR>       Save each cache file's tiles as BMP images (for RdpCacheStitcher) and a PNG collage, a folder per cache file
      --collage-only        With --extract, save only the collages
      --collage-width <N>   Tiles per row of the collages [default: 64]
  -C, --clobber             Overwrite files when saving or extracting

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file rdp-cache -d evidence/ -o rdp-cache.csv --extract rdp-cache/
juntei parse-file rdp-cache -f Cache0000.bin --extract rdp-cache/ --collage-only
```

Siehe [RDP-Bitmap-Cache](../artifacts/rdp-cache.md).

## `parse-file recycle-bin` { #parse-file-recycle-bin }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file recycle-bin <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Directory to search recursively for Recycle Bin index files ($I files)
  -f, --file <FILE>      File path to one $I file

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
  -C, --clobber             Overwrite files when saving

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file recycle-bin -d evidence/ -o recycle-bin.csv
juntei parse-file recycle-bin -f '$IABC123.docx' -t jsonl | jq .
```

Siehe [Papierkorb](../artifacts/recycle-bin.md).

## `parse-file remote-access` { #parse-file-remote-access }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file remote-access <INPUT> [OPTIONS]

Read connection_trace.txt, file_transfer_trace.txt and *.trace (AnyDesk), Connections_incoming.txt,
Connections.txt and TeamViewer*_Logfile.log (TeamViewer), SPLog.txt and FTCLog.txt (Splashtop),
the logs in a RustDesk folder, Atera's package logs (Packages\AgentPackage*\log.txt) and a
ScreenConnect client's user.config.

Input:
  -d, --directory <DIR>  Directory to search recursively for AnyDesk, TeamViewer, Splashtop, RustDesk, Atera and ScreenConnect logs
  -f, --file <FILE>      File path to one log (connection_trace.txt, ad_svc.trace, Connections_incoming.txt, TeamViewer15_Logfile.log, SPLog.txt…)
  -a, --all-lines        Include every log line, not only connections, sessions, addresses and file transfers

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
  -C, --clobber             Overwrite files when saving

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file remote-access -d evidence/ -o remote-access-logs.csv
juntei parse-file remote-access -f "C:/ProgramData/AnyDesk/connection_trace.txt" -t jsonl
```

Ein Datensatz je Verbindung, Sitzungsanfrage, Remote-ID oder -Adresse, Authentifizierung, Dateiübertragung,
Befehl und Sitzungsende, jeweils mit der Zeile und der Zeit wie geschrieben sowie der Grundlage seiner UTC-Zeit. Siehe
[Protokolle von Fernzugriffstools](../artifacts/remote-access-logs.md).

## `parse-file shell-history` { #parse-file-shell-history }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file shell-history <INPUT> [OPTIONS]

Read .bash_history, .sh_history (bash or ksh93), .zsh_history, .zhistory, fish_history (in
.local\share\fish), .python_history and .node_repl_history in user profiles and WSL home folders:
one row per command, with the time the shell wrote for it (bash time stamps, zsh EXTENDED_HISTORY,
fish).

Input:
  -d, --directory <DIR>  Directory to search recursively for history files in user profiles and WSL home folders
  -f, --file <FILE>      File path to one history file (another name is recognized by its content)

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
  -C, --clobber             Overwrite files when saving

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file shell-history -d evidence/ -o shell-history.csv
juntei parse-file shell-history -f copied/.zsh_history -t jsonl
```

Ein Datensatz je Verlaufseintrag, in Dateireihenfolge, mit dem Benutzer, der WSL-Distribution und der Zeit, die die
Shell für den Eintrag geschrieben hat (Zeitstempel von bash, `EXTENDED_HISTORY` von zsh und fish), in UTC. Die meisten
Einträge haben keine Zeit. Siehe [Unix-Shell- und REPL-Verlauf](../artifacts/shell-history.md).

## `parse-file scheduled-tasks` { #parse-file-scheduled-tasks }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file scheduled-tasks <INPUT> [OPTIONS]

Read the Task Scheduler's task definitions (the XML files in Windows\System32\Tasks), Task Scheduler 1.0's
.job files (Windows\Tasks) and exported task XML: one record per action, with the task's registration details,
principal, settings and triggers, and a .job file's last run time, exit code and status.

Input:
  -d, --directory <DIR>  Directory to search recursively for Windows\System32\Tasks folders and Windows\Tasks\*.job files (or a copied Tasks folder)
  -f, --file <FILE>      File path to one task file, .job file or exported task XML

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
  -C, --clobber             Overwrite files when saving

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file scheduled-tasks -d evidence/ -o scheduled-tasks.csv
juntei parse-file scheduled-tasks -f exported-task.xml -t jsonl
juntei parse-file scheduled-tasks -f At1.job -t json
```

Ein Datensatz je Aktion jeder Aufgabe (einer bei einer Aufgabe ohne Aktionen), mit dem Befehl oder COM-Handler,
dem Konto, unter dem die Aktion läuft, den Triggern in Worten, jeder Einstellung und den Registrierungsangaben. Die
`.job`-Dateien der Aufgabenplanung 1.0 (`Windows\Tasks\*.job`) füllen dieselben Spalten und ergänzen die letzte
Ausführungszeit (Ortszeit), den Exit-Code und den Status; ein Konto zeichnen sie nicht auf. Zeiten bleiben wie
geschrieben, mit ihrem Zeitbezug. Die Zusammenfassung listet die Befehle auf, die Aufgaben außerhalb von
`\Microsoft\` ausführen. Siehe [Dateien geplanter Aufgaben](../artifacts/scheduled-tasks.md).

## `parse-file thumbcache` { #parse-file-thumbcache }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file thumbcache <INPUT> [OPTIONS]

Read Explorer's thumbnail caches (thumbcache_16.db to thumbcache_2560.db, thumbcache_sr.db, thumbcache_wide.db,
thumbcache_exif.db, thumbcache_wide_alternate.db, thumbcache_custom_stream.db) and thumbcache_idx.db from
Windows Vista to Windows 11: one row per cached entry with its cache ID, image type, size, SHA-256 and checksum
results. Windows Search keeps the same cache ID for each indexed file (System.ThumbnailCacheId).

Input:
  -d, --directory <DIR>  Directory to search recursively for thumbnail caches (thumbcache_*.db)
  -f, --file <FILE>      File path to one thumbnail cache file or thumbcache_idx.db (a cache file is read with the thumbcache_idx.db beside it)

Output:
  -o, --output <FILE>       Save every entry's record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
  -x, --extract <DIR>       Save each cached image as Windows stored it (BMP, JPEG or PNG), a folder per cache file
  -C, --clobber             Overwrite files when saving or extracting

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file thumbcache -d evidence/ -o thumbcache.csv --extract thumbnails/
juntei parse-file thumbcache -f Explorer/thumbcache_256.db -t jsonl
```

Ein Datensatz je zwischengespeicherter Miniaturansicht, mit Cache-ID, Bezeichner, Bildtyp und -größe, SHA-256 und
der Angabe, ob die Prüfsummen von Windows übereinstimmen, sowie aus `thumbcache_idx.db` den Caches, die dieselbe
Cache-ID enthalten. `--extract` speichert jedes Bild so, wie Windows es abgelegt hat, in einem Ordner pro Cachedatei.
Die Cache-ID ist die Windows-Search-Eigenschaft `System.ThumbnailCacheId`, die eine Miniaturansicht mit dem Pfad
ihrer Datei verknüpft. Siehe [Miniaturansichten-Cache](../artifacts/thumbcache.md).

## `parse-file web-access-logs` { #parse-file-web-access-logs }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file web-access-logs <INPUT> -o <DIR> [OPTIONS]

Read the access logs of Apache httpd (including XAMPP), Nginx and Apache Tomcat in the Common and
Combined Log Formats, with or without a virtual host and extra fields, plain or gzip-compressed: one
request per line with its time in UTC and the logged UTC offset, in the request model of parse-file iis.

Input:
  -d, --directory <DIR>  Directory to search recursively for access logs (recognized by their content)
  -f, --file <FILE>      File path to one access log (plain text or gzip)
      --computer <NAME>  Computer name for the Comp column

Output:
  -o, --output <DIR>        Directory to save WebAccessLogs-Requests and WebAccessLogs-SigmaAlerts in
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl
  -C, --clobber             Replace existing result tables

Sigma:
      --sigma               Scan the requests with the bundled webserver Sigma rules that are not IIS-only
      --sigma-rules <PATH>  Also load webserver rules from a YAML file or directory (enables the scan)
      --rule-notices        Print source credits and license texts for the bundled rules

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file web-access-logs -d evidence/ -o web-logs --sigma
juntei parse-file web-access-logs -f access.log.2.gz -o web-logs -t jsonl
```

Ein Datensatz je Anfrage im Common und Combined Log Format, mit oder ohne virtuellen Host und zusätzliche Felder,
unkomprimiert oder gzip-komprimiert, in den Anfragespalten von `parse-file iis`: die Zeit in UTC mit dem protokollierten
Offset, der Client, die in Methode, Pfad und Abfrage aufgeteilte Anfrage, der Status, die Größe, der Benutzer, der
User-Agent und der Referer. Escape-Sequenzen werden dekodiert, und `Raw` enthält die Zeile wie protokolliert. Zeilen,
die keine Zugriffsprotokollzeilen sind, behalten ihren Datensatz mit dem Grund in `Problems`. Bei Verzeichniseingabe
werden die Protokolle an ihrem Inhalt erkannt. `--sigma` prüft die Anfragen mit den 21 mitgelieferten Webserver-Regeln,
die nicht nur für IIS gelten. Siehe [Webzugriffsprotokolle](../artifacts/web-access-logs.md).

## `parse-file wmi-repository` { #parse-file-wmi-repository }

[WMI-Repository](../artifacts/wmi-repository.md) · Namespaces, Klassen, Instanzen und Verknüpfungen zwischen Ereignisfiltern und Consumern

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file wmi-repository <INPUT> [OPTIONS]

Read offline WMI repository files together. Keep OBJECTS.DATA, INDEX.BTR and MAPPING1.MAP to
MAPPING3.MAP in the same directory. Each binding links to its filter and consumer by record ID
when both can be identified. A subscription record does not establish execution.

Input:
  -d, --directory <DIR>  Directory to search recursively for WMI repositories
  -f, --file <FILE>      One OBJECTS.DATA file beside its index and mapping files
      --computer <NAME>  Attribute these repositories to a known computer

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, write the records to stdout
  -C, --clobber             Overwrite the output file

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file wmi-repository -d evidence/ -o wmi.csv
juntei parse-file wmi-repository -f Repository/OBJECTS.DATA --computer LAB01 -o wmi.jsonl -t jsonl
```
