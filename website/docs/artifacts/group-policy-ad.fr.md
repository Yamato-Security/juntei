# Stratégies de groupe dans Active Directory { #group-policy-in-active-directory }

## Stockage des stratégies de groupe { #how-group-policy-is-stored }

Un objet de stratégie de groupe (GPO) comporte deux parties :

- le **conteneur de stratégie de groupe** (GPC), un objet `groupPolicyContainer` de la partition de domaine
  d'Active Directory, sous `CN=Policies,CN=System,<domain>`. Il contient le nom du GPO (son GUID), son nom
  d'affichage, son statut (`flags` : 1 désactive les paramètres utilisateur, 2 les paramètres ordinateur), sa
  version (`versionNumber` : la version utilisateur dans les 16 bits de poids fort, la version ordinateur dans les
  16 bits de poids faible), les extensions côté client dont chaque moitié a besoin (`gPCMachineExtensionNames`,
  `gPCUserExtensionNames`), son filtre WMI (`gPCWQLFilter`) et ses autorisations ;
- le **modèle de stratégie de groupe** (GPT), un dossier `Policies\{GUID}\` de SYSVOL, répliqué sur chaque
  contrôleur de domaine. Il contient `GPT.INI` (la même version) et les paramètres : `Registry.pol`, des scripts, le
  modèle de sécurité `GptTmpl.inf`, les fichiers XML des préférences de stratégie de groupe (Group Policy
  Preferences, GPP) et les packages d'installation de logiciels.

Un GPO n'a aucun effet tant qu'il n'est pas lié. L'attribut `gPLink` d'un domaine, d'une OU ou d'un site liste ses
GPO sous forme d'entrées `[LDAP://<GPO DN>;<options>]` : l'option 1 désactive un lien, l'option 2 l'applique
(enforced). La dernière entrée a l'ordre de lien 1, la priorité la plus élevée. `gPOptions` à 1 sur un conteneur
bloque l'héritage : les liens des conteneurs situés au-dessus ne s'appliquent plus, sauf ceux qui sont appliqués
(enforced). Un ordinateur ou un utilisateur se trouve dans l'étendue des liens de son domaine et de chaque OU située
au-dessus de lui ; le client de stratégie de groupe ne lit pas les liens des conteneurs `CN=` tels que `CN=Users` et
`CN=Computers`.

Un GPO dans l'étendue ne s'applique à un compte que si ses autorisations accordent à ce compte à la fois **Lecture**
(Read) et le droit étendu **Appliquer la stratégie de groupe** (Apply Group Policy), ce qui constitue le filtrage de
sécurité, et, s'il a un filtre WMI, si chaque requête du filtre renvoie un résultat sur l'ordinateur. Par défaut, Authenticated Users
dispose des deux droits, et Domain Admins, Enterprise Admins et SYSTEM peuvent modifier le GPO.

<span class="evidence-strength">Meilleure conclusion :</span> la base de données indique quels GPO existaient, comment
ils étaient liés, à qui ils pouvaient s'appliquer, qui pouvait les modifier et quand chaque attribut a changé pour la
dernière fois, à la date de la copie. Elle montre quels comptes se trouvaient dans l'étendue selon ces règles ; qu'un
GPO se soit réellement exécuté sur un ordinateur ressort des propres preuves de cet ordinateur.

## Ce que les ordinateurs enregistrent { #what-the-computers-record }

Chaque ordinateur enregistre le résultat de son dernier traitement de la stratégie de groupe dans sa ruche
`SOFTWARE`, sous `Microsoft\Windows\CurrentVersion\Group Policy` :

| Clé | Contenu |
|---|---|
| `State\Machine` et `State\<user SID>` | Le DN et le site du compte lors du dernier traitement, ainsi que le début et la fin de celui-ci (`Extension-List\{00000000-…}`) |
| `State\…\GPO-List\<n>` | Chaque GPO traité : son GUID, son nom d'affichage, sa version et son lien, et s'il a été refusé par le filtrage de sécurité (`AccessDenied`) ou par son filtre WMI (`WQLFilterPass`) |
| `History\{CSE}\<n>` et `Shadow\{CSE}\<n>` | Les GPO que chaque extension côté client a appliqués à l'ordinateur |
| `NTUSER.DAT` : `Software\Microsoft\Windows\CurrentVersion\Group Policy\History\{CSE}\<n>` | La même chose pour un utilisateur |

Le cache de stratégie de groupe (`C:\Windows\System32\GroupPolicy\DataStore\<n>\sysvol\<domain>\Policies\{GUID}\`)
conserve des copies des dossiers de GPO qu'un ordinateur a appliqués, et `C:\Windows\System32\GroupPolicy\` contient
la stratégie locale. Juntei les lit comme SYSVOL. Le
[guide des fichiers de stratégie de groupe et de l'état des stratégies dans le registre](group-policy.md) décrit
ces clés et ces fichiers ; `gpo-analysis` les lit avec les mêmes parseurs. L'équivalent dans les journaux
d'événements est le journal
`Microsoft-Windows-GroupPolicy/Operational` : les événements 5312 et 5313 listent les GPO appliqués et ceux qui ont
été filtrés, avec la raison, par exemple `Denied (WMI Filter)` ou `Denied (Security)`. Analysez-le avec
[Hayabusa](https://github.com/Yamato-Security/hayabusa) ; `gpo-analysis` ne lit pas les journaux d'événements.

## Emplacement et collecte { #location-and-collection }

```text
C:\Windows\NTDS\ntds.dit, edb.log, edbNNNNN.log, edb.chk
C:\Windows\Logs\edb*.log
C:\Windows\SYSVOL\domain\Policies\{GUID}\
C:\Windows\SYSVOL_DFSR\domain\Policies\{GUID}\
C:\Windows\System32\config\SOFTWARE
C:\Users\<user>\NTUSER.DAT
C:\Windows\System32\GroupPolicy\
```

Le dossier de la base de données peut être différent (son chemin figure dans la ruche `SYSTEM` du contrôleur de
domaine, sous `Services\NTDS\Parameters`). Collectez le dossier entier : la base de données est ouverte tant que le
contrôleur de domaine fonctionne, et ses modifications les plus récentes ne se trouvent que dans les journaux de
transactions jusqu'à ce qu'elles soient écrites dans la base. Collectez SYSVOL sur le même contrôleur de domaine et,
sur les autres ordinateurs, leurs ruches `SOFTWARE` et `NTUSER.DAT` avec leurs journaux de transactions ainsi que
leur dossier `System32\GroupPolicy`. Pour une copie dont les journaux n'ont pas été rejoués, consultez
[Une base de données « dirty »](../commands/gpo-analysis.md#a-dirty-database).

La même clé indique les dossiers des journaux de transactions (`Database log files path`) et du point de contrôle (`DSA Working Directory`), qui peuvent se trouver sur un autre volume. Collectez-les aussi. Si la collecte contient la ruche `SYSTEM`, Juntei y trouve les journaux.

## Lire les tables { #reading-the-tables }

### GPOs { #gpos }

- `Domain` est le domaine du GPO. `PartialReplica` marque la copie en lecture seule, détenue par un catalogue global,
  d'un GPO d'un autre domaine : elle est listée, mais ses compteurs et ses colonnes SYSVOL et hôtes restent vides
  (voir les limites d'interprétation de [gpo-analysis](../commands/gpo-analysis.md)).
- `Status`, `Flags`, `VersionNumber`, `UserVersion` et `ComputerVersion` tels qu'AD les stocke. Une moitié dont la
  version est 0 n'a aucun paramètre pour le client (`HalfEmpty` compte les comptes ainsi exclus).
- `MachineExtensions` et `UserExtensions` nomment les extensions côté client dont les moitiés ont besoin. Un client
  n'exécute normalement que celles-ci.
- `Created` et `Changed` sont `whenCreated` et `whenChanged`. `VersionChanged`, `FlagsChanged`,
  `PermissionsChanged`, `MachineExtensionsChanged`, `UserExtensionsChanged`,
  `WMI-FilterLinkChanged`, `FileSysPathChanged` et `NameChanged` sont la dernière modification de chaque attribut
  d'après les métadonnées de réplication ; `LastChangeDC` est le contrôleur de domaine qui a effectué la plus récente
  d'entre elles.
- `Links` compte les liens activés et `LinkedTo` liste chaque lien. `InScopeUsers` et `InScopeComputers` comptent
  les comptes situés sous les liens ; `AffectedUsers` et `AffectedComputers`, ceux auxquels le GPO s'applique.
  `DeniedBySecurityFiltering`, `NotGranted`, `HalfDisabled` et `HalfEmpty` comptent les autres ;
  `WMI-FilterPass`, `WMI-FilterFail` et `WMI-FilterUnknown`, les estimations du filtre WMI.
- Avec SYSVOL : `SysvolFolder`, `SysvolVersion` (avec ses moitiés) et `VersionMismatch` ; une version de
  `GPT.INI` différente de celle d'AD peut signifier que SYSVOL a été modifié sans les outils de stratégie de groupe.
  `UnregisteredExtensions` liste les extensions dont le contenu de SYSVOL a besoin mais qu'AD ne liste pas.
- Avec des ordinateurs collectés : `CacheVersions` (la version présente dans le cache de chaque ordinateur),
  `HostsApplied`, `HostsDenied`, `HostsNotListed` et `HostVersions` ; `HostVersionDiffers` compte les
  ordinateurs qui ont appliqué une version différente de celle d'AD, ce qui aide à dater une modification.
- `Tags` : `VersionMismatch`, `NoSysvolFolder`, `Unlinked`, `UnexpectedEditor`, `Deleted`,
  `HostVersionDiffers`, `InTransactionLog`, `UnregisteredExtension`, `VersionZeroWithSettings`,
  `PartialReplica`.

### Links { #links }

Une ligne par entrée `gPLink`, dans l'ordre de stockage (`Position`). `LinkOrder` est l'ordre qu'affiche la GPMC
(1 = la priorité la plus élevée, la dernière entrée). Viennent ensuite `LinkEnabled`, `Enforced`, `BlockInheritance`
(le `gPOptions` du conteneur) et `Applies`, qui indique si le client utilise le lien : les liens situés sur des
conteneurs supprimés ou sur des conteneurs `CN=`, les liens désactivés et les liens vers des GPO manquants ou
supprimés ne s'appliquent pas, et les liens de site ne peuvent pas être tranchés hors ligne. `DuplicateLink` marque
un GPO listé une nouvelle fois dans le même `gPLink` (seule sa première entrée compte). `PartialReplica` marque un
lien situé sur un conteneur de la copie d'un autre domaine détenue par un catalogue global, ou vers un GPO d'une
telle copie, qui n'est pas analysée ; un lien vers un GPO d'un domaine que la base de données ne contient pas a pour
cible `GPO of another domain`. `LinksChanged`, `LinksChangedOn` et `LinksVersion` décrivent la dernière
modification du `gPLink` du conteneur ; `BlockInheritanceChanged`, celle de son `gPOptions`.

### Permissions { #permissions }

Une ligne par entrée de la DACL, dans l'ordre, et une pour le propriétaire. `ApplyGroupPolicy` et `Read` indiquent
si l'entrée accorde les droits dont le filtrage de sécurité a besoin ; `CanEdit` et `EditRights`, si elle permet au
compte ou au groupe concerné de modifier le GPO (écriture, création, suppression, modification des autorisations ou
du propriétaire). `UnexpectedEditor` marque un éditeur autre que Domain Admins, Enterprise Admins, SYSTEM et
CREATOR OWNER, ou un propriétaire autre que ceux-ci, le groupe Administrators, Group Policy Creator Owners et ses
membres. Les entrées marquées `Inherit only` ne s'appliquent pas au GPO lui-même. Modifier les paramètres d'un GPO
nécessite aussi un accès en écriture à son dossier SYSVOL, que la base de données n'enregistre pas.

### Affected { #affected }

Une ligne par moitié de GPO et par compte : les paramètres ordinateur pour les ordinateurs, les paramètres
utilisateur pour les utilisateurs. `Status` vaut `Applies`, ou `Denied (Apply Group Policy)` ou `Denied (Read)`
lorsqu'une entrée de refus exclut le compte (les comptes auxquels les droits ne sont simplement pas accordés sont
seulement comptés). `Precedence` classe les GPO qui s'appliquent au compte (1 l'emporte en cas de conflit). `Link`,
`LinkOrder`, `LinkEnforced`, `Inheritance` et `AllLinks` indiquent comment le GPO atteint le compte ; `AllowedBy` et
`AllowedChain`, quel compte ou groupe accorde Appliquer la stratégie de groupe et par quels groupes, par exemple
`alice -> CORP\Helpdesk -> CORP\IT`. `WMI-FilterResult` vaut `Pass (estimated from AD)`,
`Fail (estimated from AD)`, `Unknown: <reason>` ou `No WMI filter`, et `WMI-FilterBasis` liste les valeurs
comparées. `HostEvidence` vaut `Confirmed applied`, `Denied on host (security filtering)`,
`Denied on host (WMI filter)`, `Disabled on host`, `Applied earlier (extension history only)`,
`Not in the host's applied list` ou `No host evidence`, avec `HostVersion` et `HostVersionStatus` par rapport à
`AD-Version`.

### Changes { #changes }

Une ligne par attribut d'un GPO, d'un conteneur qui le lie (`gPLink` et `gPOptions` uniquement) ou d'un filtre WMI.
`Version` compte les modifications de l'attribut (1 : jamais modifié depuis qu'il a été défini). `Changed` et
`OriginatingDC` indiquent quand et où la dernière modification a été faite. `InvocationState` vaut `retired`
lorsque le contrôleur de domaine a depuis reçu un nouvel ID d'invocation (après une restauration ou le retour à un
instantané de machine virtuelle), avec `InvocationRetiredTime`.

