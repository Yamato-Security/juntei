# Windows-Benachrichtigungen (wpndatabase.db) { #windows-notifications-wpndatabasedb }

## Was die Datenbank aufzeichnet { #what-the-database-records }

Apps verwenden die Windows-Push-Benachrichtigungsplattform, um Toast-Benachrichtigungen anzuzeigen, ihre Kacheln
und Badges im Startmenü zu aktualisieren und Roh-Push-Benachrichtigungen zu empfangen. Der Benutzerdienst für
Windows-Push-Benachrichtigungen (`WpnUserService_<id>`) jedes Benutzers speichert sie in einer SQLite-Datenbank,
`wpndatabase.db`, im Profil des Benutzers:

- `Notification`: eine Zeile je Benachrichtigung, die Windows vorhält, mit ihrem Typ (`toast`, `tile`, `badge` oder
  `raw`; `toastCondensed` kennzeichnet einen Toast, der auf einen Platzhalter reduziert wurde), der XML-Payload der
  App (Titel und Text, die ein Toast anzeigte, sein Startargument, Bilder und Schaltflächen), dem Tag und der Gruppe
  der App sowie dem Eingangs- und dem Ablaufzeitpunkt;
- `NotificationHandler`: eine Zeile je bei der Plattform registrierter App (ihre App-ID: eine AppUserModelID, ein
  Paketfamilienname mit seiner App oder der Pfad eines Desktopprogramms), mit ihrem Typ und dem Zeitpunkt, zu dem
  die Zeile erstellt und zuletzt geändert wurde;
- `HandlerSettings` und `HandlerAssets`: die Benachrichtigungseinstellungen und Ressourcen jeder App;
- `NotificationData`: Werte, die eine App an einen Toast gebunden hat, etwa Wert und Titel einer Fortschrittsleiste;
- `WNSPushChannel`: die Cloud-Push-Kanäle, die Apps bei den Windows-Push-Benachrichtigungsdiensten geöffnet haben,
  mit ihrem URI und ihren Zeiten;
- `TimedNotification` (Windows 11) und `TransientTable`: Timer und Zustelldetails, meist leer;
- `Metadata`: wie viele Benachrichtigungen jedes Typs Windows je App behält.

Eine Benachrichtigung bleibt in der Tabelle, bis sie abläuft oder bis der Benutzer, die App oder das Limit der App
sie entfernt. Auf der Labor-VM lief ein Toast drei Tage nach seinem Eingang ab, sofern die App keine andere Zeit
festlegte; Schließen oder Entfernen löschte seine Zeile; und sobald eine App mehr als 20 Toasts hatte
(`toast:maxCount`), ersetzte Windows die ältesten Toasts durch `toastCondensed`-Zeilen, die ID, Tag, Gruppe und
Zeiten behalten, aber keine Payload. Wurde ein Toast durch einen ersetzt, der dasselbe Tag und dieselbe Gruppe hatte,
wurde die alte Zeile gelöscht und eine neue mit einer neuen ID geschrieben. Ein geplanter Toast wurde erst
geschrieben, als Windows ihn zustellte. Kacheln und Badges von Desktop-Apps, die nicht paketiert sind, wurden nicht
gespeichert.

<span class="evidence-strength">Bestmögliche Schlussfolgerung:</span> Windows hat die Benachrichtigung zum
Eingangszeitpunkt von der App erhalten, mit dem Text und den Aktionen, die die App ihr mitgegeben hat. Ihr
Vorhandensein zeigt nicht, dass der Benutzer sie gesehen, gelesen oder darauf reagiert hat, und der Text ist das,
was die App geschrieben hat.

## Speicherort und Sicherung { #location-and-collection }

```text
C:\Users\<user>\AppData\Local\Microsoft\Windows\Notifications\wpndatabase.db
C:\Users\<user>\AppData\Local\Microsoft\Windows\Notifications\wpndatabase.db-wal
C:\Users\<user>\AppData\Local\Microsoft\Windows\Notifications\wpndatabase.db-shm
```

