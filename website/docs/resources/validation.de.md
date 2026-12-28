# Parservalidierung { #parser-validation }

Die von Juntei gepflegten Parser-Crates werden mit öffentlichem Beweismaterial und unabhängigen
Implementierungen getestet. Diese Vergleiche helfen, Regressionen und Interpretationsunterschiede zu erkennen; sie
machen keinen Parser unfehlbar. Bewahren Sie die Quellbeweise auf, prüfen Sie die Problem- bzw.
Schadensfelder jedes Datensatzes und validieren Sie folgenreiche Befunde mit einem anderen Artefakt oder einer anderen Implementierung.

Die folgenden Aussagen bewahren die Validierungsinformationen, die früher in der Haupt-README von Juntei
standen. Aktuelle Testdaten und Implementierungsdetails finden Sie in den verlinkten Parser-Repositorys.

## Amcache { #amcache }

Juntei verwendet [ys-amcache-parser](https://github.com/Yamato-Security/ys-amcache-parser), einen
Apache-2.0-Fork von
[amcache-forensic](https://github.com/SecurityRonin/amcache-forensic) von Security Ronin. Seine
[Ausgabedokumentation](https://github.com/Yamato-Security/ys-amcache-parser/blob/main/docs/output.md)
definiert jedes Feld zu ausführbaren Dateien, Geräten, Befunden und Zusammenfassungen.

## BITS-Jobs { #bits-jobs }

`parse-ese bits` liest `qmgr.db` mit dem ESE-Leser von
[ys-srum-parser](https://github.com/Yamato-Security/ys-srum-parser) und dekodiert die Job- und Dateidatensätze selbst;
Microsoft dokumentiert sie nicht. Da keine öffentliche Warteschlange verfügbar war, verwenden die Tests eine reale
Warteschlange von Windows 11 (Build 26300) mit 16 Jobs, die eigens dafür auf einem Laborcomputer angelegt wurden; die
Warteschlange wurde anschließend bereinigt. Für diese Jobs stimmten 568 Werte mit dem überein, was Windows direkt nach
dem Laden der kopierten Warteschlange durch BITS meldete (`Get-BitsTransfer -AllUsers` und `bitsadmin /info /verbose`):
Namen, Beschreibungen, Typen, Status, Prioritäten, Besitzer mit ihren Integritätsstufen, Benachrichtigungsbefehlszeilen
und -Flags, die drei Zeiten der Jobs, Proxys, ACL-Flags, Fehler, Wiederholungseinstellungen, Übertragungsrichtlinien,
HTTP-Methoden, Antwortdateien sowie für jede Datei URL, lokaler Pfad, Größe und übertragene Bytes. Eine unabhängige
Dekodierung in Python, die die Zeilen mit `dissect.esedb` von Fox-IT liest, ergab dieselben 58 Datensätze mit allen
2.552 Werten, per Carving gewonnene Datensätze eingeschlossen. [BitsParser](https://github.com/fireeye/BitsParser) von
Mandiant las dieselben Namen, Beschreibungen, Status, Prioritäten, Besitzer, Benachrichtigungsbefehle, Erstellungszeiten,
Pfade, URLs und Größen, soweit sein Layout reicht. Upload-Jobs und Upload-Dateien liest es nicht, ebenso wenig die Zeiten
eines Jobs mit einem Fehler, und sein `ModifiedTime` ist eine andere im Job gespeicherte Zeit, nicht die
Änderungszeit, die Windows meldet.

Eine „dirty“ Warteschlange, die mit der ESE von Windows selbst erstellt wurde (festgeschriebene Änderungen, eine
Entfernung und eine offene Transaktion), wird mit eingespieltem Protokoll so gelesen, wie `esentutl /r` von Windows sie
wiederherstellt: dieselben 15 Jobs und 18 Dateien. Eine reale „dirty“ Kopie, die nicht veröffentlicht wird, weil sich
ihr Protokoll nicht bereinigen ließ, ergab dieselben Zeilen wie ihre Wiederherstellung durch Windows.
[bits_parser](https://github.com/ANSSI-FR/bits_parser) der ANSSI liest die Warteschlangen `qmgr0.dat` und `qmgr1.dat`
von Windows Vista bis 8.1, die Juntei noch nicht liest: Es gab keine öffentlichen Beispiele davon, um einen Leser nach
demselben Maßstab zu validieren.

## Datenbank der AD CS-Zertifizierungsstelle { #ad-cs-certification-authority-database }

`parse-ese certlog` liest die Datenbank der Zertifizierungsstelle mit dem ESE-Leser von
[ys-srum-parser](https://github.com/Yamato-Security/ys-srum-parser) und dekodiert die Zertifikate mit einem eigenen
Leser für ihre DER-Kodierung. Verglichen wurde mit einer unabhängigen Auswertung: dem ESE-Leser von
`dissect.database` für die Zeilen, dem Python-Paket `cryptography` und `pyasn1` für die Zertifikate und die
Microsoft-Erweiterungen sowie den dokumentierten Regeln für die Namen, Codes und Identitätshinweise. Bei der
öffentlichen Datenbank einer Zertifizierungsstelle unter Windows Server 2019 aus den Tests von dissect.database
stimmten alle 528 Felder ihrer 11 Anforderungen überein. Eine synthetische Datenbank, die mit der ESE von Windows 11
selbst im selben Layout geschrieben wurde, blieb mit ihren Transaktionsprotokollen „dirty“: Junteis Wiedergabe im
Arbeitsspeicher ergab dieselben 16 Datensätze wie ihre mit `esentutl /r` wiederhergestellte Kopie, und alle 768
Felder stimmten mit der unabhängigen Auswertung dieser Kopie überein (dafür wurde dissect.database mit dem Decoder
von `dissect.util` um die LZ4-Komprimierung der ESE von Windows 11 erweitert). Die Seriennummern, Hashes und
Gültigkeitszeiträume, die die Zertifizierungsstelle speichert, stimmten in beiden Datenbanken mit den Zertifikaten
überein.

## CryptnetUrlCache { #cryptneturlcache }

`parse-file cryptnet-url-cache` liest die Dateien selbst und folgt dabei den Strukturen, die Microsoft in
`wincrypt.h` dokumentiert. Keine öffentliche Sammlung enthält diese Dateien, daher verwenden die Tests synthetische
Caches. Der [CryptnetURLCacheParser](https://github.com/AbdulRhmanAlfaifi/CryptnetURLCacheParser) von AbdulRhman
Alfaifi liest aus jedem Eintrag, den er lesen kann, dieselben Werte für URL, letzte Synchronisierungszeit,
Last-Modified-Zeit, Inhaltsgröße, ETag und Content-MD5. Das Layout wurde außerdem an realen, nicht öffentlichen
Caches überprüft.

## DPAPI { #dpapi }

`parse-dpapi` liest die Dateien und führt die Kryptografie selbst aus, mit den Crates von RustCrypto für die Hashes
und Chiffren und `num-bigint` für den RSA-Schritt bei Domänen-Sicherungsschlüsseln (auf das Crate `rsa` wurde wegen
seines offenen Timing-Advisorys RUSTSEC-2023-0071 verzichtet). Jedes Geheimnis wurde mit impacket 0.13.1 von Fortra
verglichen: mit dessen `dpapi`-Modul für Masterschlüssel, CREDHIST, Anmeldeinformationen, Tresore und WLAN-Schlüssel
und mit `secretsdump` für `DPAPI_SYSTEM` aus den Hives `SYSTEM` und `SECURITY`. Die Schritte der App-gebundenen
Browserschlüssel (AES-GCM und ChaCha20-Poly1305) wurden separat mit pycryptodome nachvollzogen. Für den Vergleich
wurde impacket nur ausgeführt; nichts von seinem Code ist in Juntei enthalten.

| Testdateien | Schlüsselmaterial | Verglichene Geheimnisse | Abweichend |
|---|---|---:|---:|
| Synthetische Sammlung (`synthetic/C`) | Lokales Kennwort, zwei NT-Hashes, `DPAPI_SYSTEM` aus den Hives | 29 sowie beide `DPAPI_SYSTEM`-Werte | 0 |
| Synthetische Domänenkonten (`synthetic/C/Users`) | Domänen-Sicherungsschlüssel (`.pvk`) | 3 | 0 |
| Konto unter Windows 11 26H2 nach einer Kennwortänderung (`lab/after`) | Das neue Kennwort, mit der CREDHIST-Kette | 15 | 0 |
| Dasselbe Konto vor der Änderung (`lab/before`) | Das alte Kennwort | 1 | 0 |

Die synthetischen Geheimnisse umfassen alle Geheimnisse der Sammlung außer einem WLAN-Schlüssel, der im Klartext
gespeichert ist. Darunter sind ein Masterschlüssel im Stil von Windows Vista mit HMAC-SHA-1 und 3DES, Schlüssel, die
sich nur über CREDHIST öffnen lassen, beide NT-Hash-Formen von Domänenkonten sowie die Maschinen- und
SYSTEM-Benutzerschlüssel unter dem aktuellen und dem alten `DPAPI_SYSTEM`. Auf dem Laborcomputer öffnete ein Lauf mit
dessen eigenen Hives `SYSTEM` und `SECURITY` und Maschinenschlüsseln außerdem die Anmeldeinformation einer geplanten
Aufgabe, die Windows für das Konto gespeichert hatte, einen mit dem Maschinenschlüssel geschützten WLAN-Schlüssel und
App-gebundene Browserschlüssel, deren zwei DPAPI-Schichten Windows als SYSTEM und als das Konto um eigens für den
Test erstellte Inhalte geschrieben hat (Flags 1, 2 und 3 und ein einfacher Schlüssel): impacket lieferte dieselben
24 Geheimnisse. Diese Dateien enthalten die Schlüssel des Computers und werden nicht veröffentlicht. Die Tests von
Juntei prüfen außerdem, dass ohne `--reveal` kein Geheimnis in die CSV-, JSON- oder JSONL-Ausgabe, die
Zusammenfassung, das Protokoll oder die Gesamttimeline gelangt und dass beschädigte und abgeschnittene Dateien
gemeldet werden, ohne den Lauf abzubrechen. Details und Prüfsummen stehen in `test_files/dpapi/README.md`.

## Master File Table { #master-file-table }

Das Crate mft von [ys-ntfs-parser](https://github.com/Yamato-Security/ys-ntfs-parser) ist ein gepflegter Fork des Crates
[mft](https://github.com/omerbenamram/mft) von Omer Ben-Amram. Über acht `$MFT`-Dateien hinweg – das Beispiel des
Crates, den NIST Hacking Case und sechs Dateien aus dem DFIR Artifact Museum – stimmten 1.048.733 CSV-Zeilen und -Spalten
in der Reihenfolge mit einem Referenzparser überein. Die Vergleiche umfassten die Standardausgabe, `--all-times`,
`--short-names` und `--cutoff`; die Darstellung der Zeitstempel war der beabsichtigte Unterschied.

## NTFS-Transaktionsprotokoll ($LogFile) { #ntfs-transaction-log-logfile }

Das Crate logfile von [ys-ntfs-parser](https://github.com/Yamato-Security/ys-ntfs-parser) wird auf Basis von
[Sootmark ntfslog](https://github.com/Sootmark/ntfslog) gepflegt. Seine Validierung umfasst sechs vollständige Protokolle aus dem DFIR
Artifact Museum, öffentliche Testdaten der Versionen 1.1 und 2.0, dekodierte Redo/Undo-Metadaten sowie Journal-Schreibvorgänge,
die mit unabhängig geparsten NTFS-Daten verglichen wurden. Detaillierte Angaben zur Abdeckung und bekannte Unterschiede finden Sie im
Parser-Repository.

Juntei ergänzt CLI-Tests, die auf dem öffentlichen go-ntfs-Testvolume (2.129 Datensätze) jedes CSV-Feld mit JSON und JSONL
vergleichen, separate Redo/Undo-Daten und Längen der Roh-Payloads prüfen, beschädigte Protokolle testen,
das Überschreiben von Beweisen verweigern und verhindern, dass aktuelle MFT-Pfade wiederverwendeten Datensatznummern folgen.
Regressionsfälle unterscheiden betroffene MFT-Datensätze von dem geöffneten Attribut, über das sie schreiben,
prüfen flache Metadaten von Verzeichniseinträgen/Datenattributen und verhindern die volumeübergreifende Zuordnung von MFTs.
Tests von `auto-parse` mit mehreren Volumes decken separate CSV-Dateien und eine einzelne JSONL-Datei mit Herkunftsangaben ab.

Der Befehl wurde außerdem an sechs privat gesicherten Windows-Protokollen geprüft: Alle 708.465 exportierten CSV-Datensätze
stimmten Feld für Feld mit JSONL überein, und die Exporte von `auto-parse` pro Host behielten dieselbe Anzahl an Datensätzen.
Die Quellbeweise werden nicht mit dem Repository verteilt. Diese Prüfungen bestätigen die Konsistenz der Ausgabe,
nicht, dass jede protokollierte Transaktion eine abgeschlossene Benutzeraktion darstellt.

## PowerShell-Transkripte { #powershell-transcripts }

`parse-file powershell-transcript` liest die Dateien selbst. Die Transkripte von Windows PowerShell 5.1 aus plaso, auf
Englisch und auf Deutsch, ergeben die Header-Werte, Befehle und Ausgaben, die die Tests von plaso erwarten. Transkripte,
die PowerShell 7.6.6 geschrieben hat (interaktiv mit Aufrufheadern, ein Lauf mit `-Command`, ein minimaler Header mit
einer angehängten Sitzung, eine Sitzung, deren Prozess beendet wurde, und Transkription per Richtlinie), werden Sitzung
für Sitzung gelesen.

## Unix-Shell- und REPL-Verläufe { #unix-shell-and-repl-histories }

`parse-file shell-history` liest die Dateien selbst und folgt dabei dem Code jedes Programms, das sie schreibt und
liest: bash 5.3, zsh, fish, ksh93, CPython 3.14, libedit sowie Node.js 22 und 24. Die bash-, zsh- und fish-Beispiele von
plaso ergeben die Einträge und Zeiten, die die Tests von plaso erwarten. bash, zsh, fish, ksh93, Python, libedit und
Node.js haben Verläufe für die Tests geschrieben, und jedes Programm hat seine Datei mit denselben Befehlen und Zeiten
wie Juntei zurückgelesen: `history -r` (bash, mit `HISTTIMEFORMAT`), `fc -R` (zsh), `history` (fish), `hist -l` (ksh93),
`read_history_file` (die neue REPL von Python), `read_history()` (libedit) und `setupHistory()` (Node.js 24). Ein
unabhängiges Einlesen jeder Testdatei mit Python ergibt dieselben Datensätze, in CSV wie in JSON.

## Prefetch { #prefetch }

[ys-prefetch-parser](https://github.com/Yamato-Security/ys-prefetch-parser) ist ein gepflegter Fork von
[frnsc-prefetch](https://github.com/ForensicRS/frnsc-prefetch) von ForensicRS. Seine dekodierte Ausgabe wurde
mit [libscca](https://github.com/libyal/libscca) verglichen, der unabhängigen Prefetch-Implementierung von libyal.

## Protokolle des Programmkompatibilitäts-Assistenten { #program-compatibility-assistant-logs }

`parse-file pca` liest die Dateien selbst. Bei den Windows-11-22H2-Dateien aus dem DFIRArtifactMuseum stimmen alle
231 Zeilen des [PCAParser](https://github.com/AndrewRathbun/PCAParser) von Andrew Rathbun Feld für Feld überein, und
die Testdateien von plaso ergeben die Werte, die die PCA-Parser von plaso erwarten.

## .NET-CLR-Nutzungsprotokolle { #net-clr-usage-logs }

`parse-file clr-usage-logs` liest die Protokolle selbst. Ein für den Vergleich in Python geschriebenes, unabhängiges
Einlesen, das keinen Code mit Juntei teilt (das Python-Modul `csv` für die Werte und reguläre Ausdrücke für die drei
Zeilenformate der Laufzeitumgebung), findet in jeder Spalte aller 31 Protokolle des Testsatzes denselben Wert, in der
CSV-, JSON- und JSONL-Ausgabe gleichermaßen, und meldet Probleme bei genau den Protokollen, bei denen auch Juntei
Probleme meldet. Die Protokolle sind 19, die `clr.dll` 4.8.10011.0 auf einer Labor-VM mit Windows 11 Version 26H2
(ARM64) für Testprogramme und Windows PowerShell geschrieben hat, ausgeführt als Benutzer, SYSTEM, LocalService und
NetworkService in den x64-, x86- und ARM64-Laufzeitumgebungen, sowie 12 synthetische Protokolle: leer, mit NUL
gefüllt, abgeschnitten, aufgefüllt, UTF-16 und UTF-8 mit Byte Order Mark, LF-Zeilenumbrüche, Bytes, die kein UTF-8
sind, eine Zeile mit 60.000 Zeichen, fehlerhafte Zeilen, gemischte Architekturen und der Ordner einer paketierten App.
Die VM-Läufe haben außerdem ermittelt, wann die Laufzeitumgebung ein Protokoll schreibt: nur bei normaler Beendigung,
höchstens einmal in 24 Stunden, wobei sie die Datei ersetzt, nie über 32 KiB und auf diesem Build nur, wenn
`AllowPotentiallyInsecureAutoNgenBehaviors` gesetzt ist.

## USN-Journal { #usn-journal }

Das Crate usn von [ys-ntfs-parser](https://github.com/Yamato-Security/ys-ntfs-parser) ist ein gepflegter
Fork von [Sootmark usn](https://github.com/Sootmark/usn). Bei sechs echten Journalen stimmten Junteis
zeitbezogene Pfade übergeordneter Verzeichnisse überall dort mit einem unabhängigen Parser überein, wo dieser Parser einen Pfad auflöste. Juntei
löste zudem 4.321 Datensätze auf, die beim Vergleich unaufgelöst blieben. Sein Carver erzeugte keine falschen
Datensätze, als er mit 880 MB `$MFT`-Daten getestet wurde.

## Verzeichnisindizes ($I30) { #directory-indexes-i30 }

Das Modul `i30` des Crates mft von [ys-ntfs-parser](https://github.com/Yamato-Security/ys-ntfs-parser) liest INDX-Datensätze
und deren Slack. Bei zwei `$I30`-Streams eines mit ntfs-3g erstellten Volumes (Junteis
`test_files/i30/`) und bei drei öffentlichen, von Windows geschriebenen `$I30`-Beispielen stimmten seine verwendeten Einträge und die Einträge im
Slack mit denen von [dfir_ntfs](https://github.com/msuhanov/dfir_ntfs) von Maxim Suhanov überein, mit
denselben Namen und Zeitstempeln. Wo dfir_ntfs eine Referenz auf das übergeordnete Verzeichnis jenseits von 32 Bit meldet (Bytes, die das
übergeordnete Verzeichnis überschrieben haben), lässt Juntei das übergeordnete Verzeichnis leer.

## Bootsektor ($Boot) { #boot-sector-boot }

Das Crate boot von [ys-ntfs-parser](https://github.com/Yamato-Security/ys-ntfs-parser) ist eine Eigenentwicklung von Yamato
Security. Bei den fünf öffentlichen `$Boot`-Dateien des DFIR Artifact Museum (Windows 10, 11 und
Server 2012 R2) stimmte jedes Feld mit einem Referenzparser überein. Bei mit `mkntfs` erstellten Volumes mit Sektoren von 512,
1.024 und 4.096 Byte und Clustern von 4 KiB bis 64 KiB stimmten die Größen, die Cluster von `$MFT` und `$MFTMirr`
sowie die Seriennummern mit `fsstat` aus The Sleuth Kit überein. Der Windows-11-`$Boot` des Museums
hat die Volume-Seriennummer, die die LNK-Datei desselben Hosts aufzeichnet, und die fünf Dateien haben
denselben Bootcode.

## Sicherheitsbeschreibungen ($Secure:$SDS) { #security-descriptors-securesds }

Das Crate secure von [ys-ntfs-parser](https://github.com/Yamato-Security/ys-ntfs-parser) ist eine Eigenentwicklung von Yamato
Security. Über die fünf `$SDS`-Streams des Museums hinweg (7.808 Sicherheitsbeschreibungen, 60.781 ACEs) stimmten die
Sicherheits-IDs, Hashes, Offsets, Besitzer, Gruppen, Steuerungs-Flags und ACE-Anzahlen mit einem Referenzparser
überein, und Typ, Flags, Maske, SID und Objekttypen jedes ACE stimmten mit `dissect.ntfs` überein. Jeder
aufgezeichnete Hash gehört zu seiner Sicherheitsbeschreibung, jede Spiegelkopie stimmt mit ihrem Eintrag überein, und jede Sicherheitsbeschreibung hat
SDDL, einschließlich der Bedingungen ihrer 3.384 Callback-ACEs.

## SRUM { #srum }

[ys-srum-parser](https://github.com/Yamato-Security/ys-srum-parser) basiert auf den Crates
[ese](https://github.com/Sootmark/ese) und [srum](https://github.com/Sootmark/srum) von Sootmark. Über
11 echte Datenbanken hinweg stimmte jede Spalte der 45.255 ausgegebenen Einträge mit einer unabhängigen Dekodierung
der von `dissect.esedb` bereitgestellten Werte überein.

## Benutzerzugriffsprotokollierung { #user-access-logging }

`parse-ese ual` liest UAL-Datenbanken mit demselben ESE-Leser. Über 16 echte Datenbanken hinweg (308 Zeilen, davon
145 Client-Zeilen) stimmte jeder Wert mit einer unabhängigen Dekodierung der von `dissect.esedb` bereitgestellten
Werte überein. In jeder Client-Zeile war der erste Tag mit einer Anzahl der UTC-Tag von `InsertDate`, der letzte der
UTC-Tag von `LastAccess`, und die Anzahlen ergaben zusammen `TotalAccesses`.

## Active-Directory-Konten { #active-directory-accounts }

`parse-ese ntds` liest `ntds.dit` mit demselben ESE-Leser und derselben Wiedergabe der Transaktionsprotokolle wie
`gpo-analysis`. Jede exportierte Spalte jedes Sicherheitsprinzipals (alle außer `SourceFile` und `Problems`) wurde
mit einer unabhängigen Lesart verglichen: dissect.database 1.1 von Fox-IT für die Objekte und ihre Attribute und
der ESE-Leser von dissect für die Zeilen der `link_table`, die der ESE-Leser von impacket (0.13.1) Zeile für Zeile
gleich las. Die Metadaten der Gruppenmitgliedschaften, die Replikationsmetadaten der Löschungen, die
LargeInteger-Zeitpunkte sowie die Konto- und Gruppen-Flags dekodierte das Vergleichsskript selbst, anhand der
Spezifikationen von Microsoft.

| Datenbank | Sicherheitsprinzipale | Verglichene Werte | Abweichend |
|---|---:|---:|---:|
| Domänencontroller des DFIR Artifact Museum, unverändert (`--no-log-replay`) | 97 | 4.365 | 0 |
| Derselbe, Protokolle eingespielt (dissect liest die von `ese-recover` geschriebene Kopie) | 97 | 4.365 | 0 |
| Domänencontroller des GOAD-Labors (Tests von dissect.database) | 183 | 8.235 | 0 |
| Beispieldatenbank `fve` von dissect.database | 93 | 4.185 | 0 |
| Beispieldatenbank `large` von dissect.database | 41.346 | 1.860.570 | 0 |

Die beiden ESE-Leser stimmten bei jeder Zeile der `link_table` überein (84, 137, 90 und 29.063 Zeilen). Die
GOAD-Datenbank enthält eine entfernte Gruppenmitgliedschaft: Die Metadaten ihres Werts datieren die Entfernung auf
dieselbe Sekunde wie ihr `link_deltime`. Keine der Beispieldatenbanken enthält eingeschränkte oder
ressourcenbasierte Delegierung, ein gruppenverwaltetes Dienstkonto, ein Konto mit Ablaufdatum oder eine
deaktivierte Mitgliedschaft; Unit-Tests decken diese Fälle daher mit synthetischen Werten ab. Die Tests prüfen
außerdem, dass kein Wert eines geheimen Attributs (Kennwort-Hashes, ergänzende Anmeldeinformationen, Werte von
Vertrauensstellungs- und LSA-Secrets, der PEK) in ein Ausgabeformat gelangt. Eine AD-LDS-Datenbank wird gemeldet
und nicht gelesen, und abgeschnittene und beschädigte Kopien behalten, was lesbar ist. Details und Prüfsummen
stehen in `test_files/ntds/README.md`.

## Webbrowser { #web-browsers }

[ys-browser-parser](https://github.com/Yamato-Security/ys-browser-parser) ist ein gepflegter Fork der Crates
browser, sqlite und plist von Sootmark, ausgewählt nach einem Vergleich mit einer anderen Rust-Bibliothek sowie mit
Plaso, Velociraptor (SQLiteHunter) und Hindsight anhand derselben Datenbanken. `parse-sqlite browser` wurde anhand
von 38 öffentlichen Datenbanken mit der Bibliothek `sqlite3` verglichen, die jeweils eine Kopie jeder Datenbank mit
ihrer `-wal`-Datei las: die Testdateien von Plaso (Chrome 8 bis 68, Firefox 2 bis 118), mit Chromium 150 und
Firefox 140 erstellte Profile sowie die Testdatenbanken von ys-browser-parser für den Formularverlauf. Alle 293
Besuche, 21 Downloads, 692 Cookies und 41 Formulareinträge stimmten überein. Gelöschte Einträge wurden nur dort
wiederhergestellt, wo Einträge gelöscht worden waren: die zwei Seiten und zwei Besuche, die aus dem Verlauf von
Firefox 140 gelöscht worden waren, mit ihren Zeiten, URLs und Titeln, sowie die gelöschten Formulareinträge der
Testdatenbanken.

## Windows-Zeitachse { #windows-timeline }

`parse-sqlite activities-cache` liest `ActivitiesCache.db` mit dem SQLite-Leser von
[ys-browser-parser](https://github.com/Yamato-Security/ys-browser-parser) und wendet dabei die `-wal`-Datei an.
Es wurde anhand der drei öffentlichen Datenbanken des DFIR Artifact Museum (zwei von Windows 10 und eine von
Windows 11, deren Tabellen alle in der `-wal`-Datei stehen) sowie anhand synthetischer Datenbanken verglichen:

- mit der Python-Bibliothek `sqlite3`, die eine Kopie jeder Datenbank mit ihrer `-wal`-Datei las, wobei die Felder
  separat dekodiert wurden: Alle 2.637 Werte der 84 Aktivitäten stimmten überein, ebenso alle 285 Werte der
  synthetischen Datensätze;
- mit dem eigenen SQLite- und WAL-Leser von `dissect.database`: Alle 1.255 verglichenen Werte stimmten überein;
- mit dem `windows_timeline`-Parser von Plaso: Seine 33 Ereignisse zu verwendeten Anwendungen haben dieselben
  Startzeiten, Anwendungen und Dauern, seine 44 übrigen Ereignisse dieselben Startzeiten, Anzeigenamen und
  Beschreibungen (gelesen aus Kopien ohne die Einstellungsaktivitäten, an deren Base64-Payloads die Abfrage von
  Plaso scheitert).

Außerdem wurde jeder festgeschriebene Zustand der `-wal`-Dateien der Museumsdatenbanken (57 und 146 Commits) mit
`sqlite3` gelesen: In ihnen wurde keine Aktivität gelöscht, und Juntei stellt keine wieder her. Die älteren
Zeilenversionen, die die Logs aufbewahren, sind frühere Zustände von Aktivitäten, die noch in der Tabelle stehen.
In der synthetischen Datenbank sind die gelöschte Aktivität und der hochgeladene Vorgang die beiden Zeilen, die
Juntei wiederherstellt.

## Capability Access Manager { #capability-access-manager }

`parse-sqlite capability-access` liest `CapabilityAccessManager.db` und `CapabilityConsentStorage.db` mit dem
SQLite-Leser von [ys-browser-parser](https://github.com/Yamato-Security/ys-browser-parser) und wendet dabei die
`-wal`-Dateien an. Es fand sich keine öffentliche Datenbank unter einer Lizenz, die ihre Aufnahme ins Repository
erlaubt. Die Bedeutung der Zeilen wurde daher auf einer Lab-VM mit Windows 11 (Build 26300) geprüft: PowerShell und
ein Testprogramm verwendeten den Standort, als Benutzer und als SYSTEM, während Skripte die Zeiten protokollierten.
Jede Verwendung erhielt beim Beenden eine Zeile, mit Start- und Stoppzeiten, die höchstens 0,05 Sekunden von den
protokollierten abwichen; die `FileID`-Zeichenfolgen bestehen aus `0000`, gefolgt vom SHA-1 der Programmdateien (mit
`sha1sum` geprüft); die 14 Einstellungen stimmen mit dem `Value` der `ConsentStore`-Schlüssel der Registry überein
(1 `Allow`, 2 `Deny`, 3 `Prompt`).

- Die Python-Bibliothek `sqlite3` las eine Kopie jeder Datenbank mit ihrer `-wal`-Datei, wobei Nachschlagewerte,
  Zeiten, SHA-1 und Einstellungsnamen separat dekodiert wurden: Alle 434 Werte der 44 vorhandenen Datensätze der
  Testdatenbanken stimmten überein, ebenso jeder Wert von vier Kopien der eigenen Datenbanken der VM, die während
  des Tests erstellt wurden (bis zu 89 Datensätze je Kopie).
- Jeder festgeschriebene Zustand jeder `-wal`-Datei wurde mit `sqlite3` gelesen: Die gelöschten Zeilen, die Juntei
  aus `-wal`-Frames wiederherstellt, stehen in einem früheren Zustand und nicht im letzten, und die nicht
  festgeschriebene Zeile steht in keinem.
- Der Test des `cam`-Plugins von dissect.target und seine Testdatenbank (lokal verwendet, nicht ins Repository
  aufgenommen): dieselbe Mikrofonverwendung durch Edge, dieselbe Verwendung durch den Audiorekorder und dieselbe
  Identitätszeile sowie alle 38 Werte seiner drei vorhandenen Zeilen.

## Diagnosedaten { #diagnostic-data }

`parse-sqlite event-transcript` liest `EventTranscript.db` mit demselben SQLite-Leser. Es wurde anhand der
öffentlichen Datenbank von Plaso (Windows 10, 2.526 Ereignisse), der Datenbank einer Lab-VM mit Windows 11
(22 Ereignisse, mit ihrer `-wal`-Datei) und synthetischer Datenbanken verglichen:

- mit dem Test von Plaso: 2.526 Ereignisse sowie Name, Hash, Zeit, Schlüsselwörter, protokollierende Binärdateien,
  Erzeuger, Providergruppe, Payload-Größe, iKey und Version des ersten Ereignisses;
- mit der Python-Bibliothek `sqlite3`, die eine Kopie jeder Datenbank mit ihrer `-wal`-Datei las, wobei Zeiten,
  Nachschlagewerte, Tags und Payloads separat dekodiert wurden: Alle 50.860 Werte der 2.543 vorhandenen Ereignisse
  der Testdatenbanken stimmten überein, ebenso alle 440 Werte der 22 Ereignisse der VM;
- jeder festgeschriebene Zustand der `-wal`-Datei der synthetischen Datenbank wurde mit `sqlite3` gelesen: Das
  gelöschte Ereignis, das Juntei aus einem `-wal`-Frame wiederherstellt, steht in einem früheren Zustand und nicht
  im letzten, und das nicht festgeschriebene Ereignis steht in keinem.

In der Datenbank von Plaso ist der `timestamp` jedes Ereignisses gleich dem `time` seiner Payload. Auf der Lab-VM
lagen die Ereigniszeiten 4 Tage und 10 Stunden hinter der Systemuhr, bei jedem Ereignis um denselben Betrag; der
Wert `AggregationStartTime` einer `AppInteractivitySummary`-Payload folgte der Systemuhr.

## Windows-Benachrichtigungen { #windows-notifications }

`parse-sqlite notifications` liest `wpndatabase.db` mit dem SQLite-Leser von
[ys-browser-parser](https://github.com/Yamato-Security/ys-browser-parser) und wendet dabei die `-wal`-Datei an.
Es wurde anhand der öffentlichen Windows-10-Datenbank von Plaso und anhand eigens für die Tests erstellter
Datenbanken verglichen: zwei, die nachbilden, was Windows 11 Build 26300 auf einer Labor-VM für erfundene Toasts
gespeichert hat, die aus PowerShell unter drei App-IDs ausgelöst wurden (eine mit allen Änderungen noch in der
`-wal`-Datei, eine nach dem Verdichten, nach Entfernungen und einem Checkpoint), sowie synthetische mit jedem
Benachrichtigungstyp, ungewöhnlichen Werten und beschädigten Payloads.

- Ein Python-Skript, das keinen Code mit Juntei teilt, las eine Kopie jeder Datenbank mit der Python-Bibliothek
  `sqlite3`, rechnete die Zeiten selbst um und las die Payloads mit ElementTree: Alle 1.566 Werte der 122
  vorhandenen Datensätze stimmten bis auf einen überein, eine Entität, die die Dokumenttypdeklaration einer
  synthetischen Payload definiert; ElementTree expandiert sie, Juntei behält sie so, wie sie geschrieben ist. Bei
  vier Kopien der eigenen Datenbank der Labor-VM mit echten Benachrichtigungen anderer Apps (nicht veröffentlicht)
  stimmten jeweils 263 bis 274 Datensätze und bis zu 2.724 Werte überein.
- Jeder festgeschriebene Zustand jeder `-wal`-Datei wurde mit `sqlite3` gelesen: Jede gelöschte Benachrichtigung,
  die Juntei ohne Problem wiederherstellt, ist eine Zeile eines früheren Zustands; ID, Typ, Reihenfolge, Tag,
  Eingangszeit und Payload sind dieselben (2 von 2 und 33 von 34 in den beiden Nachbildungen, 77 von 79 in einer
  Kopie von der VM). Die übrigen sind Strukturen, die zu einer Zeile passen, aber keine gültige Zeit enthalten, und
  weisen in `Problems` darauf hin.
- Die Testwerte von Plaso für seine Datenbank (der erste Handler und der erste Toast mit ihren Zeiten) stimmen
  überein.
- Auf der Labor-VM lag die Eingangszeit jedes Toasts zwischen den Zeiten, die das Skript vor und nach dem Auslösen
  protokolliert hatte, die Ablaufzeit war die vom Skript gesetzte (sonst drei Tage später), die Systemstartzeit
  stimmte mit der von WMI gemeldeten überein, und die Erstellungszeit eines Handlers stimmte mit dem ersten Toast
  der App überein.

## Internet Explorer und Edge Legacy (WebCache) { #internet-explorer-and-legacy-edge-webcache }

`parse-ese webcache` liest `WebCacheV01.dat` mit
[ys-browser-parser](https://github.com/Yamato-Security/ys-browser-parser). Es wurde anhand der zwei öffentlichen
WebCache-Datenbanken von Plaso mit dem ESE-Leser von `dissect.database` verglichen: einer von Internet Explorer 11
und einer „dirty“ Datenbank von Windows 10 mit Verlauf, Downloads und Cookies des alten Edge. Alle 4.156 Zeilen
stimmten Wert für Wert überein: 44 Container, 182 Verlaufseinträge, 6 Downloads, 170 Cookies und 3.754 weitere
Einträge. Der Vergleich dekodierte die Download-Datensätze eigenständig. Datensätze, die die Datenbanken als gelöscht
kennzeichnen, wurden bei beiden ausgelassen.

## Windows-Search-Index { #windows-search-index }

`parse-ese windows-search` liest `Windows.edb` mit dem ESE-Leser von
[ys-srum-parser](https://github.com/Yamato-Security/ys-srum-parser). Es wurde anhand von drei öffentlichen
Indizes, alle im Zustand „dirty“ belassen, mit `esedbexport` von libyal und SIDR von Stroz Friedberg verglichen:
dem Windows-7-Index von Plaso (`SystemIndex_0A`) und den Windows-10- und Windows-11-Indizes des DFIR Artifact
Museum (`SystemIndex_PropertyStore`, ESE-Formatrevisionen 110 und 200). Alle Pfade, Besitzer, Typen,
Computernamen, Größen und Zeiten stimmten überein: 6.691 Werte des Windows-11-Property-Store gegenüber
`esedbexport`, 6.332 des Windows-10-Property-Store gegenüber SIDR und die Windows-7-Zeichenfolgen in ihren drei
Kodierungen gegenüber `esedbexport`. Ein Teil des Windows-10-Index liegt nur in Blattseiten, die seine
Branch-Seiten nicht erreichen; beide Werkzeuge lesen sie, und Juntei ebenfalls. Eine Gatherer-Spalte weicht
beabsichtigt ab: ESE setzt `Priority` auf NULL, sobald ein Element gecrawlt wurde, was beide Werkzeuge aus den im
Datensatz verbliebenen Bytes ausgeben.

`parse-sqlite windows-search` liest den SQLite-Index von Windows 11 22H2 und neuer mit dem SQLite-Leser von
[ys-browser-parser](https://github.com/Yamato-Security/ys-browser-parser). Am 22H2-Paar des DFIR Artifact Museum
wurde es mit dem Python-Modul `sqlite3` verglichen, das die linguistische Sortierfolge des Gatherers registriert
braucht, um `Windows-gather.db` zu öffnen, sowie mit einer unabhängigen Dekodierung jedes Werts nach dem
Variant-Typ, den seine Metadatenzeile nennt. Alle 572 Elemente stimmten überein, mit allen 20.646
Eigenschaftswerten und den 572 Gatherer-Zeilen: 13.536 CSV-Werte und 25.954 JSON-Werte. Das Plugin `search` von
dissect.target von Fox-IT, das `Windows.db` allein liest, stimmte bei 3.736 Pfaden, Größen, Typen,
Zusammenfassungen und Zeiten überein (innerhalb der 2 Mikrosekunden, die seine Gleitkommaumrechnung verliert).
Sein eigener SQLite-Leser überspringt die 227 Werte, die in inneren B-Baum-Zellen gespeichert sind und die SQLite
und Juntei lesen. Ein synthetisches Paar, dessen neueste Zeilen nur in seinen Write-Ahead-Logs stehen, wurde so
gelesen, wie SQLite es liest, ohne eine Datei zu verändern.

## Outlook { #outlook }

`parse-file outlook` liest PST-, OST-, `.msg`- und `.oft`-Dateien mit
[ys-outlook-parser](https://github.com/Yamato-Security/ys-outlook-parser), dessen PST- und OST-Leser ein Fork von
Microsofts [outlook-pst-rs](https://github.com/microsoft/outlook-pst-rs) ist und dessen `.msg`-Leser nach den offenen
Spezifikationen von Microsoft geschrieben wurde.

- **PST und OST**: 66 öffentliche PST- und OST-Dateien (Apache Tika, artemis, die Beispiele von Aspose.Email, das
  DFIR Artifact Museum, Enron, die Beispiele von GroupDocs, java-libpst, die Testdaten von libyal, outlook-pst-rs und
  pst-extractor) wurden Eigenschaft für Eigenschaft mit libpff verglichen: jede Eigenschaft jedes Nachrichtenspeichers,
  Ordners, jeder Nachricht, jedes Empfängers und Anhangs sowie die Daten jedes Anhangs. 324.175 Werte stimmten
  überein, und keiner wich ohne Erklärung ab. Die übrigen sind das, was nur ys-outlook-parser liest (15.846 Werte von
  Nachrichten, Empfängern und Anhängen, an denen libpff scheitert, und eines Nachrichtenspeichers, den es nicht öffnen
  kann; 8.223 von versteckten Elementen), Empfängerzellen, die libpff als leer oder null ausgibt, obwohl ihre Zeilen
  sie als nicht vorhanden ausweisen (49.077), Eintrags-IDs und Typen von Ordnern, die so berechnet werden, wie MAPI
  es tut (2.004), sowie Objekte und eingebettete Nachrichten, die libpff als Rohdaten ausgibt (480). Zwei der Dateien
  kann keiner der beiden Leser überhaupt lesen.
- **`.msg` und `.oft`**: 214 öffentliche Dateien mit 2.404 Nachrichten, Empfängern und Anhängen und 41.002
  Eigenschaften wurden mit extract-msg verglichen: 110.114 Werte stimmten überein, und jede der 791 Abweichungen ist
  erklärt: 601 sind Fehler von extract-msg bei Zeiten, 35 stammen aus ANSI-Dateien, die es mit der falschen Codepage
  dekodiert, und die übrigen sind das, was es auslässt oder hinzufügt.
- **Beschädigte Eingaben**: Mehr als 260.000 mutierte `.msg`-Dateien und 160.000 mutierte PSTs sowie eigens
  präparierte Dateien wurden ohne Absturz, ohne Hängenbleiben und ohne unbegrenzten Speicherverbrauch gelesen.

## LNK-Verknüpfungen { #lnk-shortcuts }

[ys-lnk-parser](https://github.com/Yamato-Security/ys-lnk-parser) ist ein gepflegter Fork des Crates
[shell](https://github.com/Sootmark/shell) von Sootmark. Er wurde anhand von 1.118 öffentlichen
Verknüpfungen verglichen. Von den 30 mit dem Referenzparser gemeinsamen CSV-Spalten wichen 16 einzelne Werte ab:
13 Zielpfade mit beschädigten, abgeschnittenen, Platzhalter-, MTP- oder Systemsteuerungselementen; zwei
Listen zusätzlicher Datenblöcke mit unbekannten oder abgeschnittenen Blöcken; und eine MFT-Referenz, die der
Referenzparser aus anderen Bytes las. Juntei meldet beschädigte Strukturen, statt sie stillschweigend
zu normalisieren.

## Jump Lists { #jump-lists }

[ys-jump-lists-parser](https://github.com/Yamato-Security/ys-jump-lists-parser) nutzt die Arbeiten von Sootmark zu
Compound Files und Jump Lists, wobei eingebettete Links von `ys-lnk-parser` dekodiert werden. Über 77 öffentliche
Jump Lists hinweg stimmten alle 13.057 gemeinsamen Vergleichszellen – einschließlich Zeitstempeln auf 100 ns genau – mit dem
Referenzparser überein. Sechs Dateien, die die Referenz ablehnte (leere benutzerdefinierte Listen, eine fehlende Fußzeile oder eine Datei,
die keine Jump List war), wurden von Juntei entweder dekodiert oder ausdrücklich gemeldet.

## Editor-Tabs { #notepad-tabs }

`parse-file notepad-tabs` liest die Dateien selbst. Ein unabhängiger Python-Leser, der für den Vergleich anhand der
Formatbeschreibungen von ogmini und AbdulRhman Alfaifi geschrieben wurde und keinen Code mit Juntei teilt, liefert in
allen 1.449 Feldern der 63 Datensätze aus den Labor-, ogmini- und synthetischen Testdateien sowie in vier weiteren
Snapshots der Laborsitzung denselben Wert. Die einzigen Unterschiede betreffen die beschädigten synthetischen Dateien,
bei denen Juntei behält, was lesbar ist, der strengere Leser aber nicht: einen abgeschnittenen Text, den lesbaren Teil
eines abgeschnittenen Bearbeitungsblocks, die Datensätze von Zustandsdateien ohne Tab-Datei und einer abgeschnittenen
Fensterkopie sowie den Tab, den die einzige Fensterkopie mit vollständiger Tab-Liste einordnet (die ihre
CRC32-Prüfung nicht besteht). Eine Dateizeit nach dem Jahr 9999 ist in Juntei leer, und Juntei meldet ein Problem.

[notepad_parser](https://github.com/AbdulRhmanAlfaifi/notepad_parser) 0.2.0 von Alfaifi, aus dem Quellcode gebaut,
liest 125 Tab-Dateien: die Labordateien zu acht Zeitpunkten der Sitzung, die Dateien von ogmini, die synthetischen
Dateien und die eigenen Beispieldateien von notepad_parser, von denen die großen nicht in den Tests von Juntei
enthalten sind. Alle 1.541 verglichenen Werte stimmen mit denen von Juntei überein: Tab-Typ, Pfad, Größe, Dateizeit
(auf die Sekunde, wie notepad_parser sie anzeigt), SHA-256, Kodierung, Zeilenenden, der Text mit angewendeten
Bearbeitungsblöcken, die Anzahl der Blöcke und, bei Tabs ohne Zustandsdatei, Auswahl und Einstellungen.

Die Labordateien stammen vom Editor 11.2609 unter Windows 11, gesteuert per Tastatureingaben in einer VM. Die
gespeicherte Zeit jedes Datei-Tabs entspricht auf 100 Nanosekunden genau der letzten Schreibzeit der Datei, wie sie
vor dem Öffnen im Editor gesetzt war oder wie das Speichern durch den Editor sie hinterlassen hat, und der angewendete
Text jedes Tabs stimmt mit dem eingegebenen überein.

## Papierkorb { #recycle-bin }

`parse-file recycle-bin` ist Junteis eigener Parser. Bei den öffentlichen Beispieldateien von
[rifiuti2](https://github.com/abelcheung/rifiuti2) hatte jeder Datensatz, den rifiuti2 liest, dieselbe Löschzeit
(sekundengenau, wie rifiuti2 sie anzeigt), dieselbe Größe und denselben Pfad: 25 Datensätze in drei Ordnern mit
`$I`-Dateien von Windows Vista und Windows 10. Juntei liest auch, was rifiuti2 ablehnt: einen Ordner, der beide
`$I`-Versionen mischt, einen `$I`-Header ohne Pfad und abgeschnittene Datensätze, jeweils mit gemeldeter Beschädigung.
Die `$I`-Dateien der Testdaten von Plaso liefern die Zeiten, Größen und Pfade, die die Tests von Plaso erwarten.

## RDP-Bitmap-Cache { #rdp-bitmap-cache }

`parse-file rdp-cache` ist Junteis eigener Parser. Auf kofu, einem der sechs Hosts der Sammlung des CODE BLUE 2026 CTF,
ist jede der 1.911 Kacheln seiner drei `Cache????.bin`-Dateien Pixel für Pixel das Bild, das
[bmc-tools](https://github.com/ANSSI-FR/bmc-tools) erzeugt. Dasselbe gilt für die 1.980 Kacheln der öffentlichen
`Cache0000.bin` der Challenge „Phantom Connection“ von ApoorvCTF 2025, darunter 105 mit 64 × 48 Pixeln. bmc-tools liest
jede Kachel als 64 Pixel breit, sodass die schmaleren Kacheln am rechten Bildschirmrand verzerrt herauskommen; Juntei
liest jede Kachel in ihrer eigenen Breite.

Es wurde kein öffentlicher `.bmc`-Cache mit Kacheln gefunden: Die obigen Beispiele haben, wie die Caches anderer Clients
ab Windows 10, nur eine leere `bcache24.bmc`. Das Lesen von `.bmc` wurde daher mit Dateien getestet, die nach dem
Format erstellt wurden: unkomprimierte Kacheln aller vier Farbtiefen, kleine Kacheln, auf die das Ende einer früheren
Kachel folgt, beschädigte Slots und 3.000 zufällige RLE-komprimierte 16-Bit-Kacheln, die jeden Befehl (Order) von
MS-RDPBCGR 3.1.9 verwenden, wobei kein Befehl über das Ende der ersten Zeile einer Kachel hinausreicht. Juntei und
bmc-tools dekodieren alle 3.000 zu denselben Pixeln. Beginnt ein Befehl in der ersten Zeile und reicht über sie hinaus,
unterscheiden sich die beiden: Juntei folgt der Spezifikation und dem Decoder von FreeRDP, die die Regeln der ersten
Zeile für den gesamten Befehl beibehalten, während bmc-tools die Regeln mitten im Befehl wechselt.

## Miniaturansichten-Caches { #thumbnail-caches }

`parse-file thumbcache` ist Junteis eigener Parser. Eine für den Vergleich in Python geschriebene unabhängige Lesart,
die keinen Code mit Juntei teilt, findet in jedem Feld von 830 Einträgen und Indexeinträgen (18.234 Feldern) aus
Caches aller Formatversionen denselben Wert: in den Windows-10- und Windows-11-Caches des DFIR Artifact Museum, den
Testcaches von Windows Vista, 7, 8.1, 10 und 11 aus [dissect.thumbcache](https://github.com/fox-it/dissect.thumbcache),
den Windows-7-Caches der [Greendale-Specimens](https://github.com/dfirlabs/greendale-specimens) von dfirlabs, in
Caches, die Windows 11 Version 26H2 auf einer Labor-VM geschrieben hat, bevor und nachdem es Miniaturansichten von
eigens für die Tests erstellten Bildern angelegt hatte, und in synthetischen Caches von Windows Vista bis 11. Jede
Header- und Datenprüfsumme der von Windows geschriebenen Caches stimmt, und aus ihnen wurden keine Einträge gecarvt.
Die Tests von Juntei enthalten die Windows-11-Caches des Museums, die Einträge der drei Testbilder von der Labor-VM und
die synthetischen Caches, darunter beschädigte Dateien.

dissect.thumbcache, als separates Programm ausgeführt, liest dieselben 820 Einträge mit denselben Cache-IDs,
Bezeichnern, Erweiterungen und SHA-256-Werten der Bilder; Caches von Windows 8 (Formatversion 30) liest es nicht. Es
liest auch dieselben Indexeinträge, außer in Indizes von Windows 8.1, in denen es jeden Slot 4 Bytes zu spät liest:
Seine Cache-IDs enthalten dort Flag-Bytes, und keine der 51 Cache-IDs, die es aus seinem eigenen Windows-8.1-Testindex liest,
ist die ID eines Eintrags in den Caches daneben. Juntei liest die Slots ab Byte 120, wo die Anzahl der Slots und die Dateigröße
sie verorten und wo ihre Offsets auf Einträge mit denselben Cache-IDs zeigen. Von Windows 8 geschriebene Caches standen
nicht zur Verfügung; die synthetischen folgen der Beschreibung in libwtcdb.

Die Cache-IDs sind dieselben, die Windows Search speichert. Auf der Labor-VM waren die IDs, die Windows über seine API
für Miniaturansichten (`IThumbnailCache`) zurückgab, und die `System.ThumbnailCacheId` der Dateien die `CacheID`-Werte
ihrer Einträge, und 13 Elemente der `Windows.db` der VM sind mit ihren Caches verknüpft. Die Windows-11- und
Windows-10-Indizes des Museums verknüpfen 7 bzw. 8 Elemente (letzterer in seiner sauberen und in seiner „dirty“ Kopie
gleichermaßen), der Windows-7-Index von Greendale 5, wie unter
[Eine Miniaturansicht mit ihrer Datei verknüpfen](../artifacts/thumbcache.md#link-a-thumbnail-to-its-file) beschrieben.

## ShimCache { #shimcache }

[ys-shimcache-parser](https://github.com/Yamato-Security/ys-shimcache-parser) ist ein gepflegter Fork
von
[shimcache-forensic](https://github.com/SecurityRonin/shimcache-forensic) von Security Ronin, mit Unterstützung für Registry-Hives und
Transaktionsprotokolle. Bei 20 öffentlichen `SYSTEM`-Hives (24 Steuerungssätze und 7.290 Einträge) sowie 17
eigenständigen AppCompatCache-Werten stimmte jeder Eintrag in Pfad, Zeitstempel, Ausführungs-Flag, Flags und
Position mit der Ausgabe des Referenzparsers überein.

## Microsoft-Defender-Quarantäne { #microsoft-defender-quarantine }

[ys-defender-history-parser](https://github.com/Yamato-Security/ys-defender-history-parser) ist ein
gepflegter Fork des Crates
[defender](https://github.com/Sootmark/defender) von Sootmark. Ein Quarantäneordner, den die Testwerkzeuge des Parsers im Defender-Format
geschrieben haben, wird vom unabhängigen Quarantäne-Reader von
`dissect.target` übereinstimmend dekodiert.

## Microsoft-Defender-Schutzprotokolle { #microsoft-defender-protection-logs }

`parse-file defender-logs` liest die Protokolle mit `read_mplog` desselben Parsers. Bei den drei öffentlichen
Schutzprotokollen des DFIRArtifactMuseum liest der Parser jede Zeile, die
[mplog_parser](https://github.com/Intrinsec/mplog_parser) von Intrinsec liest, und dazu die Einträge, die dieser
auslässt. Die Tests von Juntei zählen die Einträge jeder Art im eigenen Text der Protokolle und prüfen, dass jeder
Wert, den der Parser liest, in einer Spalte oder in `Details` steht.

## Protokolle von Fernzugriffstools { #remote-access-tool-logs }

`parse-file remote-access` liest die Textprotokolle der Tools selbst. AnyDesk 9.8.3 unter Windows 11 und
AnyDesk 8.1.0 unter Ubuntu aus den Labordaten von DLEAPP lieferten jede Verbindungszeile, jede Übertragungszeile und jedes
Trace-Ereignis, das DLEAPP erwartet, in denselben Zeilen und mit denselben Zeiten; nur zwei Befehlszeilen weichen ab, um das
nachgestellte Leerzeichen, das Juntei entfernt. Die Verbindungslisten von TeamViewer 15.50.5 aus den Testdateien von plaso
ergaben die Werte von plaso, und sein Protokoll ergab die 1.013 Einträge von plaso; mit dem Offset seiner `Start:`-Zeilen
umgerechnet, stimmt die Sitzung im Protokoll mit Beginn und Ende der eingehenden Verbindung überein. Die Tests gleichen
außerdem die Verbindungsliste von AnyDesk für dieselben Anfragen mit seinen Traces ab. Echte Dateien von Atera oder
ScreenConnect, die veröffentlicht werden dürfen, wurden nicht gefunden: Ihre Tests verwenden Dateien, die aus den von Synacktiv,
JPCERT/CC und Trend Micro veröffentlichten Zeilen (Atera) bzw. im Einstellungsformat von .NET (ScreenConnect)
geschrieben wurden.

## Dateien geplanter Aufgaben { #scheduled-task-files }

`parse-file scheduled-tasks` liest das XML selbst und folgt dabei dem Schema der Aufgabenplanung von Microsoft. Ein
für den Vergleich geschriebenes, unabhängiges Einlesen mit ElementTree von Python findet in allen 204 Aufgabendateien
der Rechner mit Windows 10 und Windows Server 2022 aus dem DFIR Artifact Museum dieselben Werte für
Registrierungsangaben, Einstellungen, Trigger (mit dem Zeitbezug jeder Grenze), Prinzipal und Aktionen, insgesamt
5.976 Felder, und die CSV-Ausgabe enthält dieselben Werte wie die JSONL-Ausgabe. Die synthetischen Testdateien decken
jeden Trigger- und Aktionstyp, jede Einstellung, UTF-16 in beiden Bytereihenfolgen, UTF-8, Padding, unbekannte
Elemente und beschädigte Dateien ab; ElementTree lehnt die beschädigten Dateien ab, daher prüfen die Tests, was Juntei
aus ihnen behält.

`.job`-Dateien der Aufgabenplanung 1.0 werden nach Abschnitt 2.4 von
[MS-TSCH](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-tsch/96446df7-7683-40e0-a713-b01933b93b18)
von Microsoft gelesen, mit dem Parser `winjob` von plaso als zweiter Referenz. Ein für den Vergleich allein anhand der
Spezifikation geschriebenes, unabhängiges Einlesen mit dem Modul `struct` von Python liest jedes Feld des Abschnitts
fester Länge, die letzte Ausführungszeit, die Zeichenfolgen, die Benutzerdaten und reservierten Daten, jeden
Triggerwert (mit den Tagen, Wochen und Monaten jedes Triggertyps) und die Job-Signatur. Die `SCHED_*`-Namen entnimmt es
der Liste der Fehler- und Erfolgskonstanten der Aufgabenplanung von Microsoft, die dieselben 43 Namen enthält wie die
Tabelle von Juntei. In der Windows-7-Testdatei `wintask.job` von plaso und den 17 synthetischen Dateien mit
`.job`-Inhalt findet es in allen 3.181 Feldern dieselben Werte, und die CSV-Ausgabe enthält dieselben Werte wie die
JSONL-Ausgabe (792 Zellen). `wintask.job` ergibt außerdem die Werte, die die Tests von plaso erwarten: die letzte
Ausführung am 2013-08-24 12:42:00.112, einen täglichen Trigger ab 2013-07-12 15:42 ohne Enddatum, das Programm, die
Parameter und den Autor `Brian`. Die synthetischen Dateien decken die Produktversionen von Windows Vista, 7,
8, 8.1 und 10, jedes Feld und jeden Triggertyp, die Statuscodes, die Job-Signatur, unbekannte Versionen und Werte,
Offsets außerhalb der Datei, Zeichenfolgen, die länger als die Datei sind, Triggeranzahlen, die die Größe der Datei
übersteigen, 300 Trigger und abgeschnittene Dateien ab. Bei 3.000 Kopien dieser Dateien, in denen zufällige Bytes
geändert, eingefügt oder abgeschnitten wurden, stimmen beide Lesarten in allen 280.413 Feldern der 2.952 Kopien
überein, die noch eine Aufgabe enthalten, und Juntei liest jede Kopie, ohne abzubrechen. Juntei liest das Feld, das die
Spezifikation als Größe des Trigger-Arrays bezeichnet, als Anzahl der Trigger, so wie Windows es schreibt und plaso es
liest. Weitere öffentliche `.job`-Dateien unter einer kompatiblen Lizenz wurden nicht gefunden (das DFIR Artifact
Museum enthält nur Aufgaben-XML).

## Windows-Firewall-Protokolle { #windows-firewall-logs }

`parse-file firewall` liest die Protokolle selbst, anhand des `#Fields`-Headers jedes Protokolls. Ein für den
Vergleich in Python geschriebenes, unabhängiges Einlesen, das keinen Code mit Juntei teilt, findet in jedem Feld aller
530 Datensätze der 16 Testprotokolle (11.660 Felder) denselben Wert, in der CSV-, JSON- und JSONL-Ausgabe
gleichermaßen, und bei jedem Datensatz dieselbe Anzahl von Problemen. Die Protokolle sind drei, die Windows 11
Version 26H2 auf einer Labor-VM geschrieben hat (das aktuelle Protokoll mit einer `INFO-EVENTS-LOST`-Zeile und zwei
`pfirewall.log.old`-Dateien aus verschiedenen Rotationen, eine davon mit NUL-Auffüllung, alle Adressen ersetzt), das öffentliche Testprotokoll von plaso im
Layout mit 17 Feldern sowie synthetische Protokolle mit dem Layout von Windows Vista bis Windows 10, anderen
Feldreihenfolgen und Zeitformaten, wiederholten und fehlenden Headern und beschädigten Zeilen. Das Protokoll von plaso
ergibt die 15 Einträge, die die Tests von plaso erwarten, und alle zehn Werte, die sie bei einem davon prüfen: die
Zeit, beide Adressen und Ports, die Größe, die TCP-Flags sowie die Sequenz-, Bestätigungs- und Fensternummern. Die
Tests von Juntei vergleichen außerdem jeden Datensatz der Windows-11-Protokolle mit den Feldern seiner Zeile.

## Zugriffsprotokolle von Webservern { #web-server-access-logs }

`parse-file web-access-logs` liest die Protokolle selbst und folgt dabei den dokumentierten Formaten von mod_log_config
in Apache httpd, dem Log-Modul von Nginx und dem AccessLogValve von Tomcat. Die Testprotokolle sind das
Apache-Testprotokoll von plaso, ein Nginx-Protokoll aus dem DFIR Artifact Museum, Protokolle, die Apache httpd 2.4.71,
Nginx 1.30.6 und Apache Tomcat 10.1.63 für die Tests geschrieben haben (zehn Protokolle in den Formaten common und
combined, `vhost_common` von Apache, `vhost_combined` von Debian, `main` von Nginx und Formaten mit zusätzlichen
Feldern), jeweils mit denselben 29 Anfragen, darunter Angriffe und die Escape-Sequenzen, die jeder Server schreibt,
sowie synthetische Dateien mit seltenen Varianten, beschädigten Zeilen, rotierten und Gzip-Kopien und Dateien, die keine
Zugriffsprotokolle sind.

Ein für den Vergleich in Python geschriebenes, unabhängiges Einlesen gleicht jede Zeile mit regulären Ausdrücken ab,
die aus den dokumentierten Formaten gebildet sind, und dekodiert die Escape-Sequenzen nach den Regeln des jeweiligen
Servers, die seinem Quellcode entnommen sind. In den 23 Zugriffsprotokollen mit 391 Zeilen findet es dieselben 11
Zeilen, die keine Zugriffsprotokollzeilen sind, und in jeder der übrigen 380 Zeilen dieselben 18 Werte (6.840 Werte),
und die CSV-Ausgabe enthält dieselben Werte wie die JSONL-Ausgabe (9.384 Zellen). Das Apache-Testprotokoll von plaso
ergibt die 14 Einträge und die Werte, die die Tests von plaso erwarten; Juntei behält außerdem Zeile 8, die plaso mit
einer Warnung überspringt, und dekodiert das `\"`, das plaso unverändert lässt.

Für den Sigma-Scan wurden die Anfragen jeder Datei in ein IIS-W3C-Protokoll mit denselben Feldern geschrieben und mit
`parse-file iis --sigma` geprüft. Die 20 mitgelieferten Erkennungsregeln, die für beide gelten, ergaben dieselben 148
Alarme bei denselben 362 Anfragen. Bei 3.000 Kopien der Testdateien, in denen zufällige Bytes geändert, eingefügt oder
abgeschnitten wurden, las Juntei jede Datei, ohne abzubrechen.

## Aus der Registry abgeleitete Artefakte { #registry-derived-artifacts }

[ys-registry-parser](https://github.com/Yamato-Security/ys-registry-parser) wird mit
[yarp](https://github.com/msuhanov/yarp) verglichen, und zwar bei belegten Schlüsseln, Werten, dem Einspielen von Transaktionen bei „dirty“ Hives,
der Wiederherstellung freier Zellen, Zell-Slack, Daten jenseits der Hive-Bins sowie Datensätzen, die durch das Einspielen entfernt oder ersetzt wurden.
Artefaktspezifische Vergleiche umfassen:

- Dienste, Werte und Fehlerbehandlungsaktionen aus `SYSTEM`-Hives von Windows 7 und aus „dirty“ Windows-11-Hives;
- mit yarp und libfwsi dekodierte RecentDocs über neun öffentliche `NTUSER.DAT`-Hives hinweg;
- unabhängig mit yarp dekodierte geplante Aufgaben über sieben öffentliche `SOFTWARE`-Hives hinweg, die
  Windows 7–11, Server 2012 R2 und Server 2022 abdecken; sowie
- mit `dissect.target` verglichene SAM-Kontostrukturen über sieben öffentliche `SAM`-Hives hinweg.

Die vollständige Liste der Referenzwerkzeuge, Formatforschung, Spezifikationen und öffentlichen Beweisquellen finden Sie unter
[Danksagungen](../acknowledgements.md).

## WMI-Repository { #wmi-repository }

Getestet mit Daten von Windows 7, Windows 10 22H2, Windows 11 sowie Windows Server 2016 und 2019.

Bei den drei öffentlichen Windows-7-Repositorys stimmten alle 5.936 indizierten Instanzen mit der korrigierten python-cim-Referenz überein. Verglichen wurden Namespace, Klasse, 24.356 Eigenschaftswerte und beide Kopfzeiten auf die Mikrosekunde genau. Eingebettete Objekte wurden anhand ihrer Offsets verglichen.

[Mandiant FLARE, Windows 7](https://github.com/mandiant/flare-wmi/tree/b0a5a094ff9ca7d7a1c4fc711dc00c74dec4b6b1/python-cim/tests/repos/win7) · [Sootmark WMI, python-cim](https://github.com/Sootmark/wmi/tree/68c85870619a2a081d96857ab4da584858ddf360/tests/oracle)

```bash
cargo test --locked --test wmi_repository_cli
```
