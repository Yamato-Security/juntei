# Windows-Firewall-Protokolle { #windows-firewall-logs }

## Was das Protokoll aufzeichnet { #what-the-log-records }

Wenn die Protokollierung eingeschaltet ist, schreibt die Windows-Firewall ein Textprotokoll: eine Zeile für jede
Verbindung, die sie zugelassen, und jedes Paket, das sie verworfen hat. Jede Zeile nennt das Netzwerkprotokoll, die
Quell- und Zieladressen und -ports, die Richtung, die Größe des Pakets sowie TCP- oder ICMP-Details. Neuere Versionen
von Windows 11 fügen die ID des Prozesses hinzu, dem der Socket gehört. Das Protokoll ist unabhängig von den Security-
und Sysmon-Ereignisprotokollen und kann daher Netzwerkaktivität auf einem Computer zeigen, auf dem diese ausgeschaltet
waren, gelöscht oder nie gesichert wurden.

Das Protokoll beginnt mit einem Header im W3C-Stil, und die Zeile `#Fields` benennt die Felder jeder folgenden Zeile:

```text
#Version: 1.5
#Software: Microsoft Windows Firewall
#Time Format: Local
#Fields: date time action protocol src-ip dst-ip src-port dst-port size tcpflags tcpsyn tcpack tcpwin icmptype icmpcode info path pid

2026-12-26 22:59:39 ALLOW TCP 192.0.2.8 192.0.2.10 50438 5985 0 - 0 0 0 - - - RECEIVE 4
2026-12-26 22:59:47 INFO-EVENTS-LOST - - - - - - - - - - - - 495 -
```

Windows Vista bis Windows 10 schreiben dieselbe Liste ohne `pid`. Juntei liest jede Zeile anhand der `#Fields`-Zeile
darüber und liest daher beide Layouts, eine Feldliste in anderer Reihenfolge und Felder, die Windows nicht schreibt.

- **`ALLOW`**: Die Firewall hat eine Verbindung zugelassen. Windows protokolliert sie einmal, beim Aufbau der
  Verbindung, nicht jedes Paket. `SEND` ist ausgehend, `RECEIVE` eingehend.
- **`DROP`**: Die Firewall hat ein Paket verworfen, etwa einen eingehenden Verbindungsversuch, den eine Regel blockiert
  hat.
- **`INFO-EVENTS-LOST`**: Windows konnte nicht jede Zeile schreiben. `Info` gibt an, wie viele Zeilen verloren gingen.

<span class="evidence-strength">Bestmögliche Schlussfolgerung:</span> Die Firewall des Computers hat zur
protokollierten Zeit eine Verbindung zwischen diesen Adressen und Ports zugelassen oder ein Paket verworfen. Das
Protokoll sagt nicht, ob die Verbindung danach funktioniert hat, welcher Benutzer dahinterstand oder was übertragen
wurde.

## Speicherort und Sicherung { #location-and-collection }

```text
C:\Windows\System32\LogFiles\Firewall\pfirewall.log
C:\Windows\System32\LogFiles\Firewall\pfirewall.log.old
```

Die Protokollierung ist standardmäßig ausgeschaltet. Sie wird für jedes Profil (Domäne, Privat und Öffentlich)
eingestellt, getrennt für zugelassene Verbindungen und verworfene Pakete, und nur ein Profil, dessen Firewall
eingeschaltet ist, schreibt Zeilen. Ein Administrator oder eine Gruppenrichtlinie kann einen anderen Pfad und
Dateinamen festlegen, und jedes Profil kann ein eigenes Protokoll haben. Erreicht das Protokoll seine maximale Größe
(standardmäßig 4.096 KB, höchstens 32.767 KB), benennt Windows es in `pfirewall.log.old` um, ersetzt dabei die
vorherige `.old`-Datei und beginnt ein neues Protokoll. Auf einem stark ausgelasteten Computer können beide Dateien in
wenigen Stunden voll sein.

Die Einstellungen liegen im `SYSTEM`-Hive unter
`ControlSet00n\Services\SharedAccess\Parameters\FirewallPolicy\<profile>\Logging`
(`LogFilePath`, `LogFileSize`, `LogDroppedPackets` und `LogSuccessfulConnections`; die Profile sind
`DomainProfile`, `StandardProfile` für Privat und `PublicProfile`), und Gruppenrichtlinien schreiben sie unter
`SOFTWARE\Policies\Microsoft\WindowsFirewall\<profile>\Logging`. Prüfen Sie sie, um zu wissen, ob ein fehlendes
Protokoll oder fehlende zugelassene Verbindungen bedeuten, dass die Protokollierung ausgeschaltet war. Auf einem
laufenden Computer zeigt `Get-NetFirewallProfile` sie an.

