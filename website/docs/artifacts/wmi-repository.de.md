# WMI-Repository { #wmi-repository }

**Welches Ereignis würde einen gespeicherten Befehl oder ein Skript auslösen, und was würde ausgeführt?**

Mit Windows Management Instrumentation (WMI) können Administratoren Bedingungen für Aktionen festlegen. So kann etwa eine Statusänderung eines Diensts einen Protokolleintrag auslösen. Ein Abonnement kann einen Neustart überdauern. Prüfen Sie Bedingung, Aktion und Konto gemeinsam, um die Konfiguration einzuordnen.

**Ein indiziertes Abonnement belegt weder seine Aktivierung noch eine Ausführung.**

## Eine konsistente Kopie sichern { #collection }

Legen Sie Datendatei, Index und alle verfügbaren Zuordnungsdateien aus demselben Snapshot desselben Computers zusammen ab. Mindestens eine lesbare Zuordnung ist erforderlich. Eine ältere Sicherung kann auf andere Seiten verweisen. Analysieren Sie eine Kopie, ohne das Repository neu aufzubauen.

```text
Windows\System32\wbem\Repository\
├── OBJECTS.DATA
├── INDEX.BTR
├── MAPPING1.MAP
├── MAPPING2.MAP
└── MAPPING3.MAP
```

## Mit Juntei auswerten { #parsing }

`-d` durchsucht Verzeichnisse rekursiv, `-f` wählt eine einzelne Datendatei aus. Verwenden Sie `--computer` nur bei Daten eines bekannten Hosts. Mit `-t` ohne `-o` gehen die Daten an die Standardausgabe. Das Standarddateiformat ist CSV. Bei mehrzeiligen Skripten bietet sich JSONL an.

```bash
juntei parse-file wmi-repository -d evidence/ -o wmi.csv
juntei parse-file wmi-repository -f Repository/OBJECTS.DATA --computer LAB01 -o wmi.jsonl -t jsonl
juntei auto-parse -d evidence/ -o parsed/ -j combined.jsonl
```

`auto-parse` → `parsed/<host>/Persistence/WMIRepository.csv` · `WMIRepository-logs.txt`

## Ein Abonnement nachverfolgen { #subscriptions }

Beginnen Sie mit den Zeilen des Typs `Binding`. Ordnen Sie auf demselben Host in derselben Quelldatei `FilterRecordID` und `ConsumerRecordID` jeweils der passenden `RecordID` zu. Der Filter legt die Bedingung fest, der Consumer die Aktion. Überwachter Namespace und Speicherort des Abonnements können voneinander abweichen.

```bash
jq -c 'select(.RecordType == "Binding") | {SourceFile, RecordID, FilterRecordID, ConsumerRecordID}' wmi.jsonl
```

`tests/wmi_repository_cli.rs` · `LAB01` · `root\Lab`

| `RecordType` | `RecordID` | Feld |
| --- | --- | --- |
| `Binding` | `9.108` | `FilterRecordID = 6.106` · `ConsumerRecordID = 7.107` |
| `Filter` | `6.106` | `EventNamespace = root\Other` · `Query = SELECT * FROM Example` |
| `Consumer` | `7.107` | `Name = Viewer` · `ScriptingEngine = Demo` |

`Resolved` · `Unresolved` · `Ambiguous` · `MissingReference` · `UnsupportedReference`

Bei fehlenden, entfernten, mehrdeutigen oder nicht unterstützten Verweisen bleibt der Originaltext erhalten. Ein fehlendes Ziel kann auf eine unvollständige Sicherung hinweisen. Verknüpfen Sie keine ähnlichen Namen oder Datensätze aus unterschiedlichen Kopien.

Als Ersteller kann eine Administratorengruppe eingetragen sein. Ersteller, Ausführungskonto und angemeldeter Benutzer können verschieden sein.

Vergleichen Sie die Aktion mit dem erwarteten Softwarebestand. Prüfen Sie die Registrierung im WMI-Activity-Protokoll oder in den Sysmon-Ereignissen 19–21. Suchen Sie für die Ausführung gesondert nach Prozessstarts wie Security 4688 oder Sysmon 1. Behandeln Sie Skripttext als nicht vertrauenswürdig.

