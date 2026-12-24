# Dateien geplanter Aufgaben { #scheduled-task-files }

## Was die Dateien aufzeichnen { #what-the-files-record }

Die Aufgabenplanung 2.0 (ab Windows Vista) speichert jede registrierte Aufgabe als XML-Datei unter
`C:\Windows\System32\Tasks`. Die Datei trägt den Namen der Aufgabe ohne Dateierweiterung und liegt in Ordnern, die
denen der Aufgabe entsprechen: `\Microsoft\Windows\Defrag\ScheduledDefrag` ist
`Tasks\Microsoft\Windows\Defrag\ScheduledDefrag`. Die Dateien sind in UTF-16LE mit Byte Order Mark geschrieben.
`schtasks /query /xml` und die Konsole der Aufgabenplanung exportieren dasselbe XML.

Jede Datei folgt dem Schema der Aufgabenplanung von Microsoft:

- **`RegistrationInfo`**: der URI der Aufgabe (ihr Name), Autor, Beschreibung, Registrierungsdatum, Quelle, Version,
  Dokumentation und Sicherheitsbeschreibung.
- **`Triggers`**: wann die Aufgabe startet: zu einem Zeitpunkt, nach einem täglichen, wöchentlichen oder monatlichen
  Zeitplan, beim Systemstart, bei der Anmeldung, im Leerlauf, bei einem Ereignis in einem Ereignisprotokoll, bei ihrer
  Registrierung, bei einer Sitzungsänderung (Verbinden, Trennen, Sperren oder Entsperren) und, in integrierten Aufgaben
  ab Windows 8, bei der Änderung eines WNF-Zustands. Jeder Trigger hat optionale Start- und Endgrenzen (wann er aktiv
  wird und wann er abläuft), Wiederholung, Verzögerungen und ein Zeitlimit.
- **`Principals`**: das Konto, unter dem die Aufgabe läuft (ein Benutzer oder eine Gruppe), sein Anmeldetyp und seine
  Ausführungsebene.
- **`Settings`**: ob die Aufgabe aktiviert und verborgen ist, ihr Zeitlimit, Einstellungen zu Leerlauf, Netzwerk,
  Energie und Neustart und mehr.
- **`Actions`**: was sie ausführt: Programme mit Argumenten und Arbeitsverzeichnis, COM-Handler (eine Klassen-ID und
  Daten) und, auf alten Systemen, E-Mails und Meldungsfenster.

<span class="evidence-strength">Bestmögliche Schlussfolgerung:</span> Auf dem Computer wurde eine Aufgabe mit dieser
Definition registriert: Diese Aktionen laufen unter diesem Konto, wenn diese Trigger auslösen. Ob und wann die Aufgabe
lief, zeigt die Datei nicht.

## Speicherort und Sicherung { #location-and-collection }

```text
C:\Windows\System32\Tasks\<folder>\<task name>
```

Sichern Sie den gesamten `Tasks`-Baum zusammen mit dem `SOFTWARE`-Hive (sein Schlüssel `TaskCache` enthält die
Registry-Seite jeder Aufgabe und ihre letzten Ausführungszeiten) und dem Ereignisprotokoll
`Microsoft-Windows-TaskScheduler/Operational`. Bei Verzeichniseingabe und mit `auto-parse` wird jede Datei unterhalb
jedes `Windows\System32\Tasks`-Ordners gelesen. Heißt der Ordner von `-d` selbst `Tasks` (ein kopierter
`Tasks`-Ordner), wird jede Datei darin gelesen, und die Aufgabennamen beginnen bei diesem Ordner. `-f` liest eine
einzelne Aufgabendatei oder exportierte XML-Datei von einem beliebigen Ort; außerhalb eines `Tasks`-Ordners wird die
Aufgabe nach ihrem URI benannt.

`.job`-Dateien der Aufgabenplanung 1.0 in `C:\Windows\Tasks` werden noch nicht gelesen.

## Hinweise für die Analyse { #analyst-cautions }

- **Das Registrierungsdatum ist das, was das registrierende Programm geschrieben hat.** `RegistrationInfo/Date` stammt
  aus dem XML, nicht aus dem Dateisystem. Die Konsole und `schtasks /create` schreiben normalerweise den Zeitpunkt der
  Registrierung, aber ein Installationsprogramm oder ein Tool eines Angreifers kann es weglassen oder einen beliebigen
  Wert schreiben, und integrierte Aufgaben tragen oft alte Daten (2005 bis 2010) aus der Zeit, als Microsoft sie
  geschrieben hat.
