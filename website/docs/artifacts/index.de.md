# Artefaktleitfaden { #artifact-guide }

[**295 einzelne Artefakte in 72 Gruppen**](../overview/supported-evidence.md#individual-artifacts)

Windows bewahrt sich überschneidende Spuren im Dateisystem, in der Registry, in Kompatibilitätsdatenbanken,
im Verlauf der Benutzeroberfläche, in der Ressourcenerfassung und in Sicherheitsprodukten. Juntei parst diese Quellen,
doch die Ermittlerin oder der Ermittler muss weiterhin interpretieren, was jede Quelle bedeutet.

## Artefakt nach Fragestellung wählen { #choose-an-artifact-by-question }

| Fragestellung der Untersuchung | Hier beginnen | Untermauern mit |
|---|---|---|
| Welche Richtlinie könnte ein Startskript auf diesem Computer verteilt haben? | [Gruppenrichtlinien in der Registrierung](group-policy.md#registry) | [Gruppenrichtliniendateien](group-policy.md#files), [Prefetch](prefetch.md) |
| Welche PowerShell-Befehlszeilen wurden gespeichert? | [PowerShell-Verlauf](powershell-history.md) | PowerShell-Ereignisprotokolle, Prozesstelemetrie, Prefetch |
| Was hat eine PowerShell-Sitzung ausgeführt, und was hat sie angezeigt? | [PowerShell-Transkripte](powershell-transcripts.md) | [PowerShell-Verlauf](powershell-history.md), PowerShell-Ereignisprotokolle, Prozesstelemetrie |
| Was wurde in Git Bash, einer WSL-Distribution oder den Eingabeaufforderungen von Python und Node.js eingegeben? | [Unix-Shell- und REPL-Verlauf](shell-history.md) | [PowerShell-Verlauf](powershell-history.md), Prozesserstellungsereignisse, [Prefetch](prefetch.md), `$MFT` und USN-Journal |
| Wurde diese ausführbare Datei ausgeführt? | [Prefetch](prefetch.md) | [ShimCache](shimcache.md), [SRUM](srum.md), Ereignisprotokolle |
| Wann hat ein Benutzer ein Programm unter Windows 11 zuletzt gestartet, und ist es abgestürzt? | [Protokolle des Programmkompatibilitäts-Assistenten](pca.md) | [Amcache](amcache.md), [Prefetch](prefetch.md), [BAM](bam.md) |
| Welche .NET-Framework-Programme liefen unter welchem Konto, und welche Bibliotheken haben sie geladen? | [.NET-CLR-Nutzungsprotokolle](clr-usage-logs.md) | [Prefetch](prefetch.md), [Amcache](amcache.md), Prozesserstellungsereignisse, `$MFT` und USN-Journal |
| War diese Datei jemals vorhanden? | [Amcache](amcache.md), [$MFT](mft.md) | [USN-Journal](usn-journal.md), [$I30](i30.md), [Windows-Search-Index](windows-search.md), ShimCache |
| Welche Dateien, E-Mails und Seiten befanden sich auf diesem Computer, und was stand in einem Dokument? | [Windows-Search-Index](windows-search.md) | [$MFT](mft.md), [USN-Journal](usn-journal.md), [Outlook](outlook.md), [Webbrowser](browser.md) |
| Wie sahen die Bilder, Videos und Dokumente aus, die ein Benutzer durchsucht hat, auch nachdem sie gelöscht wurden? | [Miniaturansichten-Cache](thumbcache.md) | [Windows-Search-Index](windows-search.md), [Papierkorb](recycle-bin.md), [$MFT](mft.md), [USN-Journal](usn-journal.md) |
| Wann wurde eine Datei erstellt, umbenannt oder gelöscht? | [USN-Journal](usn-journal.md) | [$MFT](mft.md), [$I30](i30.md), Defender-Quarantäne |
| Was hat ein Benutzer in den Papierkorb verschoben, und wann? | [Papierkorb](recycle-bin.md) | [USN-Journal](usn-journal.md), [$MFT](mft.md), [LNK](lnk.md), [Jump Lists](jump-lists.md) |
| Welcher Name oder Zeitstempel existierte vor einer Metadatenänderung? | [$LogFile](logfile.md) | [$MFT](mft.md), [USN-Journal](usn-journal.md), [$I30](i30.md) |
| Wem gehört eine Datei, und wer darf sie ändern? | [$Secure:$SDS](secure-sds.md) mit [$MFT](mft.md) | [SAM](sam.md), Security-Ereignisprotokolle |
| Auf welchem Volume befand sich das Ziel einer Verknüpfung oder Prefetch-Datei? | [$Boot](boot.md) | [LNK](lnk.md), [Prefetch](prefetch.md), [USB-Geräte](usb.md) |
| Was wurde im Editor eingegeben und nie gespeichert, und welche Dateien waren darin geöffnet? | [Editor-Tabs (Notepad)](notepad-tabs.md) | [Jump Lists](jump-lists.md), [LNK](lnk.md), [RecentDocs](recentdocs.md), `$MFT` und USN-Journal |
| Was hat ein Benutzer geöffnet? | [Jump Lists](jump-lists.md), [LNK](lnk.md), [RecentDocs](recentdocs.md) | [Windows-Zeitachse](activities-cache.md), SRUM, Prefetch |
| Welche Programme und Dateien hat ein Benutzer geöffnet, und wie lange wurden die Programme verwendet? | [Windows-Zeitachse](activities-cache.md) | [Prefetch](prefetch.md), [UserAssist](userassist.md), [Jump Lists](jump-lists.md), [LNK](lnk.md) |
| Welche Programme haben Kamera, Mikrofon oder Standort verwendet, und wann? | [Capability Access Manager](capability-access.md) | [Prefetch](prefetch.md), [Amcache](amcache.md), [BAM](bam.md), Prozesserstellungsereignisse |
| Was haben die Diagnosedaten von Windows über die verwendeten Apps, Geräte und Seiten aufgezeichnet? | [Diagnosedaten](event-transcript.md) | [Webbrowser](browser.md), [Windows-Zeitachse](activities-cache.md), [SRUM](srum.md), Ereignisprotokolle |
| Hat ein Programm eine große Datenmenge übertragen? | [SRUM](srum.md) | Telemetrie von Firewall, Proxy, DNS, Paketmitschnitten oder EDR |
| Welche Websites hat ein Benutzer besucht, und was hat er heruntergeladen? | [Webbrowser](browser.md), [Internet Explorer und Edge Legacy](webcache.md) | Proxy- und DNS-Protokolle, `$MFT` und USN-Journal, Defender, SRUM |
| Welche Verbindungen hat die Firewall zugelassen oder blockiert, von welchen Adressen und zu welchen Ports? | [Windows-Firewall-Protokolle](firewall.md) | Security-Ereignisse 5156 und 5157, [SRUM](srum.md), [Netzwerke](networks.md), Proxy- und DNS-Protokolle sowie die Protokolle der entfernten Computer |
| Was haben `certutil` oder Windows über eine URL heruntergeladen, und liegt die Datei noch im Cache? | [CryptnetUrlCache](cryptnet-url-cache.md) | [Prefetch](prefetch.md), Prozesserstellungsereignisse, Proxy- und DNS-Protokolle, `$MFT` und USN-Journal |
| Was hat ein Programm mit BITS zum Download oder Upload in die Warteschlange gestellt, und was wird ausgeführt, wenn der Job endet? | [BITS-Jobs](bits.md) | Ereignisprotokoll BITS-Client, Prozesserstellungsereignisse, [Prefetch](prefetch.md), `$MFT` und USN-Journal, Proxyprotokolle |
| Mit wem hat ein Benutzer E-Mails ausgetauscht, und was war angehängt? | [Outlook](outlook.md) | Protokolle von Mailservern und Gateways, `$MFT` und USN-Journal, Defender, LNK und Jump Lists |
| Welche Apps haben Benachrichtigungen angezeigt, und was stand in den Nachrichten, Warnungen und Erinnerungen? | [Windows-Benachrichtigungen](notifications.md) | Die eigenen Daten der Apps, [SRUM](srum.md), [Outlook](outlook.md), [Webbrowser](browser.md) |
| Welche Webanfragen erreichten IIS und welche wies HTTP.sys ab? | [IIS-W3C- und HTTPERR-Protokolle](../commands/execution.md#parse-file-iis) | Webanwendungsprotokolle und Ereignisse zur Prozesserstellung |
| Welche Anfragen erreichten einen Apache-, Nginx- oder Tomcat-Server, und sah eine davon nach einem Angriff aus? | [Webzugriffsprotokolle](web-access-logs.md) | Webanwendungsprotokolle, Dateien im Web-Stammverzeichnis (`$MFT` und USN-Journal), Ereignisse zur Prozesserstellung |
| Welche Clients und Konten haben diesen Server genutzt, und an welchen Tagen? | [Benutzerzugriffsprotokollierung (UAL)](ual.md) | Security-Ereignisprotokolle, SMB- und RDP-Protokolle, Firewall-Protokolle |
| Wer hat sich mit AnyDesk, TeamViewer, Splashtop, RustDesk, Atera oder ScreenConnect verbunden, von wo aus, und was wurde übertragen oder ausgeführt? | [Protokolle von Fernzugriffstools](remote-access-logs.md) | Ereignisse zur Diensterstellung und Anmeldung, [Prefetch](prefetch.md), [Amcache](amcache.md), Firewall- und Proxyprotokolle |
| Was hat ein Benutzer auf den Computern gesehen, die er per Remotedesktop erreicht hat? | [RDP-Bitmap-Cache](rdp-cache.md) | [Fernzugriff (Benutzerseite)](remote-access.md), [Jump Lists](jump-lists.md), die Anmeldeereignisse der entfernten Computer und [UAL](ual.md) |
| Welche Domänenkonten wurden erstellt, gelöscht oder privilegierten Gruppen hinzugefügt, und welche dürfen delegieren? | [Active-Directory-Konten](ntds.md) | Security-Ereignisprotokolle der Domänencontroller (4720, 4726, 4728, 4732, 4756), [Gruppenrichtlinien in Active Directory](group-policy-ad.md) |
| Hat ein GPO Aufgaben, Skripte oder Administratoren an viele Computer verteilt, und an welche? | [Gruppenrichtlinien in Active Directory](group-policy-ad.md) | Die Gruppenrichtlinien-Ereignisprotokolle der Computer, [Aufgabenplaner-Cache](taskcache.md), [Dienste](services.md), [SAM](sam.md) |
| Wurde Persistenz eingerichtet? | [Dienste](services.md), [TaskCache](taskcache.md), [Registry](registry.md) | Ereignisprotokolle, Prefetch, `$MFT` |
| Welche geplanten Aufgaben sind registriert, was führen sie aus, unter welchem Konto und wann starten sie? Wann lief eine `.job`-Aufgabe zuletzt? | [Dateien geplanter Aufgaben](scheduled-tasks.md) | [TaskCache](taskcache.md), die Ereignisprotokolle der Aufgabenplanung und Security, [Prefetch](prefetch.md) |
| Welches Ereignis würde einen gespeicherten Befehl oder ein Skript auslösen, und was würde ausgeführt? | [WMI-Repository](wmi-repository.md) | WMI-Activity, Sysmon 19–21, Security 4688 |
| Was hat Defender erkannt, und was hat es dagegen unternommen? | [Defender-Erkennungsverlauf](defender-history.md) | [Defender-Quarantäne](defender-quarantine.md), Ereignisprotokolle |
| Welche Programme hat Defender gescannt, und welche Befehlszeilen und Dateien hat es gemeldet? | [Defender-Schutzprotokolle](defender-logs.md) | [Defender-Erkennungsverlauf](defender-history.md), [Prefetch](prefetch.md), Ereignisprotokolle |
| Was hat Defender entfernt? | [Defender-Quarantäne](defender-quarantine.md) | Ereignisprotokolle, `$MFT`, USN-Journal |
| Wurden lokale Konten hinzugefügt oder geändert? | [SAM](sam.md) | Security-Ereignisprotokolle und Transaktionsverlauf der Registry |
| Welche Anmeldeinformationen hat ein Benutzer für welche Server und Websites gespeichert, und welche WLANs kannte der Computer? | [DPAPI-Anmeldeinformationen und -Schlüssel](dpapi.md) | Anmeldeereignisse (4624 und 4648 mit expliziten Anmeldeinformationen), [Fernzugriff (Benutzerseite)](remote-access.md), [Netzwerke](networks.md), [LSA-Secrets](lsa-secrets.md) |
| Wer hat von der Zertifizierungsstelle ein Zertifikat erhalten, und für welche Identität? Kann man sich damit als jemand anderes anmelden? | [Datenbank der AD CS-Zertifizierungsstelle](certlog.md) | Security-Ereignisprotokolle der Domänencontroller (Ereignis 4768 mit Zertifikatfeldern), Überwachungsereignisse der Zertifizierungsstelle, [UAL](ual.md) |

## Warnungen vor den Feldern lesen { #read-warnings-before-fields }

Jede Artefaktseite folgt demselben Ablauf:

1. **Was es ist** und welche Fragen es beantworten kann.
2. **Wo es zu finden ist** und wie sich die Sicherung darauf auswirkt.
3. **Was es beweist – und was nicht.**
4. **Wie es** mit Juntei geparst wird.
5. **Wie jedes Ausgabefeld zu lesen ist.**
6. **Wie es** mit unabhängigen Beweisen korreliert wird.
7. **Weitere Informationen** für tiefergehende Recherche.

!!! danger "Ungewöhnliche Datensätze sind kein Beweis für Bösartigkeit"
    Juntei parst Beweise, die ein Analyst interpretieren muss. Die Prüfungen von Persistence Hunter bleiben verfügbar, aber ein konfigurierter Autostarteintrag kann auch legitimer Administration dienen. Korrelieren Sie Beobachtungen mit Kontext und unabhängigen Beweisen, bevor Sie sie als bösartig bewerten.
