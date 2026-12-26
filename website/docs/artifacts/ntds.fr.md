# Comptes Active Directory { #active-directory-accounts }

## Ce que la base de données enregistre { #what-the-database-records }

Un contrôleur de domaine conserve sa copie d'Active Directory dans `ntds.dit`, une base de données ESE. Chaque
objet du domaine est une ligne de sa `datatable` : utilisateurs, ordinateurs, groupes, comptes de service
administrés, comptes d'approbation et principaux de sécurité étrangers, qui représentent des comptes d'autres
domaines et des identités bien connues. Un catalogue global contient en outre une copie partielle en lecture seule
des autres domaines de la forêt. Les appartenances aux groupes sont des lignes de `link_table`, une par valeur de
l'attribut `member` de chaque groupe.

`parse-ese ntds` liste chaque principal de sécurité de la base de données, y compris ceux qui ont été supprimés,
avec :

- son identité : nom de compte, UPN, SID, RID, nom unique (DN) et GUID d'objet
- l'état de son compte : les indicateurs `userAccountControl` par leur nom, `adminCount`, le groupe principal,
  l'étendue et le type du groupe, les SPN et la délégation
- sa description, son nom d'hôte et son système d'exploitation
- ses heures : création, modification, définition du mot de passe, les deux types de dernière ouverture de
  session, dernier mot de passe erroné, expiration et suppression
- ses appartenances directes aux groupes, par nom et par SID, avec l'heure d'ajout de chacune, et les
  appartenances retirées depuis, avec l'heure du retrait

Elle permet de répondre à des questions comme : quels comptes ont été créés ou supprimés autour d'une intrusion,
quels comptes peuvent déléguer, lesquels sont marqués comme protégés par `adminCount`, quels comptes ont ouvert
une session sur ce contrôleur de domaine et quand, et qui a été ajouté à un groupe privilégié, et quand.

Les hachages de mots de passe, les historiques de mots de passe, les clés Kerberos, les mots de passe
d'approbation et les autres secrets ne sont jamais lus. Consultez [Secrets](#secrets).

## Emplacement et collecte { #location-and-collection }

```text
C:\Windows\NTDS\ntds.dit, edb.log, edbNNNNN.log, edb.chk
C:\Windows\Logs\edb*.log
C:\Windows\System32\config\SYSTEM
```

Le dossier de la base de données peut être différent : la ruche `SYSTEM` du contrôleur de domaine l'indique sous
`Services\NTDS\Parameters`, avec les dossiers de ses journaux de transactions et de son point de contrôle, qui
peuvent se trouver sur un autre volume. Collectez le dossier entier avec les journaux. La base de données est
ouverte tant que le contrôleur de domaine fonctionne ; une copie prise dans un cliché instantané de volume est donc
généralement « dirty » : ses modifications les plus récentes ne se trouvent que dans les journaux. Juntei les
rejoue en mémoire comme le décrit [Rejeu des journaux ESE](../commands/ese-recover.md). Une copie faite par
installation à partir d'un support (`ntdsutil ifm`) est déjà cohérente.

La base de données contient tous les hachages de mots de passe du domaine, chiffrés avec une clé conservée dans la
ruche `SYSTEM`. Juntei ne les lit jamais, mais le fichier les contient quand même : stockez-le et partagez-le comme
la partie la plus sensible des preuves.

Chaque contrôleur de domaine a sa propre copie. Les attributs répliqués concordent entre eux une fois la
réplication à jour ; les attributs non répliqués, comme `lastLogon` et `badPasswordTime`, diffèrent. Collectez
donc chaque contrôleur de domaine lorsque les ouvertures de session comptent.

Une instance AD LDS (ADAM) conserve son annuaire dans `adamntds.dit`. Son schéma n'a pas d'attributs de compte ;
`parse-ese ntds` la signale donc comme non lue au lieu de lister ses objets.

## Précautions d'analyse { #analyst-cautions }