Die Datenbank läuft im Write-Ahead-Log-Modus (WAL) von SQLite, und der Dienst hält sie geöffnet, solange der
Benutzer angemeldet ist. Ihre neuesten Änderungen stehen nur in `wpndatabase.db-wal`, bis SQLite sie in die
Datenbankdatei übernimmt, was standardmäßig geschieht, sobald das Log etwa 1.000 Seiten enthält: Auf der Labor-VM
standen alle Toasts einer Testsitzung noch ausschließlich in der `-wal`-Datei. Sichern Sie immer die `-wal`-Datei
neben der Datenbank; die `-shm`-Datei ist nur ein Index des Logs. Die Dateisystemzeiten der geöffneten Dateien
können hinter ihrem Inhalt zurückbleiben; datieren Sie die Benachrichtigungen daher nicht anhand dieser Zeiten. Bei
Verzeichniseingabe und mit `auto-parse` wird jede `wpndatabase.db` in beliebiger Tiefe zusammen mit den Dateien
daneben gelesen; verwenden Sie `-f` für eine einzelne Datenbank.

Frühe Builds von Windows 10 speicherten Benachrichtigungen in einer anderen Datei, `appdb.dat`, im selben Ordner.
Juntei liest sie nicht.

## Hinweise für die Analyse { #analyst-cautions }

- `ArrivalTime` ist der Zeitpunkt, zu dem Windows die Benachrichtigung gespeichert hat: Auf der Labor-VM lag er
  zwischen den Zeiten, die unmittelbar vor und nach dem Aufruf der App protokolliert wurden. Bei einem geplanten
  Toast ist es der Zustellzeitpunkt.
- `ExpiryTime` ist eine geplante Frist: `ExpirationTime` der App, andernfalls (auf der Labor-VM) drei Tage nach dem
  Eingang. Liegt die Zeit zum Zeitpunkt der Sicherung in der Vergangenheit, hatte Windows die Zeile noch nicht
  entfernt.
- `BootTime` bezeichnet den Systemstart, nach dem die Benachrichtigung einging (`BootId`, ein FILETIME, der auf der
  Labor-VM mit der von WMI gemeldeten Startzeit übereinstimmte). `ExpiresOnReboot` ist gesetzt, wenn die App
  verlangt hat, dass die Benachrichtigung beim nächsten Neustart aus dem Benachrichtigungscenter verschwindet.
- `HandlerCreatedTime` eines Handlers ist der Zeitpunkt, zu dem sich die App erstmals bei der Plattform registriert
  hat (auf der Labor-VM der erste Toast einer neuen App-ID), und `HandlerModifiedTime` der Zeitpunkt, zu dem seine
  Zeile zuletzt geändert wurde. Sie sind als Text in UTC gespeichert. Ein Handler überdauert seine
  Benachrichtigungen und kann daher zeigen, dass eine App Benachrichtigungen gesendet hat, auch lange nachdem diese
  verschwunden sind.
- Titel, Text und Bilder sind das, was die App in die Payload geschrieben hat. Eine App-ID wählt das Programm, das
  die Benachrichtigung ausgelöst hat: Jedes Programm kann Toasts unter der ID von PowerShell oder unter einer
  erfundenen ID auslösen, wie es die Testdaten aus dem Labor tun.
- `DisplayTimestamp` ist eine Zeit, die die App zur Anzeige gewählt hat, nicht der Eingangszeitpunkt der
  Benachrichtigung. Eine Zeit ohne Zeitzone wird so beibehalten, wie sie geschrieben ist.
- `toastCondensed`-Zeilen haben keinen Text. Der vollständige Toast, den sie ersetzt haben, kann als gelöschte Zeile
  erhalten sein.
- Vom Benutzer oder von der App entfernte Benachrichtigungen stehen nicht in der Tabelle. Gelöschte Zeilen, die im
  freien Speicherplatz oder in älteren Seiten der `-wal`-Datei erhalten sind, werden mit `Status` `Deleted`, einer
  Konfidenz und ihrem Fundort wiederhergestellt. Ihre Konfidenz ist meist `Low`; eine Struktur, die zu einer Zeile
  passt, aber keine gültige Zeit enthält, weist in `Problems` darauf hin. Frühere Versionen von Zeilen, die noch
  vorhanden sind (dieselbe ID und derselbe Typ), werden nicht ausgegeben.
- Die Schlüssel von `HandlerSettings` sind von Microsoft nicht dokumentiert und werden so beibehalten, wie sie
  gespeichert sind. Bei einer neuen Desktop-App auf der Labor-VM waren `s:toast` und `s:banner` auf 1 gesetzt.
- URIs von Push-Kanälen enthalten Zugriffstoken für den Clouddienst der App. Behandeln Sie sie als sensibel.
- `DataVersion` wird so beibehalten, wie es gespeichert ist. Auf der Labor-VM schrieb Windows den Wert nach einem
  Toast mit gebundenen Daten in jeder Zeile neu.

