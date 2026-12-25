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

Windows Vista und neuere Versionen schreiben zusätzlich zum Aufgaben-XML eine binäre `.job`-Datei in
`C:\Windows\Tasks` für jede Aufgabe, die über die ältere Schnittstelle der Aufgabenplanung 1.0 registriert wurde: mit
`at.exe` oder mit einem Programm, das die alte Schnittstelle verwendet, etwa einem alten Installationsprogramm oder
manchen Updatern. Die Datei ist nach der Aufgabe benannt: `At1.job` ist die Aufgabe `\At1`. Die Spezifikation des
Formats führt die Produktversionen von Windows Vista, 7, 8, 8.1 und 10 unter denen auf, die es schreiben.
Abschnitt 2.4 von
[MS-TSCH](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-tsch/96446df7-7683-40e0-a713-b01933b93b18)
von Microsoft beschreibt das Format:

- **Ein Abschnitt fester Länge** (68 Bytes): die Windows-Version, die die Datei geschrieben hat (die Produktversion),
  die Version des Dateiformats, die UUID der Aufgabe, die Offsets ihrer Zeichenfolgen und Trigger, die Einstellungen
  für Wiederholungsversuche und Leerlauf, die Priorität, die maximale Laufzeit sowie Exit-Code, Status und Zeitpunkt der
  **letzten Ausführung**.
- **Ein Abschnitt variabler Länge**: wie viele Instanzen gerade laufen, das Programm (der Anwendungsname), seine
  Parameter und sein Arbeitsverzeichnis, der Autor, ein Kommentar, Daten, die das erstellende Programm gespeichert hat,
  reservierte Daten (der letzte Startfehler), die Trigger und eine optionale Job-Signatur. Trigger starten die Aufgabe
  einmal, täglich, wöchentlich, monatlich an bestimmten Tagen oder Wochentagen, im Leerlauf, beim Systemstart oder bei
  der Anmeldung, ab einem Anfangsdatum und einer Startzeit, mit optionalem Enddatum, optionaler Dauer und optionalem
  Wiederholungsintervall.

<span class="evidence-strength">Bestmögliche Schlussfolgerung:</span> Auf dem Computer wurde eine Aufgabe mit dieser
Definition registriert: Diese Aktionen laufen unter diesem Konto, wenn diese Trigger auslösen. Ob und wann die Aufgabe
lief, zeigt das Aufgaben-XML nicht. Eine `.job`-Datei mit einer letzten Ausführungszeit zeigt, dass der Dienst der
Aufgabenplanung die Aufgabe zuletzt zu dieser Ortszeit gestartet hat, mit diesem Status und diesem Exit-Code; frühere
Ausführungen werden nicht aufbewahrt.

## Speicherort und Sicherung { #location-and-collection }

```text
C:\Windows\System32\Tasks\<folder>\<task name>
C:\Windows\Tasks\<task name>.job
```

Sichern Sie den gesamten `System32\Tasks`-Baum und die `.job`-Dateien von `Windows\Tasks` zusammen mit dem
`SOFTWARE`-Hive (sein Schlüssel `TaskCache` enthält die Registry-Seite jeder Aufgabe und ihre letzten
Ausführungszeiten) und dem Ereignisprotokoll `Microsoft-Windows-TaskScheduler/Operational`. Bei Verzeichniseingabe und
mit `auto-parse` wird jede Datei unterhalb jedes `Windows\System32\Tasks`-Ordners gelesen, dazu die `.job`-Dateien
direkt in jedem `Windows\Tasks`-Ordner. `SA.DAT` (die Statusdatei des Dienstes) und `desktop.ini` in `Windows\Tasks`
sind keine Aufgabendateien. Heißt der Ordner von `-d` selbst `Tasks` (ein kopierter `Tasks`-Ordner), wird jede Datei
darin gelesen, und die Aufgabennamen beginnen bei diesem Ordner; die `.job`-Dateien direkt darin werden als
`.job`-Dateien gelesen. `-f` liest eine
einzelne Aufgabendatei, `.job`-Datei oder exportierte XML-Datei von einem beliebigen Ort; außerhalb eines
`Tasks`-Ordners wird eine Aufgabe nach ihrem URI benannt und eine `.job`-Datei nach ihrem Dateinamen ohne `.job`
(`\At1`). Jede Datei wird nach ihrem Inhalt gelesen: Aufgaben-XML, das unter einem `.job`-Namen gespeichert ist, wird
als XML gelesen, und eine `.job`-Datei unter einem anderen Namen als `.job`-Datei.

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

