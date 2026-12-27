# Active-Directory-Konten { #active-directory-accounts }

## Was die Datenbank aufzeichnet { #what-the-database-records }

Ein Domänencontroller speichert seine Kopie von Active Directory in `ntds.dit`, einer ESE-Datenbank. Jedes
Objekt der Domäne ist eine Zeile ihrer `datatable`: Benutzer, Computer, Gruppen, verwaltete Dienstkonten,
Vertrauensstellungskonten und fremde Sicherheitsprinzipale (Foreign Security Principals), die für Konten anderer
Domänen und für bekannte Identitäten stehen. Ein globaler Katalog enthält außerdem eine schreibgeschützte
Teilkopie der übrigen Domänen der Gesamtstruktur. Gruppenmitgliedschaften sind Zeilen der `link_table`, eine pro
Wert des `member`-Attributs jeder Gruppe.

`parse-ese ntds` listet jeden Sicherheitsprinzipal der Datenbank auf, auch die gelöschten, mit:

- seiner Identität: Kontoname, UPN, SID, RID, Distinguished Name und Objekt-GUID
- seinem Kontozustand: die `userAccountControl`-Flags mit Namen, `adminCount`, primäre Gruppe, Bereich und
  Typ der Gruppe, SPNs und Delegierung
- seiner Beschreibung, seinem Hostnamen und seinem Betriebssystem
- seinen Zeitpunkten: Erstellung, Änderung, Kennwortänderung, beide Arten der letzten Anmeldung, letztes
  falsches Kennwort, Ablauf und Löschung
- seinen direkten Gruppenmitgliedschaften mit Name und SID, jeweils mit dem Zeitpunkt der Aufnahme, sowie den
  inzwischen entfernten Mitgliedschaften mit dem Zeitpunkt der Entfernung

Damit lassen sich Fragen beantworten wie: Welche Konten wurden rund um ein Eindringen erstellt oder gelöscht?
Welche Konten dürfen delegieren, und welche sind durch `adminCount` als geschützt markiert? Welche Konten haben
sich wann an diesem Domänencontroller angemeldet? Wer wurde wann einer privilegierten Gruppe hinzugefügt?