## Mit Juntei parsen { #parse-with-juntei }

```text
Usage: juntei parse-sqlite notifications <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Directory to search recursively for Windows notification databases
                         (wpndatabase.db)
  -f, --file <FILE>      File path to one wpndatabase.db (its -wal file next to it is read too)

Output:
  -o, --output <FILE>       Save every record to this file
  -t, --output-type <TYPE>  csv (default), json or jsonl
  -C, --clobber             Overwrite the output file when saving
```

```bash
juntei parse-sqlite notifications -d Users -o notifications.csv
juntei parse-sqlite notifications -f wpndatabase.db -t jsonl \
  | jq 'select(.RecordType == "Notification") | {ArrivalTime, AppID, Title, Body, Launch}'
```

CSV ist das Standarddateiformat. Mit `-t csv`, `-t json` oder `-t jsonl` ohne `-o` werden Datensätze auf stdout
ausgegeben. Ohne beide Optionen erscheint nur eine Zusammenfassung. Mit `-C` überschreiben Sie eine vorhandene
Ausgabe. Die Ausgabe wird niemals über die Datenbank oder ihre `-wal`- oder `-shm`-Datei geschrieben, auch nicht
mit `-C`.

Juntei liest die Datenbank ohne SQLite und ohne sie zu verändern und wendet dabei die festgeschriebenen Frames
ihrer `-wal`-Datei so an, wie SQLite es tun würde. Es schreibt eine Datei mit einer Spalte `RecordType`:

- `Notification`: ein Datensatz je `Notification`-Zeile, mit App-ID, Typ und Zeiten ihres Handlers und ihren
  `NotificationData`-Werten;
- `Handler`: ein Datensatz je `NotificationHandler`-Zeile, auch für Apps ohne Benachrichtigungen, mit der Zahl
  seiner vorhandenen Benachrichtigungen sowie seinen Einstellungen und Ressourcen;
- `PushChannel` und `TimedNotification`: ein Datensatz je Zeile dieser Tabellen, mit der App-ID des Handlers;

danach die wiederhergestellten gelöschten Zeilen. Es gibt nur wenige Handler und Kanäle, und wenn sie in derselben
Datei wie die Benachrichtigungen stehen, bleibt der Kontext jeder App in einer einzigen Tabelle; filtern Sie nach
`RecordType`, um sie zu trennen. Die Tabellen und ihre Spalten werden anhand ihres Namens gefunden, sodass sowohl
das Schema von Windows 10 als auch das von Windows 11 gelesen wird; Spalten, die Juntei nicht interpretiert,
behalten ihre Werte in `OtherColumns`.

Das XML der Payload wird ohne seine Dokumenttypdeklaration gelesen, innerhalb von Grenzen für Größe, Tiefe und
Anzahl der Elemente. Der Titel ist der erste Text des ersten Binding-Elements, das Text enthält, der Haupttext der
übrige Text dieses Elements; ein als Attribution platzierter Text wird getrennt gehalten. Eine Kachel wiederholt
ihren Text in einem Binding-Element je Größe, daher wird nur das erste gelesen; die Vorlagen aller werden
aufgeführt. Eine Payload, die nicht wohlgeformt ist, behält, was vor der Beschädigung gelesen wurde, mit einem
Hinweis in `Problems`. Rohbenachrichtigungen enthalten die eigenen Daten der App; sie werden so beibehalten, wie sie
gespeichert sind, und nicht als XML gelesen.

Die Zusammenfassung zählt die Datenbanken (und bei wie vielen eine `-wal`-Datei angewendet wurde), die Benutzer, die
Schemaversionen, die Benachrichtigungen nach Typ, die Apps mit Benachrichtigungen, die Handler, die Push-Kanäle, die
wiederhergestellten gelöschten Zeilen, den Bereich der Eingangszeiten, die Datensätze ohne jede Zeit und die
Probleme. Eine Datenbank, deren `-wal`-Datei fehlt, nicht lesbar oder beschädigt ist, wird gemeldet und so weit wie
möglich gelesen. Eine Datei namens `wpndatabase.db`, die keine Benachrichtigungsdatenbank ist, wird gemeldet und
übersprungen; die übrigen Datenbanken werden weiterhin gelesen.

## Ausgabefelder { #output-fields }