Für `.job`-Dateien:

- **Eine `.job`-Datei speichert nur die letzte Ausführung.** Jede Ausführung überschreibt `LastRunTime`, `ExitCode`
  und `Status`. Frühere Ausführungen stehen im Ereignisprotokoll der Aufgabenplanung. Eine Aufgabe, die nie gelaufen
  ist, hat keine letzte Ausführungszeit und den Status `SCHED_S_TASK_HAS_NOT_RUN`.
- **Die letzte Ausführungszeit ist Ortszeit.** Sie ist eine SYSTEMTIME ohne Zeitzone: die Ortszeit des Computers zu dem
  Zeitpunkt, als der Dienst sie schrieb. `LastRunTimeZone` ist `Local`. Prüfen Sie die Zeitzone des Computers
  (`SYSTEM`-Hive) für dieses Datum, bevor Sie die Zeit umrechnen, und übergeben Sie `--assume-offset` an
  `super-timeline`. Juntei prüft den gespeicherten Wochentag anhand des Datums und meldet eine Abweichung.
- **Der Exit-Code gehört zur letzten Ausführung.** `ExitCode` ist der Exit-Code des Programms, wenn die letzte
  Ausführung beendet ist (`SCHED_S_TASK_READY`); solange sie läuft oder wenn die Aufgabe nie gelaufen ist, sagt er
  nichts aus. Ein Fehler, der den Start des Programms verhindert hat, wird über den Exit-Code weitergegeben. `Status`
  ist der Zustand der Aufgabe: bereit, wird ausgeführt, deaktiviert, noch nicht ausgeführt, beendet (die Ausführung
  wurde abgebrochen) oder ein anderer `SCHED_S_*`- oder `SCHED_E_*`-Wert. `JobDetails.StartError` enthält den letzten
  Startfehler. Werte mit einem Namen zeigen ihn an, etwa `SCHED_S_TASK_RUNNING (0x00041301)`.
- **Eine `.job`-Datei hat kein Ausführungskonto.** Das Konto speichert der Dienst, nicht die Datei, daher ist `User`
  leer. `Author` ist Freitext, den das Programm geschrieben hat, das die Aufgabe erstellt hat (oft der Benutzer, der
  sie erstellt hat). Das gleichnamige Aufgaben-XML enthält das Konto.
- **Dieselbe Aufgabe kann zweimal erscheinen.** Eine über die Schnittstelle 1.0 registrierte Aufgabe hat sowohl eine
  `.job`-Datei als auch Aufgaben-XML. Beide Datensätze haben denselben `TaskName` (`\At1`); `Format` unterscheidet
  sie. Das XML enthält das Konto und die Registrierungsangaben, die `.job`-Datei die letzte Ausführung. Eine
  `.job`-Datei ohne Aufgaben-XML oder umgekehrt kann bedeuten, dass eines von beiden entfernt oder nachträglich
  hineinkopiert wurde.
- **Die Signatur wird nicht geprüft.** Windows kann eine `.job`-Datei mit einem Hash aus der SID ihres Besitzers, der
  UUID und dem Programm signieren. Die Signatur bleibt in `JobDetails.Signature` erhalten, lässt sich aber ohne den
  Schlüssel des Computers nicht prüfen.
- **Nicht definierte Flag-Bits sind normal.** Dateien, die Windows schreibt, können Bits der Aufgaben-Flags setzen, die
  die Spezifikation nicht benennt; die Windows-7-Testdatei von plaso setzt `0x20800000`. Sie bleiben in
  `Settings.UndefinedFlags` erhalten und sind für sich genommen kein Zeichen von Manipulation.
- **Offsets und Längen werden geprüft.** Jeder Offset, jede Zeichenfolgenlänge und jede Triggeranzahl wird gegen die
  Datei geprüft. Eine beschädigte Datei behält, was gelesen werden konnte: Eine Zeichenfolge, die über das Dateiende
  hinausreicht, behält ihren lesbaren Teil, die Trigger werden über ihren Offset gefunden, wenn sich die Daten davor
  nicht lesen lassen, und höchstens 256 Trigger werden dekodiert. Unbekannte Produkt- oder Dateiversionen, Triggertypen
  und Prioritäten werden in `Problems` gemeldet, und die Datei wird trotzdem gelesen.