- **Les heures n'ont pas toutes le même sens.** `Created`, `PasswordLastSet`, `LastLogonTimestamp`,
  `AccountExpiration` et `DeletionTime` sont répliqués : chaque contrôleur de domaine a la même valeur.
  `LastLogon` et `BadPasswordTime` sont propres à ce contrôleur de domaine, et `Changed` indique quand ce
  contrôleur de domaine a écrit l'objet pour la dernière fois, y compris pour une modification répliquée.
- **`LastLogonTimestamp` est en retard.** Windows ne le met à jour que lorsque la valeur enregistrée est plus
  ancienne que `msDS-LogonTimeSyncInterval` (14 jours par défaut, moins une part aléatoire pouvant aller jusqu'à
  5 jours) ; il peut donc avoir jusqu'à 14 jours de retard sur la dernière ouverture de session. Il sert à repérer
  les comptes inactifs, pas à dater une ouverture de session.
- **Une heure vide peut signifier 0.** Windows écrit 0 pour une ouverture de session ou un mot de passe erroné qui
  n'a jamais eu lieu, et pour un `accountExpires` qui n'arrive jamais, ce que signifie aussi 0x7FFFFFFFFFFFFFFF.
  Juntei laisse ces valeurs vides au lieu d'écrire 1601 ou 30828. Un `PasswordLastSet` à 0 signifie que le mot de
  passe n'a jamais été défini ou qu'il doit être changé à la prochaine ouverture de session.
- **Les objets supprimés perdent des attributs.** Sans la Corbeille AD, un objet supprimé devient un tombstone
  (objet désactivé) qui ne conserve que certains attributs (dont son SID, son nom de compte et son dernier parent)
  et perd ses appartenances aux groupes. Avec la Corbeille, un objet supprimé conserve ses attributs pendant la
  durée de vie des objets supprimés (180 jours par défaut), puis devient un tombstone. Les tombstones sont purgés
  à l'issue de la durée de vie des tombstones (180 jours par défaut). `Deleted` vaut `true` dans les deux cas.
- **Une copie partielle est incomplète.** La copie d'un autre domaine détenue par un catalogue global ne contient
  que les attributs du jeu d'attributs partiel. Par défaut, cela exclut `PasswordLastSet`, `LastLogon`,
  `BadPasswordTime`, `AdminCount` et le système d'exploitation, et seuls les groupes universels conservent leurs
  membres. `PartialReplica` marque ces principaux de sécurité ; pour le reste, lisez un contrôleur de domaine de
  l'autre domaine.
- **Les heures d'appartenance supposent la réplication des valeurs liées.** Les appartenances ajoutées avant que
  la forêt utilise la réplication des valeurs liées (niveau fonctionnel de forêt Windows Server 2003) n'ont pas
  d'heure. Une appartenance retirée reste dans la base de données jusqu'à l'expiration de la durée de vie des
  tombstones.
- **`adminCount` ne s'efface pas.** Il est mis à 1 lorsqu'un compte a fait partie d'un groupe protégé, et Windows
  ne le remet pas à zéro quand le compte quitte le groupe. C'est une piste, pas une appartenance actuelle.
- **Un paramètre de délégation est une configuration.** Il indique ce que Kerberos autorise pour le compte, et non
  que la délégation a été utilisée. Cherchez son utilisation dans les journaux d'événements Security des
  contrôleurs de domaine (événements 4769 et 4624).
- **Les appartenances aux groupes sont directes.** Les appartenances par des groupes imbriqués et le groupe
  principal ne sont pas développés : suivez `MemberOf` jusqu'aux enregistrements des groupes, et lisez
  `PrimaryGroup`.

## Analyser avec Juntei { #parse-with-juntei }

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

CSV est le format de fichier par défaut. Avec `-t json` ou `-t jsonl` sans `-o`, les enregistrements sont écrits
sur stdout. Sans aucune de ces options, seul un résumé s'affiche :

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

Le résumé indique aussi si les journaux ont été rejoués et liste les bases de données AD LDS, les fichiers qui ne
sont pas des bases de données Active Directory et les problèmes. Ajoutez `-C` pour écraser une sortie existante.
La sortie n'est jamais écrite par-dessus l'un des fichiers d'entrée, même avec `-C`.

