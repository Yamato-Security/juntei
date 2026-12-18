# Gruppenrichtlinienanalyse { #group-policy-analysis }

Angreifer, die eine Domäne kontrollieren, nutzen häufig Gruppenrichtlinien, um alle Computer auf einmal zu
erreichen: Eine sofortige geplante Aufgabe, ein Startskript oder ein neuer lokaler Administrator in einem GPO wird
bei der nächsten Richtlinienaktualisierung auf jedem Computer ausgeführt, für den das GPO gilt. `juntei gpo-analysis`
rekonstruiert Gruppenrichtlinien offline aus der `ntds.dit` eines Domänencontrollers, zusammen mit SYSVOL und
gesicherten Computern, sofern Ihnen diese vorliegen, und beantwortet folgende Fragen:

- welche GPOs existieren, welche sich geändert haben, wann jede Einstellung geändert wurde und auf welchem
  Domänencontroller;
- was sie bewirken (geplante Aufgaben, Skripte, lokale Gruppen, Dienste, Registry-Werte, Benutzerrechte);
- wo sie verknüpft sind und wer sie bearbeiten darf;
- für wen sie gelten und was jeder gesicherte Computer als angewendet angibt;
- was in einer Quelle existiert, in einer anderen aber nicht (ein GPO nur in SYSVOL, eine Verknüpfung zu einem
  fehlenden GPO, ein GPO nur in den Transaktionsprotokollen einer „dirty“ Datenbank).

Der [Gruppenrichtlinien-Leitfaden](../artifacts/group-policy-ad.md) erläutert die Beweise, jede Tabelle und wie weit
jedem Wert vertraut werden kann.

## Verwendung { #usage }

```text
Version: 1.3.1 (IIS Armageddon Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei gpo-analysis -f <NTDS.DIT> -o <DIR> [OPTIONS]

Input:
  -d, --directory <DIR>  Evidence directory: its ntds.dit databases, SYSVOL and collected computers are used
  -f, --file <FILE>      File path to one ntds.dit (the transaction logs beside it are searched as well)
      --sysvol <DIR>     SYSVOL: a Policies folder, the SYSVOL folder or a collection holding it
      --hosts <DIR>      Collected computers whose registry and Group Policy cache confirm what applied
      --no-log-replay    Read ntds.dit without replaying logs. Still search the logs for GPO GUIDs

Output:
  -o, --output <DIR>        Directory to save the tables in
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl
  -C, --clobber             Overwrite files when saving
      --affected-limit <N>  Save at most this many Affected rows per GPO (the counts in GPOs stay complete)
      --no-affected         Leave out the Affected table (the counts in GPOs stay complete)

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

## Beispiele { #examples }

```bash
# A domain controller's database alone
juntei gpo-analysis -f DC01/C/Windows/NTDS/ntds.dit -o gpo

# With SYSVOL and the collected computers
juntei gpo-analysis -f DC01/C/Windows/NTDS/ntds.dit --sysvol DC01/C/Windows/SYSVOL --hosts collection/ -o gpo

# A collection: the databases, SYSVOL and the computers are found in it
juntei gpo-analysis -d collection/ -o gpo -t jsonl