## Mit Juntei parsen { #parse-with-juntei }

```text
Usage: juntei parse-file scheduled-tasks <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find Windows\System32\Tasks folders and Windows\Tasks\*.job files (or read a copied Tasks folder)
  -f, --file <FILE>      Parse one task file, .job file or exported task XML

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json or jsonl
  -C, --clobber             Overwrite an existing output
```

```bash
juntei parse-file scheduled-tasks -d evidence/ -o scheduled-tasks.csv
juntei parse-file scheduled-tasks -d evidence/ -t jsonl | jq 'select(.Hidden == true)'
juntei parse-file scheduled-tasks -f exported-task.xml -t json
juntei parse-file scheduled-tasks -f At1.job -t json
```

CSV ist das Standarddateiformat. Mit `-t csv`, `-t json` oder `-t jsonl` ohne `-o` werden Datensätze auf stdout
ausgegeben. Ohne beide Optionen erscheint nur eine Zusammenfassung: die Aufgaben (mit der Anzahl der deaktivierten und
verborgenen), die Formate (wenn es `.job`-Dateien gibt, mit der Anzahl derer mit einer letzten Ausführungszeit), die
Aktionen und Trigger nach Typ, die Konten, unter denen die Aufgaben laufen, Aufgaben, deren URI nicht ihr Pfad ist, und
was jede Aufgabe außerhalb von `\Microsoft\` ausführt (mit der letzten Ausführung einer `.job`-Datei). Mit `-C`
überschreiben Sie eine vorhandene Ausgabe. Die Ausgabe wird niemals über eine der Eingabedateien geschrieben, auch nicht
mit `-C`.

Juntei schreibt **einen Datensatz pro Aktion**, Aufgabe für Aufgabe in Pfadreihenfolge. Eine Aufgabe mit drei Aktionen
ergibt drei Datensätze, und eine Aufgabe ohne Aktionen ergibt trotzdem einen. Jeder Datensatz enthält die gesamte
Aufgabe. Ein Filter auf einen Befehl, ein Konto oder eine Einstellung findet die Aufgabe daher ohne Join, und die Zeilen
entsprechen denen des TaskCache. Die Trigger stehen als Sätze in `Triggers`, etwa
`Every 2 weeks on Monday and Friday from 2024-03-04T22:30:00-05:00` oder
`At logon of any user, delay 30 seconds`, und vollständig in `TriggerDetails`. Eine `.job`-Datei enthält ein einziges
Programm und ergibt daher einen Datensatz: Ihr Anwendungsname steht in `Command`, ihre Parameter in `Args` und ihr
Kommentar in `Description`, und ihre Trigger stehen in denselben Worten wie die Trigger von Aufgaben-XML
(`Every 3 days from 2024-03-05T09:00:00 (local time)`).

Das Einlesen ist begrenzt: Dateien über 8 MiB werden nicht gelesen, und eine Datei wird bis zu 65.536 Elemente, 128
Ebenen tief, je 256 Trigger, Aktionen und Prinzipale sowie 256 unbekannte Elemente mit je bis zu 16.384 Zeichen gelesen.
Eine Dokumenttypdeklaration wird nicht verwendet, und Entitäten werden nie expandiert. Von einer `.job`-Datei werden bis
zu 256 Trigger und 4.096 Bytes Daten nach den Triggern gelesen.

## Ausgabefelder { #output-fields }

| Feld | Interpretation |
|---|---|
| `RegistrationDate` | `RegistrationInfo/Date` wie geschrieben. Leer, wenn die Aufgabe keines hat. Keine Dateisystemzeit und kein Beweis dafür, wann die Aufgabe erstellt wurde. |
| `RegistrationTimeZone` | Worauf sich das Datum bezieht: `Local` (kein Offset; die Ortszeit des Computers), `UTC` oder der Offset (`+09:00`). Leer, wenn der Wert kein Datum ist. |
| `LastRunTime` | Die letzte Ausführung einer `.job`-Datei wie geschrieben (`2024-03-05T09:14:22.123`), in der Ortszeit des Computers. Leer, wenn die Aufgabe nicht gelaufen ist, bei Aufgaben-XML und wenn der Wert kein Datum mit Uhrzeit ist (die Rohwerte stehen in `JobDetails.LastRunSystemTime`). |
| `LastRunTimeZone` | `Local`, wenn es eine letzte Ausführungszeit gibt. |
| `TaskName` | Der Pfad der Aufgabe unterhalb des Ordners `Tasks` (`\Microsoft\Windows\Defrag\ScheduledDefrag`) oder der Name einer `.job`-Datei ohne `.job` (`\At1`). Außerhalb eines `Tasks`-Ordners der URI des Aufgaben-XML (der Dateiname, wenn es keinen hat). |
| `Enabled`, `Hidden` | `Settings/Enabled` und `Settings/Hidden` der Aufgabe, mit den Standardwerten des Schemas (aktiviert, nicht verborgen), wenn die Datei nichts angibt; bei einer `.job`-Datei ihre Flags `TASK_FLAG_DISABLED` und `TASK_FLAG_HIDDEN`. Leer, wenn der Wert weder true noch false ist. |
| `ActionIndex` | Die Position der Aktion in der Aufgabe, ab 0. Leer bei einer Aufgabe ohne Aktionen. |
| `ActionCount` | Wie viele Aktionen die Aufgabe hat. |
| `ActionType` | `Exec`, `ComHandler`, `SendEmail` oder `ShowMessage` (ein anderer Name nur in einer beschädigten oder erfundenen Datei, und `Problems` meldet ihn). |
| `Command`, `Args`, `WorkingDirectory` | Befehl, Argumente und Arbeitsverzeichnis einer Programmaktion (Anwendungsname, Parameter und Arbeitsverzeichnis einer `.job`-Datei), wie geschrieben: Umgebungsvariablen werden nicht expandiert. |
| `COM-ClassID` | Die Klassen-ID eines COM-Handlers. |
| `ActionData` | Die Daten eines COM-Handlers (sein XML wie geschrieben, wenn sie Elemente enthalten), `From -> To: Subject` einer E-Mail oder `Title: Body` einer Meldung. |
| `User` | Das Konto, unter dem die Aktionen laufen; bekannte SIDs werden benannt. Leer bei einer `.job`-Datei, die es nicht aufzeichnet. |
| `UserSource` | `Principal UserId` oder `Principal GroupId`. |
| `LogonType`, `RunLevel` | Der Anmeldetyp des Prinzipals (`InteractiveToken`, `Password`, `S4U`, …) und seine Ausführungsebene (`LeastPrivilege` oder `HighestAvailable`). |
| `Triggers` | Jeder Trigger in Worten, in Dateireihenfolge. Grenzen ohne Offset sind mit `(local time)` gekennzeichnet, ebenso alle Datumsangaben einer `.job`-Datei. |
| `ExitCode` | Der Exit-Code der letzten Ausführung einer `.job`-Datei, hexadezimal, mit seinem Namen, wenn er ein `SCHED_*`-Wert ist. |
| `Status` | Der Status einer `.job`-Datei: `SCHED_S_TASK_READY (0x00041300)`, `SCHED_S_TASK_RUNNING`, `SCHED_S_TASK_HAS_NOT_RUN`, `SCHED_S_TASK_DISABLED`, `SCHED_S_TASK_TERMINATED` oder ein anderer Wert. |
| `Author`, `Description`, `URI` | Die Registrierungsangaben wie geschrieben (Autor und Kommentar einer `.job`-Datei; sie hat keinen URI). |
| `PathMatchesURI` | Ob der URI der Pfad der Aufgabe ist (ohne Rücksicht auf einen führenden Backslash und die Groß-/Kleinschreibung). Leer mit `-f` außerhalb eines `Tasks`-Ordners oder wenn es keinen URI gibt. |
| `TaskSource`, `TaskVersion`, `Documentation` | `RegistrationInfo/Source`, `Version` und `Documentation`. |
| `SecurityDescriptor` | `RegistrationInfo/SecurityDescriptor`, eine SDDL-Zeichenfolge wie geschrieben. |
| `Context` | Die Prinzipal-ID, die der `Context` der Aktionen nennt. |
| `UserID`, `GroupID` | `UserId` und `GroupId` dieses Prinzipals wie geschrieben. |
| `Settings` | Jede Einstellung wie geschrieben (`"true"`, `"PT72H"`), verschachtelte Einstellungen (`IdleSettings`, `NetworkSettings`, `RestartOnFailure`, `MaintenanceSettings`) als Objekte. Bei einer `.job`-Datei: `ErrorRetryCount`, `ErrorRetryIntervalMinutes`, `IdleDeadlineMinutes`, `IdleWaitMinutes`, `Priority` (die Prioritätsklasse), `MaximumRunTimeMilliseconds`, `Flags` mit `FlagNames` und `UndefinedFlags`. |
| `TriggerDetails` | Ein Objekt pro Trigger: `Type`, `ID` und jeder Wert wie geschrieben, `StartBoundaryTimeZone` und `EndBoundaryTimeZone`, Zeitpläne, Wiederholung sowie `Subscription` und `ValueQueries` eines Ereignistriggers. Zu einer `UserID` gehört ihr `User`-Name. Bei einer `.job`-Datei: `Type` (`ONCE`, `DAILY`, `WEEKLY`, `MONTHLYDATE`, `MONTHLYDOW`, `EVENT_ON_IDLE`, `EVENT_AT_SYSTEMSTART`, `EVENT_AT_LOGON`), `BeginDate`, `StartTime`, `EndDate`, `DurationMinutes`, `IntervalMinutes`, `Flags` mit `FlagNames`, die typabhängigen Werte `DaysInterval`, `WeeksInterval`, `DaysOfWeek`, `DaysOfMonth`, `WhichWeek` und `Months`, die rohen `TriggerSpecific`-Werte und `TriggerSize`. |
| `PrincipalDetails` | Ein Objekt pro Prinzipal, mit jedem Wert und dem Namen von `User` oder `Group`. |
| `ActionDetails` | Jeder Wert der Aktion des Datensatzes (einschließlich `HeaderFields` und `Attachments` einer E-Mail). |
| `TaskData` | Das eigene `Data`-Element der Aufgabe oder die Benutzerdaten einer `.job`-Datei, hexadezimal. |
| `JobDetails` | Der Rest einer `.job`-Datei: `ProductVersion` und `ProductName` (die Windows-Version, die sie geschrieben hat), `FileVersion`, `UUID`, `ApplicationNameOffset`, `TriggerOffset`, `LastRunSystemTime` (die Rohfelder), `RunningInstanceCount`, `UserDataSize`, `ReservedDataSize` mit `StartError` und `TaskFlags`, `TriggerCount`, `Signature` und Daten nach den Triggern. Leer bei Aufgaben-XML. |
| `UnknownXML` | Elemente und Attribute, die das Schema nicht kennt oder die in einem anderen Namensraum stehen, wie geschrieben, mit ihrer Position (`Task/Settings: <Shiny>true</Shiny>`). |
| `Format`, `FormatVersion` | `XML` und das Attribut `version` von `<Task>` (die Schemaversion, für die die Aufgabe gespeichert wurde) oder `JOB` und die Formatversion der `.job`-Datei (`1`). |
| `SourceFile` | Die Aufgabendatei, relativ zum Eingabeverzeichnis (mit `-f` ihr Name). |
| `Problems` | XML-Fehler und wo das Lesen abbrach, Werte, die keine Datumswerte oder booleschen Werte sind, fehlende Befehle oder Klassen-IDs, ein `Context`, der keinen Prinzipal nennt, mehr als ein Prinzipal und Text, der kein gültiges UTF-16 oder UTF-8 ist. Bei einer `.job`-Datei: Offsets, Längen und Anzahlen, die nicht in die Datei passen, unbekannte Versionen, Prioritäten und Triggertypen, ungültige Datums- und Zeitangaben und Daten nach den Triggern, die keine Signatur sind. Nicht unterdrücken. |

In CSV werden Textlisten mit `; ` verbunden, und die Details sind kompaktes JSON. JSON und JSONL behalten dieselben
Felder: `Enabled`, `Hidden` und `PathMatchesURI` sind boolesche Werte, `ActionIndex` und `ActionCount` Zahlen,
`Triggers`, `UnknownXML` und `Problems` Listen, die Details (einschließlich `JobDetails`) Objekte und Listen, und leere
Werte sind `null`.

## Verhalten in der Zeitleiste { #timeline-behavior }

`auto-parse` speichert die Datensätze als `Persistence/ScheduledTasks.csv` (bzw. `.json`/`.jsonl`) und fügt sie der
kombinierten Zeitleiste `-j` hinzu. `super-timeline` erzeugt pro Aktion ein Ereignis zum `RegistrationDate` ihrer
Aufgabe, `Scheduled task registration date (as written in the task)`, mit dem Aufgabennamen als Pfad, dem Konto als
Benutzer und dem Befehl oder der Klassen-ID in den Details. Ein Datum ohne Offset ist Ortszeit und erfordert
`--assume-offset`. Die Aufgabe einer `.job`-Datei wird zu einem Ereignis zu ihrer `LastRunTime`,
`Scheduled task last recorded run (.job file)`, mit dem Befehl, dem Exit-Code und dem Status in den Details: eine
Ausführung, die der Dienst der Aufgabenplanung aufgezeichnet hat, und nur die letzte. Diese Zeit ist immer Ortszeit und
erfordert daher `--assume-offset`. Eine Aufgabe, die keine der beiden Zeiten hat, bleibt nur in der geparsten Ausgabe.
Die Grenzen und Datumsangaben der Trigger werden nie zu Ereignissen: Sie sind Zeitpläne, nichts, was geschehen ist.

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
6. Eine `.job`-Datei zeigt eine Aufgabe, die über die alte Schnittstelle registriert wurde (ein `at`-Job oder ein
   altes Installationsprogramm); vergleichen Sie sie mit dem Aufgaben-XML mit demselben `TaskName`.

## Getestete Versionen { #tested-versions }

Aufgabendateien von Windows 10 und Windows Server 2022 aus dem DFIR Artifact Museum (alle 204, davon 15 in den Tests
von Juntei) und synthetische Dateien, die jeden Trigger- und Aktionstyp, jede Einstellung, UTF-16 in beiden
Bytereihenfolgen, UTF-8, Padding, unbekannte Elemente und beschädigte Dateien abdecken. Ein unabhängiges Einlesen mit
ElementTree von Python findet in allen 204 öffentlichen Dateien dieselben Werte.

`.job`-Dateien: die Windows-7-Datei aus den Testdaten von plaso (`wintask.job`) und synthetische Dateien, die anhand der
Spezifikation mit den Produktversionen von Windows Vista, 7, 8, 8.1 und 10 geschrieben wurden und jedes Feld, jeden
Triggertyp, die Statuscodes, die Job-Signatur und beschädigte Dateien abdecken. Ein unabhängiges Einlesen mit dem Modul
`struct` von Python findet in allen dieselben Werte, und `wintask.job` ergibt die Werte, die die Tests von plaso
erwarten. Weitere öffentliche `.job`-Dateien unter einer kompatiblen Lizenz wurden nicht gefunden; von Windows Vista,
8, 8.1 und 10 geschriebene Dateien sind daher nicht getestet.

## Weitere Informationen { #further-details }

- [Aufgabenplaner-Cache](taskcache.md): die Registry-Seite jeder Aufgabe, mit den letzten Ausführungszeiten
- [Persistence Hunter](../commands/persistence-hunter.md): bewertet Aufgabenaktionen zusammen mit anderen
  Persistenzmechanismen
- [Microsoft: Schema der Aufgabenplanung](https://learn.microsoft.com/en-us/windows/win32/taskschd/task-scheduler-schema)
- [Microsoft: MS-TSCH Abschnitt 2.4, .JOB-Dateiformat](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-tsch/96446df7-7683-40e0-a713-b01933b93b18)
- [Microsoft: Fehler- und Erfolgskonstanten der Aufgabenplanung](https://learn.microsoft.com/en-us/windows/win32/taskschd/task-scheduler-error-and-success-constants)
- [plaso: Parser für Jobdateien der Windows-Aufgabenplanung](https://github.com/log2timeline/plaso/blob/main/plaso/parsers/winjob.py)
- [Microsoft: schtasks](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/schtasks)
- [MITRE ATT&CK T1053.005 Scheduled Task](https://attack.mitre.org/techniques/T1053/005/)
- [DFIR Artifact Museum](https://github.com/AndrewRathbun/DFIRArtifactMuseum)