Juntei écrit un enregistrement par principal de sécurité, dans l'ordre de la base de données, base par base. Le
type provient des classes de l'objet et, pour les comptes, de `userAccountControl` : un ordinateur avec
`server_trust_account` est un contrôleur de domaine, un ordinateur avec `partial_secrets_account` un contrôleur
de domaine en lecture seule, et un utilisateur avec `interdomain_trust_account` est un compte d'approbation. Les
objets d'autres classes, comme les contacts et les objets `trustedDomain`, ne sont pas des principaux de sécurité
et sont ignorés.

Une base de données qui ne peut pas être lue entièrement conserve ce qui a été lu : un fichier tronqué ou
endommagé donne les principaux de sécurité des pages lisibles, ou un message expliquant pourquoi ce n'est pas une
base de données Active Directory. Juntei ne s'arrête jamais à cause de dommages.

## Champs de sortie { #output-fields }

Les listes sont jointes par `|` en CSV et sont des tableaux en JSON et JSONL. Les heures sont en UTC, au format
RFC 3339.

| Champ | Interprétation |
|---|---|
| `Domain` | Le nom DNS du domaine auquel appartient le principal de sécurité. Vide pour les principaux de sécurité bien connus de la partition de configuration. |
| `AccountName` | `sAMAccountName`. Les comptes d'ordinateur, de service administrés et d'approbation se terminent par `$`. Vide pour les principaux de sécurité étrangers. |
| `UserPrincipalName` | `userPrincipalName`, s'il est défini. |
| `ObjectType` | `User`, `Computer`, `Domain controller`, `Read-only domain controller`, `Managed service account`, `Group managed service account`, `Delegated managed service account`, `Trust account`, `Group` ou `Foreign security principal`. |
| `ObjectClass` | La classe la plus spécifique de l'objet, par exemple `user`, `inetOrgPerson`, `computer` ou `msDS-GroupManagedServiceAccount`. |
| `SID` | `objectSid`. |
| `RID` | L'identificateur relatif du SID, pour les SID ayant au moins deux sous-autorités. |
| `DistinguishedName` | Le DN de l'objet, reconstruit à partir de l'arborescence de la base de données, avec les virgules et les autres caractères spéciaux échappés. Le DN d'un objet supprimé se trouve sous `CN=Deleted Objects`, avec `\0ADEL:<GUID>` dans son nom. |
| `ObjectGUID` | `objectGUID`. |
| `Deleted` | `true` pour un objet supprimé (`isDeleted`), qu'il soit un tombstone ou dans la Corbeille. |
| `Enabled` | `false` lorsque `userAccountControl` contient `disabled`. Vide pour les groupes et les principaux de sécurité étrangers. |
| `UserAccountControlFlags` | Les indicateurs `userAccountControl` par leur nom : `script`, `disabled`, `home_directory_required`, `locked_out`, `password_not_required`, `password_cant_change`, `encrypted_text_password_allowed`, `temporary_duplicate_account`, `normal_account`, `interdomain_trust_account`, `workstation_trust_account`, `server_trust_account`, `dont_expire_password`, `mns_logon_account`, `smartcard_required`, `trusted_for_delegation`, `not_delegated`, `use_des_key_only`, `dont_require_preauth`, `password_expired`, `trusted_to_auth_for_delegation`, `no_auth_data_required`, `partial_secrets_account` et `use_aes_keys`. Les autres bits sont écrits en hexadécimal. Windows calcule `locked_out` et `password_expired` à la demande et ne les tient pas à jour dans la valeur enregistrée. |
| `UserAccountControl` | La valeur enregistrée, sous forme de nombre. |
| `AdminCount` | `adminCount` : 1 lorsque le compte fait ou a fait partie d'un groupe protégé. |
| `PrimaryGroupID` | `primaryGroupID` : le RID du groupe principal du compte (513 Domain Users, 515 Domain Computers, 516 Domain Controllers). |
| `PrimaryGroup` | Le nom du groupe principal, lorsque la base de données le contient. |
| `GroupType` | L'étendue et le type d'un groupe : `builtin`, `global`, `domain_local` ou `universal` (et `app_basic` ou `app_query`), puis `security` ou `distribution`. |
| `ServicePrincipalNames` | `servicePrincipalName`. N'importe quel utilisateur du domaine peut demander un ticket de service pour un compte utilisateur doté d'un SPN. |
| `Delegation` | `unconstrained` (`trusted_for_delegation`), `protocol_transition` (`trusted_to_auth_for_delegation`), `constrained` (`msDS-AllowedToDelegateTo` est défini) et `resource_based` (`msDS-AllowedToActOnBehalfOfOtherIdentity` est défini). |
| `AllowedToDelegateTo` | Les services de la délégation contrainte, tirés de `msDS-AllowedToDelegateTo`. |
| `AllowedToActOnBehalfOf` | Candidats directs à la délégation basée sur les ressources dans `msDS-AllowedToActOnBehalfOfOtherIdentity`, sous la forme `name (SID)` ou SID. Juntei vérifie le droit d’accès de contrôle et les refus directs applicables. Les groupes et les autorisations conditionnelles peuvent modifier l’accès effectif. |
| `Description` | `description`. |
| `HostName` | Le `dNSHostName` d'un ordinateur. |
| `OperatingSystem`, `OperatingSystemVersion` | Les attributs `operatingSystem` et `operatingSystemVersion` d'un ordinateur, tels que l'ordinateur les a écrits pour la dernière fois. |
| `Created` | `whenCreated` : quand l'objet a été créé, sur le contrôleur de domaine qui l'a créé (secondes entières). |
| `Changed` | `whenChanged` : quand ce contrôleur de domaine a écrit l'objet pour la dernière fois (secondes entières). |
| `PasswordLastSet` | `pwdLastSet`. Vide pour 0 : jamais défini, ou doit être changé à la prochaine ouverture de session. |
| `LastLogon` | `lastLogon` : la dernière ouverture de session traitée par ce contrôleur de domaine. Non répliqué. |
| `LastLogonTimestamp` | `lastLogonTimestamp` : une dernière ouverture de session répliquée, avec jusqu'à 14 jours de retard. |
| `BadPasswordTime` | `badPasswordTime` : le dernier mot de passe erroné essayé auprès de ce contrôleur de domaine. Non répliqué. |
| `AccountExpiration` | `accountExpires`, lorsqu'il s'agit d'une date. Vide pour 0 et pour « jamais » (0x7FFFFFFFFFFFFFFF). |
| `DeletionTime` | Quand l'objet a été supprimé : l'heure figurant dans les métadonnées de réplication de son attribut `isDeleted`, sur le contrôleur de domaine où il a été supprimé (secondes entières). |
| `LastKnownParent` | Le conteneur d'un objet supprimé avant sa suppression. |
| `MemberOf`, `MemberOfSID` | Les groupes dont le principal de sécurité est actuellement membre direct, par nom et par SID. Les noms prennent la forme `DOMAIN\name` pour les principaux du domaine et `BUILTIN\name` pour les groupes intégrés ; les identités bien connues portent le nom qu'affiche Windows. |
| `MemberOfAddedTime` | Pour chaque groupe de `MemberOf`, le dernier ajout de l'appartenance (les métadonnées de réplication de la valeur `member`). Vide pour une appartenance ajoutée avant la réplication des valeurs liées. |
| `RemovedFrom`, `RemovedFromSID` | Les groupes dont le principal de sécurité a été retiré et dont la base de données conserve encore les valeurs retirées. Une valeur désactivée (`link_deactivetime`), qu'aucun échantillon public ne contient, figure aussi ici. |
| `RemovedFromAddedTime` | Pour chaque groupe de `RemovedFrom`, le premier ajout de l'appartenance. |
| `RemovedFromTime` | Pour chaque groupe de `RemovedFrom`, le retrait de l'appartenance. Vide pour une valeur désactivée. |
| `Members`, `MemberSID` | Les membres directs actuels d'un groupe, par nom et par SID. Un membre d'un autre domaine ou une identité bien connue est stocké comme principal de sécurité étranger : Juntei le nomme d'après le compte de même SID lorsque la base de données en contient un (dans la copie partielle d'un catalogue global), d'après son nom bien connu, ou à défaut d'après son SID. |
| `PartialReplica` | `true` pour un principal de sécurité provenant de la copie partielle en lecture seule d'un autre domaine détenue par un catalogue global. |
| `SourceDC` | Le contrôleur de domaine auquel appartient cette base de données. |
| `SourceFile` | La base de données, relative au répertoire d'entrée. |
| `Problems` | Une valeur qui n'a pas pu être lue, par exemple un descripteur de sécurité de délégation ou des métadonnées de réplication endommagés. Ne les masquez pas. |