| Feld | Interpretation |
|---|---|
| `SourceFile` | Die gelesene Datenbank, relativ zum Eingabeverzeichnis, oder bei `-f` ihr Name. |
| `User`, `UserSource` | Der Benutzer: der Profilordner im Pfad der Datenbank (`ProfilePath`). Leer bei einer Datenbank außerhalb eines Profilordners. |
| `RecordType` | `Notification`, `Handler`, `PushChannel` oder `TimedNotification`. |
| `Status` | `Live` bezeichnet vorhandene Zeilen und `Deleted` wiederhergestellte gelöschte Zeilen. `Uncommitted` kennzeichnet Zeilen aus einer Transaktion ohne Commit, `InvalidWAL` Zeilen aus einem ungültigen Log-Frame. Beide bleiben im Export, zählen aber weder als Löschungen noch als Ereignisse in `super-timeline`. |
| `ArrivalTime`, `ExpiryTime` | Wann die Benachrichtigung einging und wann sie abläuft (UTC). |
| `NotificationType` | `toast`, `tile`, `badge`, `raw` oder `toastCondensed`, wie gespeichert. |
| `AppID`, `HandlerType` | App-ID und Typ des Handlers: `app:desktop` (ein Desktopprogramm oder eine von ihm registrierte App-ID), `app:immersive` (eine paketierte App) oder `app:system` (eine Windows-Komponente). |
| `Title`, `Body`, `Attribution` | Der Text der Payload: die erste Zeile; die übrigen Zeilen, durch Zeilenumbrüche verbunden; der als Attribution platzierte Text. |
| `Launch`, `ActivationType`, `Scenario` | Das Argument `launch` des Wurzelelements (was ein Klick auf den Toast öffnet oder an die App übergibt), `activationType` und `scenario` (etwa `reminder`, `alarm` oder `incomingCall`). |
| `Template` | Die Vorlage jedes Binding-Elements, verbunden mit `, `: `ToastGeneric` bei den meisten Toasts und die Größen einer Kachel, etwa `TileSmall, TileMedium, TileWide`. |
| `ImageSources` | `src` jedes Bildes, in CSV verbunden mit ` \| `. |
| `Actions` | `Content`, `Args` (sein `arguments`) und `ActivationType` jeder Schaltfläche und jedes Menüeintrags; in CSV `content (arguments)`, verbunden mit ` \| `. |
| `BadgeValue` | `value` eines Badges: eine Zahl oder der Name eines Symbols. |
| `DisplayTimestamp` | `displayTimestamp` der Payload in UTC oder, wenn keine Zeitzone angegeben ist, wie geschrieben. |
| `Tag`, `Group` | Das Tag und die Gruppe, die die App der Benachrichtigung gegeben hat, wie gespeichert. Eine neue Benachrichtigung, die dasselbe Tag und dieselbe Gruppe hat, ersetzt die alte. |
| `NotificationData` | Die an die `{placeholders}` der Payload gebundenen Werte, nach Schlüssel. |
| `ExpiresOnReboot` | Ob die Benachrichtigung beim nächsten Systemstart entfernt wird. |
| `BootTime` | `BootId`: der Zeitpunkt des Systemstarts, nach dem die Benachrichtigung einging (UTC). |
| `HandlerCreatedTime`, `HandlerModifiedTime` | Wann die Zeile des Handlers erstellt und zuletzt geändert wurde (UTC). Bei Benachrichtigungs- und Kanaldatensätzen beschreiben sie den Handler des Datensatzes. |
| `NotificationCount` | Bei Handler-Datensätzen: die vorhandenen Benachrichtigungen des Handlers. |
| `HandlerSettings`, `HandlerAssets` | Bei Handler-Datensätzen: die `HandlerSettings`- und `HandlerAssets`-Zeilen des Handlers, nach Schlüssel. |
| `WNSID`, `ParentID` | `WNSId` des Handlers (in den Beispieldaten `NonImmersivePackage` bei einem Desktopprogramm; `System` oder ein Paketname bei einer Windows-Komponente; leer bei paketierten Apps) und `ParentId`. |
| `ChannelID`, `ChannelURI` | ID und URI eines Push-Kanals. |
| `ChannelCreatedTime`, `ChannelExpiryTime` | Wann der Push-Kanal geöffnet wurde und wann er abläuft (UTC). |
| `URL` | `Url` einer zeitgesteuerten Benachrichtigung. |
| `NotificationID`, `Order` | `Id` der Benachrichtigung (bleibt erhalten, wenn Windows sie verdichtet) und `Order`, der Schlüssel der Zeile (ein neuer für jede neue Zeile). |
| `HandlerID` | `RecordId` des Handlers. |
| `ActivityID` | Die GUID `ActivityId` der Benachrichtigung; leer, wenn sie nur aus Nullen besteht. |
| `PayloadType`, `DataVersion` | Wie gespeichert. |
| `TransientTable` | Die `TransientTable`-Zeilen der Benachrichtigung als Objekte. |
| `Payload` | Die Payload, wie gespeichert: XML-Text, UTF-16-Text mit Byte-Order-Mark dekodiert oder Hexadezimalziffern bei anderen Bytes. |
| `OtherColumns` | Nicht interpretierte Spalten der Zeile mit ihren Werten (zum Beispiel `WNFEventName` und `ContainerSid` eines Handlers, `DeviceVersion` eines Push-Kanals sowie `TimerEventId` und `WnfStateName` einer zeitgesteuerten Benachrichtigung). |
| `Confidence`, `RecoveredFrom`, `LostColumns` | Bei einer wiederhergestellten Zeile: wie sicher die Zuordnung zu ihrer Tabelle ist, wo ihr Datensatz gefunden wurde (Seite, Offset, freier Speicherplatz oder ein älterer `-wal`-Frame) und die Spalten, deren Werte verloren gingen. |
| `Problems` | Werte, die sich nicht dekodieren ließen, Zeiten, die keine Zeiten sind, Beschädigungen der Payload, fehlende Handler und sonstige Beschädigungen. Nicht unterdrücken. |