- **Die meisten Zeiten haben keinen Offset.** Das Registrierungsdatum und die Grenzen der Trigger sind als
  XML-Datumswerte geschrieben. Ohne Offset sind sie Ortszeit des Computers; `Z` bedeutet UTC, und manche haben einen
  Offset wie `-08:00`. Juntei behält jeden Wert wie geschrieben und gibt in `RegistrationTimeZone` und bei jeder Grenze
  in `StartBoundaryTimeZone` oder `EndBoundaryTimeZone` an, worauf er sich bezieht (`Local`, `UTC` oder der Offset).
- **Ein Trigger ist ein Zeitplan, keine Ausführung.** Die Startgrenze ist der Zeitpunkt, ab dem ein Trigger aktiv wird,
  und sie kann lange vor oder nach der Registrierung der Aufgabe liegen. Sie zeigt nicht, dass die Aufgabe lief. Die
  letzte Ausführungszeit und das Ergebnis stehen im [TaskCache](taskcache.md); das Protokoll der Aufgabenplanung
  zeichnet jede Ausführung auf (Ereignisse 100, 102, 200 und 201).
- **Datei und Registry können voneinander abweichen.** Die Aufgabenplanung hält von jeder Aufgabe eine Kopie in
  `TaskCache`. Nach Manipulation, unvollständiger Registrierung oder Beschädigung kann eine Aufgabe an einer Stelle
  vorhanden sein und an der anderen fehlen oder an beiden Stellen andere Aktionen haben. Vergleichen Sie beide: Die
  Aktionszeilen dieses Befehls und die von `parse-registry taskcache` haben `TaskName` und den nullbasierten
  `ActionIndex` gemeinsam.
- **`Hidden` ist hier die Einstellung der Aufgabe.** `Settings/Hidden` blendet eine Aufgabe in der Konsole aus, sofern
  dort nicht „Ausgeblendete Aufgaben anzeigen“ gewählt ist. Viele integrierte Aufgaben verwenden diese Einstellung.
  `Hidden` im TaskCache ist etwas anderes: eine Aufgabe, deren Registry-Einträge geändert wurden, um sie zu verbergen.
- **Namen, Autoren und Beschreibungen sind Freitext.** Integrierte Aufgaben verwenden Ressourcenzeichenfolgen wie
  `$(@%SystemRoot%\system32\defragsvc.dll,-801)`. Wer eine Aufgabe registriert, kann einen beliebigen Autor eintragen.
  Eine Aufgabe kann also vorgeben, von Microsoft zu stammen, und im Ordner `\Microsoft\` liegen.
- **Ein URI, der nicht dem Pfad der Datei entspricht,** bedeutet, dass die Datei umbenannt oder unter einem anderen
  Namen dorthin kopiert wurde. `PathMatchesURI` ist dann `false`, und die Zusammenfassung listet solche Aufgaben auf.
  Manche integrierte Aufgaben haben einen URI ohne führenden Backslash; das wird nicht als Abweichung gezählt.
- **Das Konto ist das des Prinzipals.** Die Aktionen laufen unter dem Prinzipal, den ihr `Context` nennt, oder unter
  dem einzigen Prinzipal, wenn es keinen `Context` gibt. `User` ist der Benutzer dieses Prinzipals oder, wenn er keinen
  hat, seine Gruppe (`UserSource` gibt an, welches von beiden). Juntei benennt bekannte SIDs wie `S-1-5-18`
  (`NT AUTHORITY\SYSTEM`) und `S-1-5-4` (`INTERACTIVE`); andere SIDs bleiben wie geschrieben. `LogonType`
  `Password` bedeutet, dass bei der Registrierung der Aufgabe ein Kennwort gespeichert wurde, und `RunLevel`
  `HighestAvailable` führt die Aufgabe mit den höchsten Rechten des Kontos aus (bei einem Administrator also mit
  erhöhten Rechten).
- **Eine COM-Handler-Aktion führt eine DLL aus.** Schlagen Sie ihre Klassen-ID im `SOFTWARE`-Hive nach
  (`Classes\CLSID\{…}\InprocServer32`), um herauszufinden, welche.
- **E-Mail- und Meldungsaktionen sind veraltet.** Ab Windows 8 werden sie nicht mehr unterstützt; eine solche Aktion in
  einer kürzlich registrierten Aufgabe ist ungewöhnlich.
- **Bei Beschädigung bleibt erhalten, was gelesen wurde.** Eine abgeschnittene Datei oder eine Datei mit fehlerhaftem
  XML ergibt einen Datensatz mit den Werten, die vor der Beschädigung gelesen wurden, und `Problems` gibt an, wo das
  Lesen abbrach. Elemente und Attribute, die das Schema nicht kennt, bleiben in `UnknownXML` wie geschrieben erhalten.
  Dateien, die kein Aufgaben-XML sind (eine leere Datei, eine andere Art von XML), werden in der Ausgabe als nicht
  gelesen genannt und in der Zusammenfassung gezählt.

## Mit Juntei parsen { #parse-with-juntei }

```text
Usage: juntei parse-file scheduled-tasks <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find Windows\System32\Tasks folders (or read a copied Tasks folder)
  -f, --file <FILE>      Parse one task file or exported task XML

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json or jsonl
  -C, --clobber             Overwrite an existing output
