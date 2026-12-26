# BITS-Jobs { #bits-jobs }

## Was die Warteschlange aufzeichnet { #what-the-queue-records }

Der Background Intelligent Transfer Service (BITS) lädt im Hintergrund Dateien für Programme herunter und hoch:
Windows Update, Microsoft Edge, Defender und viele andere Programme nutzen ihn, ebenso `bitsadmin` und
`Start-BitsTransfer` von PowerShell. Jede Übertragung ist ein **Job** mit einer oder mehreren **Dateien**. BITS
speichert seine Warteschlange in einer ESE-Datenbank, `qmgr.db`: eine Zeile pro Job in der Tabelle `Jobs` und eine
pro Datei in der Tabelle `Files`, jeweils bestehend aus einer GUID und einem binären Datensatz.

Ein Job enthält seinen Namen, seine Beschreibung, seinen Typ (Download, Upload oder Upload mit Antwort), seinen
Status, seine Priorität, die SID seines Besitzers, das Programm, das ihn erstellt hat, eine optionale
Benachrichtigungsbefehlszeile, die BITS als Besitzer ausführt, wenn der Job abgeschlossen ist oder fehlschlägt,
Proxyeinstellungen, Fehler, Wiederholungseinstellungen und drei Zeiten: wann der Job erstellt, zuletzt geändert und
vollständig übertragen wurde. Eine Datei enthält ihre URL, ihren lokalen Pfad, den Namen der temporären Datei,
Größen, Bytebereiche und die Zeit der Datei an ihrer Quelle.