`ArrivalTime`, `ExpiryTime`, `BootTime` und die Zeiten der Push-Kanäle sind als FILETIME gespeichert und werden in
UTC mit ihrer Genauigkeit von 100 Nanosekunden ausgegeben. Die Zeiten eines Handlers sind als Text gespeichert, den
SQLite in UTC schreibt (`YYYY-MM-DD HH:MM:SS`). Null bedeutet nicht gesetzt und ergibt ein leeres Feld. Ein Wert,
der keine Zeit ist, wird in seinem Feld weggelassen und in `Problems` genannt.

JSON und JSONL haben dieselben Felder in derselben Reihenfolge mit typisierten Werten: Zahlen bleiben Zahlen,
`ExpiresOnReboot` ist `true` oder `false`, und fehlende Werte sind `null`. `ImageSources`, `Actions`,
`TransientTable` und `LostColumns` sind Listen, `NotificationData`, `HandlerSettings`, `HandlerAssets` und
`OtherColumns` Objekte, deren Schlüssel so beibehalten werden, wie sie gespeichert sind.

## Verhalten in der Zeitleiste { #timeline-behavior }

`auto-parse` speichert die Datensätze als `Communication/Notifications.csv` (bzw. `.json`/`.jsonl`) und fügt sie
der kombinierten Zeitleiste `-j` hinzu. `super-timeline` erzeugt ein Ereignis je gesetzter Zeit:

| Datensatz | Feld | Ereignis |
|---|---|---|
| `Notification` | `ArrivalTime` | `Windows notification arrived (<type>)` |
| `Notification` | `ExpiryTime` | `Windows notification expiration (<type>, scheduled removal)` |
| `Handler` | `HandlerCreatedTime` | `Windows notification handler created (app registered for notifications)` |
| `Handler` | `HandlerModifiedTime` | `Windows notification handler last modified` (nur wenn sie von der Erstellungszeit abweicht) |
| `PushChannel` | `ChannelCreatedTime` | `Windows push notification channel created` |
| `PushChannel` | `ChannelExpiryTime` | `Windows push notification channel expiration (scheduled)` |

`<type>` ist der Benachrichtigungstyp. Der Eingang ist `recorded_activity`, Erstellung und letzte Änderung eines
Handlers sowie die Erstellung eines Kanals sind `activity_metadata`, die Ablaufzeiten `configuration_metadata`: geplante Zeitpunkte, die nichts
Geschehenes beschreiben. Der Pfad des Ereignisses ist die App-ID. Die Zeiten eines Handlers erscheinen einmal, in
seinem eigenen Datensatz, nicht bei jeder Benachrichtigung. `BootTime` und `DisplayTimestamp` erzeugen keine
Ereignisse. Ein Datensatz ohne jede Zeit bleibt in der geparsten Ausgabe und wird als Datensatz ohne Zeitangabe
gezählt.

## Untersuchungsstrategie { #investigation-strategy }

