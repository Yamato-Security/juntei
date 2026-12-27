# Webzugriffsprotokolle { #web-access-logs }

## Was die Protokolle aufzeichnen { #what-the-logs-record }

Apache httpd, Nginx und Apache Tomcat schreiben für jede Anfrage eine Zeile in ihre Zugriffsprotokolle. Unter Windows
werden sie mit XAMPP oder WampServer installiert, aus den Builds von Apache Lounge und nginx.org oder als Teil von
Java-Anwendungen, die Tomcat mitbringen. Die meisten Installationen behalten die Standardformate bei, die alle
Varianten des Common Log Format sind:

```text
203.0.113.10 - analyst [26/Dec/2026:23:06:35 +0900] "GET /private/ HTTP/1.1" 200 42
host ident user [time] "request line" status bytes
```

- **Common** (`common` in Apache und Tomcat): die Clientadresse, das Ident-Feld (fast immer `-`), der Benutzer der
  HTTP-Authentifizierung, die Zeit mit dem UTC-Offset des Servers, die Anfragezeile, der Status und die Größe des
  Antwortinhalts.
- **Combined** (`combined` in allen drei Servern): dasselbe, gefolgt von den Headern `Referer` und `User-Agent` in
  Anführungszeichen.
- **Virtueller Host**: `vhost_common` von Apache und `vhost_combined` von Debian stellen den Namen der Website oder
  `name:port` voran.
- **Zusätzliche Felder**: alles, was ein benutzerdefiniertes Format nach diesen Feldern anfügt. Beispiele sind die
  Bearbeitungsdauer, die Bytezähler von mod_logio und die weitergeleitete Adresse (`"$http_x_forwarded_for"`), die das
  Format `main` in der `nginx.conf` von Nginx für Windows anfügt.

<span class="evidence-strength">Bestmögliche Schlussfolgerung:</span> Ein Client mit der protokollierten Adresse hat
die protokollierte Anfragezeile zur protokollierten Zeit an den Server gesendet, und der Server hat mit dem
protokollierten Status und der protokollierten Größe geantwortet. Das Protokoll zeigt weder den Inhalt der Anfrage noch,
was die Anwendung mit der Anfrage gemacht hat.

## Speicherort und Sicherung { #location-and-collection }

```text
C:\xampp\apache\logs\access.log
C:\xampp\tomcat\logs\localhost_access_log.<date>.txt
C:\wamp64\logs\access.log
C:\Apache24\logs\access.log
C:\Program Files\Apache Software Foundation\Apache2.4\logs\access.log
C:\nginx-<version>\logs\access.log
C:\Program Files\Apache Software Foundation\Tomcat <version>\logs\localhost_access_log.<date>.txt
```

Administratoren verlegen Protokolle oft auf ein anderes Laufwerk oder benennen sie nach der Website, daher erkennt
Juntei Zugriffsprotokolle an ihrem Inhalt. Bei Verzeichniseingabe und mit `auto-parse` werden die ersten 16 KiB jeder
Datei gelesen, deren Name nach einem Protokoll aussieht: eine `.log`-Datei und ihre rotierten Kopien (`access.log.1`,
`access.log.2.gz`) oder eine Datei mit `access` im Namen, die keine Endung, die Endung `.txt` oder eine Rotationsnummer
oder ein Datum hat (`access_log`, `ssl_access_log-20261226`, `localhost_access_log.2026-12-26.txt`). Die Datei wird
gelesen, wenn mindestens eine ihrer ersten 16 Zeilen eine Zugriffsprotokollzeile ist und mindestens die Hälfte davon es
sind; Fehlerprotokolle, IIS-Protokolle und andere `.log`-Dateien bleiben daher unberührt. Gzip-komprimierte Kopien
werden genauso gelesen. Verwenden Sie `-f` für ein Protokoll mit einem anderen Namen.

Der Server wird aus dem Dateinamen bestimmt (`nginx_access.log`, `tomcat_access.log`,
`<prefix>_access_log.<date>.txt` von Tomcat) oder aus dem nächstgelegenen der vier übergeordneten Ordner, der einen
Server nennt (`xampp\apache`, `Apache24`, `nginx-1.30.6`, `Tomcat 10.1`, `apache-tomcat-10.1.63`, `wamp64`,
`/var/log/nginx`, `/var/log/httpd`). Ein Protokoll mit einem anderen Namen in einem anderen Ordner wird trotzdem
gelesen, mit leerem `Server`.

