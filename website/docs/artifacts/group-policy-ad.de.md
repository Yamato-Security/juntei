# Gruppenrichtlinien in Active Directory { #group-policy-in-active-directory }

## Wie Gruppenrichtlinien gespeichert werden { #how-group-policy-is-stored }

Ein Gruppenrichtlinienobjekt (GPO) besteht aus zwei Teilen:

- dem **Gruppenrichtliniencontainer** (GPC), einem `groupPolicyContainer`-Objekt in der Domänenpartition von
  Active Directory unter `CN=Policies,CN=System,<domain>`. Er enthält den Namen des GPO (seine GUID), seinen
  Anzeigenamen, seinen Status (`flags`: 1 deaktiviert die Benutzereinstellungen, 2 die Computereinstellungen), seine
  Version (`versionNumber`: die Benutzerversion in den oberen 16 Bit, die Computerversion in den unteren
  16 Bit), die clientseitigen Erweiterungen, die jede Hälfte benötigt (`gPCMachineExtensionNames`,
  `gPCUserExtensionNames`), seinen WMI-Filter (`gPCWQLFilter`) und seine Berechtigungen;
- der **Gruppenrichtlinienvorlage** (GPT), einem Ordner `Policies\{GUID}\` in SYSVOL, der auf jeden
  Domänencontroller repliziert wird. Sie enthält `GPT.INI` (dieselbe Version) und die Einstellungen: `Registry.pol`,
  Skripte, die Sicherheitsvorlage `GptTmpl.inf`, XML-Dateien der Gruppenrichtlinieneinstellungen (Group Policy
  Preferences, GPP) und Softwareinstallationspakete.

Ein GPO bewirkt nichts, solange es nicht verknüpft ist. Das Attribut `gPLink` einer Domäne, einer OU oder eines
Standorts listet deren GPOs als Einträge `[LDAP://<GPO DN>;<options>]` auf: Option 1 deaktiviert eine Verknüpfung,
Option 2 erzwingt sie. Der letzte Eintrag hat die Verknüpfungsreihenfolge 1, die höchste Priorität. `gPOptions` 1
auf einem Container deaktiviert die Vererbung: Verknüpfungen der übergeordneten Container gelten dann nicht mehr,
mit Ausnahme der erzwungenen. Ein Computer oder Benutzer liegt im Geltungsbereich der Verknüpfungen auf seiner
Domäne und auf jeder OU über ihm; der Gruppenrichtlinienclient liest keine Verknüpfungen auf `CN=`-Containern wie
`CN=Users` und `CN=Computers`.

Ein GPO im Geltungsbereich gilt für ein Konto nur, wenn seine Berechtigungen diesem Konto sowohl **Lesen** (Read)
als auch das erweiterte Recht **Gruppenrichtlinie übernehmen** (Apply Group Policy) gewähren (Sicherheitsfilterung)
und, falls es einen WMI-Filter hat, wenn jede Abfrage des Filters auf dem Computer etwas zurückgibt. Standardmäßig
haben Authenticated Users beide Rechte, und Domain Admins, Enterprise Admins und SYSTEM dürfen das GPO bearbeiten.

<span class="evidence-strength">Bestmögliche Schlussfolgerung:</span> Die Datenbank zeigt, welche GPOs zum
Zeitpunkt der Kopie existierten, wie sie verknüpft waren, für wen sie gelten konnten, wer sie bearbeiten durfte und
wann jedes Attribut zuletzt geändert wurde. Sie zeigt, welche Konten nach diesen Regeln im Geltungsbereich lagen;
dass ein GPO tatsächlich auf einem Computer ausgeführt wurde, belegen die eigenen Beweise dieses Computers.

## Was die Computer aufzeichnen { #what-the-computers-record }

Jeder Computer zeichnet das Ergebnis seiner letzten Gruppenrichtlinienverarbeitung in seinem `SOFTWARE`-Hive unter
`Microsoft\Windows\CurrentVersion\Group Policy` auf:

| Schlüssel | Inhalt |
|---|---|
| `State\Machine` und `State\<user SID>` | DN und Standort des Kontos bei der letzten Verarbeitung sowie deren Beginn und Ende (`Extension-List\{00000000-…}`) |
| `State\…\GPO-List\<n>` | Jedes verarbeitete GPO: GUID, Anzeigename, Version und Verknüpfung sowie ob es durch die Sicherheitsfilterung (`AccessDenied`) oder durch seinen WMI-Filter (`WQLFilterPass`) verweigert wurde |
| `History\{CSE}\<n>` und `Shadow\{CSE}\<n>` | Die GPOs, die jede clientseitige Erweiterung auf den Computer angewendet hat |
| `NTUSER.DAT`: `Software\Microsoft\Windows\CurrentVersion\Group Policy\History\{CSE}\<n>` | Dasselbe für einen Benutzer |

Der Gruppenrichtliniencache (`C:\Windows\System32\GroupPolicy\DataStore\<n>\sysvol\<domain>\Policies\{GUID}\`)
bewahrt Kopien der GPO-Ordner auf, die ein Computer angewendet hat, und `C:\Windows\System32\GroupPolicy\` enthält
die lokale Richtlinie. Juntei liest sie wie SYSVOL. Der
[Leitfaden zu Gruppenrichtliniendateien und Gruppenrichtlinien in der Registrierung](group-policy.md) beschreibt
diese Schlüssel und Dateien; `gpo-analysis` liest sie mit denselben Parsern. Das Gegenstück im Ereignisprotokoll
ist das Protokoll
`Microsoft-Windows-GroupPolicy/Operational`: Die Ereignisse 5312 und 5313 listen die angewendeten GPOs und die
herausgefilterten GPOs mit dem Grund auf, etwa `Denied (WMI Filter)` oder `Denied (Security)`. Analysieren Sie es
mit [Hayabusa](https://github.com/Yamato-Security/hayabusa); `gpo-analysis` liest keine Ereignisprotokolle.

## Speicherort und Sicherung { #location-and-collection }

```text
C:\Windows\NTDS\ntds.dit, edb.log, edbNNNNN.log, edb.chk
C:\Windows\Logs\edb*.log
C:\Windows\SYSVOL\domain\Policies\{GUID}\
C:\Windows\SYSVOL_DFSR\domain\Policies\{GUID}\
C:\Windows\System32\config\SOFTWARE
C:\Users\<user>\NTUSER.DAT
C:\Windows\System32\GroupPolicy\
```

Der Ordner der Datenbank kann abweichen (sein Pfad steht im `SYSTEM`-Hive des Domänencontrollers unter
`Services\NTDS\Parameters`). Sichern Sie den gesamten Ordner: Die Datenbank ist geöffnet, solange der
Domänencontroller läuft, und ihre neuesten Änderungen stehen nur in den Transaktionsprotokollen, bis sie in die
Datenbank geschrieben werden. Sichern Sie SYSVOL vom selben Domänencontroller und von den anderen Computern deren
`SOFTWARE`- und `NTUSER.DAT`-Hives mit ihren Transaktionsprotokollen sowie ihren Ordner `System32\GroupPolicy`.
Zu einer Kopie, deren Protokolle nicht eingespielt wurden, siehe
[Eine „dirty“ Datenbank](../commands/gpo-analysis.md#a-dirty-database).

Derselbe Schlüssel nennt die Ordner der Transaktionsprotokolle (`Database log files path`) und des Checkpoints (`DSA Working Directory`), die auf einem anderen Volume liegen können. Sichern Sie auch diese. Enthält die Sammlung den `SYSTEM`-Hive, findet Juntei die Protokolle dort.

## Die Tabellen lesen { #reading-the-tables }

### GPOs { #gpos }

- `Domain` ist die Domäne des GPO. `PartialReplica` markiert die schreibgeschützte Kopie eines GPO einer anderen
  Domäne in einem globalen Katalog: Sie wird aufgelistet, aber ihre Zählungen sowie ihre SYSVOL- und Host-Spalten
  bleiben leer (siehe die Grenzen der Interpretation von [gpo-analysis](../commands/gpo-analysis.md)).
- `Status`, `Flags`, `VersionNumber`, `UserVersion` und `ComputerVersion` geben die Werte so wieder, wie AD sie
  speichert. Eine Hälfte mit der Version 0 hat keine Einstellungen für den Client (`HalfEmpty` zählt die Konten,
  die dadurch herausfallen).
- `MachineExtensions` und `UserExtensions` nennen die clientseitigen Erweiterungen, die die Hälften benötigen. Ein
  Client führt normalerweise nur diese aus.
- `Created` und `Changed` sind `whenCreated` und `whenChanged`. `VersionChanged`, `FlagsChanged`,
  `PermissionsChanged`, `MachineExtensionsChanged`, `UserExtensionsChanged`,
  `WMI-FilterLinkChanged`, `FileSysPathChanged` und `NameChanged` sind die letzte Änderung des jeweiligen
  Attributs aus den Replikationsmetadaten; die jüngste davon wurde auf `LastChangeDC` vorgenommen.
- `Links` zählt die aktivierten Verknüpfungen, und `LinkedTo` listet jede Verknüpfung auf. `InScopeUsers` und
  `InScopeComputers` zählen die Konten unter den Verknüpfungen, `AffectedUsers` und `AffectedComputers`
  diejenigen, für die das GPO gilt. `DeniedBySecurityFiltering`, `NotGranted`, `HalfDisabled` und
  `HalfEmpty` zählen die übrigen, `WMI-FilterPass`, `WMI-FilterFail` und `WMI-FilterUnknown` die
  Schätzungen des WMI-Filters.
- Mit SYSVOL: `SysvolFolder`, `SysvolVersion` (mit ihren Hälften) und `VersionMismatch`; eine Version in
  `GPT.INI`, die von der in AD abweicht, kann bedeuten, dass SYSVOL ohne die Gruppenrichtlinientools bearbeitet
  wurde. `UnregisteredExtensions` listet Erweiterungen auf, die der SYSVOL-Inhalt benötigt, AD aber nicht aufführt.
- Mit gesicherten Computern: `CacheVersions` (die Version im Cache jedes Computers),
  `HostsApplied`, `HostsDenied`, `HostsNotListed` und `HostVersions`; `HostVersionDiffers` zählt
  Computer, die eine andere Version als die in AD angewendet haben, was bei der Datierung einer Änderung hilft.
- `Tags`: `VersionMismatch`, `NoSysvolFolder`, `Unlinked`, `UnexpectedEditor`, `Deleted`,
  `HostVersionDiffers`, `InTransactionLog`, `UnregisteredExtension`, `VersionZeroWithSettings`,
  `PartialReplica`.

### Links { #links }

Eine Zeile pro `gPLink`-Eintrag in gespeicherter Reihenfolge (`Position`). `LinkOrder` ist die Reihenfolge, die
die GPMC anzeigt (1 = die höchste Priorität, der letzte Eintrag). Dazu kommen `LinkEnabled`, `Enforced`,
`BlockInheritance` (das `gPOptions` des Containers) und `Applies`, das angibt, ob der Client die Verknüpfung
verwendet: Verknüpfungen auf gelöschten Containern und auf `CN=`-Containern, deaktivierte Verknüpfungen und
Verknüpfungen zu fehlenden oder gelöschten GPOs gelten nicht, und über Standortverknüpfungen lässt sich offline
nicht entscheiden. `DuplicateLink` markiert ein GPO, das im selben `gPLink` erneut aufgeführt ist (nur sein erster
Eintrag zählt). `PartialReplica` markiert eine Verknüpfung auf einem Container der Kopie einer anderen Domäne in
einem globalen Katalog oder zu einem GPO einer solchen Kopie, die nicht analysiert wird; eine Verknüpfung zu einem
GPO einer Domäne, die die Datenbank nicht enthält, hat das Ziel `GPO of another domain`. `LinksChanged`,
`LinksChangedOn` und `LinksVersion` beschreiben die letzte Änderung des `gPLink` des Containers,
`BlockInheritanceChanged` die seines `gPOptions`.

### Permissions { #permissions }

Eine Zeile pro DACL-Eintrag in ihrer Reihenfolge und eine für den Besitzer. `ApplyGroupPolicy` und `Read` geben an,
ob der Eintrag die Rechte gewährt, die die Sicherheitsfilterung benötigt; `CanEdit` und `EditRights`, ob er dem
eingetragenen Konto oder der eingetragenen Gruppe erlaubt, das GPO zu ändern (Schreiben, Erstellen, Löschen, Ändern
der Berechtigungen oder des Besitzers). `UnexpectedEditor` markiert einen Bearbeiter, der nicht Domain Admins,
Enterprise Admins, SYSTEM oder CREATOR OWNER ist, oder einen Besitzer, der weder einer von diesen noch die Gruppe
Administrators noch Group Policy Creator Owners oder eines ihrer Mitglieder ist. Mit `Inherit only`
gekennzeichnete Einträge gelten nicht für das GPO selbst. Um die Einstellungen eines GPO zu bearbeiten, ist
außerdem Schreibzugriff auf seinen SYSVOL-Ordner nötig, den die Datenbank nicht aufzeichnet.

### Affected { #affected }

Eine Zeile pro GPO-Hälfte und Konto: Computereinstellungen für Computer, Benutzereinstellungen für Benutzer.
`Status` ist `Applies` oder `Denied (Apply Group Policy)` bzw. `Denied (Read)`, wenn ein Verweigerungseintrag das
Konto ausschließt (Konten, denen die Rechte lediglich nicht gewährt werden, werden nur gezählt). `Precedence` ordnet
die GPOs, die für das Konto gelten (1 setzt sich bei Konflikten durch). `Link`, `LinkOrder`, `LinkEnforced`,
`Inheritance` und `AllLinks` geben an, wie das GPO das Konto erreicht; `AllowedBy` und `AllowedChain`, welches
Konto bzw. welche Gruppe „Gruppenrichtlinie übernehmen“ gewährt und über welche Gruppen, etwa
`alice -> CORP\Helpdesk -> CORP\IT`. `WMI-FilterResult` ist `Pass (estimated from AD)`,
`Fail (estimated from AD)`, `Unknown: <reason>` oder `No WMI filter`, und `WMI-FilterBasis` listet die verglichenen
Werte auf. `HostEvidence` ist `Confirmed applied`, `Denied on host (security filtering)`,
`Denied on host (WMI filter)`, `Disabled on host`, `Applied earlier (extension history only)`, `Not in the host's applied list` oder
`No host evidence`, mit `HostVersion` und `HostVersionStatus` im Vergleich zu `AD-Version`.

### Changes { #changes }

Eine Zeile pro Attribut eines GPO, eines verknüpfenden Containers (nur `gPLink`, `gPOptions`) oder eines
WMI-Filters. `Version` zählt die Änderungen des Attributs (1: seit dem Setzen nie geändert). `Changed` und
`OriginatingDC` geben an, wann und wo die letzte Änderung vorgenommen wurde. `InvocationState` ist `retired`, wenn
der Domänencontroller seitdem eine neue Aufruf-ID (Invocation ID) erhalten hat (nach einer Wiederherstellung oder
dem Zurücksetzen auf einen Snapshot einer virtuellen Maschine), zusammen mit `InvocationRetiredTime`.

### Settings und Files { #settings-and-files }

`Settings` enthält die Datensätze von `parse-file group-policy` für jeden GPO-Ordner mit denselben Spalten (siehe
[Gruppenrichtliniendateien](group-policy.md#files)), denen `Host` (der Computer eines Caches oder einer lokalen
Richtlinie) und `GPO` (der Name des GPO in AD) vorangehen und `Tags` folgt. `RecordType` gibt an, was gelesen
wurde: `Preference` (mit dem Element in `Section` sowie `Command` und `Parameters` einer Aufgabe), `Script`,
`RegistryPolicy`, `SecurityTemplate`, `PolicyMetadata` usw. `Changed` ist der Zeitpunkt, zu dem ein GPP-Element
zuletzt geändert wurde, laut MS-GPPREF in UTC. `Tags` benennen, was eine Einstellung ist (`ImmediateTask`,
`ScheduledTask`, `Script`, `LocalAdminChange`, `LocalAccount`, `LocalGroup`, `cpassword`, `UserRight`,
`GroupMembership`, `Service`, `FileCopy`, `Autostart`, `DefenderPolicy`, `FirewallPolicy`, `CredentialSetting`,
`RemoteDesktop`, `Loopback`, `Shortcut`, `DriveMap`); über eine Absicht sagen sie nichts aus. `Files` listet jede
Datei der Ordner auf, mit `Source` (`SYSVOL`, `SYSVOL (DfsrPrivate copy)`, `GP cache on <computer>` oder
`Local policy on <computer>`), ihrem SHA-256, den Zeitpunkten der gesicherten Kopie und den Tags
`ExecutableOrScript` und `SoftwareInstallation`; für die eigenen NTFS-Zeitstempel der Dateien verwenden Sie die
`$MFT` des Volumes.

### AppliedOnHosts, Orphans und die Transaktionsprotokolle { #appliedonhosts-orphans-and-the-transaction-logs }

`AppliedOnHosts` hat eine Zeile pro GPO in den Listen eines Computers, aus den Datensätzen von
`parse-registry group-policy` (`List`: `State`, `History`, `Shadow`, `DataStore`, `User History`), mit der
`Domain` des GPO, der angewendeten Version im Vergleich zur Version in AD, der Verknüpfung, dem Standort des
Computers, dem letzten Schreibzeitpunkt des Schlüssels und den Zeitpunkten der letzten Verarbeitung. `InAD` ist
`Yes`, `Deleted`, `No` oder, bei einem GPO einer Domäne, die die Datenbank nicht vollständig enthält,
`Other domain (not analyzed)`. `Orphans` listet mit der `Domain` des GPO `SYSVOL folder without a GPO in ntds.dit`,
`SYSVOL folder of a deleted GPO`, `GPO without a SYSVOL folder`,
`Link to a GPO that isn't in ntds.dit`, `Link to a deleted GPO`, `Applied on a host but not in ntds.dit` und
`In a host's Group Policy cache but not in ntds.dit` auf. Bei einem bösartigen GPO kann eine solche Zeile der
einzige Beweis sein. `TransactionLogHits` zählt jede GPO-GUID in jedem Transaktionsprotokoll, in UTF-16 und ASCII;
bei einer GUID, die `ntds.dit` nicht enthält, existiert das Objekt des GPO möglicherweise nur im nicht eingespielten
Protokoll.

## Hinweise für die Analyse { #analyst-cautions }

- Die Tabellen spiegeln die Datenbankkopie wider. Entfernte Gruppenmitgliedschaften, frühere Verknüpfungen und
  frühere Werte sind verloren; Replikationsmetadaten bewahren nur die letzte Änderung jedes Attributs.
- Die Uhr eines Domänencontrollers und die Replikationsverzögerung wirken sich auf jeden Zeitpunkt im Verzeichnis
  aus. `OriginatingDC` nennt den Domänencontroller, auf dem eine Änderung vorgenommen wurde, nicht das Konto, das sie
  vorgenommen hat; das kann das Security-Ereignisprotokoll (Ereignis 5136 bei aktivierter Überwachung von
  Verzeichnisdienständerungen).
- `Affected` schätzt den Geltungsbereich offline. Über Standorte, Loopbackverarbeitung, Zielgruppenadressierung auf
  Elementebene und die meisten WMI-Filter lässt sich nicht entscheiden, und ein Computer, der ausgeschaltet oder
  offline war, hat nichts angewendet.
- GPP-`cpassword`-Werte sind mit einem Schlüssel verschlüsselt, den Microsoft veröffentlicht hat (MS14-025):
  Behandeln Sie jede `cpassword`-Zeile unabhängig vom Datum als offengelegte Anmeldeinformation.
- Gelöschte GPOs verbleiben mit wenigen Attributen in `CN=Deleted Objects`, bis sie endgültig entfernt werden; ihr
  SYSVOL-Ordner wird in der Regel mit ihnen gelöscht.