JSON et JSONL conservent les mêmes champs : `RID`, `UserAccountControl`, `AdminCount` et
`PrimaryGroupID` sont des nombres, `Deleted`, `Enabled` et `PartialReplica` des booléens, les listes des
tableaux, et les valeurs vides valent `null`.

## Secrets { #secrets }

Juntei exclut les colonnes de ces attributs de chaque table qu'il lit et les vide dans chaque ligne, avant de
décoder la moindre valeur : `unicodePwd`, `dBCSPwd`, `ntPwdHistory`, `lmPwdHistory`,
`supplementalCredentials`, `currentValue`, `priorValue`, `trustAuthIncoming`,
`trustAuthOutgoing`, `initialAuthIncoming`, `initialAuthOutgoing`, `pekList`,
`msDS-ExecuteScriptPassword`, `msDS-ManagedPassword`, `msFVE-RecoveryPassword`,
`msFVE-KeyPackage`, `msTPM-OwnerInformation`, `msTPM-OwnerInformationTemp`,
`msPKIDPAPIMasterKeys`, `msPKIAccountCredentials`, `userPassword`, `unixUserPassword` et les mots de
passe LAPS (`ms-Mcs-AdmPwd`, `msLAPS-Password`, `msLAPS-EncryptedPassword`,
`msLAPS-EncryptedPasswordHistory`, `msLAPS-EncryptedDSRMPassword` et
`msLAPS-EncryptedDSRMPasswordHistory`). Les tests vérifient qu'aucune de leurs valeurs n'atteint la sortie CSV,
JSON ou JSONL, ni le résumé.