Sichern Sie den gesamten Ordner `logs`, einschließlich der rotierten und komprimierten Kopien. Beim Staging von
Datenträgerabbildern werden die Dateien mit `access` im Namen aus Serverordnern kopiert sowie jede andere Datei mit
einem der oben genannten Namen, deren Anfang ein Zugriffsprotokoll ist.

Juntei prüft auch rotierte Dateien mit Datum wie `access.log-20261226.gz`. Füllt die erste Anfrage die gesamte Stichprobe, prüft Juntei zuerst den Anfang und beim Parsen den vollständigen Eintrag.

## Hinweise für die Analyse { #analyst-cautions }

- **Die Clientadresse ist die der Verbindung.** Hinter einem Reverse Proxy oder Load Balancer ist es die Adresse des
  Proxys, sofern der Server nicht so eingerichtet wurde, dass er die weitergeleitete Adresse protokolliert
  (mod_remoteip, das Modul realip von Nginx oder `RemoteIpValve` von Tomcat). Eine weitergeleitete Adresse stammt aus
  einem Header, den jeder Client senden kann.
- **Die Zeiten sind Anfragezeiten, keine Schreibzeiten.** Apache und Tomcat protokollieren die Zeit, zu der die Anfrage
  eintraf, Nginx die Zeit, zu der sie abgeschlossen war. Jede Zeile wird geschrieben, wenn die Anfrage abgeschlossen
  ist; die Zeile einer langsamen Anfrage kann daher mit einer früheren Zeit nach den Zeilen späterer Anfragen stehen.
  Sortieren Sie nach `Timestamp`, nicht nach Zeilen, wenn Sie einen Ablauf rekonstruieren.
- **Der Benutzername ist das, was der Client gesendet hat.** `User` ist der Benutzer der HTTP-Authentifizierung. Bei
  einem Status `401` ist es der Name, den der Client versucht hat, kein bestätigtes Konto.
- **Das Protokoll enthält keine Anfrageinhalte.** Von einem POST an eine Webshell sind nur Pfad und Abfrage zu sehen.
  Suchen Sie nach den Dateien selbst und nach Prozessen, die das Konto des Servers gestartet hat.
- **Status und Größe beschreiben die Antwort.** Ein `404` oder `400` bedeutet, dass der Angriff keine Seite erreicht
  hat, nicht, dass nichts geschehen ist. `BytesSent` ist in `common` und `combined` die Größe des Antwortinhalts (`-`,
  wenn es keinen gibt), und die Größe mit Headern, wenn das Format `%O` protokolliert.
- **Escape-Sequenzen werden dekodiert.** Die Server schreiben Anführungszeichen, Backslashes und Bytes, die kein
  druckbares ASCII sind, als Escape-Sequenzen: Apache `\"`, `\\` und `\xhh`, Nginx `\xHH` (`\x22` für ein
  Anführungszeichen), Tomcat `\"`, `\\` und `\uXXXX`. Juntei dekodiert sie: Maskierte Bytes, die UTF-8 ergeben, werden
  zu Zeichen, und Steuerzeichen sowie Bytes, die kein UTF-8 sind, werden als `\xhh` geschrieben. Deshalb kann `\x41` in
  einem Wert Text sein, den der Client gesendet hat, oder ein dekodiertes Byte. `Raw` enthält die Zeile so, wie sie
  protokolliert wurde.
- **Binäre Anfragezeilen sind kein HTTP.** Eine Anfragezeile wie `\x16\x03\x01...` ist ein TLS-Handshake, der an einen
  unverschlüsselten HTTP-Port gesendet wurde: ein Scanner oder ein falsch konfigurierter Client.
- **Der Servername stammt aus Datei- und Ordnernamen.** Er entscheidet, welche serverspezifischen Sigma-Regeln gelten.
  Prüfen Sie `Server` bei Protokollen, die umbenannt oder verschoben wurden.

