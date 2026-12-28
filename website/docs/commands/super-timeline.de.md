# Gesamttimeline { #super-timeline }

`super-timeline` überführt geparste Artefakte in ein gemeinsames Ereignisschema. Die Ausgabe ist **standardmäßig unsortiert**: Sie folgt der Reihenfolge der gefundenen Eingabedateien und der Projektionsreihenfolge des jeweiligen Parsers, unabhängig davon, wann die einzelnen Worker fertig werden. `--sort` sortiert chronologisch und führt Duplikate zusammen. Ein Prefetch-Datensatz kann mehrere Ausführungszeiten enthalten, ein MFT-Datensatz acht oder mehr Dateizeitstempel. Jeder davon wird zu einem eigenen, beschrifteten Ereignis. So lassen sich Beweise aus verschiedenen Quellen leichter vergleichen, ohne dass verloren geht, was jeder Zeitstempel tatsächlich bedeutet.

Verwenden Sie die Ergebnisse von [`auto-parse`](auto-parse.md) statt des ursprünglichen Beweisverzeichnisses:

```bash
juntei auto-parse -d evidence/ -o parsed/
juntei super-timeline -d parsed/ -o SuperTimeline.csv
```

Bewahren Sie Parser-Ergebnisse, Manifeste und Originalbeweise auf. Die Timeline ist eine Analyseprojektion; sie ersetzt diese Daten nicht und erstellt keinen nativen Plaso-Datenspeicher.

## Verwendung { #usage }

```bash
# Native CSV (default)
juntei super-timeline -d parsed/ -o SuperTimeline.csv

# Chronological CSV with duplicate consolidation
juntei super-timeline -d parsed/ -o SortedTimeline.csv --sort

# Native JSON Lines
juntei super-timeline -d parsed/ -o SuperTimeline.jsonl -t jsonl

# Combine native records and an existing Hayabusa JSONL timeline
juntei super-timeline -f NativeRecords.jsonl --hayabusa Hayabusa.jsonl \
  -o SuperTimeline.jsonl -t jsonl

# Timesketch import profile; also available with CSV
juntei super-timeline -d parsed/ -o Timesketch.jsonl -t jsonl --profile timesketch

# Default: compact rows, gzip output (SuperTimeline.csv.gz)
juntei super-timeline -d parsed/ -o SuperTimeline.csv.gz

# Full detail, plain CSV
juntei super-timeline -d parsed/ -o FullTimeline.csv --full --no-compression

# One row for a record's events at the same time, listing every meaning
juntei super-timeline -d parsed/ -o SuperTimeline.csv --merge-times

# One standalone CSV needs an artifact identifier and, if unavailable, a computer name
juntei super-timeline -f MFT.csv --input-artifact mft --computer HOST01 \
  -o Host01Timeline.csv

# Reduce the time range, memory used by sorting, or number of workers
juntei super-timeline -d parsed/ -o IncidentTimeline.jsonl -t jsonl \
  --timeline-start "2026-10-20T06:00:00Z" --timeline-end "2026-10-20T14:00:00Z" \
  --sort --memory-limit 64 -T 4 --temp-dir scratch/
```

`--hayabusa FILE` ist mehrfach oder allein nutzbar und importiert vorhandene Ereignis-/Alarmzeiten samt Regelkontext, ohne Hayabusa auszuführen. Informationseinträge mit `Details` als Zeichenfolge werden unterstützt. `--artifact mft,prefetch` beschränkt die Projektion auf ausgewählte Artefaktkennungen. Zeitgrenzen sind einschließlich und benötigen einen expliziten UTC-Offset oder `Z`.

### Eingabe auswählen { #choosing-an-input }

| Eingabe | Erkennung |
|---|---|
| `-d DIR` | `manifest.json` liefert erfolgreiche primäre Aufgaben, Artefakt-IDs, Rechner und genaue Ausgabedateien. Sekundäre `auto-parse -j`-Aufgaben werden gegen Doppelimporte ausgeschlossen. Die Zeilen primärer WMI-Aufgaben mit Status `partial` zählen ebenfalls zu den Datensätzen ohne Zeitangabe. |
| `-f FILE` | Natives JSON/JSONL nutzt eingebettete Felder `Artifact` und `Comp`. Unmarkierte Exporte benötigen `--input-artifact`; einzelne CSV-Dateien benötigen es immer. |
| `--computer NAME` | Ersatz bei fehlendem Rechnernamen im Datensatz; unbekannte Rechner heißen ausdrücklich `Unknown`. |
| `--hayabusa FILE` | JSONL mit Hayabusa-Zeiten, Regelmetadaten, Rechner und gegebenenfalls `EvtxFile`. |

Aktuelle Manifeste erlauben das Verschieben des Ergebnisverzeichnisses und lösen gespeicherte absolute Ausgabepfade dort neu auf. Eingaben einschließlich Symlink-Zielen müssen darin bleiben. Ältere Artefaktverzeichnisse für Amcache, SRUM und Jump Lists werden unterstützt; Kategorieverzeichnisse benötigen explizite `OutputFiles`.

Unterstützt werden aktuelle Manifeste mit ausgaberelativen Pfaden und flach abgelegten Mehrtabellen-Exporten sowie sämtliche von der automatischen Analyse eingeplanten Artefakte, einschließlich Browser, WebCache, Outlook und UAL.

Bei VHDX-/E01-Abbildern enthalten Quellenangaben das Abbild und den internen Pfad; der Abbildname bleibt im Ereigniskontext. Zum Lesen der geparsten Ergebnisse ist der temporäre Staging-Arbeitsbereich nicht erforderlich.