## Analyse automatique { #automatic-parsing }

`auto-parse` exécute `parse-ese ntds` sur chaque ordinateur collecté qui contient un `ntds.dit` et enregistre
les données dans `LateralMovement/NTDS.csv` (ou `.json`/`.jsonl`), à côté des tables `GPO-<Table>` de
[`gpo-analysis`](../commands/gpo-analysis.md). Lorsque la ruche `SYSTEM` de l'ordinateur indique une base de
données sur un autre volume de la collecte, c'est cette base de données qui est lue. Avec les images VHDX et E01,
la base de données et ses journaux sont extraits avant l'analyse.

## Comportement dans la chronologie { #timeline-behavior }

`super-timeline` crée ces événements pour chaque principal de sécurité, avec son nom de compte comme utilisateur
(pour les comptes), son DN comme chemin, et son type, son domaine, son SID, ses indicateurs et sa délégation dans
les détails :

| Événement | Source |
|---|---|
| `<kind> created (whenCreated)` | `Created` |
| `Password last set (pwdLastSet)` | `PasswordLastSet` |
| `Last logon on this domain controller (lastLogon)` | `LastLogon` |
| `Last logon, replicated (lastLogonTimestamp, up to 14 days behind)` | `LastLogonTimestamp` |
| `Account expires (accountExpires)` | `AccountExpiration`, uniquement lorsqu'il s'agit d'une date |
| `<kind> deleted (isDeleted replication metadata)` | `DeletionTime` |
| `Added to group <group> (member value metadata)` | `MemberOfAddedTime` |
| `First added to group <group> (member value metadata)` | `RemovedFromAddedTime` |
| `Removed from group <group> (member value metadata)` | `RemovedFromTime` |