## Mit Juntei parsen { #parse-with-juntei }

```text
Usage: juntei parse-file web-access-logs <INPUT> -o <DIR> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find access logs
  -f, --file <FILE>      Parse one access log (plain text or gzip)
      --computer <NAME>  Computer name for the Comp column

Output:
  -o, --output <DIR>        Save the result tables
  -t, --output-type <TYPE>  csv, json or jsonl
  -C, --clobber             Replace existing result tables

Sigma:
      --sigma               Scan the requests with the bundled webserver rules
      --sigma-rules <PATH>  Also load webserver rules
      --rule-notices        Print the bundled rules' credits and licenses
```

```bash
juntei parse-file web-access-logs -d evidence/ -o web-logs --sigma
juntei parse-file web-access-logs -f access.log.2.gz -o web-logs -t jsonl
juntei parse-file web-access-logs -d C/nginx/logs -o web-logs --sigma-rules local-rules
```

Juntei schreibt `WebAccessLogs-Requests` und, mit `--sigma` oder `--sigma-rules`, `WebAccessLogs-SigmaAlerts` in das
Ausgabeverzeichnis, standardmäßig als CSV oder mit `-t` als JSON oder JSONL. Mit `-C` ersetzen Sie vorhandene Tabellen.
Die Ausgabe wird niemals über eine Eingabedatei geschrieben, auch nicht mit `-C`. Die Zusammenfassung zählt die
Protokolle je Server, die Anfragen, die Zeilen, die keine Zugriffsprotokollzeilen sind, und bei einem Scan die Regeln
und ihre Treffer.

Aus jeder Zeile wird ein Datensatz, Datei für Datei in der Reihenfolge der Pfade und Zeile für Zeile. Die ersten 64
Zeilen einer Datei entscheiden, ob ihre Zeilen mit einem virtuellen Host beginnen, wenn eine einzelne Zeile das nicht
erkennen lässt, etwa wenn sowohl die Website als auch der Client Hostnamen sind. Eine Zeile, die keine
Zugriffsprotokollzeile ist, behält ihren Datensatz mit leerer Zeit, `Raw` und dem Grund in `Problems`. Zeilen, die mit
einem Problem gelesen werden, etwa eine Anfrage mit Anführungszeichen, die der Server nicht maskiert hat, oder ein
User-Agent ohne schließendes Anführungszeichen, behalten, was gelesen wurde, und geben an, was nicht stimmte. Zeilen,
die länger als 1 MiB sind, werden gemeldet, aber nicht gelesen. Bei einer beschädigten Gzip-Datei bleiben die Zeilen
vor der Beschädigung erhalten, und der Lauf endet mit einem Fehler.

## Sigma-Regeln { #sigma-rules }

