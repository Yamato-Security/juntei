# Gruppenrichtlinien { #group-policy }

**Welche Richtlinie könnte ein Startskript auf diesem Computer verteilt haben?**

Windows kann eine Verknüpfung trotz lückenhaftem Cache behalten. Die Zuweisung eines Skripts allein belegt keine Ausführung.

## Fundorte { #sources }

Behalten Sie für die Zuordnung zu Richtlinie und Bereich die Ordnerstruktur bei. Sichern Sie auch die benachbarten Transaktionsprotokolle zur automatischen Wiederherstellung der Registrierungsdateien. Auf Domänencontrollern liegen Vorlagen auch in SYSVOL.

- `%SystemRoot%\System32\GroupPolicy` · `%SystemRoot%\System32\GroupPolicyUsers\<SID>`
- `%SystemRoot%\System32\GroupPolicy\DataStore\0\sysvol\<domain>\Policies\{GUID}`
- `%ProgramData%\Microsoft\Group Policy\History` · `%LOCALAPPDATA%\Microsoft\Group Policy\History`
- `%SystemRoot%\SYSVOL\domain\Policies\{GUID}`
- `SOFTWARE\Microsoft\Windows\CurrentVersion\Group Policy`
- `NTUSER.DAT\Software\Microsoft\Windows\CurrentVersion\Group Policy`

## Beide Quellen auswerten { #commands }

```shell
juntei parse-file group-policy -d evidence/ -o policies.csv
juntei parse-registry group-policy -d evidence/ -o policy-state.csv
juntei parse-file group-policy -f Registry.pol -t jsonl
juntei parse-registry group-policy -f SOFTWARE -t jsonl
```

[`auto-parse`](../commands/auto-parse.md) → `<host>/SystemInformation/`

- `GroupPolicy.csv` (`group-policy`) — Lokale Richtlinien, zwischengespeicherte Vorlagen, Registrierungseinstellungen, Sicherheitsvorlagen, Einstellungen und Skriptzuweisungen
- `Registry-GroupPolicy.csv` (`registry-group-policy`) — Verknüpfungen, Listen und Verlauf für Computer und Benutzer, Domänencontroller und Verarbeitungszeiten

## Ergebnisse auswerten { #interpretation }

`GPO-GUID` · `Domain` · `Host` · `Scope` · `User` · `UserSID` · `ItemUID` · `ExtensionGUID`

Gleichen Sie Richtlinien-GUID und Domäne ab und unterscheiden Sie Benutzer und Computer. Einstellungen und Erweiterungen haben eigene Kennungen. Leere Felder bedeuten fehlende Angaben in der Quelle.

### Gruppenrichtliniendateien { #files }

- `scripts.ini` · `psscripts.ini` → `Section`, `Order`, `Command`, `Parameters`. Prüfen Sie Befehl und Parameter zusammen. Die Reihenfolge bezeichnet die Skriptnummer, den Richtlinieneintrag oder die INI-Zeile. Juntei führt keine Befehle aus.
- `Registry.pol` · `GptTmpl.inf` · `Preferences\*.xml` → `Name`, `Action`, `KeyPath`, `ValueName`, `ValueType`, `ValueData`. Prüfen Sie Einstellung und Aktion. Eine Richtlinie kann Werte löschen. Beachten Sie bei der Ermittlung der Empfänger auch die Zielgruppenfilter im Originaleintrag.
- `GPT.ini` → `Version`, `UserVersion`, `MachineVersion`. Die oberen 16 Bit der Vorlagenversion zählen Benutzeränderungen, die unteren 16 Bit Computeränderungen.
- `GPO.cmt` · `comment.cmtx` → `PolicyComment` (`ValueData`, `Raw`).

### Gruppenrichtlinien in der Registrierung { #registry }

- `GPLink-List` → `PolicyLink`. `GPO-List` → `PolicyList`. `History` · `DataStore` · `Shadow` · `ExtensionState`.
- `DisplayName` · `DSPath` · `FileSysPath` · `Link` · `Enabled` · `NoOverride` · `Disabled` · `AccessDenied` · `WQLFilterPass` · `Status` · `DCName`. Eine Verknüpfung kennzeichnet einen Kandidaten. Prüfen Sie Liste, Verlauf, Deaktivierung, Zugriffsrechte und WMI-Filter getrennt. Der Domänencontroller lässt sich nur anhand eines aufgezeichneten Namens bestimmen.
- `Version` → `ContainerVersion`, `FileSystemVersion`. Die Liste in der Registrierung vergleicht Verzeichnis- und Dateisystemversion für denselben Bereich. Abweichungen sollten untersucht werden.

### [`super-timeline`](../commands/super-timeline.md) { #timeline }

`Changed` · `KeyLastWritten` · `StartTime` · `EndTime` · `RefreshDateTimeRaw`

Die Zeitleiste unterscheidet die Bearbeitung einer Einstellung in UTC, den letzten Schreibzugriff auf den Schlüssel sowie Beginn und Ende der Verarbeitung. Die Aktualisierungszeit ohne gesicherten UTC-Versatz und Skriptzuweisungen ohne Zeitangabe entfallen.

`RecordType` · `PolicySource` · `SourcePath` · `HiveType` · `TransactionLogStatus` · `LogsApplied` · `Problems` · `Raw`

Prüfen Sie Quellpfad, Protokollstatus und Lesefehler. Die Rohdaten enthalten weitere Einstellungen. Kennwortattribute im XML sind maskiert. Argumente und Registrierungswerte können weiterhin vertrauliche Daten enthalten.

```text
SystemInformation/Registry-GroupPolicy.csv
PolicyLink   Machine   11111111-2222-3333-4444-555555555555   Enabled=1

SystemInformation/GroupPolicy.csv
Script       Machine   11111111-2222-3333-4444-555555555555   Startup   example.cmd
```

Ein Registrierungseintrag ohne passende Datei kann auf eine unvollständige Sicherung oder einen erneuerten Cache zurückgehen. Prüfen Sie vor Aussagen zur Ausführung die Prozessstartereignisse auf dem Computer.

Der Parser liest UTF-8 und UTF-16, meldet Dateien über 32 MiB und lehnt XML mit DTD ab. Die Ansicht zeigt aktive Schlüssel. Gelöschte Einträge untersucht der allgemeine Registrierungsleser.

```shell
juntei parse-registry read -f SOFTWARE --recover-deleted --key-regex 'Group Policy' -o keys.csv
```

## Weitere Informationen { #further-details }

- [Microsoft Learn · Group Policy processing](https://learn.microsoft.com/en-us/windows-server/identity/ad-ds/manage/group-policy/group-policy-processing)
- [MS-GPOL · GPO list](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-gpol/78591ad0-0aac-40fe-befd-5249191f9b66) · [GPT.ini](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-gpol/59bb540a-64f4-4c52-9c55-5ca2fd2c0270)
- [MS-GPREG · Registry.pol](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-gpreg/5c092c22-bf6b-4e7f-b180-b20743d368f5) · [MS-GPSB · GptTmpl.inf](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-gpsb/fa15485d-ae9f-456e-a08f-81f2e5725a7e)
- [MS-GPSCR · Scripts](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-gpscr/ff1fd13e-1e18-4160-9b50-0263e108e5e1) · [MS-GPPREF · XML](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-gppref/55d49337-d652-4268-95b2-cfdf21e99ca4)
- [Microsoft Learn · Group Policy Preferences history](https://learn.microsoft.com/en-us/troubleshoot/windows-server/group-policy/remove-this-item-if-it-is-no-longer-applied-option)