Angreifer nutzen BITS, um Werkzeuge herunterzuladen und ein Programm später erneut auszuführen: Die
Benachrichtigungsbefehlszeile wird jedes Mal ausgeführt, wenn der Job abgeschlossen ist oder fehlschlägt, und ein
Job kann tagelang warten (MITRE ATT&CK [T1197](https://attack.mitre.org/techniques/T1197/)).

<span class="evidence-strength">Bestmögliche Schlussfolgerung:</span> Ein Programm, das unter dem Konto des Besitzers
lief, hat die Übertragung der Datei zur Erstellungszeit in die Warteschlange gestellt, und bei der letzten Speicherung
hatte der Job in BITS den angezeigten Status, die angezeigten Größen und den angezeigten Fehler. Eine
Benachrichtigungsbefehlszeile in einem aktuellen Job wird ausgeführt, wenn der Job endet. Ob das
Benachrichtigungsprogramm bereits gelaufen ist, zeichnet die Warteschlange nicht auf.

## Speicherort und Sicherung { #location-and-collection }

```text
C:\ProgramData\Microsoft\Network\Downloader\qmgr.db
C:\ProgramData\Microsoft\Network\Downloader\edb.log, edb00001.log, ..., edb.chk, edbres*.jrs
```

Sichern Sie den gesamten Ordner `Downloader`. BITS hält die Datenbank geöffnet, daher ist eine Kopie von einem
laufenden Computer meist „dirty“: Ihre neuesten Änderungen stehen nur in den Transaktionsprotokollen (`edb*.log`)
und der Prüfpunktdatei (`edb.chk`) daneben. `parse-ese bits` spielt sie im Arbeitsspeicher ein, wie es jeder
`parse-ese`-Befehl tut; siehe [ESE-Log-Wiedergabe](../commands/ese-recover.md). Bei Verzeichniseingabe und mit
`auto-parse` wird jede `qmgr.db` gefunden, und beim Bereitstellen von Disk-Images werden die Protokolle mitkopiert.

Windows Vista bis 8.1 (und Server 2008 bis 2012 R2) speicherten die Warteschlange in `qmgr0.dat` und `qmgr1.dat`,
in einem anderen Format. `parse-ese bits` liest diese Dateien noch nicht: Eine Verzeichnissuche führt sie als nicht gelesen auf und
setzt die Verarbeitung fort.

## Hinweise für die Analyse { #analyst-cautions }

- **Abgeschlossene Jobs verlassen die Warteschlange.** Ein Job wird entfernt, wenn das Programm, das ihn erstellt
  hat, ihn abschließt oder abbricht. Die aktuellen Jobs sind daher die, die noch warten, fehlschlagen oder angehalten
  sind oder die übertragen, aber noch nicht bestätigt wurden. Ältere Versionen von Jobs und die Datensätze entfernter
  Jobs können in der Datenbankdatei verbleiben: Juntei stellt sie per Carving wieder her und schreibt sie als
  `Carved`-Datensätze.
- **Der Status entspricht der letzten Speicherung.** BITS schreibt einen Job, wenn sich sein Status ändert, nicht bei
  jeder Änderung einer Eigenschaft: Eine neue Beschreibung kann bis zu einer späteren Speicherung fehlen. Ein Job mit
  einem vorübergehenden Fehler wurde in den Tests als `Queued` gespeichert; der Status für einen vorübergehenden
  Fehler erscheint daher möglicherweise nie.
- **Die meisten Jobs sind legitim.** Windows Update, Edge und andere Updater nutzen BITS täglich. Achten Sie auf
  Benachrichtigungsbefehlszeilen, von `bitsadmin.exe` oder `powershell.exe` erstellte Jobs, URLs zu IP-Adressen
  oder unbekannten Hosts und lokale Pfade in Benutzer-, `Temp`- oder `ProgramData`-Ordnern.
- **Der Besitzer ist eine SID.** Juntei schreibt die Namen bekannter Konten (SYSTEM, LOCAL SERVICE, NETWORK SERVICE)
  in `User`. Schlagen Sie andere SIDs in der SAM, im Schlüssel `ProfileList` oder im Active Directory nach. Die
  Benachrichtigungsbefehlszeile wird unter dem Konto des Besitzers ausgeführt.
- **Der Ersteller ist das erste Programm.** `CreatorProgram` ist das Programm, das den Job erstellt hat. Ein
  Programm, das ihn später geändert hat, wird nicht aufgezeichnet.
- **Ein gecarvter Datensatz ist eine Version, nicht der Job.** Ein gecarvter Job zeigt die Felder und Zeiten dieser
  Version und listet die GUIDs der Dateien auf, die er damals hatte. Juntei verknüpft ihn nie über die GUID mit
  Dateien: Ordnen Sie `FileID`-Werte von Hand zu und vergleichen Sie ihn mit dem aktuellen Job mit derselben `JobID`.
- **Der freie Speicher enthält Datensätze anderer Programme.** Gecarvte Dateidatensätze ohne Job, etwa von alten
  Edge-Updates, sind häufig. Sie belegen, dass eine Datei übertragen wurde, aber nicht, wann.
- **Benutzerdefinierte Header sind verschlüsselt.** BITS schützt die benutzerdefinierten HTTP-Header eines Jobs mit
  DPAPI. `CustomHeaders` gibt nur an, ob der Job welche hat.
- **Die Quellzeit stammt vom Server.** `SourceFileTime` ist die Zeit, die der Server für eine heruntergeladene Datei
  angegeben hat, bei einem Upload die letzte Schreibzeit der lokalen Datei. Sie beschreibt keine Aktivität auf diesem
  Computer.
- **Die Zeiten sind UTC.** Alle Zeiten sind FILETIMEs in UTC.
- **Unter Windows 11 getestet.** Das Datensatzlayout ist nicht dokumentiert. Es wurde unter Windows 11 (Build 26300)
  ermittelt und geprüft. Ist ein Feld unter einer anderen Version anders angeordnet, bricht das Lesen dieses
  Datensatzes ab. Was gelesen wurde, bleibt erhalten, und `Problems` gibt an, wo das Lesen endete.

## Mit Juntei parsen { #parse-with-juntei }

```text
Usage: juntei parse-ese bits <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find qmgr.db files
  -f, --file <FILE>      Parse one qmgr.db
      --no-log-replay    Read a dirty qmgr.db as it is

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json, or jsonl
  -C, --clobber             Overwrite an existing output
```

```bash
juntei parse-ese bits -d evidence/ -o bits.csv
juntei parse-ese bits -f qmgr.db -t jsonl | jq 'select(.NotifyCommandLine != null)'
juntei parse-ese bits -f qmgr.db -t jsonl | jq 'select(.Record == "Current") | {JobName, State, RemoteName, LocalName}'
```

Mit `-o` speichern Sie eine Datei im Standardformat CSV. Ohne Ausgabedatei schreiben `-t json` und
`-t jsonl` die Datensätze auf die Standardausgabe. Sonst zeigt das Terminal aktuelle und
rekonstruierte Aufträge und Dateien, aktuelle Aufträge nach Status und Besitzer sowie die ersten 20
unterschiedlichen Benachrichtigungsbefehle. Mit `-C` überschreiben Sie einen Bericht.
Eingabedatenbanken, ihre Transaktionsprotokolle und bei der Verzeichnissuche gefundene ältere
Warteschlangen bleiben geschützt. Sind keine Datensätze lesbar, bleibt der alte Bericht erhalten.

Juntei schreibt einen Datensatz pro Datei jedes Jobs, jeweils mit den Feldern des Jobs, und einen Datensatz für einen
Job ohne Dateien. Zuerst kommen die aktuellen Jobs in Tabellenreihenfolge, mit ihren Dateien in der Reihenfolge, in
der der Job sie auflistet. Danach folgen die gecarvten Jobs in der Reihenfolge, in der sie in der Datenbankdatei
stehen, die aktuellen Dateien, die kein Job auflistet, und die gecarvten Dateien, ebenfalls in der Reihenfolge, in
der sie in der Datenbankdatei stehen.
Jeder unterschiedliche gecarvte Datensatz wird einmal geschrieben, und Kopien eines aktuellen Datensatzes werden
ausgelassen. Beschädigungen brechen den Lauf nicht ab: Ein Datensatz, der sich nicht bis zum Ende lesen lässt,
behält, was gelesen wurde, und `Problems` gibt an, wo das Lesen endete.

## Ausgabefelder { #output-fields }

| Feld | Interpretation |
|---|---|
| `CreationTime` | Wann der Job erstellt wurde (UTC, RFC 3339). |
| `ModificationTime` | Wann der Job zuletzt geändert wurde (UTC). |
| `TransferCompletionTime` | Wann alle Dateien des Jobs übertragen waren (UTC). Bis dahin leer. |
| `JobName` | Der Anzeigename des Jobs, wie ihn das Programm festgelegt hat. |
| `Description` | Die Beschreibung des Jobs. |
| `JobID` | Die GUID des Jobs, wie `bitsadmin` sie anzeigt. |
| `JobType` | `Download`, `Upload` oder `UploadReply`. |
| `State` | `Queued`, `Connecting`, `Transferring`, `Suspended`, `Error`, `TransientError`, `Transferred`, `Acknowledged` oder `Cancelled`. |
| `Priority` | `Foreground`, `High`, `Normal` oder `Low`. |
| `OwnerSID` | Die SID des Besitzers des Jobs. |
| `User` | Der Name des Besitzers, bei einer bekannten SID. |
| `OwnerIntegrity` | Die Integritätsstufe, die BITS für das Token des Besitzers aufgezeichnet hat: `Low`, `Medium`, `High`, `System` und weitere, oder die RID in Hexadezimal. |
| `OwnerElevated` | Ob das Token des Besitzers erhöht war. |
| `CreatorProgram` | Das Programm, das den Job erstellt hat. |
| `NotifyCommandLine` | Der Befehl, den BITS ausführt, wenn der Job abgeschlossen ist oder fehlschlägt. BITS speichert das Programm oft noch einmal am Anfang der Parameter: Dann sind dies nur die Parameter, sonst das Programm, gefolgt von den Parametern. |
| `NotifyProgram`, `NotifyParameters` | Das Benachrichtigungsprogramm und seine Parameter, wie gespeichert. |
| `NotifyFlags` | Wann der Job benachrichtigt: `JobTransferred`, `JobError`, `Disable`, `JobModification`, `FileTransferred`, `FileRangesTransferred` oder `None`. |
| `FileCount` | Wie viele Dateien der Job auflistet. |
| `FileIndex` | Die Position der Datei in der Liste des Jobs, ab 1. |
| `FileID` | Die GUID der Datei. Bei einer gecarvten Datei nur, wenn die Datenbankzeile um sie herum noch vorhanden ist. |
| `RemoteName` | Die URL oder der UNC-Pfad der entfernten Datei (bei einem Upload das Ziel). |
| `LocalName` | Die lokale Datei. |
| `TempName` | Die temporäre Datei (`BIT*.tmp`), in die BITS herunterlädt, bevor es sie umbenennt. |
| `BytesTotal` | Die Größe der Datei. Leer, solange BITS sie nicht kennt. |
| `BytesTransferred` | Wie viele Bytes übertragen wurden. |
| `Ranges` | Die herunterzuladenden Bytebereiche als `offset:length` (`eof` bis zum Ende). Leer für die ganze Datei. |
| `SourceFileTime` | Bei einem Download die letzte Schreibzeit der entfernten Datei, bei einem Upload die der lokalen Datei (UTC). |
| `VolumePath` | Das Volume der lokalen Datei als Volume-GUID-Pfad. |
| `ReplyFile` | Die Antwortdatei eines Upload-Jobs mit Antwort. |
| `HttpMethod` | `GET`, oder `BITS_POST` bei Uploads. |
| `ProxyUsage` | `Preconfig` (die Einstellungen des Systems), `NoProxy`, `Override` oder `AutoDetect`. |
| `ProxyList`, `ProxyBypassList` | Die Proxys und die Hosts, die sie umgehen, bei `Override`. |
| `CustomHeaders` | Ob der Job benutzerdefinierte HTTP-Header hat (verschlüsselt gespeichert, nicht angezeigt). |
| `ACL-Flags` | Welche Teile der Sicherheitsbeschreibungen der Dateien BITS kopiert: `Owner`, `Group`, `Dacl`, `Sacl` oder `None`. |
| `ErrorCode` | Der letzte Fehler des Jobs, ein HRESULT wie `0x80072EE2` (Zeitüberschreitung). |
| `ErrorContext` | Wo der Fehler auftrat: `LocalFile`, `RemoteFile`, `GeneralTransport`, `RemoteApplication` und weitere. |
| `TransientErrorCount` | Wie viele vorübergehende Fehler der Job hatte. |
| `RetryDelay` | Sekunden, die BITS nach einem vorübergehenden Fehler bis zum erneuten Versuch wartet. |
| `NoProgressTimeout` | Sekunden ohne Fortschritt, nach denen ein vorübergehender Fehler zu einem Fehler wird. |
| `MaxDownloadTime` | Sekunden, die der Job mit der Übertragung verbringen darf. |
| `TransferPolicy` | Die Netzwerkkosten, bei denen der Job übertragen darf, als `BITS_COST_STATE`-Flags in Hexadezimal (`0x800000FF`: immer). |
| `Record` | `Current` für eine Zeile der Tabelle `Jobs` oder `Files`, `Carved` für einen in den Bytes der Datei gefundenen Datensatz. |
| `Page` | Die Datenbankseite der Zeile oder des gecarvten Datensatzes. |
| `Offset` | Wo ein gecarvter Datensatz in der Datei beginnt. |
| `SourceFile` | Die Datenbank, relativ zum Eingabeverzeichnis. |
| `Problems` | Ein Datensatz, der nicht bis zum Ende gelesen werden konnte, eine Zeile, deren GUID von der ihres Datensatzes abweicht, eine Datei, die kein Job auflistet, oder eine Datei eines Jobs ohne eigene Zeile. Nicht unterdrücken. |

JSON und JSONL behalten dieselben Felder: Größen, Zähler, Sekunden, `Page` und `Offset` sind Zahlen,
`OwnerElevated` und `CustomHeaders` sind boolesche Werte, `Ranges` ist eine Liste, und leere Werte sind `null`.

## Verhalten in der Zeitleiste { #timeline-behavior }

`auto-parse` speichert die Datensätze als `NetworkActivity/BitsJobs.csv` (bzw. `.json`/`.jsonl`) und fügt sie der
kombinierten Zeitleiste `-j` hinzu. `super-timeline` erzeugt bis zu drei Ereignisse pro Datensatz, zur
`CreationTime` (`BITS job created`), zur `ModificationTime` (`BITS job last modified`) und zur
`TransferCompletionTime` (`BITS job transfer completed`) des Jobs, mit der URL als Pfad und dem Besitzer als
Benutzer. `SourceFileTime` bleibt in den Details. Ein gecarvter Datensatz behält seinen Offset in der Ereignis-ID,
sodass seine Ereignisse nie mit denen des aktuellen Jobs zusammengeführt werden.

## Untersuchungsstrategie { #investigation-strategy }

1. Lesen Sie in der Zusammenfassung die aktuellen und gecarvten Benachrichtigungsbefehlszeilen und ermitteln Sie die
   Programme, die sie ausführen.
2. Filtern Sie nach Jobs, die von `bitsadmin.exe`, `powershell.exe` oder anderen Programmen erstellt wurden, die
   keine Updater sind, und nach URLs zu IP-Adressen oder ungewöhnlichen Hosts.
3. Prüfen Sie in der `$MFT`, im USN-Journal und im Defender-Verlauf, wohin die Dateien gelangt sind (`LocalName`,
   `TempName`), und berechnen Sie die Hashes der Dateien, die noch vorhanden sind.
4. Vergleichen Sie die gecarvten Datensätze mit den aktuellen Jobs: Dort können ein entfernter Job oder eine frühere
   URL oder Befehlszeile stehen.
5. Gleichen Sie die Zeiten mit dem Ereignisprotokoll `Microsoft-Windows-Bits-Client/Operational` (Ereignisse 3, 59
   und 60: Job erstellt, Übertragung gestartet und beendet) und mit Prozesserstellungsereignissen für
   `bitsadmin.exe` ab.

## Getestete Versionen { #tested-versions }

Die Tests verwenden eine reale Warteschlange von Windows 11 (Build 26300) mit 16 eigens dafür angelegten Jobs: Jobs
von SYSTEM und NETWORK SERVICE, Uploads und Uploads mit Antwort, eine Benachrichtigungsbefehlszeile, mehrere Dateien
über einen Proxy, übertragene, fehlgeschlagene und angehaltene Jobs sowie Namen mit Nicht-ASCII-Zeichen, dazu frühere
Versionen der Jobs und alte Edge-Downloads im freien Speicher. 568 Werte stimmten mit dem überein, was
`Get-BitsTransfer` und `bitsadmin` für dieselben Jobs meldeten, und eine unabhängige Lesart ergab dieselben
Datensätze. Eine synthetische „dirty“ Warteschlange, die mit der ESE von Windows selbst erstellt wurde, wird so
gelesen, wie die Wiederherstellung von Windows sie liest. BitsParser von Mandiant liest dieselben Werte, soweit sein
Layout reicht. Warteschlangen von Windows 10 wurden nicht getestet. Siehe
[Parservalidierung](../resources/validation.md#bits-jobs).

## Weitere Informationen { #further-details }

- [CryptnetUrlCache](cryptnet-url-cache.md): was CryptoAPI und `certutil` heruntergeladen haben
- [Persistence Hunter](../commands/persistence-hunter.md): stellt Benachrichtigungsbefehlszeilen von BITS per Carving wieder her
- [Microsoft: Background Intelligent Transfer Service](https://learn.microsoft.com/en-us/windows/win32/bits/background-intelligent-transfer-service-portal)
- [Microsoft: BG_JOB_STATE](https://learn.microsoft.com/en-us/windows/win32/api/bits/ne-bits-bg_job_state)
- [Microsoft: IBackgroundCopyJob2::SetNotifyCmdLine](https://learn.microsoft.com/en-us/windows/win32/api/bits1_5/nf-bits1_5-ibackgroundcopyjob2-setnotifycmdline)
- [Microsoft: bitsadmin](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/bitsadmin)
- [MITRE ATT&CK: BITS Jobs (T1197)](https://attack.mitre.org/techniques/T1197/)
- [BitsParser](https://github.com/fireeye/BitsParser)