Sichern Sie den Ordner `Firewall` und jedes Protokoll unter einem Pfad, den die Einstellungen nennen. Bei
Verzeichniseingabe und mit `auto-parse` werden jede `pfirewall.log` und `pfirewall.log.old` gelesen sowie jede andere
`.log`- oder `.old`-Datei, die mit dem Header der Firewall beginnt (`#Software: Microsoft Windows Firewall`), etwa
`domainfw.log` unter einem per Richtlinie festgelegten Pfad.

## Hinweise für die Analyse { #analyst-cautions }

- **Die Zeiten sind lokal.** Windows schreibt die Ortszeit des Computers ohne Offset, und der Header gibt
  `#Time Format: Local` an. `TimeZone` ist `Local`, oder `UTC`, wenn der Header das angibt, oder `Unknown`, wenn der
  Header es nicht angibt oder das Protokoll keinen Header hat. Juntei behält die Zeit so, wie sie geschrieben wurde.
  Ermitteln Sie die Zeitzone des Computers mit `parse-registry system-info` und übergeben Sie ihren Offset mit
  `--assume-offset` an `super-timeline`. Reicht das Protokoll über eine Umstellung auf oder von der Sommerzeit, ist ein
  einzelner Offset für einen Teil des Protokolls falsch.
- **Protokolliert wird nur, was konfiguriert wurde.** Ohne Protokollierung verworfener Pakete gibt es keine
  `DROP`-Zeilen und ohne Protokollierung zugelassener Verbindungen keine `ALLOW`-Zeilen. Ein Profil mit ausgeschalteter
  Firewall protokolliert nichts. In Tests unter Windows 11 hinterließen Verbindungsversuche zu einem Port, an dem kein
  Programm lauschte, überhaupt keine Zeile, während Versuche zu einem lauschenden Port, die eine Regel blockierte, als
  `DROP` protokolliert wurden. Ein Portscan kann weit weniger Zeilen hinterlassen, als er Pakete gesendet hat.
- **Eine `ALLOW`-Zeile ist keine erfolgreiche Sitzung.** Die Firewall hat den Aufbau der Verbindung zugelassen. Der
  Dienst konnte sie trotzdem ablehnen, und das Protokoll enthält weder die Dauer der Sitzung noch die gesendeten Bytes.
  `Size` ist die Größe eines verworfenen Pakets; für zugelassene Verbindungen schreibt Windows 0.
- **Die Richtung bezieht sich auf den Computer.** Bei `SEND` ist die Quelle der Computer selbst, bei `RECEIVE` das
  Ziel. Ein Computer mit mehreren Adressen kann unter jeder davon erscheinen.
- **Die Prozess-ID benennt einen Prozess, kein Programm und keinen Benutzer.** `ProcessID` gibt es nur in Protokollen
  mit dem Feld `pid`. Prozess-IDs werden wiederverwendet; gleichen Sie sie daher mit Prozesserstellungsereignissen aus
  derselben Zeit ab (Security 4688 oder Sysmon 1). Prozess-ID 4 ist der System-Prozess: Der SMB-Server des Kernels,
  HTTP.sys (das WinRM und IIS bedient) und ICMP werden mit ihr protokolliert.
- **Zeilen können außer der Reihe stehen und verloren gehen.** Windows schreibt das Protokoll in Schüben. Eine
  `INFO-EVENTS-LOST`-Zeile trägt die Zeit, zu der Windows sie geschrieben hat, und die kann später sein als die der
  folgenden Zeilen; die verlorenen Zeilen fehlen endgültig.
- **Das Protokoll kann verändert werden.** Es ist eine Textdatei: Jeder mit Administratorrechten kann die
  Protokollierung ausschalten, das Protokoll ändern oder löschen. Eine Lücke ist kein Beweis für eine Manipulation, aber
  prüfen Sie die Einstellungen sowie `$MFT` und USN-Journal auf die Dateien.

## Mit Juntei parsen { #parse-with-juntei }

```text
Usage: juntei parse-file firewall <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find Windows Firewall logs
  -f, --file <FILE>      Parse one log

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json, or jsonl
  -C, --clobber             Overwrite an existing output
```

```bash
juntei parse-file firewall -d evidence/ -o firewall.csv
juntei parse-file firewall -d evidence/ -t jsonl | jq 'select(.Action == "DROP")'
juntei parse-file firewall -f Windows/System32/LogFiles/Firewall/pfirewall.log
```