### Settings et Files { #settings-and-files }

`Settings` contient les enregistrements de `parse-file group-policy` pour chaque dossier de GPO, avec les mêmes
colonnes (voir [Fichiers de stratégie de groupe](group-policy.md#files)), précédées de `Host` (l'ordinateur d'un
cache ou d'une stratégie locale) et de `GPO` (le nom du GPO dans AD), et suivies de `Tags`. `RecordType` indique ce
qui a été lu : `Preference` (avec l'élément dans `Section` et, pour une tâche, `Command` et `Parameters`),
`Script`, `RegistryPolicy`, `SecurityTemplate`, `PolicyMetadata`, etc. `Changed` est l'heure de la dernière
modification d'un élément de préférence, en UTC selon MS-GPPREF. `Tags` nomment ce qu'est un paramètre
(`ImmediateTask`, `ScheduledTask`, `Script`, `LocalAdminChange`, `LocalAccount`, `LocalGroup`, `cpassword`,
`UserRight`, `GroupMembership`, `Service`, `FileCopy`, `Autostart`, `DefenderPolicy`, `FirewallPolicy`,
`CredentialSetting`, `RemoteDesktop`, `Loopback`, `Shortcut`, `DriveMap`) ; elles ne disent rien de l'intention.
`Files` liste chaque fichier des dossiers, avec `Source` (`SYSVOL`, `SYSVOL (DfsrPrivate copy)`,
`GP cache on <computer>` ou `Local policy on <computer>`), son SHA-256, les heures de la copie collectée et les
étiquettes `ExecutableOrScript` et `SoftwareInstallation` ; pour les heures NTFS propres aux fichiers, utilisez la
`$MFT` du volume.

### AppliedOnHosts, Orphans et les journaux de transactions { #appliedonhosts-orphans-and-the-transaction-logs }

`AppliedOnHosts` comporte une ligne par GPO figurant dans les listes d'un ordinateur, d'après les enregistrements de
`parse-registry group-policy` (`List` : `State`, `History`, `Shadow`, `DataStore`, `User History`), avec le
`Domain` du GPO, la version appliquée comparée à celle d'AD, le lien, le site de
l'ordinateur, l'heure de dernière écriture de la clé et les heures du dernier traitement. `InAD` vaut `Yes`,
`Deleted`, `No` ou, pour un GPO d'un domaine que la base de données ne contient pas entièrement,
`Other domain (not analyzed)`. `Orphans` liste, avec le `Domain` du GPO,
`SYSVOL folder without a GPO in ntds.dit`, `SYSVOL folder of a deleted GPO`, `GPO without a SYSVOL folder`,
`Link to a GPO that isn't in ntds.dit`, `Link to a deleted GPO`, `Applied on a host but not in ntds.dit` et
`In a host's Group Policy cache but not in ntds.dit`. Pour un GPO malveillant, une telle ligne peut être la seule
preuve. `TransactionLogHits` compte chaque GUID de GPO dans chaque journal de transactions, en UTF-16 et en ASCII ;
pour un GUID que `ntds.dit` ne contient pas, l'objet du GPO peut n'exister que dans le journal non rejoué.

## Précautions d'analyse { #analyst-cautions }

- Les tables reflètent la copie de la base de données. Les appartenances aux groupes supprimées, les liens
  antérieurs et les valeurs antérieures ont disparu ; les métadonnées de réplication ne conservent que la dernière
  modification de chaque attribut.
- L'horloge d'un contrôleur de domaine et le délai de réplication affectent toutes les heures de l'annuaire.
  `OriginatingDC` nomme le contrôleur de domaine sur lequel une modification a été faite, et non le compte qui l'a
  faite ; le journal d'événements Security le peut (événement 5136 lorsque l'audit des modifications de l'annuaire
  est activé).
- `Affected` estime l'étendue hors ligne. Les sites, le traitement par bouclage, le ciblage au niveau de l'élément et
  la plupart des filtres WMI ne peuvent pas être tranchés, et un ordinateur éteint ou hors ligne n'a rien appliqué.
- Les valeurs `cpassword` des GPP sont chiffrées avec une clé que Microsoft a publiée (MS14-025) : traitez toute
  ligne `cpassword` comme un identifiant exposé, quelle que soit sa date.
- Les GPO supprimés restent dans `CN=Deleted Objects` avec peu d'attributs jusqu'à leur purge ; leur dossier SYSVOL
  est généralement supprimé avec eux.