# A large domain: keep every count, save at most 1,000 Affected rows per GPO
juntei gpo-analysis -f ntds.dit -o gpo --affected-limit 1000
```

## Eingaben { #inputs }

- `-f` liest eine einzelne `ntds.dit` und sucht die zugehörigen Transaktionsprotokolle und den Prüfpunkt.
- `-d` liest jede `ntds.dit` unterhalb des Verzeichnisses (bei mehreren Datenbanken ein Unterordner der Ausgabe pro
  Datenbank), die GPO-Ordner von SYSVOL (`Policies\{GUID}`, auch unter `SYSVOL_DFSR`) und jeden gesicherten
  Computer; alles wird so gefunden, wie `auto-parse` es findet.
- `--sysvol` gibt SYSVOL an, wenn es an anderer Stelle liegt: einen `Policies`-Ordner, den `SYSVOL`-Ordner oder eine
  Sammlung, die ihn enthält. Kopien in den privaten Ordnern der DFS-Replikation (`DfsrPrivate`) werden gelesen und
  als solche gekennzeichnet.
- `--hosts` gibt eine Sammlung von Computern an. Juntei liest den `SOFTWARE`-Hive jedes Computers, die
  `NTUSER.DAT` seiner Benutzer, seinen Gruppenrichtliniencache und seine lokale Richtlinie (`System32\GroupPolicy`)
  und spielt dabei die Transaktionsprotokolle der Hives ein.

`auto-parse` folgt dem SYSVOL-Pfad in `Netlogon\Parameters\SysVol`, auch wenn `ntds.dit` und SYSVOL auf verschiedenen Laufwerken liegen. Wählen Sie den Ordner mit den Volumes des Domänencontrollers. `gpo-analysis -d` führt weitere Kopien in `Files` und `Settings` auf und erläutert Ausschlüsse in `Problems`. Mit `-f` und `--sysvol` wählen Sie ein bestimmtes Paar aus.

Die Richtliniendateien und der Gruppenrichtlinienzustand der Computer werden mit den Parsern von
`parse-file group-policy` und `parse-registry group-policy` gelesen; siehe den
[Leitfaden zu Gruppenrichtliniendateien und Gruppenrichtlinien in der Registrierung](../artifacts/group-policy.md).

Es wird nichts entschlüsselt: Kennwort-Hashes und der Verschlüsselungsschlüssel der Datenbank werden nie gelesen,
und ein `cpassword` der Gruppenrichtlinieneinstellungen (Group Policy Preferences, GPP) wird als vorhanden gemeldet,
ohne seinen Wert. Die Eingaben werden nur gelesen, und das Ausgabeverzeichnis muss außerhalb von ihnen liegen.

## Ausgabetabellen { #output-tables }

Jeder Lauf schreibt dieselben 13 Tabellen, `GPO-<Table>.csv` (oder `.json` bzw. `.jsonl`), auch wenn eine davon
leer ist (nur die Tabelle Affected kann auf Wunsch weggelassen werden):

| Tabelle | Eine Zeile pro |
|---|---|
| `GPOs` | GPO: Status, Versionen, Erweiterungen, WMI-Filter, Besitzer, Zeitpunkte der letzten Änderung jedes wichtigen Attributs, Verknüpfungen, Anzahl der Konten, für die es gilt, Vergleiche mit SYSVOL und den Hosts, Tags |
| `Links` | `gPLink`-Eintrag auf einer Domäne, einer OU oder einem Standort: Verknüpfungsreihenfolge, aktiviert, erzwungen, Vererbung deaktiviert, ob der Client die Verknüpfung anwendet und wann sich die Verknüpfungen des Containers zuletzt geändert haben |
| `Permissions` | Eintrag der DACL eines GPO sowie dessen Besitzer: Gruppenrichtlinie übernehmen (Apply Group Policy), Lesen, die Rechte, mit denen sich das GPO bearbeiten lässt, und Bearbeiter, die nicht zu den Standardbearbeitern gehören |
| `WMIFilters` | WMI-Filter: Name, Autor, Abfragen, Zeitpunkte, die GPOs, die ihn verwenden |
| `Affected` | GPO-Hälfte und Benutzer oder Computer, für den sie gilt (oder den ein Verweigerungseintrag ausschließt), mit der Verknüpfung, der Gruppenkette, die sie gewährt, der Schätzung des WMI-Filters und der Bestätigung durch den Host |
| `Changes` | Attribut eines GPO, eines verknüpfenden Containers (`gPLink`, `gPOptions`) oder eines WMI-Filters, aus den Replikationsmetadaten: wann es zuletzt geändert wurde, seine Version und der Domänencontroller, auf dem die Änderung erfolgte |
| `Settings` | Datensatz von `parse-file group-policy` zu einem GPO-Ordner von SYSVOL, des Gruppenrichtliniencaches eines Computers oder der lokalen Richtlinie, mit dem Namen des GPO und Tags |
| `Files` | Datei dieser Ordner, mit Größe, Zeitpunkten wie vorgefunden und SHA-256 |
| `AppliedOnHosts` | GPO, das ein gesicherter Computer für den Computer oder einen Benutzer als angewendet oder verweigert aufführt |
| `Orphans` | GPO-GUID, die in einer Quelle gefunden wurde, in einer anderen aber fehlt |
| `TransactionLogs` | Datei des Transaktionsprotokollsatzes neben der Datenbank |
| `TransactionLogHits` | In einem Transaktionsprotokoll gefundene GPO-GUID |
| `Problems` | Aufgetretenes Problem: Zustand der Datenbank, fehlende Protokolle, beschädigte Datensätze, nicht lesbare Dateien |

## Untersuchungsablauf { #investigation-workflow }

1. Lesen Sie zuerst `GPO-Problems`. Einer Datenbank im Zustand „Dirty Shutdown“ können ihre neuesten Änderungen
   fehlen: siehe [Eine „dirty“ Datenbank](#a-dirty-database).
2. Sortieren Sie `GPOs` nach `Created`, `Changed` und den `*Changed`-Spalten, um neue und kürzlich geänderte GPOs
   zu finden. Lesen Sie `Tags`: `VersionMismatch`, `UnexpectedEditor`, `UnregisteredExtension`,
   `VersionZeroWithSettings`, `InTransactionLog` und `NoSysvolFolder` verdienen einen genaueren Blick.
3. Verfolgen Sie in `Changes` die relevanten Attribute (`gPLink` eines Containers, `versionNumber`,
   `nTSecurityDescriptor`, `gPCMachineExtensionNames`) zusammen mit dem Domänencontroller, auf dem die jeweilige
   Änderung vorgenommen wurde.
4. Suchen Sie in `Permissions` nach `UnexpectedEditor`-Zeilen: Konten, die ein GPO bearbeiten können, aber nicht zu
   den Standardbearbeitern gehören.
5. Filtern Sie `Settings` nach den Tags `ImmediateTask`, `ScheduledTask`, `Script`,
   `LocalAdminChange`, `cpassword`, `UserRight`, `Autostart` und `DefenderPolicy`, und vergleichen Sie
   `Changed` mit den Zeitpunkten in `Changes`.
6. Suchen Sie in `Orphans` und `TransactionLogHits` nach GPOs, die nur SYSVOL, ein Computer oder die
   Transaktionsprotokolle kennen.
7. Sehen Sie in `Affected` nach, für wen ein GPO gilt, und bestätigen Sie dies anschließend mit `HostEvidence` und
   `AppliedOnHosts` sowie mit den Gruppenrichtlinien-Ereignisprotokollen der Computer (analysiert mit
   [Hayabusa](https://github.com/Yamato-Security/hayabusa)).
8. Erstellen Sie eine [Gesamttimeline](super-timeline.md), um die Erstellung von GPOs, Änderungen an Verknüpfungen
   und Änderungen an GPP-Elementen zwischen den übrigen Beweisen einzuordnen.

## Grenzen der Interpretation { #interpretation-limits }

- Gruppenmitgliedschaften, Kontostatus und Verknüpfungen entsprechen dem Stand der Datenbankkopie, nicht dem
  Zeitpunkt, zu dem ein GPO angewendet wurde.
- Replikationsmetadaten liefern nur die letzte Änderung jedes Attributs, zusammen mit seiner Version (wie oft es
  geändert wurde).
- Die Standorte der Computer werden in der Domänenpartition nicht aufgezeichnet: Standortverknüpfungen werden
  aufgelistet, aber nicht aufgelöst, sodass ein mit einem Standort verknüpftes GPO keine `Affected`-Zeilen hat.
- Die Loopbackverarbeitung wird nicht aufgelöst. Eine Loopback-Einstellung erhält in `Settings` das Tag `Loopback`.
- WMI-Filter werden nur bei einfachen Abfragen auf `Win32_OperatingSystem` und `Win32_ComputerSystem` anhand des
  Computerobjekts geschätzt; das Ergebnis weist darauf hin, und Benutzer erhalten `Unknown`. Eine
  `Fail`-Schätzung behält ihre Zeile.
- Die Sicherheitsfilterung modelliert das Konto, seine Gruppen (verschachtelt, die primäre Gruppe), Everyone,
  Authenticated Users und bei Domänencontrollern ENTERPRISE DOMAIN CONTROLLERS sowie die BUILTIN-Gruppen der
  Domäne. SIDs von Anmeldesitzungen (INTERACTIVE, NETWORK, This Organization) werden nicht modelliert.
- Clients verarbeiten normalerweise nur die clientseitigen Erweiterungen, die die Erweiterungslisten des GPO in AD
  nennen; ein GPO, dessen SYSVOL-Ordner Einstellungen für eine dort nicht aufgeführte Erweiterung enthält, wurde
  möglicherweise nie ausgeführt. Die Belege der Hosts und die Gruppenrichtlinien-Ereignisprotokolle entscheiden.
- Ein Domänencontroller, der ein globaler Katalog ist, enthält außerdem schreibgeschützte Kopien der übrigen Domänen
  der Gesamtstruktur, mit nur den Attributen des partiellen Attributsatzes. Deren GPOs, Container und Verknüpfungen
  werden mit gesetztem `PartialReplica` aufgelistet, aber weder mit SYSVOL noch mit den Computern verglichen, und
  ihre Benutzer und Computer werden nicht aufgelöst. Analysieren Sie jede Domäne mit der Datenbank eines ihrer
  eigenen Domänencontroller.
- Jede Domäne hat ihre eigene Default Domain Policy und Default Domain Controllers Policy, mit denselben GUIDs in
  jeder Domäne; daher werden GPO-Ordner und die Einträge der Computer anhand von Domäne und GUID zugeordnet.
  `SYSVOL\domain\Policies` gilt als die eigene Domäne des Domänencontrollers; `SYSVOL\<domain>\Policies` und
  `sysvol\<domain>\Policies` im Cache nennen die Domäne. Der Eintrag eines Computers erhält seine Domäne aus dem
  `DSPath` des GPO, seinem SYSVOL-Pfad oder seiner Verknüpfung, andernfalls aus dem eigenen DN des Computers.
  Einträge für Domänen, die die Datenbank nicht vollständig enthält, werden in `AppliedOnHosts` als
  `Other domain (not analyzed)` aufgeführt; sie werden nicht gezählt und gelten nicht als verwaist.

## Eine „dirty“ Datenbank { #a-dirty-database }

Die neuesten Änderungen an Gruppenrichtlinien können nur in den Protokollen stehen. Juntei prüft zuerst die in der Registrierung des Domänencontrollers angegebenen Ordner (`NTDS\Parameters`), dann den Ordner von `ntds.dit` (meist `Windows\NTDS`). Ohne passende Registrierungseinträge kommt auch `Windows\Logs` infrage. Die Wiedergabe erfolgt im Arbeitsspeicher, ohne das Beweismaterial zu verändern. Ist eine sichere Wiedergabe nicht möglich oder ist `--no-log-replay` gesetzt, liest Juntei die ursprünglichen Seiten. Die Suche nach GPO-GUIDs in den Protokollen läuft trotzdem. Eine GUID allein belegt keinen Transaktionsabschluss.

Um eine konsistente Kopie zu erhalten, stellen Sie eine Kopie des gesamten Ordners auf einem Windows-Computer wieder
her. Führen Sie dies niemals auf den Originalbeweisen aus:

```bat
:: a copy of the NTDS folder: ntds.dit, every edb*.log and edb.chk
esentutl /mh C:\Case\NTDS\ntds.dit
esentutl /r edb /l C:\Case\NTDS /s C:\Case\NTDS /d C:\Case\NTDS
esentutl /mh C:\Case\NTDS\ntds.dit
```

Die zweite Header-Ausgabe muss `State: Clean Shutdown` anzeigen. Führen Sie dann `gpo-analysis` auf der
wiederhergestellten Kopie aus. Wurden die Protokolle nicht gesichert, sind die Änderungen, die nur in ihnen standen,
für dieses Verfahren verloren.

## In auto-parse und super-timeline { #in-auto-parse-and-super-timeline }

[`auto-parse`](auto-parse.md) führt `gpo-analysis` für jeden gesicherten Computer aus, der eine `ntds.dit`
enthält, und setzt `--hosts` auf die gesamten Beweise, sodass jeder gesicherte Computer bestätigt, was angewendet
wurde. Die Tabellen liegen in `LateralMovement` als `GPO-<Table>.csv` (JSON in `LateralMovement/GPO/`), zusammen
mit `GPO-logs.txt`. [`super-timeline`](super-timeline.md) kennzeichnet die Erstellung und Änderung von GPOs und
WMI-Filtern sowie die letzte Änderung jedes Attributs. Bearbeitungen von GPP-Elementen und die
Gruppenrichtlinienverarbeitung jedes Computers stammen aus den Gruppenrichtliniendateien und den Gruppenrichtlinien
in der Registrierung, die `auto-parse` ebenfalls für jeden Computer parst.