## Ausgabefelder { #fields }

| Feld | Auswertung |
| --- | --- |
| `RecordType`, `State` | Datensatztyp und Dekodierungsstatus. Eine Klasse beschreibt eine Struktur, eine Instanz enthält Werte. |
| `Comp`, `CompSource` | Host und Quelle seines Namens. Die automatische Analyse nennt die Ermittlungsmethode. Bei unbekanntem Host bleibt das Feld leer. |
| `User`, `UserSource`, `CreatorSID` | SID des Erstellers und gegebenenfalls ihr bekannter Name. Nicht aufgelöste SIDs bleiben numerisch. |
| `Namespace`, `NamespaceSource`, `ChildNamespace` | Namespace, Grundlage der Zuordnung und vollständiger Pfad des untergeordneten Namespace. |
| `NamespaceOwnerSID`, `NamespaceDACL` | Eigentümer des Sicherheitsdeskriptors und Zugriffsrechte in gespeicherter Reihenfolge. Die Masken geben numerische WMI-Rechte an. Die ursprünglichen Bytes bleiben in den Eigenschaften. |
| `Class`, `SuperClass`, `Name` | Klasse, übergeordnete Klasse und gegebenenfalls Instanzname. |
| `EventNamespace`, `QueryLanguage`, `Query`, `EventAccess` | Ereignisquelle, Abfragesprache, Bedingung und Zugriffsbeschränkung des Filters. |
| `ExecutablePath`, `CommandLineTemplate` | Gespeicherte Programmdatei und Befehlsvorlage. Argumente können Platzhalter enthalten. |
| `ScriptingEngine`, `ScriptFileName`, `ScriptText` | Skriptmodul, referenzierte Datei und eingebetteter Text. Der Dateiname allein enthält keinen Dateiinhalt. |
| `Filter`, `Consumer`, `MaintainSecurityContext` | Ursprüngliche Pfade von Filter und Consumer sowie Angabe zur Beibehaltung des Sicherheitskontexts. |
| `FilterStatus`, `FilterRecordID`, `ConsumerStatus`, `ConsumerRecordID` | Auflösungsstatus beider Ziele und bei eindeutiger Zuordnung die lokale Datensatz-ID. |
| `ClassTimeUTC`, `InstanceTime1UTC`, `InstanceTime2UTC` | Kopfzeiten in UTC. Es sind keine Erstellungszeiten. Siehe [Verhalten in der Zeitleiste](#timeline-behavior). |
| `Properties` | Deklarierte Eigenschaftstypen der Klasse oder typisierte Instanzwerte. CSV enthält das Objekt als JSON in einer Zelle. `CIMObjectOffset` verweist in einen Datenbereich. Eingebettete Objekte werden nicht rekursiv dekodiert. |
| `SourceFile`, `IndexFile`, `MappingFile`, `MappingGeneration` | Relativer Quellpfad und begleitende Dateien im selben Ordner. Verwendet wird die neueste lesbare Zuordnungsgeneration. |
| `IndexKey`, `IndexPage`, `RecordID` | Indexpfad, logische Indexseite und Objektkennung aus logischer Objektseite und Eintrags-ID. Beziehen Sie die Quelldatei in die Identifizierung ein. |
| `LogicalPage`, `Offset`, `Size` | Logische Objektseite, physischer Byteoffset des ersten Fragments und indizierte Länge in Bytes. Folgeseiten können verstreut liegen. |
| `Problems` | Lese- und Dekodierungsfehler. Prüfen Sie sie, bevor Sie Schlüsse aus fehlenden Werten ziehen. |

## Verhalten in der Zeitleiste { #timeline-behavior }

Die Kopfzeiten geben nicht an, wann ein Objekt erstellt oder geändert wurde. In Tests unter Windows 11 erhielt jede Klasse und Instanz, die während der Laufzeit des WMI-Dienstes geschrieben wurde, die Zeit, zu der der Dienst das Repository öffnete, plus 100 Nanosekunden pro Schreibvorgang. Ein Objekt, das Tage nach dem Dienststart erstellt wurde, zeigte die Startzeit. `InstanceTime2UTC` wiederholt `ClassTimeUTC` der Klasse der Instanz.

`ClassTimeUTC` und `InstanceTime1UTC` zeigen nur, dass Windows das Objekt zu dieser Zeit oder später zuletzt geschrieben hat. Daher nimmt `super-timeline` WMI-Zeilen nicht in die Zeitleiste auf und zählt sie als Datensätze ohne Zeit. Den Zeitpunkt einer Registrierung zeigen das WMI-Activity-Protokoll oder die Sysmon-Ereignisse 19–21.

## Umfang und Grenzen { #limits }

Juntei verwendet die Objekt- und Indexzuordnung stets als Paar aus derselben Datei. Weichen Kopien derselben Generation voneinander ab, bevorzugt Juntei ein vollständiges Paar und danach das Paar mit den meisten dekodierten Datensätzen. Erst wenn sich kein Objekt der neueren Generation dekodieren lässt, prüft Juntei eine ältere. Eine nicht lesbare Zuordnungsdatei macht das Inventar ebenfalls unvollständig, da ihre Generation unbekannt ist und sie die neueste sein kann. `MappingFile` und `Problems` zeigen die Auswahl und den Grund.

Juntei prüft beim Vergleich die Zeitstempel, die SIDs der Ersteller und die Berechtigungen der Namespaces. Bei gleicher Anzahl von Datensätzen und Problemen bevorzugt Juntei die Kopie mit mehr vollständig aufgelösten Bindungen und danach die mit mehr aufgelösten Endpunkten. Bei weiterem Gleichstand wählt Juntei die erste Datei in der Sortierung nach Dateinamen und meldet den Gleichstand.

`Indexed` steht für über den gewählten Index erreichbare Objekte. `IndexWithWarnings` weist auf Probleme im Repository hin. `Partial` enthält noch auswertbare Felder. `Undecoded` kennzeichnet Probleme mit einer Eingabe oder einem Objekt. Der Status unterscheidet aktive und gelöschte Abonnements nicht.

[Persistence Hunter](../persistence-hunter/index.md#wmi_event_subscription) sucht separat in den Rohdaten nach Zeichenfolgen, die nach einer Löschung erhalten sein können. Neuaufbau und Wiederverwendung von Seiten können Spuren beseitigen. Beide Verfahren arbeiten ohne Abfrage laufender WMI-Anbieter.

Unterstützt wird das Format 2.2 seit Vista mit 64-stelligen Kennungen. Das ältere XP-Format wird nicht unterstützt. Die Grenzwerte für Indexsuche und dekodierte Datenmenge wachsen mit der Größe der Repository-Dateien, sodass auch ein großes Server-Repository vollständig gelesen wird. Auch die Vererbungstiefe ist begrenzt. Jeder erreichte Grenzwert wird in der Ausgabe gemeldet.

Getestet mit Daten von Windows 7, Windows 10 22H2, Windows 11 sowie Windows Server 2016 und 2019.

## Weiterführende Informationen { #further-details }

- [`parse-file wmi-repository`](../commands/execution.md#parse-file-wmi-repository) · [WMI-Repository](../resources/validation.md#wmi-repository)
- Microsoft Learn · [WMI](https://learn.microsoft.com/en-us/windows/win32/wmisdk/receiving-events-at-all-times) · [`__EventFilter`](https://learn.microsoft.com/en-us/windows/win32/wmisdk/--eventfilter) · [`__FilterToConsumerBinding`](https://learn.microsoft.com/en-us/windows/win32/wmisdk/--filtertoconsumerbinding)
- [Sysmon 1, 19–21](https://learn.microsoft.com/en-us/sysinternals/downloads/sysmon) · [Security 4688](https://learn.microsoft.com/en-us/windows/security/threat-protection/auditing/event-4688)
- [Joachim Metz, dtformats](https://github.com/libyal/dtformats/blob/main/documentation/WMI%20repository%20file%20format.asciidoc) · [Mandiant FLARE, python-cim](https://github.com/mandiant/flare-wmi/tree/master/python-cim) · [Sootmark WMI](https://github.com/Sootmark/wmi/tree/68c85870619a2a081d96857ab4da584858ddf360/tests/oracle)