`Changed` et `BadPasswordTime` restent dans les enregistrements, mais ne produisent pas d'événement. Une date
d'expiration est une échéance configurée, pas un événement qui s'est produit.

## Stratégie d'investigation { #investigation-strategy }

1. Triez par `Created` et `DeletionTime` autour de l'incident : comptes créés puis supprimés par un intrus, et
   comptes d'ordinateur inattendus (par défaut, tout utilisateur du domaine peut en ajouter dix).
2. Lisez les heures d'appartenance des groupes privilégiés (Domain Admins, Enterprise Admins, Administrators,
   Backup Operators, DnsAdmins, etc.), à la fois `MemberOfAddedTime` et les colonnes `RemovedFrom` : une
   appartenance de courte durée ne laisse qu'une valeur retirée.
3. Vérifiez la délégation : `unconstrained` en dehors des contrôleurs de domaine, `protocol_transition`, et
   `AllowedToActOnBehalfOf` sur les ordinateurs, qu'un intrus peut définir pour prendre le contrôle d'un
   ordinateur.
4. Vérifiez les comptes utilisateur qui ont des `ServicePrincipalNames` (cibles du Kerberoasting),
   `dont_require_preauth` (AS-REP roasting), `password_not_required` ou `dont_expire_password`.
5. Comparez `LastLogon` entre les bases de données des contrôleurs de domaine, et confirmez les ouvertures de
   session avec leurs journaux d'événements Security (4624, 4768 et 4769).
6. Corrélez les modifications de comptes avec les événements 4720, 4726, 4728, 4732, 4756 et 4738 des
   contrôleurs de domaine, et avec [Stratégies de groupe dans Active Directory](group-policy-ad.md) pour les
   modifications de stratégie faites au même moment.

## Versions testées { #tested-versions }

Deux bases de données publiques figurent dans les tests : le contrôleur de domaine Windows Server 2012 R2 du
DFIR Artifact Museum (« dirty », avec son journal de transactions) et le contrôleur de domaine du laboratoire
GOAD issu des tests de dissect.database (Windows Server 2019, un catalogue global avec une copie partielle d'un
domaine enfant, trois approbations, des objets supprimés et une appartenance à un groupe retirée). Chaque colonne
de chaque principal de sécurité de ces deux bases, ainsi que des échantillons `large` et `fve` de
dissect.database (41 439 principaux de plus), correspond à une lecture indépendante faite avec dissect.database,
et le lecteur ESE d'impacket recoupe les lignes de `link_table`. Une base de données AD LDS et des copies
endommagées sont également testées. Consultez
[Validation des parseurs](../resources/validation.md#active-directory-accounts).

Aucune base de données publique ne contient de délégation contrainte ou basée sur les ressources, de compte de
service administré de groupe ni de compte avec une date d'expiration. Des tests unitaires les couvrent avec des
valeurs synthétiques.

## Plus de détails { #further-details }

- [Stratégies de groupe dans Active Directory](group-policy-ad.md) : les GPO de la même base de données
- [Rejeu des journaux ESE](../commands/ese-recover.md) : comment les journaux de transactions sont trouvés et rejoués
- [Comptes locaux SAM](sam.md) : comptes locaux des serveurs membres et des postes de travail
- [Microsoft : User-Account-Control attribute](https://learn.microsoft.com/en-us/windows/win32/adschema/a-useraccountcontrol)
- [Microsoft : \[MS-ADTS\] Active Directory Technical Specification](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-adts/d2435927-0999-4c62-8c6d-13ba31a52e1a)
- [Microsoft : \[MS-DRSR\] VALUE_META_DATA_EXT_V1](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-drsr/5c5dbe7f-a9d6-4f8b-ac41-5cfb5b0bb2a5)
- [Microsoft : Active Directory Recycle Bin](https://learn.microsoft.com/en-us/windows-server/identity/ad-ds/get-started/adac/active-directory-recycle-bin)
- [dissect.database](https://github.com/fox-it/dissect.database)