```

```bash
juntei parse-file scheduled-tasks -d evidence/ -o scheduled-tasks.csv
juntei parse-file scheduled-tasks -d evidence/ -t jsonl | jq 'select(.Hidden == true)'
juntei parse-file scheduled-tasks -f exported-task.xml -t json
```

CSV ist das Standarddateiformat. Mit `-t csv`, `-t json` oder `-t jsonl` ohne `-o` werden Datensätze auf stdout
ausgegeben. Ohne beide Optionen erscheint nur eine Zusammenfassung: die Aufgaben (mit der Anzahl der deaktivierten und
verborgenen), die Aktionen und Trigger nach Typ, die Konten, unter denen die Aufgaben laufen, Aufgaben, deren URI nicht
ihr Pfad ist, und was jede Aufgabe außerhalb von `\Microsoft\` ausführt. Mit `-C` überschreiben Sie eine vorhandene
Ausgabe. Die Ausgabe wird niemals über eine der Eingabedateien geschrieben, auch nicht mit `-C`.

Juntei schreibt **einen Datensatz pro Aktion**, Aufgabe für Aufgabe in Pfadreihenfolge. Eine Aufgabe mit drei Aktionen
ergibt drei Datensätze, und eine Aufgabe ohne Aktionen ergibt trotzdem einen. Jeder Datensatz enthält die gesamte
Aufgabe. Ein Filter auf einen Befehl, ein Konto oder eine Einstellung findet die Aufgabe daher ohne Join, und die Zeilen
entsprechen denen des TaskCache. Die Trigger stehen als Sätze in `Triggers`, etwa
`Every 2 weeks on Monday and Friday from 2024-03-04T22:30:00-05:00` oder
`At logon of any user, delay 30 seconds`, und vollständig in `TriggerDetails`.

Das Einlesen ist begrenzt: Dateien über 8 MiB werden nicht gelesen, und eine Datei wird bis zu 65.536 Elemente, 128
Ebenen tief, je 256 Trigger, Aktionen und Prinzipale sowie 256 unbekannte Elemente mit je bis zu 16.384 Zeichen gelesen.
Eine Dokumenttypdeklaration wird nicht verwendet, und Entitäten werden nie expandiert.

## Ausgabefelder { #output-fields }

| Feld | Interpretation |
|---|---|
| `RegistrationDate` | `RegistrationInfo/Date` wie geschrieben. Leer, wenn die Aufgabe keines hat. Keine Dateisystemzeit und kein Beweis dafür, wann die Aufgabe erstellt wurde. |
| `RegistrationTimeZone` | Worauf sich das Datum bezieht: `Local` (kein Offset; die Ortszeit des Computers), `UTC` oder der Offset (`+09:00`). Leer, wenn der Wert kein Datum ist. |
| `TaskName` | Der Pfad der Aufgabe unterhalb des Ordners `Tasks` (`\Microsoft\Windows\Defrag\ScheduledDefrag`). Außerhalb eines `Tasks`-Ordners ihr URI (der Dateiname, wenn sie keinen hat). |
| `Enabled`, `Hidden` | `Settings/Enabled` und `Settings/Hidden` der Aufgabe, mit den Standardwerten des Schemas (aktiviert, nicht verborgen), wenn die Datei nichts angibt. Leer, wenn der Wert weder true noch false ist. |
| `ActionIndex` | Die Position der Aktion in der Aufgabe, ab 0. Leer bei einer Aufgabe ohne Aktionen. |
| `ActionCount` | Wie viele Aktionen die Aufgabe hat. |
| `ActionType` | `Exec`, `ComHandler`, `SendEmail` oder `ShowMessage` (ein anderer Name nur in einer beschädigten oder erfundenen Datei, und `Problems` meldet ihn). |
| `Command`, `Args`, `WorkingDirectory` | Befehl, Argumente und Arbeitsverzeichnis einer Programmaktion, wie geschrieben: Umgebungsvariablen werden nicht expandiert. |
| `COM-ClassID` | Die Klassen-ID eines COM-Handlers. |
| `ActionData` | Die Daten eines COM-Handlers (sein XML wie geschrieben, wenn sie Elemente enthalten), `From -> To: Subject` einer E-Mail oder `Title: Body` einer Meldung. |
| `User` | Das Konto, unter dem die Aktionen laufen; bekannte SIDs werden benannt. |
| `UserSource` | `Principal UserId` oder `Principal GroupId`. |
| `LogonType`, `RunLevel` | Der Anmeldetyp des Prinzipals (`InteractiveToken`, `Password`, `S4U`, …) und seine Ausführungsebene (`LeastPrivilege` oder `HighestAvailable`). |
| `Triggers` | Jeder Trigger in Worten, in Dateireihenfolge. Grenzen ohne Offset sind mit `(local time)` gekennzeichnet. |
| `Author`, `Description`, `URI` | Die Registrierungsangaben wie geschrieben. |
| `PathMatchesURI` | Ob der URI der Pfad der Aufgabe ist (ohne Rücksicht auf einen führenden Backslash und die Groß-/Kleinschreibung). Leer mit `-f` außerhalb eines `Tasks`-Ordners oder wenn es keinen URI gibt. |
| `TaskSource`, `TaskVersion`, `Documentation` | `RegistrationInfo/Source`, `Version` und `Documentation`. |
| `SecurityDescriptor` | `RegistrationInfo/SecurityDescriptor`, eine SDDL-Zeichenfolge wie geschrieben. |
| `Context` | Die Prinzipal-ID, die der `Context` der Aktionen nennt. |
| `UserID`, `GroupID` | `UserId` und `GroupId` dieses Prinzipals wie geschrieben. |
| `Settings` | Jede Einstellung wie geschrieben (`"true"`, `"PT72H"`), verschachtelte Einstellungen (`IdleSettings`, `NetworkSettings`, `RestartOnFailure`, `MaintenanceSettings`) als Objekte. |
| `TriggerDetails` | Ein Objekt pro Trigger: `Type`, `ID` und jeder Wert wie geschrieben, `StartBoundaryTimeZone` und `EndBoundaryTimeZone`, Zeitpläne, Wiederholung sowie `Subscription` und `ValueQueries` eines Ereignistriggers. Zu einer `UserID` gehört ihr `User`-Name. |
| `PrincipalDetails` | Ein Objekt pro Prinzipal, mit jedem Wert und dem Namen von `User` oder `Group`. |
| `ActionDetails` | Jeder Wert der Aktion des Datensatzes (einschließlich `HeaderFields` und `Attachments` einer E-Mail). |
| `TaskData` | Das eigene `Data`-Element der Aufgabe. |
| `UnknownXML` | Elemente und Attribute, die das Schema nicht kennt oder die in einem anderen Namensraum stehen, wie geschrieben, mit ihrer Position (`Task/Settings: <Shiny>true</Shiny>`). |
| `Format`, `FormatVersion` | `XML` und das Attribut `version` von `<Task>`: die Schemaversion, für die die Aufgabe gespeichert wurde. |
| `SourceFile` | Die Aufgabendatei, relativ zum Eingabeverzeichnis (mit `-f` ihr Name). |
| `Problems` | XML-Fehler und wo das Lesen abbrach, Werte, die keine Datumswerte oder booleschen Werte sind, fehlende Befehle oder Klassen-IDs, ein `Context`, der keinen Prinzipal nennt, mehr als ein Prinzipal und Text, der kein gültiges UTF-16 oder UTF-8 ist. Nicht unterdrücken. |

In CSV werden Textlisten mit `; ` verbunden, und die Details sind kompaktes JSON. JSON und JSONL behalten dieselben
Felder: `Enabled`, `Hidden` und `PathMatchesURI` sind boolesche Werte, `ActionIndex` und `ActionCount` Zahlen,
`Triggers`, `UnknownXML` und `Problems` Listen, die Details Objekte und Listen, und leere Werte sind `null`.

## Verhalten in der Zeitleiste { #timeline-behavior }

`auto-parse` speichert die Datensätze als `Persistence/ScheduledTasks.csv` (bzw. `.json`/`.jsonl`) und fügt sie der
kombinierten Zeitleiste `-j` hinzu. `super-timeline` erzeugt pro Aktion ein Ereignis zum `RegistrationDate` ihrer
Aufgabe, `Scheduled task registration date (as written in the task)`, mit dem Aufgabennamen als Pfad, dem Konto als
Benutzer und dem Befehl oder der Klassen-ID in den Details. Ein Datum ohne Offset ist Ortszeit und erfordert
`--assume-offset`. Eine Aufgabe ohne Registrierungsdatum bleibt nur in der geparsten Ausgabe. Die Grenzen der Trigger
werden nie zu Ereignissen: Sie sind Zeitpläne, nichts, was geschehen ist.

## Untersuchungsstrategie { #investigation-strategy }

1. Lesen Sie in der Zusammenfassung die Liste der Befehle, die Aufgaben außerhalb von `\Microsoft\` ausführen, und
   suchen Sie dann nach Aufgaben innerhalb von `\Microsoft\`, deren Befehl kein Windows-Programm ist.
2. Filtern Sie nach verborgenen Aufgaben, `LogonType` `Password` oder `S4U`, `RunLevel` `HighestAvailable` und nach
   Befehlen in Ordnern, in die Benutzer schreiben können (`AppData`, `ProgramData`, `Users\Public`, `Temp`), oder
   Befehlen, die Skripthosts starten (`powershell -enc`, `cmd /c`, `mshta`, `rundll32`, `regsvr32`, `wscript`).
3. Prüfen Sie kurze Wiederholungsintervalle sowie Anmelde-, Systemstart- und Ereignistrigger, die ein Programm am
   Laufen halten.
4. Vergleichen Sie mit `parse-registry taskcache` anhand von `TaskName` und `ActionIndex`, und prüfen Sie dort die
   letzte Ausführungszeit und das Ergebnis.
5. Korrelieren Sie den Aufgabennamen mit den Security-Ereignissen 4698 bis 4702 und den Ereignissen der
   Aufgabenplanung 106 (registriert), 140 (aktualisiert), 141 (gelöscht) sowie 200 und 201 (Aktion gestartet und
   abgeschlossen) und mit Prefetch und Prozesserstellungsereignissen für den Befehl.

## Getestete Versionen { #tested-versions }

Aufgabendateien von Windows 10 und Windows Server 2022 aus dem DFIR Artifact Museum (alle 204, davon 15 in den Tests
von Juntei) und synthetische Dateien, die jeden Trigger- und Aktionstyp, jede Einstellung, UTF-16 in beiden
Bytereihenfolgen, UTF-8, Padding, unbekannte Elemente und beschädigte Dateien abdecken. Ein unabhängiges Einlesen mit
ElementTree von Python findet in allen 204 öffentlichen Dateien dieselben Werte.

## Weitere Informationen { #further-details }

- [Aufgabenplaner-Cache](taskcache.md): die Registry-Seite jeder Aufgabe, mit den letzten Ausführungszeiten
- [Persistence Hunter](../commands/persistence-hunter.md): bewertet Aufgabenaktionen zusammen mit anderen
  Persistenzmechanismen
- [Microsoft: Schema der Aufgabenplanung](https://learn.microsoft.com/en-us/windows/win32/taskschd/task-scheduler-schema)
- [Microsoft: schtasks](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/schtasks)
- [MITRE ATT&CK T1053.005 Scheduled Task](https://attack.mitre.org/techniques/T1053/005/)
- [DFIR Artifact Museum](https://github.com/AndrewRathbun/DFIRArtifactMuseum)