1. Listen Sie die `Handler`-Datensätze auf: welche Apps für Benachrichtigungen registriert waren und seit wann. Ein
   unerwartetes Desktopprogramm oder eine App-ID, die erfunden aussieht, verdient einen genaueren Blick.
2. Lesen Sie die `Notification`-Datensätze nach `ArrivalTime`: Vorschauen von Chats und E-Mails, Warnungen von
   Sicherheitsprodukten, Browserbenachrichtigungen, Erinnerungen und die Startargumente, die die Toasts öffnen
   würden.
3. Prüfen Sie Zeilen mit `Status` `Deleted` auf inzwischen entfernte Benachrichtigungen und `toastCondensed`-Zeilen
   auf Apps, die viele Toasts gesendet haben.
4. Vergleichen Sie `ExpiryTime` mit dem Zeitpunkt der Sicherung: Die Tabelle enthält nur Benachrichtigungen, die
   noch nicht abgelaufen oder entfernt waren, und je App nur die neuesten.
5. Bestätigen Sie die Ergebnisse mit den eigenen Daten der Apps, der Push-Benachrichtigungstabelle von
   [SRUM](srum.md), Ereignisprotokollen und [Prefetch](prefetch.md) für die in `AppID` genannten Programme.

## Getestete Versionen { #tested-versions }

Die Tests verwenden die öffentliche Windows-10-Datenbank von Plaso (Schemaversion 7) und eigens für sie erstellte
Datenbanken. Zwei bilden die Zeilen nach, die Windows 11 Build 26300 (Schemaversion 8) auf einer Labor-VM für
erfundene Toasts gespeichert hat, die aus PowerShell unter drei App-IDs ausgelöst wurden: eine mit den Änderungen
noch in der `-wal`-Datei, eine nach dem Verdichten, nach Entfernungen und einem Checkpoint. Synthetische Datenbanken
enthalten jeden Benachrichtigungstyp, ungewöhnliche Werte und beschädigte Payloads, eine zurückgerollte
Transaktion, eine minimale Tabelle und die Datenbank eines anderen Programms; außerdem beschädigen die Tests Seiten,
kürzen Dateien und machen Logs unbrauchbar. Die Ergebnisse wurden mit einer unabhängigen Lesung mit dem
Python-Modul `sqlite3` und ElementTree geprüft, mit jedem festgeschriebenen Zustand jeder `-wal`-Datei und den
Testwerten von Plaso sowie auf der Labor-VM mit den Zeiten, zu denen die Toasts ausgelöst wurden, und mit der
Systemstartzeit.

## Weitere Informationen { #further-details }

- [Microsoft — Schemas für Kacheln, Toasts und Badges](https://learn.microsoft.com/en-us/uwp/schemas/tiles/tiles-xml-schema-portal)
- [Microsoft — Toast-Schema](https://learn.microsoft.com/en-us/uwp/schemas/tiles/toastschema/schema-root)
- [Microsoft — Inhaltsschema für App-Benachrichtigungen](https://learn.microsoft.com/en-us/windows/apps/develop/notifications/app-notifications/app-notifications-schema)
- [Microsoft — Fortschrittsleiste und Datenbindung in Toasts](https://learn.microsoft.com/en-us/windows/apps/design/shell/tiles-and-notifications/toast-progress-bar)
- [Microsoft — ToastNotification.ExpirationTime](https://learn.microsoft.com/en-us/uwp/api/windows.ui.notifications.toastnotification.expirationtime)
- [Microsoft — Übersicht über die Windows-Push-Benachrichtigungsdienste (WNS)](https://learn.microsoft.com/en-us/windows/apps/design/shell/tiles-and-notifications/windows-push-notification-services--wns--overview)
- [SQLite — Write-Ahead-Logging](https://www.sqlite.org/wal.html)
- [Plaso — Parser für Windows-Push-Benachrichtigungen](https://github.com/log2timeline/plaso/blob/main/plaso/parsers/sqlite_plugins/windows_push_notification.py)
- [Velociraptor — Definition des Benachrichtigungsdienstes von SQLiteHunter](https://github.com/Velocidex/SQLiteHunter/blob/master/definitions/Windows_Notification_Service.yaml)
- [Velociraptor — Windows.Forensics.NotificationsDatabase](https://github.com/Velocidex/velociraptor-docs/blob/master/content/exchange/artifacts/Windows.Forensics.NotificationsDatabase.yaml)