Eine Rohquelle wird aus dem Datensatz oder einem eindeutigen Manifestbefehl entnommen. Bei `-d` sind Rohquellenverweise relativ zum Beweisverzeichnis und `Details.ParsedFile` relativ zum analysierten Verzeichnis. SRUM-CSV-Tabellen werden einer Datenbank nur dann zugewiesen, wenn der Host über eine eindeutig identifizierbare gesammelte SRUDB.dat verfügt. Andernfalls verweist `SourceFile` auf die analysierte Datei und `Details.RawSourceAvailable` ist `false`.

Auf eine eigenständige Eingabe wird durch ihren Dateinamen verwiesen. Eingaben mit demselben Dateinamen verwenden unterschiedliche `./Inputs/<ID>/<filename>`-Referenzen. Absolute Rohquellenpfade außerhalb bekannter Beweiswurzeln verwenden `./Sources/<ID>/<filename>`-Bezeichner. Diese opaken Verweise halten Quellen auseinander, ohne die absoluten Verzeichnisnamen des Analysten zu exportieren; die Originalquelle finden Sie im nativen Datensatz, auf den `ParsedFile` und `InputRecord` verweisen. In den Beweisen aufgezeichnete Pfade, etwa Pfade ausführbarer Windows-Dateien, bleiben unverändert.

Aktuelle Juntei-Eingaben verwenden abgekürzte Bezeichnungen wie `Comp`, `Filename`, `Args` und `Attr`. MFT-CSV akzeptiert auch die aktuellen Spaltenköpfe `File`, `SN`, `ParentEntryNum`, `ParentSN`, `Type`, `USN`, `LogfileSN` und `HasADS`, wobei Generationen von Sequenznummern sowie DOS-/ADS-Unterscheidungen erhalten bleiben. Ältere exportierte Bezeichnungen werden weiterhin akzeptiert, und `SourceField` behält die Schreibweise der tatsächlichen Eingabe. Hayabusa-Eingaben behalten ihr eigenes Feld `Computer`. Metadaten von Bootsektoren und Sicherheitsbeschreibungen ohne Ereigniszeitstempel bleiben in den ursprünglichen geparsten Ergebnissen; sie erzeugen keine Timeline-Ereignisse.

## Gemeinsame Ereignisfelder { #common-event-fields }

| Feld | Bedeutung |
|---|---|
| `Timestamp` | UTC RFC 3339 mit neun Nachkommastellen für stabile Sortierung. Aufgefüllte Nullen erhöhen die Genauigkeit nicht. |
| `Comp` | Rechner des Eingabedatensatzes. |
| `Artifact` | Stabile Artefaktkennung wie `mft`, `prefetch`, `srum` oder `hayabusa`. |
| `TimestampType` | Bedeutung des Zeitstempels, etwa `MFT SI Data modified`. |
| `User` | Gespeichertes Konto oder SID, sofern verfügbar; kann leer sein. |
| `Path` | Betroffene Datei, Registrierungsschlüssel oder anderes artefaktspezifisches Objekt. |
| `Message` | Kurzbeschreibung für Timeline-Betrachter. Das native Profil lässt das Feld leer, wenn es nur `TimestampType: Path` wiederholen würde; das Timesketch-Profil füllt es immer. |
| `SourceFile` | Beweisrelativer Rohquellenverweis oder ein relativer Quellenbezeichner, wenn dessen Wurzel unbekannt ist; andernfalls der oben beschriebene Fallback für geparste Dateien. |
| `SourceField` | Tatsächlich verwendetes Parser-Feld oder verschachtelte Position des Zeitstempels. |
| `RecordID` | Artefaktspezifische Datensatzkennung; nicht zwingend eine EVTX-Datensatz-ID. |
| `Details` | Strukturierter Kontext: Originalzeit, Genauigkeit, Zeitbasis/-rolle, geparste Datei, Eingabedatensatz/-position und verfügbare Wiederherstellungs-/Regelmetadaten. Werte, die ihrem Standardwert entsprechen, werden weggelassen, wie unten aufgeführt. |