CSV ist das Standarddateiformat. Mit `-t csv`, `-t json` oder `-t jsonl` ohne `-o` werden Datensätze auf stdout
ausgegeben. Ohne beide Optionen erscheint nur eine Zusammenfassung: die Protokolle und ihre Header-Versionen, die
Datensätze nach Aktion und Richtung, die erste und letzte Zeit wie geschrieben, die Zeilen, die Windows nicht
protokollieren konnte, die Quellen verworfener Pakete und die zugelassenen eingehenden Verbindungen nach
Netzwerkprotokoll und lokalem Port. Mit `-C` überschreiben Sie eine vorhandene Ausgabe. Die Ausgabe wird niemals über
eine der Eingabedateien geschrieben, auch nicht mit `-C`.

Juntei schreibt einen Datensatz pro Zeile, Protokoll für Protokoll in Pfadreihenfolge, und liest jedes Protokoll
zeilenweise. Mit `-f` wird jeder Dateiname gelesen, sofern die Datei mit dem Header der Firewall beginnt. Ein
Protokoll, dessen Header fehlt, etwa weil der Anfang der Datei abgeschnitten wurde, wird nur unter den Namen von
Windows (`pfirewall.log` und `pfirewall.log.old`) gelesen, in der Feldreihenfolge von Windows, und `Problems` weist
darauf hin. Beschädigungen brechen den Lauf nicht ab: Eine Zeile, die abgeschnitten ist, Werte nach ihrem letzten Feld
hat, einen Wert enthält, der nicht zu seinem Feld passt, NUL-Bytes enthält oder länger als 8.192 Byte ist, behält, was
gelesen werden konnte, und `Problems` nennt, was nicht stimmte.

## Ausgabefelder { #output-fields }

| Feld | Interpretation |
|---|---|
| `Time` | `date` und `time` der Zeile wie geschrieben (`YYYY-MM-DD HH:MM:SS`) oder mit einem `Z`, wenn der Header angibt, dass das Protokoll in UTC geschrieben ist. Leer, wenn die Zeile kein gültiges Datum oder keine gültige Uhrzeit hat. |
| `TimeZone` | `Local`, `UTC` oder `Unknown`, aus der Zeile `#Time Format` des Protokolls. Siehe die Hinweise oben. |
| `Action` | `ALLOW`, `DROP` oder `INFO-EVENTS-LOST`. Jede andere Aktion bleibt wie geschrieben erhalten. |
| `Protocol` | `TCP`, `UDP`, `ICMP` (auch ICMPv6) oder eine Protokollnummer, etwa `2` für IGMP. |
| `SourceIP`, `SourcePort` | Woher die Verbindung oder das Paket kam. |
| `DestinationIP`, `DestinationPort` | Wohin sie oder es ging. |
| `Direction` | Das Feld `path`: `SEND` (ausgehend), `RECEIVE` (eingehend), `FORWARD` oder `UNKNOWN`. |
| `ProcessID` | Der Prozess, dem der Socket gehört (`pid`, nur in neueren Versionen von Windows 11). |
| `Size` | Die Größe des Pakets in Byte. 0 für zugelassene Verbindungen. |
| `TcpFlags` | Die Flags eines verworfenen TCP-Pakets: `A` (ACK), `F` (FIN), `P` (PSH), `R` (RST), `S` (SYN) und `U` (URG). |
| `TcpSyn`, `TcpAck` | Die TCP-Sequenz- und -Bestätigungsnummern. |
| `TcpWin` | Die TCP-Fenstergröße. |
| `IcmpType`, `IcmpCode` | Typ und Code eines ICMP-Pakets. |
| `Info` | Bei `INFO-EVENTS-LOST` die Anzahl der verlorenen Zeilen. |
| `Details` | Felder, die Windows nicht schreibt, und Werte nach dem letzten Feld (`Extra1`, `Extra2` usw.), als `name: value`-Paare. |
| `SourceFile` | Das Protokoll, relativ zum Eingabeverzeichnis. |
| `Line` | Die Zeilennummer im Protokoll. |
| `LinePart` | Position ab 1, wenn NUL-Bytes eine Zeile in mehrere Teile trennen. Bei einer ungeteilten Zeile bleibt das Feld leer. |
| `Problems` | Eine abgeschnittene oder beschädigte Zeile, ein Wert, der nicht zu seinem Feld passt, ein Protokoll ohne Header oder ein Header ohne Zeitformat. Nicht unterdrücken. |

Jedes `-` im Protokoll ist ein leerer Wert. JSON und JSONL behalten dieselben Felder: `Line` ist eine Zahl, `Details`
ein Objekt, `Problems` eine Liste, und leere Werte sind `null`. Das Protokoll nennt weder einen Computer noch einen
Benutzer: Der Computer ist der, auf dessen Datenträger das Protokoll lag.

