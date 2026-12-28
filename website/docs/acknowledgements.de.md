# Danksagungen { #acknowledgements }

Juntei existiert, weil die DFIR- und Open-Source-Communitys Parser, Formatforschung,
Referenzausgaben, Spezifikationen und Testbeweismaterial veröffentlicht haben. Die unten aufgeführten Projekte haben die Implementierung,
die Validierung, die Benennung von Feldern oder die erwartete Analystenausgabe beeinflusst. Eine Nennung bedeutet nicht, dass ihr Code
in Juntei eingebettet ist; die jeweilige Lizenz entnehmen Sie bitte dem einzelnen Projekt.

## Von Yamato Security gepflegte Parser-Grundlagen { #parser-foundations-maintained-by-yamato-security }

| Juntei-Bereich | Gepflegter Parser | Upstream/Grundlage |
|---|---|---|
| Amcache | [ys-amcache-parser](https://github.com/Yamato-Security/ys-amcache-parser) | [Security Ronin amcache-forensic](https://github.com/SecurityRonin/amcache-forensic) |
| `$MFT` | [ys-ntfs-parser](https://github.com/Yamato-Security/ys-ntfs-parser) (Crate `mft`) | [Omer Ben-Amram mft](https://github.com/omerbenamram/mft) |
| Prefetch | [ys-prefetch-parser](https://github.com/Yamato-Security/ys-prefetch-parser) | [ForensicRS frnsc-prefetch](https://github.com/ForensicRS/frnsc-prefetch) |
| USN-Journal | [ys-ntfs-parser](https://github.com/Yamato-Security/ys-ntfs-parser) (Crate `usn`) | [Sootmark usn](https://github.com/Sootmark/usn) |
| NTFS `$LogFile` | [ys-ntfs-parser](https://github.com/Yamato-Security/ys-ntfs-parser) (Crate `logfile`) | [Sootmark ntfslog](https://github.com/Sootmark/ntfslog) |
| Verzeichnisindizes (`$I30`) | [ys-ntfs-parser](https://github.com/Yamato-Security/ys-ntfs-parser) (Crate `mft`, Modul `i30`) | Unten genannte Forschung zu Index-Slack |
| NTFS `$Boot`, `$Secure:$SDS` | [ys-ntfs-parser](https://github.com/Yamato-Security/ys-ntfs-parser) (Crates `boot` und `secure`) | Microsofts MS-DTYP und die unten genannte NTFS-Forschung |
| SRUM, UAL / ESE | [ys-srum-parser](https://github.com/Yamato-Security/ys-srum-parser) | [Sootmark srum](https://github.com/Sootmark/srum) und [ese](https://github.com/Sootmark/ese) |
| Webbrowser / SQLite | [ys-browser-parser](https://github.com/Yamato-Security/ys-browser-parser) | [Sootmark browser](https://github.com/Sootmark/browser), [sqlite](https://github.com/Sootmark/sqlite) und [plist](https://github.com/Sootmark/plist) |
| LNK | [ys-lnk-parser](https://github.com/Yamato-Security/ys-lnk-parser) | [Sootmark shell](https://github.com/Sootmark/shell) |
| Jump Lists | [ys-jump-lists-parser](https://github.com/Yamato-Security/ys-jump-lists-parser) | Arbeiten von Sootmark shell zu Compound Files und Jump Lists |
| ShimCache | [ys-shimcache-parser](https://github.com/Yamato-Security/ys-shimcache-parser) | [Security Ronin shimcache-forensic](https://github.com/SecurityRonin/shimcache-forensic) |
| Defender | [ys-defender-history-parser](https://github.com/Yamato-Security/ys-defender-history-parser) | [Sootmark defender](https://github.com/Sootmark/defender) |
| Outlook | [ys-outlook-parser](https://github.com/Yamato-Security/ys-outlook-parser) | [Microsoft outlook-pst-rs](https://github.com/microsoft/outlook-pst-rs) |
| VHDX-Disk-Images (`mount`, `auto-parse --vhdx`) | [ys-vhdx-parser](https://github.com/Yamato-Security/ys-vhdx-parser) (Security Ronin `vhdx-core`) und [ntfs-core](https://github.com/SecurityRonin/ntfs-forensic), bereitgestellt mit [fuser](https://github.com/cberner/fuser) | Microsofts MS-VHDX |
| E01 / Ex01 (`mount`, `auto-parse --e01`) | [ys-e01-parser](https://github.com/Yamato-Security/ys-e01-parser) | [ewf-image](https://github.com/ebrig/ewf-image) (Apache-2.0); [libewf](https://github.com/libyal/libewf) (EWF1/EWF2) |
| Registry | [ys-registry-parser](https://github.com/Yamato-Security/ys-registry-parser) | Unten genannte Forschung zum Registry-Format und zur Wiederherstellung |

## Referenzwerkzeuge und unabhängige Validierung { #reference-tools-and-independent-validation }

- [WMI-Repository](artifacts/wmi-repository.md) — Die Formatbeschreibungen und unabhängigen Referenzergebnisse dienten zur Entwicklung und Prüfung des Offline-Dekoders. [Joachim Metz, dtformats](https://github.com/libyal/dtformats/blob/main/documentation/WMI%20repository%20file%20format.asciidoc) · [Mandiant FLARE, python-cim](https://github.com/mandiant/flare-wmi/tree/master/python-cim) · [Sootmark WMI](https://github.com/Sootmark/wmi/tree/68c85870619a2a081d96857ab4da584858ddf360/tests/oracle)
- [**PyrsistenceSniper**](https://github.com/hexastrike/PyrsistenceSniper) von Hexastrike
  lieferte den Katalog der Persistenzprüfungen, die Standard-Allowlist, den LOLBAS-Snapshot und das Referenzverhalten
  für den nativen Rust-Befehl `persistence-hunter`. Seine MIT-Lizenz und sein Copyright-Vermerk
  sind in `THIRD_PARTY_NOTICES/PyrsistenceSniper-LICENSE.txt` erhalten. Das ursprüngliche
  [PersistenceSniper](https://github.com/last-byte/PersistenceSniper) inspirierte das Python-Projekt;
  die vollständige Herkunft finden Sie in den [Danksagungen zur Persistenz](persistence-hunter/acknowledgements.md).

- [**Boreal**](https://github.com/vthib/boreal) von Vincent Thiberville ist die YARA-kompatible Rust-Engine, die in den Befehl `yara-scan` einkompiliert ist (MIT oder Apache-2.0; der Hinweis steht in `THIRD_PARTY_NOTICES/crates.txt`).
- [**YARA Forge**](https://github.com/YARAHQ/yara-forge), von Florian Roth unter YARAHQ gepflegt, kuratiert die Regelpakete Core, Extended und Full, die `yara-scan` auf Anforderung herunterlädt. Die Regeln bleiben das Werk ihrer jeweiligen Autoren unter deren eigenen Lizenzen; Juntei speichert die heruntergeladene Quelle bei jedem Ergebnissatz.
- [**Sigma**](https://github.com/SigmaHQ/sigma), von Florian Roth und Thomas Patzke entwickelt und von der SigmaHQ-Community gepflegt, ist das Regelformat von `parse-file iis --sigma` und `auto-parse --sigma`. Die mitgelieferten [IIS-Regeln](https://github.com/Yamato-Security/iis-sigma-rules), die Juntei mit Kumade teilt, enthalten SigmaHQ-Webserver-Regeln sowie angepasste Arbeiten von BLuef0x27, OffSeq, Lars Ostmann und Axon Consulting Services. Die [Quellen der IIS-Regeln](https://github.com/Yamato-Security/juntei/blob/main/THIRD_PARTY_NOTICES/iis/README.md) nennen jede einzelne. Ausgewertet werden sie, einschließlich Korrelationsregeln, von Yamato Securitys [Fork](https://github.com/Yamato-Security/sigma-rust) von Johannes Pohls [**sigma-rust**](https://github.com/jopohl/sigma-rust).
- Omer Ben-Amrams [**evtx**](https://github.com/omerbenamram/evtx) liest die Ereignisprotokolle, aus denen die Änderungszeiten von `persistence-hunter` stammen, sowie die Datensätze in den Chunks, die `carve-evtx` wiederherstellt.

- Maxim Suhanovs **regf-Spezifikation** und **yarp** prägten die Registry-Strukturen, das Wiedereinspielen von Transaktionsprotokollen
  und die Wiederherstellung gelöschter Datensätze; sein **dfir_ntfs** war die Referenz für INDX-Datensätze und
  das Carving aus Index-Slack.
- Harel Segevs **INDXRipper** ist eine weitere Referenz für das Carving von Dateinamen aus Index-Slack.
- **dfir_ntfs**, Joakim Schichts **LogFileParser** und Stroz Friedbergs **ntfs-linker** prägten die
  Validierung und Interpretation von `$LogFile`; Velocidex' **go-ntfs** lieferte öffentliches NTFS-Testbeweismaterial.
- Die Projekte von Joachim Metz / libyal – **libregf**, **libfsntfs**, **libscca**, **libfwsi**, **libesedb** und
  **libpff** – bieten detaillierte Formatforschung und unabhängige Parsing-Referenzen.
- Fox-ITs **dissect.esedb**, **dissect.ntfs** und **dissect.target** lieferten unabhängige Interpretationen von SRUM, UAL,
  `$Secure:$SDS`, SAM und Defender, die während der Validierung verwendet wurden.
- **SIDR** von Stroz Friedberg und `esedbexport` von libyal waren die unabhängigen Lesarten des
  Windows-Search-Index, zusammen mit den **esedb-kb**-Notizen von libyal zu seinen Tabellen und dem von Microsoft
  veröffentlichten Quellcode der **Extensible Storage Engine** für das Datensatzformat. Das Python-Modul
  **sqlite3** und das Plugin `search` von Fox-ITs **dissect.target** waren die unabhängigen Lesarten seiner
  SQLite-Form.
- `fsstat` aus **The Sleuth Kit** war die Referenz für NTFS-Bootsektoren von Volumes, die mit
  `mkntfs` erstellt wurden.
- Einige Werkzeuge von Eric Zimmerman haben Feldnamen und Erwartungen von Untersuchenden etabliert, die für Vergleiche herangezogen wurden.
- **regipy**, **python-registry**, **Notatin** und **artemis** lieferten Registry-Implementierungen,
  Tests oder Beispielinterpretationen.
- **LnkParse3**, AbdulRhmanAlfaifis **lnk_parser** und **jumplist_parser** sowie JLECmd lieferten
  unabhängiges LNK-/Jump-List-Verhalten und öffentliche Testfälle.
- Security Ronins **prefetch-forensic** und das Projekt **forensicnomicon** prägten Junteis
  besonders aussagekräftige Beobachtungen zu Prefetch/Amcache/ShimCache.
- **defender-dump** und dissect.target bieten separate Implementierungen zum Verständnis der Strukturen der Defender-Quarantäne
  und eines sicheren Extraktionsverhaltens.
- **wddh-parser** von Orange Cyberdefense hat das Format des Defender-Erkennungsverlaufs aufgeschlüsselt, und seine
  Beispieldateien enthalten die Werte, die WMI für sie gemeldet hat. Der Parser `windefender_history` von Plaso und das Artefakt
  `Windows.Applications.DefenderHistory` von Velociraptor dienten als unabhängige Referenzen.
- **mplog_parser** von Intrinsec war die Referenz für die Schutzprotokolle von Defender, zusammen mit den
  Beschreibungen ihrer Einträge von **CrowdStrike** und **artefacts.help**; das DFIR Artifact Museum lieferte
  öffentliche Protokolle.
- **Plaso**, **Chainsaw** und **Velociraptor** lieferten Parservergleiche, Testbeweismaterial oder
  sammlungsorientiertes Referenzverhalten für mehrere Artefakte.
- **Hindsight** von Obsidian Forensics und die **SQLiteHunter**-Definitionen von Velocidex dienten als Referenz
  für Browserverlauf, Downloads, Cookies und Formularverlauf.
- Der `windows_timeline`-Parser von **Plaso**, die **SQLiteHunter**-Definition von Velocidex für ActivitiesCache
  und das activitiescache-Plugin von **dissect.target** dienten als Referenzen für die Datenbank der
  Windows-Zeitachse, mit Plaso und dissect.database als unabhängigen Lesarten; das DFIR Artifact Museum stellte
  seine öffentlichen Testdatenbanken bereit.
- Das `cam`-Plugin von **dissect.target** und seine Testdatenbank dienten als Referenzen für die Datenbanken des
  Capability Access Managers.
- Der EventTranscript-Parser von **Plaso** und seine Testdatenbank dienten als Referenzen für die Diagnosedaten
  (`EventTranscript.db`); die Testdatenbank von Plaso ist in den Tests von Juntei enthalten.
- Der `windows_push_notification`-Parser von **Plaso** und die Definition des Benachrichtigungsdienstes in
  **SQLiteHunter** von Velocidex dienten zusammen mit Zane Gittins' Artefakt
  `Windows.Forensics.NotificationsDatabase` für **Velociraptor** als Referenzen für die Benachrichtigungsdatenbank
  von Windows, ergänzt um Microsofts Dokumentation der Toast-, Kachel- und Badge-Schemas; die Testdatenbank von
  Plaso ist in den Tests von Juntei enthalten.
- **dissect.database** von Fox-IT war die unabhängige Lesart der Active-Directory-Konten in `ntds.dit`, mit dem
  ESE-Leser von **impacket** (Fortra) als zweiter Lesart der `link_table`. Die Tests von dissect.database lieferten
  die Datenbanken des Domänencontrollers aus dem GOAD-Labor und von AD LDS.
- **impacket** von Fortra (sein `dpapi`-Modul und `secretsdump`) war die unabhängige Lesart der DPAPI-Masterschlüssel,
  von CREDHIST, Anmeldeinformationen, Tresoren, WLAN-Schlüsseln und `DPAPI_SYSTEM`; für die Formate diente die
  Dokumentation von Microsoft zu DPAPI und zu den Strukturen der Anmeldeinformationsverwaltung. Die veröffentlichte
  Forschung zur App-gebundenen Verschlüsselung von Chromium war die Referenz für deren Schlüssel-Flags.
- Das `certlog`-Werkzeug aus **dissect.database** von Fox-IT und die öffentliche Zertifizierungsstellendatenbank von
  William Billaud in den Tests des Projekts, Microsofts
  [MS-CSRA](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-csra/) sowie die Leser der
  Zertifizierungsstellendatenbank von **Velociraptor** und **artemis** dienten als Referenzen für die Datenbanken von
  AD CS-Zertifizierungsstellen; dissect.database mit dem Python-Paket **cryptography** war die unabhängige Lesart.
  Die Forschung *Certified Pre-Owned* von SpecterOps beschrieb den Missbrauch von Zertifikatvorlagen, nach dem die
  Identitätshinweise suchen.
- Die Forschung von **bohops** zur Manipulation von .NET-CLR-Nutzungsprotokollen diente als Referenz dafür, wann die
  Laufzeitumgebung Nutzungsprotokolle schreibt, und für die Einstellung `NGenAssemblyUsageLog`.
- Der **CryptnetURLCacheParser** von AbdulRhman Alfaifi und die Microsoft-Dokumentation der URL-Cache-Strukturen in
  `wincrypt.h` dienten als Referenzen für CryptnetUrlCache.
- Der Fachbeitrag von Andrew Rathbun auf AboutDFIR und sein **PCAParser**, die Forschung von **Sygnia** und die
  PCA-Parser von **Plaso** dienten als Referenzen für die Protokolle des Programmkompatibilitäts-Assistenten; das DFIR
  Artifact Museum stellte öffentliche Dateien bereit.
- Der PowerShell-Transkript-Parser von **Plaso** und seine englischen und deutschen Testtranskripte dienten als
  Referenzen für PowerShell-Transkripte, ergänzt durch den Quellcode von PowerShell, der sie schreibt.
- Die bash-, zsh- und fish-Verlaufsparser von **Plaso** und ihre Testdateien dienten als Referenzen für Shell-Verläufe,
  ergänzt durch den Quellcode von bash, zsh, fish, ksh93, CPython, libedit und Node.js, die sie schreiben und lesen.
- Der Windows-Firewall-Parser von **Plaso** und sein Testprotokoll dienten als Referenzen für die Protokolle der
  Windows-Firewall, ergänzt durch die Dokumentation von Microsoft zu den Feldern des Protokolls; das Testprotokoll von
  Plaso ist in den Tests von Juntei enthalten.
- Die **Notepad-State-Library** (MIT) und die Blogbeiträge von ogmini dienten als Referenz für die Tab- und
  Fensterdateien des Editors von Windows 11, ergänzt durch den Artikel *Exploring Windows Artifacts: Notepad Files*
  von AbdulRhman Alfaifi, seinen **notepad_parser** (MIT oder Apache-2.0) und das Artefakt
  `Windows.Forensics.NotepadParser` von **Velociraptor**. Öffentliche Testdateien der Notepad-State-Library und von
  notepad_parser sind in den Tests von Juntei enthalten, und notepad_parser diente als unabhängige Lesart.
- Das Schema der Aufgabenplanung von Microsoft diente als Referenz für die Dateien geplanter Aufgaben; das DFIR Artifact
  Museum stellte öffentliche Aufgabendateien von Windows 10 und Windows Server 2022 bereit. Das .JOB-Dateiformat aus
  [MS-TSCH](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-tsch/96446df7-7683-40e0-a713-b01933b93b18)
  von Microsoft diente als Referenz für die `.job`-Dateien der Aufgabenplanung 1.0, mit dem Parser `winjob` von
  **Plaso** als zweiter Referenz; die Testdatei `wintask.job` von Plaso ist in den Tests von Juntei enthalten.
- Die Dokumentation und der Quellcode von **Apache httpd**, **Nginx** und **Apache Tomcat** dienten als Referenz für
  die Zugriffsprotokolle von Webservern, mit dem Parser für Apache-Zugriffsprotokolle von **Plaso** als unabhängiger
  Lesart; die Testdatei `apache_access.log` von Plaso und ein Nginx-Protokoll aus dem DFIR Artifact Museum sind in den
  Tests von Juntei enthalten.
- **rifiuti2** von Abel Cheung diente als Referenz für die `$I`-Dateien des Papierkorbs, ergänzt durch die
  **dtformats**-Dokumentation von libyal zu diesem Format.
- **DLEAPP** von Alexis Brignoni lieferte AnyDesk-Laborprotokolle mit den erwarteten Ergebnissen sowie gemessene
  Kodierungen und Uhren. Die TeamViewer-Parser und Testdateien von **Plaso**, der Artikel *Legitimate RATs* von
  Synacktiv mit den Auszügen seiner Laborprotokolle im DFIR Artifact Museum und die Fernzugriffs-Plugins von
  **dissect.target** von Fox-IT dienten als Referenzen für die Protokolle von AnyDesk, TeamViewer, Splashtop und
  RustDesk. Die auf der JSAC 2023 vorgestellte Analyse von JPCERT/CC und Trend Micro zu legitimen Tools, die bei
  Ransomware-Angriffen missbraucht werden, zeigte das Befehlsprotokoll von Atera auf einem japanischen Computer.
- **BitsParser** von Mandiant (Apache-2.0) und **bits_parser** der ANSSI (MIT) dienten als Referenzen für die Job- und
  Dateidatensätze von BITS-Warteschlangen. BitsParser war außerdem eine unabhängige Lesart von `qmgr.db`, und
  **dissect.esedb** von Fox-IT las die Zeilen für eine zweite, eigens für den Vergleich geschriebene Dekodierung.
- **bmc-tools** der ANSSI und ihr CERT-FR-Bulletin zum Format, **RdpCacheStitcher** des BSI, das RDPCache-Artefakt
  von **Velociraptor** und das RDP-Cache-Plugin von **dissect.target** dienten als Referenzen für RDP-Bitmap-Caches,
  ergänzt durch den persistenten Bitmap-Cache und den Interleaved-RLE-Decoder von **FreeRDP**.
- Die **libwtcdb**-Dokumentation von Joachim Metz zum Format des Miniaturansichten-Caches des Windows-Explorers,
  **Thumbcache Viewer** von Eric Kutcher und **dissect.thumbcache** von Fox-IT dienten als Referenzen für
  Miniaturansichten-Caches; dissect.thumbcache war außerdem eine unabhängige Lesart. Die Forschung von Yogesh Khatri,
  veröffentlicht in seinem ThumbCache-Artefakt für **Velociraptor**, beschrieb die Bezeichner von Dateien außerhalb der
  eigenen Datenträger des Computers. Das DFIR Artifact Museum stellte öffentliche Caches von Windows 10 und 11 bereit,
  die Greendale-Specimens von dfirlabs stellten Caches von Windows 7 mit dem zugehörigen Windows-Search-Index
  bereit.

## Spezifikationen und Forschung { #specifications-and-research }

Wir danken Microsoft für die Veröffentlichung der Open Specifications zu Shell Links, Compound Binary Files,
NTFS-/SAM-Protokollen, Registry-, Dienst- und Aufgabenstrukturen, dem Remote Desktop Protocol sowie der API-Dokumentation. Ebenso danken wir den
Autorinnen und Autoren der forensischen Forschung zu AppCompatCache, Amcache, SRUM, Prefetch, Registry und NTFS, die
diese Artefakte für Praktiker verständlich gemacht hat.

Die Gruppenrichtlinienanalyse folgt den Microsoft-Spezifikationen
[MS-ADTS](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-adts/),
[MS-DRSR](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-drsr/),
[MS-GPOL](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-gpol/),
[MS-GPPREF](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-gppref/) und
[MS-GPREG](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-gpreg/).

## Testbeweismaterial { #test-evidence }

Öffentliches Beweismaterial aus Andrew Rathbuns
[DFIR Artifact Museum](https://github.com/AndrewRathbun/DFIRArtifactMuseum), NIST CFReDS, Plaso,
rifiuti2, Regipy, Artemis, wddh-parser von Orange Cyberdefense, Testrepositorys von Parsern und weiteren ordnungsgemäß lizenzierten Sammlungen ermöglicht Regressionstests
mit echten Windows-Daten. Juntei hält Hinweise zu Urheberschaft und Lizenz neben den enthaltenen
Testdateien vor. Die Datenbank des Domänencontrollers stammt aus James Smiths
[The Case of the Stolen Szechuan Sauce](https://dfirmadness.com/the-stolen-szechuan-sauce/), den das
DFIR Artifact Museum mit seiner Genehmigung weiterverbreitet.

## Mitwirkende { #contributors }

Wir danken allen, die an Juntei und den Parsern von Yamato Security mitgewirkt, Reviews durchgeführt oder Issues gemeldet haben, sowie allen
Benutzerinnen und Benutzern, die Grenzfälle beigesteuert haben. Die aktuellen Mitwirkenden listet GitHub auf der
[Seite der Juntei-Mitwirkenden](https://github.com/Yamato-Security/juntei/graphs/contributors) auf.

## Lizenz { #license }

Juntei wird unter der
[Reciprocal Public License 1.5](https://github.com/Yamato-Security/juntei/blob/main/LICENSE)
(RPL-1.5) veröffentlicht; das Copyright liegt bei Shirofune Security Co., Ltd. Der Quellcode wurde vor Version 1.0.0 unter der
AGPLv3 veröffentlicht. Die Lizenzen der Crates sowie des sonstigen Drittanbietercodes und der Drittanbieterdaten, mit denen es
erstellt wird, finden Sie in
[`THIRD_PARTY_NOTICES`](https://github.com/Yamato-Security/juntei/tree/main/THIRD_PARTY_NOTICES).