In CSV ist `Details` eine JSON-Zelle in Anführungszeichen, in JSONL ein Objekt. Das Timesketch-Profil benennt `Timestamp`, `TimestampType` und `Message` in `datetime`, `timestamp_desc` und `message` um; die übrigen Herkunftsfelder bleiben erhalten. Dies sind die [drei erforderlichen Timesketch-Importfelder](https://timesketch.org/guides/user/import-from-json-csv/).

`Details` enthält ausgewählten Kontext statt vollständiger Binärdaten oder sämtlicher nativer Felder. Lange Zeichenfolgen, Arrays und Objekte werden begrenzt und mit `ProjectionOmitted` markiert. `Details.ParsedFile`, `InputRecord` und, falls vorhanden, `Location` führen zum vollständigen nativen Datensatz. Bei CSV zählt die Datensatznummer die CSV-Datensätze nach der Kopfzeile, nicht die physischen Zeilen innerhalb von Zellen in Anführungszeichen. Bei JSONL ist sie die Zeilennummer, bei JSON die Nummer des Dokuments auf oberster Ebene plus eine verschachtelte Position.

Die gemeinsame Ausgabe von `-j` und `super-timeline -d` fasst identische Datensätze unter demselben
Pfad auf demselben Volume einer Erfassung zusammen. Der aktuelle Datensatz hat Vorrang, danach die
jüngste historische Kopie. `AlsoInShadowCopies` nennt die übrigen Quellen. `DuplicateOf` verweist in
den Einzeltabellen auf die beibehaltene Quelle. Mit `-f` bleiben alle Zeilen einer Tabelle sichtbar.
`--include-collection-times` erhält die jeweiligen Dateizeiten inhaltsgleicher Verknüpfungen und
Sprunglisten.

### In `Details` weggelassene Werte { #values-left-out-of-details }

Damit die Timeline klein bleibt, lässt `Details` einen Wert weg, der seinem Standardwert entspricht oder eine andere Spalte wiederholt. Ein fehlender Schlüssel bedeutet:

| Schlüssel | Bedeutung, wenn er fehlt |
|---|---|
| `Location` | Leer. |
| `RawSourceAvailable` | `true`. |
| `TimeBasis` | `Explicit UTC offset`: Der Originalwert hatte einen UTC-Offset oder `Z`. |
| `Image` | Das Abbild, das am Anfang von `SourceFile` vor `!/` genannt ist. |
| `OriginalTimestamp` | `Timestamp` mit so vielen Nachkommastellen, wie `TimePrecision` angibt, endend auf `Z`. |
| MFT `EntryNum`, `SN` | Die Eintrags- und Sequenznummer aus `RecordID` (`MFT:<entry>:<sequence>`). |
| MFT `HasADS`, `uSecZeros`, `SI<FN`, `Copied` | `False`. |
| MFT `InUse` | `True`. |
| MFT `SI-Flags` | `None`. |

Diese MFT-Standardwerte gelten für die MFT-CSV von Juntei, die diese Spalten immer enthält. Native MFT-JSON-Datensätze haben keine solchen Felder, daher führen ihre Ereignisse sie nie auf.

`TimePrecision` gibt die Einheit der letzten gespeicherten Ziffer an: `1s`, `100ms`, `10ms`, `1ms`, `100us`, `10us`, `1us`, `100ns`, `10ns` oder `1ns`, bei einem Datum `day`. Die Angabe beschreibt den gespeicherten Wert, nicht die Auflösung der Uhr, die ihn geschrieben hat.

## Bedeutung der Zeitangaben { #what-the-times-mean }

Ein Zeitstempel beschreibt ein gespeichertes Objekt und beweist allein weder Ausführung noch Angriff. Die Adapter unterscheiden deshalb:

| Artefakte | Interpretation in der Timeline |
|---|---|
| MFT | Getrennte SI-/FN-Zeiten für Änderung, Zugriff, Metadatenänderung und Erstellung; benannte FN-Attribute bleiben unterscheidbar. Mit `--sort` werden wiederholte SI-Felder in Dateinamenzeilen zusammengeführt; gemeinsame Basisdateizeiten von ADS-Zeilen entfallen in beiden Modi. Wiederhergestellte Namen aus FILE-Datensatz-Slack erhalten eigene wiederhergestellte FN-Ereignisse. Ein 8.3-Kurzname, dessen FN-Zeiten alle mit denen seines Langnamens im selben Verzeichnis übereinstimmen, wird als `Details.ShortName` an den Ereignissen des Langnamens vermerkt statt als eigene Ereignisse. Ein Kurzname mit einer abweichenden Zeit behält seine eigenen Ereignisse, ebenso jeder Kurzname, wenn das Verzeichnis mehrere Hardlinks des Eintrags mit Kurznamen enthält. |
| I30 | Gespeicherte FN-/Indexmetadaten mit verfügbarem Slack-/Wiederherstellungskontext, keine Zeitpunkte des Schreibens des Verzeichnisindexes. |
| USN-Journal | Journalzeit und Änderungsgründe; ein Datensatz kann mehrere Änderungen beschreiben und hält nicht unbedingt deren genauen Beginn fest. |
| LogFile | Gespeicherte Redo-/Undo-Schnappschüsse von Zeitstempeln und Dateinamenmetadaten. Redo und Undo bleiben getrennt. LSNs und Dateioffsets sind Kennungen und werden nie in Datumswerte umgerechnet. |
| Prefetch | Gespeicherte Ausführungszeiten; mit `--sort` werden sie mit dem passenden Prefetch-Timeline-Export zusammengeführt. Volume-Erstellungszeiten werden gesondert beschriftet. |
| SQLite-Browserdatenbanken | Gespeicherte Besuche, wiederhergestellte Metadaten zum letzten Seitenbesuch, Beginn/Ende von Downloads, Erstellung/Zugriff/Ablauf von Cookies sowie erste/letzte Nutzung von Formularverlaufseinträgen oder deren Löschmarker. Ein Downloadende beweist für sich allein weder Erfolg noch Ausführung; ein Cookie-Ablauf ist eine konfigurierte Frist. Wiederherstellungsstatus, Konfidenz und Herkunft bleiben im Kontext erhalten. |
| Internet Explorer / Edge Legacy (WebCache) | Gespeicherte Zugriffs-, Erstellungs-/Änderungs-, Ablauf- und Synchronisationszeiten von Einträgen, Downloadbeginne, Cookie-Metadaten sowie Containerzugriff und -bereinigung (Scavenging). Cache-Verwaltung beweist nicht automatisch einen Seitenaufruf durch den Benutzer. |
| Outlook PST, OST, MSG und OFT | Übermittlung/Zustellung von Nachrichten; Erstellung/Änderung von Ordnern, Elementen und Anlagen; Beginn/Ende/Erinnerungen von Kalenderelementen; Beginn/Fälligkeit/Erledigung/Erinnerungen von Aufgaben sowie explizit als Zeit typisierte Eigenschaften. Geplante Zeiten beweisen nicht, dass eine Besprechung stattfand, eine Erinnerung ausgelöst oder ein Programm ausgeführt wurde. Eine gespeicherte Zustellzeit beweist nicht, dass die Nachricht gelesen wurde. |
| Benutzerzugriffsprotokollierung (UAL) | Metadaten des ersten/letzten Zugriffs, Einfügung/Erstellung in der Datenbank, erstmals/zuletzt gesehen und die gespeicherte Startzeit des Betriebssystems. Rolle, Konto, Quelladresse und Tageszähler bleiben Kontext. Tagesdaten und Tageszählungen werden nicht zu erfundenen Anmeldungen um Mitternacht; Identitäts- und DNS-Zeilen ohne Zeitangabe bleiben in den ursprünglichen geparsten Ergebnissen. |
| Gruppenrichtlinienanalyse | Erstellung und Änderung von GPOs und WMI-Filtern sowie die letzte Änderung jedes GPO-, Verknüpfungs- und WMI-Filter-Attributs aus den Replikationsmetadaten (mit Version und Domänencontroller). Bearbeitungen von Elementen der Gruppenrichtlinieneinstellungen und die Gruppenrichtlinienverarbeitung sind Ereignisse der Gruppenrichtliniendateien und der Gruppenrichtlinien in der Registrierung. Ein Änderungszeitpunkt sagt nicht aus, wer die Änderung vorgenommen hat; die Zeitstempel der SYSVOL-Dateien bleiben der `$MFT` überlassen. |
| [Gruppenrichtlinien](../artifacts/group-policy.md#timeline) (`group-policy`, `registry-group-policy`) | Die Zeitleiste unterscheidet die Bearbeitung einer Einstellung in UTC, den letzten Schreibzugriff auf den Schlüssel sowie Beginn und Ende der Verarbeitung. Die Aktualisierungszeit ohne gesicherten UTC-Versatz und Skriptzuweisungen ohne Zeitangabe entfallen. |
| [Active Directory (NTDS)](../artifacts/ntds.md#timeline-behavior) | Erstellung und Löschung von Objekten, Kennwortänderungen, Kontoablauf, Änderungen der Gruppenmitgliedschaft und die letzte Anmeldung, auf diesem Domänencontroller und repliziert. Die replizierte letzte Anmeldung kann bis zu 14 Tage nachhinken. |
| [AD CS (CertLog)](../artifacts/certlog.md#timeline-behavior) | Antragstellung, Entscheidung und Widerruf sowie der erste und bei abweichender Zeit der letzte Versuch, die CRL zu veröffentlichen. Der Gültigkeitszeitraum eines Zertifikats belegt keinen Nutzungszeitpunkt. |
| [BITS](../artifacts/bits.md#timeline-behavior) | Erstellung, letzte Änderung und Abschluss der Übertragung eines Auftrags. Die Zeit der Quelldatei bleibt in den Details. |
| Amcache | Inventarschlüssel-Schreibzeiten, übergeordneter Volume-Schlüssel, Installationsdaten und PE-Linkmetadaten. Inventareintrag oder LinkDate allein beweist keine Ausführung. |
| ShimCache | Gespeicherte Dateiänderung, Cache-Aktualisierung und Schlüssel-Schreibzeit sind nicht automatisch Ausführungszeiten. |
| SRUM | Anbieterzeit/-intervall, Verbindungsbeginn, explizite Beginn-/Endfelder und Anwendungskennungen. Bytes, Dauer und Zähler sind keine Datumswerte. |
| LNK | MAC-Zeiten des Ziels, Tracking-Kennungserstellung und Shell-Item-Zeiten beschreiben Zielmetadaten, nicht zwingend das Öffnen der Verknüpfung. |
| Jump Lists | Metadaten zur letzten Nutzung von Einträgen, Erstellung der Tracking-Kennung und Zielzeiten eingebetteter LNK-Daten. Containerdateizeiten auf der Sammelseite sind standardmäßig ausgenommen. |
| Editor-Tabs | Die gespeicherte Dateizeit jedes Tabs, beschriftet als `Notepad tab stored file modification`, mit dem Pfad der Datei: die letzte Schreibzeit der Datei, als der Editor sie gelesen oder gespeichert hat. Der Editor bewahrt sie auf, solange der Tab nicht gespeicherte Änderungen hat. Sie ist nicht der Zeitpunkt, zu dem der Text eingegeben wurde, und die eigenen Zeiten der Tab-Dateien stammen aus dem `$MFT`. |
| RDP-Bitmap-Cache | Keine Ereignisse: Zwischengespeicherte Kacheln haben keine Zeitangaben. Ihre Datensätze bleiben in den geparsten Eingabedaten erhalten. |
| Windows-Benachrichtigungen | Wann jede Benachrichtigung eingegangen ist und wann sie abläuft; wann der Handler einer App erstellt (die App hat sich für Benachrichtigungen registriert) und zuletzt geändert wurde; wann ein Push-Kanal geöffnet wurde und wann er abläuft. Ein Eingang zeigt, dass Windows die Benachrichtigung empfangen hat, nicht, dass der Benutzer sie gesehen hat; Ablaufzeiten sind geplante Fristen. |
| Windows-Zeitachse | Beginn und Ende einer Aktivität, wann der Dienst und das aufzeichnende Gerät sie zuletzt geändert haben, wann die Cloud sie erstellt hat, ihr geplanter Ablauf sowie Erstellung und Ablauf eines ausstehenden Uploads, jeweils mit ihrer Bedeutung bezeichnet. Eine synchronisierte Aktivität kann von einem anderen Gerät des Kontos stammen und zeigt daher für sich allein nicht, dass auf diesem Computer etwas ausgeführt wurde; Ablaufzeiten sind geplante Fristen. |
| [Capability Access Manager](../artifacts/capability-access.md#timeline-behavior) | Beginn und Ende jeder Verwendung (`Capability use started (webcam)`, `Capability use stopped (webcam)`), mit dem Programmpfad oder dem Paketfamiliennamen als Pfad. Anfrage-, Identitäts- und Einstellungszeilen bleiben in den geparsten Eingabedaten. Eine Verwendung zeigt nicht, was das Programm aufgenommen hat. |
| [Diagnosedaten](../artifacts/event-transcript.md#timeline-behavior) | Die Zeit jedes Ereignisses, bezeichnet als `Diagnostic data event (<event name>)`, mit der protokollierenden Binärdatei als Pfad; die Payload bleibt in den geparsten Eingabedaten. Die Zeit stammt von der Uhr des Telemetrieclients, die von der Systemuhr abweichen kann. |
| .NET-CLR-Nutzungsprotokolle | Keine Ereignisse: Die Protokolle enthalten keine Zeiten. Verwenden Sie die `$MFT`- und USN-Journal-Datensätze jeder Protokolldatei. Ihre Datensätze bleiben in den geparsten Eingabedaten erhalten. |
| PowerShell-Verlauf | Keine Ereignisse: Verlaufszeilen haben keine Zeitangaben, und `FileLastWriteTime` ist die Zeit der Datei, nicht die eines Befehls. Ihre Datensätze bleiben in den geparsten Eingabedaten erhalten. |
| Papierkorb | Zeitpunkt, zu dem jedes Element in den Papierkorb verschoben wurde, mit dem Benutzer des Papierkorbs, dem ursprünglichen Pfad und der Angabe, ob der gelöschte Inhalt gesichert wurde. Nicht der Zeitpunkt, zu dem der Papierkorb geleert wurde, und nicht die eigenen Dateizeiten des Elements. |
| Protokolle von Fernzugriffstools | Die Zeit jedes Ereignisses, beschriftet mit dem Tool und dem Ereignis (`AnyDesk session request`, `TeamViewer connection`), und das Ende einer Verbindung. Eine lokale Zeit ohne Offset erfordert `--assume-offset`; Splashtops `SPLog.txt` schreibt kein Jahr und die `user.config` von ScreenConnect keine Zeit, daher bleiben ihre Datensätze ohne Zeitangabe. |
| Windows-Search-Index | Die Erstellungs-, Änderungs- und Zugriffszeiten, die der Indexer aus jedem Element übernommen hat, der Zeitpunkt, zu dem er das Element indiziert hat, die Besuchszeit eines Verlaufselements des Internet Explorers sowie Beginn und Ende einer Aktivität; die Änderungszeit des Gatherers nur bei einem Element, für das der Property Store keine Änderungszeit enthält. Dasselbe gilt für den ESE- und den SQLite-Index. Eine Indizierungszeit ist der Zeitpunkt, zu dem der Indexer das Element gelesen hat, nicht der, zu dem ein Benutzer es geöffnet hat. |
| [Miniaturansichten-Caches](../artifacts/thumbcache.md#timeline-behavior) | Nur der Index von Windows Vista enthält Zeiten: die letzte Änderung der Quelldatei, einmal für jeden Cache, der die Miniaturansicht enthält. Das ist nicht der Zeitpunkt, zu dem die Miniaturansicht erstellt oder angezeigt wurde. Caches ab Windows 7 erzeugen keine Ereignisse. |
| Defender-Erkennungsverlauf | Zeiten der ersten Erkennung, der letzten Statusänderung und der Bereinigung, jeweils im Datensatz jeder Ressource. Die Tracking-Startzeit ist eine als FILETIME gelesene Ganzzahl und wird nur mit `--include-interpreted-times` verwendet. |
| Defender-Quarantäne | Eintragszeit und gespeicherte Ressourcen-Erstellungs-/Zugriffs-/Schreibzeiten. Extraktionszeiten beweisen keine Aktivität am Endpunkt. |
| BAM, UserAssist, FeatureUsage | Gespeicherte Aktivität mit getrenntem Schlüssel-Schreibkontext. Zähler ohne Zeit erzeugen kein Ereignis. |
| RecentDocs, MRU, Öffnen/Speichern-MRU, ShellBags, Office | Gespeicherte Nutzungs-/Vertrauens-/Shell-Item-Zeiten und Schlüsselkontext. Die Schlüsselzeit einer Liste ist nicht die letzte Nutzung jedes einzelnen Elements. |
| SAM und LSA-Geheimnisse | Kontoanmeldung, Kennwort-/Ablauf-/Geheimnisänderungsmetadaten und Schlüsselzeiten ersetzen keine Authentifizierungsereignisprotokolle. |
| [DPAPI](../artifacts/dpapi.md#timeline-behavior) | Letzter Schreibzugriff einer Anmeldeinformation der Anmeldeinformationsverwaltung (erst nach dem Öffnen, da ihre Zeit verschlüsselt ist), letzter Schreibzugriff einer Tresor-Anmeldeinformation und Ablaufdatum des bevorzugten Masterschlüssels, mit dem Ziel oder der Datei als Pfad. Kein Ereignis enthält ein Geheimnis, auch nicht aus einer mit `--reveal` erzeugten Ausgabe. Masterschlüssel und CREDHIST-Einträge enthalten keine eigenen Zeiten. |
| [WMI-Repository](../artifacts/wmi-repository.md#timeline-behavior) | Nicht in der Zeitleiste. Die Kopfzeiten des Repositorys geben an, wann der WMI-Dienst das Repository öffnete, nicht wann ein Objekt erstellt oder geändert wurde. Die Zeilen zählen als Datensätze ohne Zeit. |
| Dienste, TaskCache, Registrierungspersistenz, BCD | Schlüssel-/Konfigurationsmetadaten und ausdrücklich gespeicherte Aufgabenzeiten. Dienstschlüssel-Schreibvorgänge beweisen keine Dienstausführung. |
| Netzwerke und USB | Netzwerkprofile/-Leases, Geräteinstallation/-ankunft/-entfernung und Schlüsselkontext. Native USB-Benutzer-MountPoints2-Zeiten behalten ihre Benutzer-Hive-Quelle. |
| Systeminformationen, installierte Programme, AppCompat, Anwendungsverlauf | Explizite Installations-, Herunterfahr-, Inventar-/Aktivitäts- und Schlüsselmetadaten. Native Systeminformations-Arrays behalten verschachtelte Profil-/Versionszeiten. |
| Überwachungsrichtlinien, Sicherheitseinstellungen, MuiCache, allgemeine Registrierung | Schlüssel-Schreibzeiten, sofern vorhanden; Werte/Zähler ohne Zeit bleiben in der nativen Eingabe verfügbar. |
| Persistence Hunter | Schlüssel-Schreib- und korrelierte Änderungszeiten. Ein Fund beweist allein weder zeitlich bestimmte Installation noch Kompromittierung. |
| Windows-Firewall-Protokolle | Die Zeit jeder Zeile, beschriftet mit dem, was die Firewall getan hat (`Windows Firewall allowed inbound connection`, `Windows Firewall dropped inbound packet`) oder, bei einer `INFO-EVENTS-LOST`-Zeile, mit `Windows Firewall could not log every event`; Protokoll, Adressen und Ports bilden den Pfad. Die Zeiten sind lokal ohne Offset und erfordern daher `--assume-offset`. Eine zugelassene Verbindung zeigt nicht, dass die Sitzung zustande kam. |
| IIS | Protokollierte Zeit jeder Anfrage, die eine Sigma-Regel ausgelöst hat; der Regeltitel ist der Zeitstempeltyp. Mit `--include-iis-requests` kommen alle Zeilen aus `IIS-Requests` zu den Alarmen hinzu. Ein Treffer kann eine Sondierung oder ein erfolgloser Versuch sein; prüfen Sie den HTTP-Status. |
| Zugriffsprotokolle von Apache, Nginx und Tomcat | Dasselbe für `WebAccessLogs-SigmaAlerts`: jeder Treffer zu seiner Anfragezeit, aus dem protokollierten Offset in UTC umgerechnet. Mit `--include-web-requests` kommen alle Zeilen aus `WebAccessLogs-Requests` hinzu; Zeilen, die keine Zugriffsprotokollzeilen sind, haben keine Zeit und werden ausgelassen. |
| Hayabusa | Ereignis-/Alarmzeit mit Regel, Schweregrad, Kanal, Ereignis-ID und Kontext. Verschiedene Regeln und Korrelationszeilen bleiben getrennt. |

Der Standardexport enthält jede Zeitstempelprojektion, auch wiederholte Metadaten; nur die FN-Zeiten eines 8.3-Kurznamens, die die seines Langnamens wiederholen, werden wie oben beschrieben einmal geschrieben. Er sortiert nicht global und führt keine Duplikate zusammen. Mit `--sort` werden doppelte Projektionen zusammengeführt; die Ausgabe kann dadurch weniger Zeilen haben als ein unsortierter Export derselben Eingaben. Gleiche Zeiten mit unterschiedlicher Bedeutung oder Herkunft bleiben in beiden Modi erhalten. Die Duplikatidentität berücksichtigt Rechner, Quelle, Artefakt, Datensatz, Zeitbedeutung und Wiederherstellungszustand. Zusammengeführte Zeilen enthalten `DuplicateCount` und begrenzte Alternativpfade/-felder. Ähnlichkeit allein führt nie zum Zusammenführen verschiedener Quellen. Bei unbekannter Rohquelle verhindert die Eingabedatensatzkennung das Vermischen verschiedener Erfassungen.

`--merge-times` schreibt die Ereignisse eines Datensatzes mit derselben Zeit in eine Zeile, wenn sie sich nur in Bedeutung und Quellfeld unterscheiden. `TimestampType` und `SourceField` listen dann jeden zusammengeführten Wert in Projektionsreihenfolge auf, getrennt durch ` | `, zum Beispiel `MFT SI Data modified | MFT SI Metadata changed | MFT SI Created`. Ein Filter nach einer einzelnen Bedeutung muss innerhalb dieser Liste danach suchen. Ereignisse mit abweichendem Pfad, abweichender Quelle oder abweichenden `Details` bleiben in eigenen Zeilen.

### Genauigkeit, Ortszeiten und Annahmen { #precision-local-times-and-assumptions }

Bekannte UTC-Felder und explizite Offsets werden auf UTC normalisiert. Originalwerte und Genauigkeit einschließlich 100-ns-FILETIMEs bleiben erhalten; bereits weggerundete Genauigkeit kann nicht wiederhergestellt werden.

Einige Shell-Item-/FAT-Felder enthalten Ortszeit, selbst wenn ein vorgelagerter Parser sie mit `Z` serialisiert. Die Timeline bewahrt den geparsten Wert und die Herkunft des Felds; sie kann die fehlende Zeitzone des Endpunkts nicht wiederherstellen und eine vorgelagerte Umrechnung nicht überprüfen. Prüfen Sie das Rohartefakt und die Einstellungen des Endpunkts, bevor Sie eine solche Zeit für eine genaue rechnerübergreifende Korrelation verwenden.

Ein naiver Zeitstempel ohne artefaktdefinierte Zeitzone wird als unaufgelöst gezählt und nicht stillschweigend als UTC behandelt. Wenn die Beweise dies rechtfertigen, geben Sie einen festen Offset mit Vorzeichen an:

```bash
juntei super-timeline -f Amcache.jsonl --input-artifact amcache \
  --assume-offset "+09:00" -o Timeline.csv
```

Reine Datumswerte benötigen diese Option ebenfalls; ihr Mitternachtsanker ist eine Annahme mit **Tagesgenauigkeit**, kein beobachtetes Ereignis. Zeitzonennamen und Sommerzeitregeln sind unzulässig. Fehlende, Null-, ungültige oder außerhalb des Bereichs liegende Werte erzeugen keine künstlichen Epochenereignisse; gültige explizite 1970-Daten bleiben erhalten.

Standardmäßig sind vier optionale Kategorien ausgeschlossen:

- `--include-collection-times`: LNK-/Jump-List-Quelldateimetadaten des Erfassungs-/Analysesystems. Mit `collection_filesystem` markiert und von Endpunktaktivität getrennt.
- `--include-interpreted-times`: allgemeine Registrierungs-QWORD-Werte, vom Leser als FILETIME interpretiert. Markierung `interpreted_value`, da viele tatsächlich Zähler sind.
- `--include-iis-requests`: alle IIS-Anfragen, einschließlich der Anfragen mit Sigma-Treffer, markiert als `IIS HTTP request`. Ein stark genutzter Webserver kann Millionen davon protokollieren.
- `--include-web-requests`: alle Apache-, Nginx- und Tomcat-Anfragen, einschließlich der Anfragen mit Sigma-Treffer,
  markiert als `Apache HTTP request`, `Nginx HTTP request` oder `Tomcat HTTP request`
  (`Web server HTTP request`, wenn der Server nicht bekannt ist).

## Ausgegebene und übersprungene Datensätze { #output-and-skipped-records }

Der Befehl schreibt **nur die mit `-o` ausgewählte Zeitleiste** in dem mit `-t` gewählten Format (standardmäßig `csv`, sonst `jsonl`). Es werden keine Begleitdateien für zeitlose Datensätze, Diagnosen oder Zusammenfassungen und keine datensatzbezogenen Diagnose-Spools erstellt. Vorhandene Begleitdateien aus früheren Läufen bleiben unberührt.

Standardmäßig ist die Ausgabe kompakt und gzip-komprimiert. `-o SuperTimeline.csv` erzeugt `SuperTimeline.csv.gz`. Für eine unkomprimierte Datei verwenden Sie `--no-compression` mit einem Dateinamen ohne `.gz`-Endung. `--full` erhält alle ursprünglichen Meldungen, Details und separaten MFT-Kurznamenzeilen. Beide Optionen sind unabhängig.

Ein MFT-Kurzname wird nur zusammengeführt, wenn die Zuordnung in beiden Richtungen eindeutig ist und die FN-Zeitstempel vor dem Datumsfilter übereinstimmen. Mehrdeutige Namen behalten eigene Zeilen.

Ein zusammengeführter Name verwendet die geparste Datei, den Eingabedatensatz, die Position und das Quellfeld der Langnamenzeile. Weicht ein Verweis ab, finden Sie den Kurznamen über `ShortNameInputRecord`, `ShortNameLocation` oder `ShortNameSourceField` in `Details`. Timesketch behält seine erforderliche Meldung in beiden Modi.

Die Terminalzusammenfassung meldet die Anzahl der Zeitleistenereignisse und zeitlosen Datensätze. Die Anzahlen ungültiger Zeitstempel und nicht aufgelöster Zeitzonen werden, wenn sie nicht null sind, gesondert angezeigt. Mit `--sort` wird auch die Anzahl der konsolidierten Duplikate gemeldet. Außerdem meldet sie, wie viele Kurznamenzeiten beim Langnamen vermerkt wurden, und mit `--merge-times`, wie viele Ereignisse in die Zeile eines anderen Ereignisses zusammengeführt wurden. Behalten Sie die ursprünglichen Analyseergebnisse für Datensätze bei, die kein Zeitleistenereignis erzeugen, und für den gesamten Artefaktkontext.

Gültige Daten, die auf eine begründete Zeitzonenannahme warten, gelten als unaufgelöste Zeitzonen und nicht als ungültige Zeitstempel. Es wird kein Zeitstempel erfunden und Datensätze ohne nutzbare zugeordnete Zeit werden nicht als synthetische Epochenereignisse in die Zeitleiste eingefügt.

Datensätze mit gültigen Zeiten außerhalb des angeforderten Bereichs werden als gefiltert und nicht ohne Zeitangabe gezählt. Ein erfolgreicher Export bedeutet, dass die ausgewählten analysierten Eingaben erfolgreich verarbeitet wurden; er bedeutet nicht, dass jedes Artefakt eingesammelt wurde, jedes Feld einen Zeitstempel hat oder jeder Angriff erkennbar ist.

CSV-Exporte können verschachtelte Metadaten verflachen: Profile der Systeminformationen, Mountpoints von USB-Benutzern, Shell-Items und anderer strukturierter Kontext können in nativem JSON/JSONL reichhaltiger sein. Verwenden Sie native Eingaben, wenn diese Felder wichtig sind. Daten, die ein CSV-Export ausgelassen hat, kann die Timeline nicht rekonstruieren. Nicht unterstützte Artefaktkennungen und fehlerhafte Eingabedateien führen zu einem Fehler statt zu einem Erfolg mit Teilergebnissen.

## Leistung und sichere Ausgabe { #performance-and-output-safety }

Eingaben werden parallel gestreamt und verarbeitet. Standardmäßig schreibt jeder Worker ein formatiertes Ereignisfragment; die Fragmente werden in der Reihenfolge der Eingabedateien aneinandergehängt, ohne Sortierung und ohne erneutes Einlesen ihrer Ereignisstrukturen. CSV erhält auch bei mehreren Eingabedateien nur eine Kopfzeile. Die Ausgabereihenfolge ist unabhängig von der Worker-Anzahl deterministisch, bedeutet aber keine chronologische Ordnung.

`Input files` zeigt die kombinierte Größe der ausgewählten analysierten Eingaben und Hayabusa-Zeitleisten. `Results saved` zeigt die Größe der gespeicherten Timeline-Datei an. Beide verwenden die gleichen menschenlesbaren `KiB`/`MiB`/`GiB`-Einheiten wie `auto-parse`.

Mit `--sort` laufen Sortierpuffer in ein privates temporäres Verzeichnis über; begrenzte Zusammenführungsdurchläufe liefern dann eine chronologische Ausgabe. Sortiert wird nach vollständigen ganzzahligen Sekunden und Nanosekunden, auch für Zeiten vor 1970. Gleiche Zeiten bleiben unabhängig von Worker-Anzahl und Sortierbudget deterministisch geordnet. Ein Fortschrittsbalken rückt mit jedem Ereignis vor, das in Zwischen- und Endzusammenführungen verarbeitet wird, auch bei wiederholten Durchläufen. Er erscheint im Terminal und wird bei umgeleiteter Ausgabe ausgeblendet.

`--memory-limit` gilt nur mit `--sort`: Es ist das gesamte **Sortierpufferbudget**, kein Limit für den RSS des Prozesses. Eingabedatensätze, der Overhead von JSON-Objekten/-Strings, CSV-Puffer und Zusammenführungsdatensätze benötigen zusätzlichen Speicher. Bei kleinen Budgets wird die Anzahl der Worker reduziert. `--max-record-size` begrenzt einen geparsten Eingabedatensatz (standardmäßig 16 MiB); ein formatiertes JSON-Array bzw. ein formatierter Bericht zählt als ein einziges Eingabedokument. Größere Dokumente benötigen unter Umständen eine höhere Grenze oder, besser, JSONL. Auch das Vorauslesen des CSV-Parsers zählt zu dieser Grenze.

Temporärspeicher muss zusätzlich zu den Ergebnissen die formatierten Ereignisfragmente (Standard) oder erweiterte Sortierdatensätze und Zusammenführungsdurchläufe (`--sort`) aufnehmen. In beiden Modi bleiben das temporäre Staging der Ausgabe und der Schutz vor dem Veröffentlichen fehlgeschlagener Eingaben erhalten. Ein Datensatz kann viele Ereignisse liefern, sodass die Timeline viel größer als die Eingabe werden kann. Filtern Sie bei Bedarf nach Zeitraum oder Artefakten und wählen Sie ein temporäres Volume mit ausreichend freiem Speicherplatz.

Strg+C bricht kooperativ ab, entfernt die privaten Sortier-/Staging-Verzeichnisse und beendet den Befehl mit dem Code `130`. Unter Linux und macOS gilt dies auch für SIGTERM und SIGHUP. Auf einen Abbruch wird beim Lesen, Normalisieren, Zusammenführen und Schreiben der Zeitleiste geprüft, bevor die Veröffentlichung beginnt. Eine nicht abfangbare Beendigung oder ein Stromausfall kann weiterhin temporäre Dateien hinterlassen.

Vorhandene Ausgabedateien erfordern `-C`. Die Zeitleiste darf Eingaben, Manifeste, referenzierte lokale Beweise oder deren geschützte Beweisverzeichnisse nicht überschreiben. Eingabefehler oder Sortierfehler lassen die bestehende Zeitleiste unberührt. Die fertige Zeitleiste wird neben ihrem Ziel zwischengespeichert und ersetzt es atomar. Verwenden Sie für jeden Lauf einen neuen Ausgabedateinamen, wenn es wichtig ist, einen früheren vollständigen Export beizubehalten.

## Neuere Mehrtabellen-Parser { #newer-multi-table-parsers }

Natives JSON/JSONL enthält den Namen jeder Tabelle. Bei einer einzelnen CSV-Datei erkennen die Browser-, WebCache- und Outlook-Adapter die Tabelle am Spaltenschema, sodass weder das Umbenennen der CSV-Datei noch die Quellsuffixe der automatischen Analyse die Interpretation der Zeitstempel ändern. UAL behält seine expliziten, bekannten Zeitstempelfelder; Zugriffszähler und fremder Text, der wie ein Datum aussieht, werden nicht als Datum gedeutet.

Outlook-Eigenschaften werden nur bei deklariertem Zeit-/Mehrfachzeittyp projiziert. Datumstext bleibt Text. Eingebettete Nachrichten behalten IDs und Elternverweise; Extraktionszeiten ersetzen keine gespeicherten Anlagenzeiten. Zeitlose Datei-, Empfänger-, Kontakt- und Eigenschaftszeilen bleiben im nativen Ergebnis, und die Terminalzusammenfassung zählt sie als zeitlose Datensätze.

Für diese Parser gelten dieselben CSV-/JSONL-Schemas. Neue Artefakte erzeugen keine Hunderte CSV-Spalten; spezifischer Kontext bleibt in `Details`.

## Weitere Informationen { #further-details }

- [Timesketch-Import von CSV/JSONL](https://timesketch.org/guides/user/import-from-json-csv/)
- [Plaso-Zeitstempelerweiterung und älteres CSV](https://plaso.readthedocs.io/en/latest/sources/user/Output-format-l2tcsv.html)
- [Plaso-Ausgabe und Formatierung](https://plaso.readthedocs.io/en/latest/sources/user/Output-and-formatting.html)
- [Beweise und Interpretation](../overview/evidence-model.md)
- [Ausgabeformate](../getting-started/output-formats.md)