## Verhalten in der Zeitleiste { #timeline-behavior }

`auto-parse` speichert die Datensätze als `NetworkActivity/FirewallLogs.csv` (bzw. `.json`/`.jsonl`) und fügt sie der
kombinierten Zeitleiste `-j` hinzu. Mit `-Z` werden UTC-Zeiten in diesem Offset angezeigt; lokale und unbekannte Zeiten
bleiben unverändert. `super-timeline` erzeugt aus der `Time` jeder Zeile ein Ereignis:
`Windows Firewall allowed outbound connection`, `Windows Firewall allowed inbound connection`,
`Windows Firewall dropped inbound packet`, `Windows Firewall dropped outbound packet` oder
`Windows Firewall could not log every event`, mit `TCP 192.0.2.8:50438 -> 192.0.2.10:5985` als Pfad (eine
IPv6-Adresse in eckigen Klammern). Eine lokale Zeit wird nur mit `--assume-offset` zu einem Ereignis.

Jede Zeile wird aufgenommen. Windows behält höchstens zwei Dateien mit je bis zu 32 MB, jede mit einigen
hunderttausend Zeilen, und blockierte Scans und unerwartete Verbindungen sind genau das, wonach Ermittler in einer
Zeitleiste suchen.

## Untersuchungsstrategie { #investigation-strategy }

1. Lesen Sie die Zusammenfassung: Die Quellen verworfener Pakete und die zugelassenen eingehenden Verbindungen nach
   lokalem Port zeigen Scans und erreichbare Dienste auf einen Blick.
2. Suchen Sie nach eingehenden Verbindungen zu Ports für den Fernzugriff (RDP 3389, SMB 445, WinRM 5985 und 5986,
   SSH 22) von unerwarteten Adressen und nach ausgehenden Verbindungen zu unbekannten Adressen, besonders von einer
   Prozess-ID, die zu einem verdächtigen Prozess passt.
3. Prüfen Sie die Protokollierungseinstellungen und die `INFO-EVENTS-LOST`-Zeilen, bevor Sie folgern, dass eine
   Verbindung nicht stattgefunden hat.
4. Rechnen Sie die Zeiten mit dem Offset des Computers um und vergleichen Sie sie dann mit Anmeldeereignissen
   (Security 4624 mit Anmeldetyp 3 oder 10), Prozesserstellungsereignissen, der Netzwerknutzung in [SRUM](srum.md) und
   den Protokollen des entfernten Computers. Wo die Überwachung von Filtering Platform Connection eingeschaltet war,
   zeichnen die Security-Ereignisse 5156 (zugelassen) und 5157 (blockiert) dieselben Entscheidungen mit dem Pfad des
   Programms auf.

## Getestete Versionen { #tested-versions }

Die Tests verwenden Protokolle, die Windows 11 Version 26H2 (Build 26300) auf einer Labor-VM geschrieben hat, mit
zugelassenem und verworfenem TCP-, UDP- und ICMP-Verkehr über IPv4 und IPv6, einer Rotation in `pfirewall.log.old`,
NUL-Auffüllung, die Windows nach dem Header geschrieben hat, und einer echten `INFO-EVENTS-LOST`-Zeile. Die Adressen
wurden durch Dokumentationsadressen ersetzt. Das öffentliche Testprotokoll von plaso und synthetische Protokolle decken
das Layout mit 17 Feldern von Windows Vista bis Windows 10 ab; synthetische Protokolle decken außerdem Protokolle unter
einem anderen Pfad, wiederholte Header, andere Feldreihenfolgen und Zeitformate, fehlende Header und beschädigte Zeilen
ab. Juntei liefert die Werte, die der Test von plaso selbst erwartet, und ein separater Python-Leser findet in jedem
Feld jeder Zeile denselben Wert. Siehe [Validierung](../resources/validation.md#windows-firewall-logs).

## Weitere Informationen { #further-details }

- [Sicherheitseinstellungen](security-settings.md): ob die Firewallprofile eingeschaltet sind
- [Systeminformationen](system-info.md): die Zeitzone des Computers, für `--assume-offset`
- [SRUM](srum.md): Netzwerknutzung nach Anwendung
- [Microsoft: Konfigurieren der Windows-Firewall-Protokollierung](https://learn.microsoft.com/en-us/windows/security/threat-protection/windows-firewall/configure-the-windows-firewall-log)
- [Microsoft: Set-NetFirewallProfile](https://learn.microsoft.com/en-us/powershell/module/netsecurity/set-netfirewallprofile)
- [Windows-Firewall-Parser von plaso](https://github.com/log2timeline/plaso/blob/main/plaso/parsers/text_plugins/winfirewall.py)