`--sigma` prüft jede Anfrage mit den mitgelieferten [Webserver-Regeln](https://github.com/Yamato-Security/iis-sigma-rules),
die nicht nur für IIS gelten: Regeln ohne `service` oder mit dem Dienst `apache`, `nginx` oder `tomcat` für ein
Protokoll dieses Servers. 21 der mitgelieferten Regeln gelten (20 Erkennungsregeln und eine Korrelation): die
allgemeinen Webserver-Regeln von SigmaHQ (SQL-Injection, Cross-Site-Scripting, Template-Injection, Pfadtraversierung,
Java- und JNDI-Payloads, Zeichenfolgen von Webshells und ReGeorg, Windows-Pfade, Enumeration von Quellcode und
Kurznamen, User-Agents von Erkundungswerkzeugen und der Endpunkt von F5 iControl) sowie die Pfadregeln NemesIIS und
IIS2Bleed aus der Community. Die Regeln für den Dienst IIS, etwa die Regeln von Yamato Security für Pfadtraversierung,
erzwungenes Browsen und Passwortversuche unter IIS, bleiben außen vor. Drei Regeln lesen `sc-win32-status`, das
Zugriffsprotokolle nicht enthalten; sie treffen hier daher nie zu, und die IIS2Bleed-Korrelation, die auf einer von
ihnen aufbaut, löst nie aus.

Jede Anfrage wird unter den IIS-W3C-Feldnamen abgeglichen, die die Regeln verwenden: `c-ip`, `cs-username`,
`cs-method`, `cs-uri-stem`, `cs-uri-query`, `cs-version`, `sc-status` und `sc-bytes`. Zeilen mit einem virtuellen Host
ergänzen `s-sitename` und `s-port`, Combined-Zeilen ergänzen `cs(Referer)` und `cs(User-Agent)`. Ein protokolliertes
`-` ist ein Nullwert; ein Feld, das das Format nicht hat, fehlt. Die dekodierten URI-Ansichten von `parse-file iis`
kommen hinzu, sodass die Regeln für dieselbe Anfrage in beiden Protokollen dieselben Werte sehen. `--sigma-rules` fügt
eigene Regeln und Korrelationen hinzu; Regeln für einen anderen Server werden nicht angewendet, und Regeln, die nur für
IIS gelten, führen zu einem Fehler. Korrelationen gruppieren Anfragen nach Computer, Server, virtuellem Host und Port
oder, wenn es keinen virtuellen Host gibt, nach Protokollordner.

`--rule-notices` gibt die Quellenangaben und Lizenztexte der mitgelieferten Regeln aus, wie bei
`parse-file iis`.

Bei `auto-parse` teilen sich beide Parser den Pfad zu den eigenen Regeln. Gelten diese nur für den anderen Servertyp, wendet dieser Parser weiterhin die mitgelieferten Regeln an.

## Ausgabefelder { #output-fields }

`WebAccessLogs-Requests`:

| Feld | Interpretation |
|---|---|
| `Comp` | Der mit `--computer` angegebene Computername (von `auto-parse` gesetzt). |
| `Timestamp` | Die protokollierte Zeit, in UTC umgerechnet (RFC 3339). Leer bei einer Zeile, die keine Zugriffsprotokollzeile ist. |
| `TimeZoneOffset` | Der UTC-Offset des Servers wie protokolliert, etwa `+09:00`. |
| `SourceFile`, `SourceLine` | Das Protokoll, relativ zum Eingabeverzeichnis, und die Zeilennummer darin (nach der Dekomprimierung). |
| `Server` | `Apache`, `Nginx` oder `Tomcat`, aus dem Datei- oder Ordnernamen. Leer, wenn die Namen es nicht erkennen lassen. |
| `Site` | Der virtuelle Host, ohne Port. |
| `ClientIP` | Die Clientadresse oder der Hostname wie protokolliert. |
| `Method`, `URIStem`, `URIQuery` | Die Methode der Anfragezeile, ihr Pfad und ihre Abfrage (nach dem ersten `?`), mit ihrer URL-Kodierung wie protokolliert. Leer, wenn die Anfragezeile nicht aufgeteilt werden konnte. |
| `Status` | Der HTTP-Status. |
| `ServerPort` | Der Port aus dem vorangestellten `name:port`. |
| `BytesSent` | Die protokollierte Größe. Leer bei `-`. |
| `User`, `Ident` | Der Benutzer der HTTP-Authentifizierung und das Ident-Feld. |
| `UserAgent`, `Referer` | Die Header einer Combined-Zeile. |
| `HTTPVersion` | Das Protokoll, etwa `HTTP/1.1`. Leer bei einer HTTP/0.9-Anfrage. |
| `RequestLine` | Die gesamte Anfragezeile, dekodiert. |
| `LogFormat` | `common`, `combined`, `vhost_common` oder `vhost_combined`. |
| `ExtraFields` | Die Felder nach den Common- oder Combined-Feldern, dekodiert und ohne ihre Anführungszeichen. |
| `Problems` | Warum eine Zeile keine Zugriffsprotokollzeile ist oder was an einer gelesenen Zeile nicht stimmte. Nicht unterdrücken. |
| `Raw` | Die Zeile wie protokolliert. |

`WebAccessLogs-SigmaAlerts` enthält einen Datensatz je Regeltreffer: `Comp`, `Timestamp`, `TimeZoneOffset`,
`SourceFile`, `SourceLine`, `Server`, `Site`, `ClientIP`, `Method`, `URIStem`, `URIQuery` und `Status` der Anfrage,
dann `RuleTitle`, `RuleID`, `Level`, `RuleAuthor` und `RuleSource`.

JSON und JSONL behalten dieselben Felder: `SourceLine` ist eine Zahl, `ExtraFields` und `Problems` sind Listen, und
leere Werte sind `null`. In CSV wird `Problems` mit `; ` verbunden und `ExtraFields` als JSON-Liste geschrieben, da die
Felder beliebigen Text enthalten können.

## Verhalten in der Zeitleiste { #timeline-behavior }

`auto-parse` speichert die Tabellen als `NetworkActivity/WebAccessLogs-Requests.csv` und
`NetworkActivity/WebAccessLogs-SigmaAlerts.csv` (bzw. `.json`/`.jsonl`) und fügt sie der kombinierten Zeitleiste `-j`
hinzu. Seine Optionen `--sigma` und `--sigma-rules` prüfen diese Protokolle ebenso wie IIS-Protokolle.
`super-timeline` fügt jeden Sigma-Treffer zu seiner Anfragezeit hinzu, mit dem Regeltitel als Zeitstempeltyp. Ein
stark genutzter Server protokolliert Millionen Anfragen, daher werden die Anfragen selbst nur mit
`--include-web-requests` hinzugefügt, als `Apache HTTP request`, `Nginx HTTP request` oder `Tomcat HTTP request`.

## Untersuchungsstrategie { #investigation-strategy }

1. Parsen Sie mit `--sigma` und beginnen Sie bei den Alarmen: Gruppieren Sie sie nach `ClientIP` und Regel, und lesen
   Sie dann jede Anfrage dieser Adressen rund um den ersten Alarm.
2. Suchen Sie nach erfolgreichen Anfragen (`200`) an Skriptdateien in Upload-Ordnern und an unbekannte Seiten sowie nach
   einem Pfad, der immer wieder mit jeweils anderer Abfrage angefordert wird: Das sind die Anzeichen einer Webshell, die
   benutzt wird.
3. Filtern Sie nach `Problems` und nach Anfragezeilen, die kein HTTP sind: Scanner und Exploits senden oft Zeilen, die
   der Server nicht lesen konnte.
4. Vergleichen Sie die Zeiten mit der Erstellung von Dateien im Web-Stammverzeichnis (`$MFT` und USN-Journal) und mit
   Prozessen, die das Konto des Servers gestartet hat.

## Getestete Versionen { #tested-versions }

Die Tests verwenden Protokolle, die Apache httpd 2.4.71, Nginx 1.30.6 und Apache Tomcat 10.1.63 für diese Tests
geschrieben haben, in jedem Standardformat, in `vhost_common` von Apache, in `vhost_combined` von Debian und mit
zusätzlichen Feldern, außerdem das öffentliche Apache-Testprotokoll von plaso, ein öffentliches Nginx-Protokoll aus dem
DFIR Artifact Museum und synthetische Protokolle mit seltenen Varianten, beschädigten Zeilen, rotierten und
komprimierten Kopien sowie Dateien, die keine Zugriffsprotokolle sind. Ein unabhängiges Einlesen in Python und die von
plaso erwarteten Werte stimmen mit Juntei überein, und dieselben Anfragen, als IIS-W3C-Protokoll geschrieben, ergeben in
`parse-file iis --sigma` dieselben Alarme. Siehe [Parservalidierung](../resources/validation.md).

## Weitere Informationen { #further-details }

- [IIS-W3C- und HTTPERR-Protokolle](../commands/execution.md#parse-file-iis): dieselben Anfragespalten und Regeln für
  IIS
- [Gesamttimeline](../commands/super-timeline.md): die Anfragen mit `--include-web-requests` hinzufügen
- [Apache httpd: Log Files](https://httpd.apache.org/docs/2.4/logs.html) und
  [mod_log_config](https://httpd.apache.org/docs/2.4/mod/mod_log_config.html)
- [Nginx: ngx_http_log_module](https://nginx.org/en/docs/http/ngx_http_log_module.html)
- [Apache Tomcat: Access Log Valve](https://tomcat.apache.org/tomcat-10.1-doc/config/valve.html#Access_Log_Valve)