Kennwort-Hashes, Kennwortverläufe, Kerberos-Schlüssel, Vertrauensstellungskennwörter und andere Geheimnisse
werden nie gelesen. Siehe [Geheimnisse](#secrets).

## Speicherort und Sicherung { #location-and-collection }

```text
C:\Windows\NTDS\ntds.dit, edb.log, edbNNNNN.log, edb.chk
C:\Windows\Logs\edb*.log
C:\Windows\System32\config\SYSTEM
```

Der Ordner der Datenbank kann abweichen: Der `SYSTEM`-Hive des Domänencontrollers nennt ihn unter
`Services\NTDS\Parameters`, zusammen mit den Ordnern ihrer Transaktionsprotokolle und ihres Checkpoints, die
auf einem anderen Volume liegen können. Sichern Sie den gesamten Ordner mit den Protokollen. Die Datenbank ist
geöffnet, solange der Domänencontroller läuft; eine Kopie aus einer Volumeschattenkopie ist daher meist
„dirty“: Ihre neuesten Änderungen stehen nur in den Protokollen. Juntei spielt sie im Arbeitsspeicher ein, wie
unter [ESE-Log-Wiedergabe](../commands/ese-recover.md) beschrieben. Eine IFM-Kopie (Install from Media,
`ntdsutil ifm`) ist bereits konsistent.

Die Datenbank enthält jeden Kennwort-Hash der Domäne, verschlüsselt mit einem Schlüssel aus dem `SYSTEM`-Hive.
Juntei liest diese Hashes nie, die Datei enthält sie aber trotzdem: Behandeln Sie sie beim Speichern und
Weitergeben als den sensibelsten Teil der Beweise.

Jeder Domänencontroller hat seine eigene Kopie. Replizierte Attribute stimmen zwischen ihnen überein, sobald die
Replikation aufgeholt hat; nicht replizierte Attribute wie `lastLogon` und `badPasswordTime` unterscheiden sich.
Sichern Sie daher jeden Domänencontroller, wenn es auf Anmeldungen ankommt.

Eine AD-LDS-Instanz (ADAM) speichert ihr Verzeichnis in `adamntds.dit`. Ihr Schema hat keine Kontoattribute;
`parse-ese ntds` meldet sie daher als nicht gelesen, statt ihre Objekte aufzulisten.

## Hinweise für die Analyse { #analyst-cautions }

- **Die Zeitpunkte bedeuten Unterschiedliches.** `Created`, `PasswordLastSet`, `LastLogonTimestamp`,
  `AccountExpiration` und `DeletionTime` werden repliziert: Jeder Domänencontroller hat denselben Wert.
  `LastLogon` und `BadPasswordTime` gehören allein diesem Domänencontroller, und `Changed` ist der Zeitpunkt,
  zu dem dieser Domänencontroller das Objekt zuletzt geschrieben hat, auch bei einer replizierten Änderung.
- **`LastLogonTimestamp` hinkt hinterher.** Windows aktualisiert den Wert nur, wenn der gespeicherte Wert älter
  ist als `msDS-LogonTimeSyncInterval` (standardmäßig 14 Tage, abzüglich eines zufälligen Anteils von bis zu
  5 Tagen). Er kann daher bis zu 14 Tage hinter der letzten Anmeldung zurückliegen. Er dient dazu, veraltete
  Konten zu finden, nicht dazu, eine Anmeldung zu datieren.
- **Eine leere Zeit kann 0 bedeuten.** Windows schreibt 0 für eine Anmeldung oder ein falsches Kennwort, das es
  nie gab, und für ein `accountExpires`, das nie eintritt; dasselbe bedeutet 0x7FFFFFFFFFFFFFFF. Juntei lässt
  diese Werte leer, statt 1601 oder 30828 zu schreiben. Ein `PasswordLastSet` von 0 bedeutet, dass das Kennwort
  nie gesetzt wurde oder bei der nächsten Anmeldung geändert werden muss.
- **Gelöschte Objekte verlieren Attribute.** Ohne den AD-Papierkorb wird ein gelöschtes Objekt zu einem
  Tombstone, der nur einige Attribute behält (darunter seine SID, seinen Kontonamen und seinen letzten
  übergeordneten Container), und verliert seine Gruppenmitgliedschaften. Mit dem Papierkorb behält ein
  gelöschtes Objekt seine Attribute für die Lebensdauer gelöschter Objekte (standardmäßig 180 Tage) und wird
  danach zu einem Tombstone. Tombstones werden nach Ablauf der Tombstone-Lebensdauer (standardmäßig 180 Tage)
  entfernt. `Deleted` ist in beiden Fällen `true`.
- **Eine Teilkopie ist unvollständig.** Die Kopie einer anderen Domäne in einem globalen Katalog enthält nur die
  Attribute des partiellen Attributsatzes. Standardmäßig fehlen damit `PasswordLastSet`, `LastLogon`,
  `BadPasswordTime`, `AdminCount` und das Betriebssystem, und nur universelle Gruppen behalten ihre Mitglieder.
  `PartialReplica` markiert diese Sicherheitsprinzipale; lesen Sie für den Rest einen eigenen Domänencontroller
  der anderen Domäne.
- **Zeitpunkte von Mitgliedschaften setzen die Replikation verknüpfter Werte voraus.** Mitgliedschaften, die
  hinzugefügt wurden, bevor die Gesamtstruktur die Replikation verknüpfter Werte (Linked Value Replication,
  ab der Gesamtstrukturfunktionsebene Windows Server 2003) nutzte, haben keine Zeitpunkte. Eine entfernte
  Mitgliedschaft bleibt in der Datenbank, bis die Tombstone-Lebensdauer verstrichen ist.
- **`adminCount` bleibt bestehen.** Der Wert wird auf 1 gesetzt, wenn ein Konto Mitglied einer geschützten
  Gruppe war, und Windows setzt ihn nicht zurück, wenn das Konto die Gruppe verlässt. Er ist ein Hinweis, keine
  aktuelle Mitgliedschaft.
- **Eine Delegierungseinstellung ist eine Konfiguration.** Sie besagt, was Kerberos für das Konto erlaubt,
  nicht, dass delegiert wurde. Ob die Delegierung genutzt wurde, zeigen die Security-Ereignisprotokolle der
  Domänencontroller (Ereignisse 4769 und 4624).
- **Gruppenmitgliedschaften sind direkt.** Mitgliedschaften über verschachtelte Gruppen und die primäre Gruppe
  werden nicht aufgelöst: Folgen Sie `MemberOf` zu den Datensätzen der Gruppen, und lesen Sie `PrimaryGroup`.

## Mit Juntei parsen { #parse-with-juntei }

```text
Usage: juntei parse-ese ntds <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find ntds.dit
  -f, --file <FILE>      Parse one ntds.dit
      --no-log-replay    Read the database without replaying its transaction logs

Output:
  -o, --output <FILE>       Save every security principal
  -t, --output-type <TYPE>  csv, json or jsonl
  -C, --clobber             Overwrite an existing output
```

```bash
juntei parse-ese ntds -f NTDS/ntds.dit -o accounts.csv
juntei parse-ese ntds -d evidence/ -o accounts.jsonl -t jsonl
juntei parse-ese ntds -f NTDS/ntds.dit -t jsonl | jq 'select(.Delegation | index("unconstrained"))'
```

CSV ist das Standarddateiformat. Mit `-t json` oder `-t jsonl` ohne `-o` werden Datensätze auf stdout
ausgegeben. Ohne beide Optionen erscheint nur eine Zusammenfassung:

```text
Databases read: 1
Domain controllers: KINGSLANDING
Domains: sevenkingdoms.local, north.sevenkingdoms.local (partial replica)
Security principals: 183 (31 users, 1 computer, 2 domain controllers, 3 trust accounts, 102 groups, 44 foreign security principals)
Deleted: 3
From global catalog partial replicas: 72
Group memberships: 48 in effect, 1 removed
Problems: 0
```

Die Zusammenfassung gibt außerdem an, ob die Protokolle eingespielt wurden, und listet AD-LDS-Datenbanken,
Dateien, die keine Active-Directory-Datenbanken sind, und Probleme auf. Mit `-C` überschreiben Sie eine
vorhandene Ausgabe. Die Ausgabe wird niemals über eine der Eingabedateien geschrieben, auch nicht mit `-C`.

Juntei schreibt einen Datensatz pro Sicherheitsprinzipal, in der Reihenfolge der Datenbank, Datenbank für
Datenbank. Die Art ergibt sich aus den Klassen des Objekts und bei Konten aus `userAccountControl`: Ein Computer
mit `server_trust_account` ist ein Domänencontroller, einer mit `partial_secrets_account` ein schreibgeschützter
Domänencontroller, und ein Benutzer mit `interdomain_trust_account` ist ein Vertrauensstellungskonto. Objekte
anderer Klassen, etwa Kontakte und `trustedDomain`-Objekte, sind keine Sicherheitsprinzipale und werden
ausgelassen.

Eine Datenbank, die nicht vollständig gelesen werden kann, behält, was gelesen wurde: Eine abgeschnittene oder
beschädigte Datei liefert die Sicherheitsprinzipale auf den lesbaren Seiten oder eine Meldung, warum sie keine
Active-Directory-Datenbank ist. Beschädigungen brechen Juntei nie ab.

## Ausgabefelder { #output-fields }

Listen werden in CSV mit `|` verbunden und sind in JSON und JSONL Arrays. Zeitpunkte sind UTC im Format RFC 3339.

| Feld | Interpretation |
|---|---|
| `Domain` | Der DNS-Name der Domäne, zu der der Sicherheitsprinzipal gehört. Leer bei den bekannten Sicherheitsprinzipalen der Konfigurationspartition. |
| `AccountName` | `sAMAccountName`. Computerkonten, verwaltete Dienstkonten und Vertrauensstellungskonten enden auf `$`. Leer bei fremden Sicherheitsprinzipalen. |
| `UserPrincipalName` | `userPrincipalName`, sofern gesetzt. |
| `ObjectType` | `User`, `Computer`, `Domain controller`, `Read-only domain controller`, `Managed service account`, `Group managed service account`, `Delegated managed service account`, `Trust account`, `Group` oder `Foreign security principal`. |
| `ObjectClass` | Die spezifischste Klasse des Objekts, etwa `user`, `inetOrgPerson`, `computer` oder `msDS-GroupManagedServiceAccount`. |
| `SID` | `objectSid`. |
| `RID` | Der relative Bezeichner der SID, bei SIDs mit zwei oder mehr Unterautoritäten. |
| `DistinguishedName` | Der DN des Objekts, aus dem Baum der Datenbank aufgebaut, mit maskierten Kommas und anderen Sonderzeichen. Der DN eines gelöschten Objekts liegt unter `CN=Deleted Objects` und enthält `\0ADEL:<GUID>` im Namen. |
| `ObjectGUID` | `objectGUID`. |
| `Deleted` | `true` bei einem gelöschten Objekt (`isDeleted`), ob Tombstone oder im Papierkorb. |
| `Enabled` | `false`, wenn `userAccountControl` `disabled` enthält. Leer bei Gruppen und fremden Sicherheitsprinzipalen. |
| `UserAccountControlFlags` | Die `userAccountControl`-Flags mit Namen: `script`, `disabled`, `home_directory_required`, `locked_out`, `password_not_required`, `password_cant_change`, `encrypted_text_password_allowed`, `temporary_duplicate_account`, `normal_account`, `interdomain_trust_account`, `workstation_trust_account`, `server_trust_account`, `dont_expire_password`, `mns_logon_account`, `smartcard_required`, `trusted_for_delegation`, `not_delegated`, `use_des_key_only`, `dont_require_preauth`, `password_expired`, `trusted_to_auth_for_delegation`, `no_auth_data_required`, `partial_secrets_account` und `use_aes_keys`. Andere Bits werden hexadezimal geschrieben. Windows berechnet `locked_out` und `password_expired` erst bei einer Abfrage und hält sie im gespeicherten Wert nicht aktuell. |
| `UserAccountControl` | Der gespeicherte Wert als Zahl. |
| `AdminCount` | `adminCount`: 1, wenn das Konto Mitglied einer geschützten Gruppe ist oder war. |
| `PrimaryGroupID` | `primaryGroupID`: die RID der primären Gruppe des Kontos (513 Domain Users, 515 Domain Computers, 516 Domain Controllers). |
| `PrimaryGroup` | Der Name der primären Gruppe, sofern die Datenbank sie enthält. |
| `GroupType` | Bereich und Typ einer Gruppe: `builtin`, `global`, `domain_local` oder `universal` (sowie `app_basic` oder `app_query`), danach `security` oder `distribution`. |
| `ServicePrincipalNames` | `servicePrincipalName`. Für ein Benutzerkonto mit SPN kann jeder Domänenbenutzer ein Dienstticket anfordern. |
| `Delegation` | `unconstrained` (`trusted_for_delegation`), `protocol_transition` (`trusted_to_auth_for_delegation`), `constrained` (`msDS-AllowedToDelegateTo` ist gesetzt) und `resource_based` (`msDS-AllowedToActOnBehalfOfOtherIdentity` ist gesetzt). |
| `AllowedToDelegateTo` | Die Dienste der eingeschränkten Delegierung, aus `msDS-AllowedToDelegateTo`. |
| `AllowedToActOnBehalfOf` | Direkte Kandidaten für die ressourcenbasierte Delegierung in `msDS-AllowedToActOnBehalfOfOtherIdentity` als `name (SID)` oder SID. Juntei prüft das erweiterte Zugriffsrecht und direkt anwendbare Verweigerungen. Gruppenmitgliedschaften und bedingte Berechtigungen können den effektiven Zugriff ändern. |
| `Description` | `description`. |
| `HostName` | Der `dNSHostName` eines Computers. |
| `OperatingSystem`, `OperatingSystemVersion` | `operatingSystem` und `operatingSystemVersion` eines Computers, wie der Computer sie zuletzt geschrieben hat. |
| `Created` | `whenCreated`: wann das Objekt erstellt wurde, auf dem Domänencontroller, der es erstellt hat (ganze Sekunden). |
| `Changed` | `whenChanged`: wann dieser Domänencontroller das Objekt zuletzt geschrieben hat (ganze Sekunden). |
| `PasswordLastSet` | `pwdLastSet`. Leer bei 0: nie gesetzt, oder es muss bei der nächsten Anmeldung geändert werden. |
| `LastLogon` | `lastLogon`: die letzte Anmeldung, die dieser Domänencontroller bearbeitet hat. Nicht repliziert. |
| `LastLogonTimestamp` | `lastLogonTimestamp`: eine replizierte letzte Anmeldung, bis zu 14 Tage im Rückstand. |
| `BadPasswordTime` | `badPasswordTime`: das letzte falsche Kennwort, das an diesem Domänencontroller versucht wurde. Nicht repliziert. |
| `AccountExpiration` | `accountExpires`, wenn es ein Datum ist. Leer bei 0 und bei „nie“ (0x7FFFFFFFFFFFFFFF). |
| `DeletionTime` | Wann das Objekt gelöscht wurde: der Zeitpunkt in den Replikationsmetadaten seines `isDeleted`-Attributs, vom Domänencontroller, auf dem es gelöscht wurde (ganze Sekunden). |
| `LastKnownParent` | Der Container eines gelöschten Objekts vor der Löschung. |
| `MemberOf`, `MemberOfSID` | Die Gruppen, in denen der Sicherheitsprinzipal jetzt direktes Mitglied ist, mit Name und SID. Namen lauten `DOMAIN\name` bei Domänenprinzipalen und `BUILTIN\name` bei integrierten Gruppen; bekannte Identitäten heißen so, wie Windows sie anzeigt. |
| `MemberOfAddedTime` | Für jede Gruppe in `MemberOf` der Zeitpunkt, zu dem die Mitgliedschaft zuletzt hinzugefügt wurde (die Replikationsmetadaten des `member`-Werts). Leer bei einer Mitgliedschaft, die vor der Replikation verknüpfter Werte hinzugefügt wurde. |
| `RemovedFrom`, `RemovedFromSID` | Die Gruppen, aus denen der Sicherheitsprinzipal entfernt wurde und deren entfernte Werte die Datenbank noch aufbewahrt. Ein deaktivierter Wert (`link_deactivetime`), den keine öffentliche Beispieldatenbank enthält, wird ebenfalls hier aufgeführt. |
| `RemovedFromAddedTime` | Für jede Gruppe in `RemovedFrom` der Zeitpunkt, zu dem die Mitgliedschaft erstmals hinzugefügt wurde. |
| `RemovedFromTime` | Für jede Gruppe in `RemovedFrom` der Zeitpunkt, zu dem die Mitgliedschaft entfernt wurde. Leer bei einem deaktivierten Wert. |
| `Members`, `MemberSID` | Die aktuellen direkten Mitglieder einer Gruppe, mit Name und SID. Ein Mitglied aus einer anderen Domäne oder eine bekannte Identität wird als fremder Sicherheitsprinzipal gespeichert: Juntei benennt es nach dem Konto mit derselben SID, wenn die Datenbank eines enthält (in der Teilkopie eines globalen Katalogs), nach seinem bekannten Namen oder andernfalls nach seiner SID. |
| `PartialReplica` | `true` bei einem Sicherheitsprinzipal aus der schreibgeschützten Teilkopie einer anderen Domäne in einem globalen Katalog. |
| `SourceDC` | Der Domänencontroller, dem diese Datenbank gehört. |
| `SourceFile` | Die Datenbank, relativ zum Eingabeverzeichnis. |
| `Problems` | Ein Wert, der nicht gelesen werden konnte, etwa eine beschädigte Sicherheitsbeschreibung der Delegierung oder beschädigte Replikationsmetadaten. Nicht unterdrücken. |

JSON und JSONL behalten dieselben Felder: `RID`, `UserAccountControl`, `AdminCount` und
`PrimaryGroupID` sind Zahlen, `Deleted`, `Enabled` und `PartialReplica` sind boolesche Werte, Listen sind
Arrays, und leere Werte sind `null`.

## Geheimnisse { #secrets }

Juntei lässt die Spalten dieser Attribute in jeder gelesenen Tabelle aus und leert sie in jeder Zeile, bevor
irgendein Wert dekodiert wird: `unicodePwd`, `dBCSPwd`, `ntPwdHistory`, `lmPwdHistory`,
`supplementalCredentials`, `currentValue`, `priorValue`, `trustAuthIncoming`,
`trustAuthOutgoing`, `initialAuthIncoming`, `initialAuthOutgoing`, `pekList`,
`msDS-ExecuteScriptPassword`, `msDS-ManagedPassword`, `msFVE-RecoveryPassword`,
`msFVE-KeyPackage`, `msTPM-OwnerInformation`, `msTPM-OwnerInformationTemp`,
`msPKIDPAPIMasterKeys`, `msPKIAccountCredentials`, `userPassword`, `unixUserPassword` und die
LAPS-Kennwörter (`ms-Mcs-AdmPwd`, `msLAPS-Password`, `msLAPS-EncryptedPassword`,
`msLAPS-EncryptedPasswordHistory`, `msLAPS-EncryptedDSRMPassword` und
`msLAPS-EncryptedDSRMPasswordHistory`). Die Tests prüfen, dass keiner ihrer Werte in die CSV-, JSON- oder
JSONL-Ausgabe oder in die Zusammenfassung gelangt.

## Automatisches Parsen { #automatic-parsing }

`auto-parse` führt `parse-ese ntds` auf jedem gesicherten Computer aus, der eine `ntds.dit` enthält, und
speichert die Datensätze als `LateralMovement/NTDS.csv` (bzw. `.json`/`.jsonl`), neben den `GPO-<Table>`-Tabellen
von [`gpo-analysis`](../commands/gpo-analysis.md). Nennt der `SYSTEM`-Hive des Computers eine Datenbank auf
einem anderen Volume der Sammlung, wird diese Datenbank gelesen. Aus VHDX- und E01-Abbildern werden die
Datenbank und ihre Protokolle vor dem Parsen bereitgestellt.

## Verhalten in der Zeitleiste { #timeline-behavior }

`super-timeline` erzeugt für jeden Sicherheitsprinzipal diese Ereignisse, mit seinem Kontonamen als Benutzer (bei
Konten), seinem DN als Pfad und seiner Art, Domäne, SID, seinen Flags und seiner Delegierung in den Details:

| Ereignis | Quelle |
|---|---|
| `<kind> created (whenCreated)` | `Created` |
| `Password last set (pwdLastSet)` | `PasswordLastSet` |
| `Last logon on this domain controller (lastLogon)` | `LastLogon` |
| `Last logon, replicated (lastLogonTimestamp, up to 14 days behind)` | `LastLogonTimestamp` |
| `Account expires (accountExpires)` | `AccountExpiration`, nur wenn es ein Datum ist |
| `<kind> deleted (isDeleted replication metadata)` | `DeletionTime` |
| `Added to group <group> (member value metadata)` | `MemberOfAddedTime` |
| `First added to group <group> (member value metadata)` | `RemovedFromAddedTime` |
| `Removed from group <group> (member value metadata)` | `RemovedFromTime` |

`Changed` und `BadPasswordTime` bleiben in den Datensätzen, erzeugen aber keine Ereignisse. Ein Ablaufdatum ist
eine konfigurierte Frist, kein eingetretenes Ereignis.

## Untersuchungsstrategie { #investigation-strategy }

1. Sortieren Sie rund um den Vorfall nach `Created` und `DeletionTime`: Konten, die ein Eindringling angelegt und
   wieder entfernt hat, und unerwartete Computerkonten (standardmäßig kann jeder Domänenbenutzer zehn hinzufügen).
2. Lesen Sie die Mitgliedschaftszeitpunkte der privilegierten Gruppen (Domain Admins, Enterprise Admins,
   Administrators, Backup Operators, DnsAdmins und ähnliche), sowohl `MemberOfAddedTime` als auch die
   `RemovedFrom`-Spalten: Eine kurzlebige Mitgliedschaft hinterlässt nur einen entfernten Wert.
3. Prüfen Sie die Delegierung: `unconstrained` außerhalb der Domänencontroller, `protocol_transition` und
   `AllowedToActOnBehalfOf` auf Computern, das ein Eindringling setzen kann, um einen Computer zu übernehmen.
4. Prüfen Sie Benutzerkonten mit `ServicePrincipalNames` (Ziele für Kerberoasting), `dont_require_preauth`
   (AS-REP-Roasting), `password_not_required` und `dont_expire_password`.
5. Vergleichen Sie `LastLogon` über die Datenbanken der Domänencontroller hinweg, und bestätigen Sie Anmeldungen
   mit deren Security-Ereignisprotokollen (4624, 4768 und 4769).
6. Korrelieren Sie Kontoänderungen mit den Ereignissen 4720, 4726, 4728, 4732, 4756 und 4738 auf den
   Domänencontrollern und mit [Gruppenrichtlinien in Active Directory](group-policy-ad.md) für
   Richtlinienänderungen, die zur selben Zeit vorgenommen wurden.

## Getestete Versionen { #tested-versions }

Zwei öffentliche Datenbanken sind Teil der Tests: der Domänencontroller unter Windows Server 2012 R2 aus dem DFIR
Artifact Museum („dirty“, mit seinem Transaktionsprotokoll) und der Domänencontroller des GOAD-Labors aus den
Tests von dissect.database (Windows Server 2019, ein globaler Katalog mit einer Teilkopie einer untergeordneten
Domäne, drei Vertrauensstellungen, gelöschten Objekten und einer entfernten Gruppenmitgliedschaft). Jede Spalte
jedes Sicherheitsprinzipals in beiden sowie in den Beispieldatenbanken `large` und `fve` von dissect.database
(41.439 weitere Sicherheitsprinzipale) stimmt mit einer unabhängigen Lesart durch dissect.database überein; der
ESE-Leser von impacket prüft dabei die Zeilen der `link_table` gegen. Eine AD-LDS-Datenbank und beschädigte Kopien
werden ebenfalls getestet. Siehe [Parservalidierung](../resources/validation.md#active-directory-accounts).

Keine öffentliche Datenbank enthält eingeschränkte oder ressourcenbasierte Delegierung, ein gruppenverwaltetes
Dienstkonto oder ein Konto mit Ablaufdatum. Unit-Tests decken diese Fälle mit synthetischen Werten ab.

## Weitere Informationen { #further-details }

- [Gruppenrichtlinien in Active Directory](group-policy-ad.md): die GPOs in derselben Datenbank
- [ESE-Log-Wiedergabe](../commands/ese-recover.md): wie die Transaktionsprotokolle gefunden und eingespielt werden
- [Lokale SAM-Konten](sam.md): lokale Konten von Mitgliedsservern und Arbeitsstationen
- [Microsoft: User-Account-Control attribute](https://learn.microsoft.com/en-us/windows/win32/adschema/a-useraccountcontrol)
- [Microsoft: \[MS-ADTS\] Active Directory Technical Specification](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-adts/d2435927-0999-4c62-8c6d-13ba31a52e1a)
- [Microsoft: \[MS-DRSR\] VALUE_META_DATA_EXT_V1](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-drsr/5c5dbe7f-a9d6-4f8b-ac41-5cfb5b0bb2a5)
- [Microsoft: Active Directory Recycle Bin](https://learn.microsoft.com/en-us/windows-server/identity/ad-ds/get-started/adac/active-directory-recycle-bin)
- [dissect.database](https://github.com/fox-it/dissect.database)
