# Chronologie Windows (ActivitiesCache.db) { #windows-timeline-activitiescachedb }

## Ce que la base de données enregistre { #what-the-database-records }

Windows 10 version 1803 a introduit la Chronologie (Timeline), l'historique des activités que l'Affichage des
tâches présentait sous les fenêtres ouvertes. Le service utilisateur de plateforme d'appareils connectés
(`CDPUserSvc`) enregistre des « activités » dans une base de données SQLite, `ActivitiesCache.db`, une par compte
qui ouvre une session sur l'ordinateur :

- une application, un fichier ou une page web ouverts (`ActivityType` 5, `Open`), avec le chemin et l'URI de
  contenu du document lorsque l'application les communique ;
- une application en cours d'utilisation, au premier plan (`ActivityType` 6, `AppInUse`), avec son début, sa fin et
  les secondes pendant lesquelles l'utilisateur y a été actif ;
- une copie ou un collage (`ActivityType` 16, `CopyPaste`) et, avec le presse-papiers cloud, le texte copié
  lui-même (`ActivityType` 10, `Clipboard`) ;
- des paramètres Windows qu'il y conserve (`ActivityType` 11, `Settings`), comme l'éclairage nocturne, le stylet et
  les paramètres rapides, dans une charge utile binaire.

La table `Activity` contient les activités. `ActivityOperation` contient les modifications en attente d'envoi vers
le cloud du compte : une ligne par insertion, mise à jour ou suppression en file d'attente. `Activity_PackageId`
liste les noms d'application sous lesquels chaque activité peut être retrouvée.

Lorsque « Envoyer mon historique des activités à Microsoft » était activé, les activités étaient envoyées et celles
des autres appareils du compte arrivaient dans cette base de données. Depuis juillet 2021, les nouvelles activités
des comptes Microsoft ne sont plus envoyées ; les comptes professionnels ou scolaires ont continué à se
synchroniser. Windows 11 n'a pas de vue Chronologie, et sa mise à jour de janvier 2024 (KB5034204) a supprimé
l'option d'envoi de l'historique des activités de Windows 11 22H2 et 23H2. Windows 11 écrit toujours la base de
données, avec des enregistrements moins nombreux et à durée de vie plus courte.

<span class="evidence-strength">Meilleure conclusion :</span> l'historique des activités du compte a enregistré
l'activité, avec l'application, le document et les heures enregistrés. Une activité synchronisée depuis un autre
appareil du même compte figure aussi dans la base de données : sa seule présence ne montre pas que quoi que ce soit
s'est exécuté sur l'ordinateur dont provient la base de données.

## Emplacement et collecte { #location-and-collection }

```text
C:\Users\<user>\AppData\Local\ConnectedDevicesPlatform\<account folder>\ActivitiesCache.db
C:\Users\<user>\AppData\Local\ConnectedDevicesPlatform\<account folder>\ActivitiesCache.db-wal
C:\Users\<user>\AppData\Local\ConnectedDevicesPlatform\<account folder>\ActivitiesCache.db-shm
```

Le dossier du compte nomme le compte : `L.<name>` pour un compte local, `AAD.<identifier>` pour un compte
professionnel ou scolaire (Microsoft Entra ID) et un identifiant pour un compte Microsoft. Un profil peut en
contenir plusieurs.

La base de données est en mode journal à écriture anticipée (WAL) de SQLite, et le service la garde ouverte tant
que l'utilisateur a une session ouverte. Ses modifications les plus récentes ne se trouvent que dans
`ActivitiesCache.db-wal` jusqu'à ce que SQLite les recopie dans le fichier de base de données, et sous Windows 11
le fichier lui-même peut n'être qu'une seule page vide, toutes les tables se trouvant dans le fichier `-wal`.
Collectez toujours le fichier `-wal` situé à côté de la base de données ; le fichier `-shm` n'est qu'un index du
journal et n'est pas nécessaire pour le lire. L'entrée par répertoire et `auto-parse` lisent chaque
`ActivitiesCache.db` à n'importe quelle profondeur, avec les fichiers situés à côté ; utilisez `-f` pour une seule
base de données.

## Précautions d'analyse { #analyst-cautions }

- Une activité synchronisée peut provenir d'un autre appareil du compte. `PlatformDeviceID` identifie l'appareil
  qui a enregistré une activité : sur un ordinateur qui ne s'est jamais synchronisé, toutes les activités portent
  la même valeur. Une date `CreatedInCloud` renseignée signifie que l'enregistrement est passé par le cloud du
  compte. `IsLocalOnly` à 1 marque une activité conservée sur cet appareil et jamais envoyée.
- Le `StartTime` d'une activité `Open` est le moment où l'application a signalé l'activité, généralement
  l'ouverture du fichier ou de la page. L'`EndTime` d'une activité `AppInUse` clôt une période au premier plan qui
  peut inclure de courtes pauses (le `MergedGap` de la charge utile, 600 secondes dans les échantillons).
  `ActiveDurationSeconds` compte les secondes pendant lesquelles l'utilisateur y a été actif et peut être plus
  court que `EndTime` moins `StartTime`.
- `LastModifiedTime` et `LastModifiedOnClient` indiquent quand l'enregistrement a été modifié pour la dernière
  fois, respectivement par le service et sur l'appareil qui l'a enregistré. Une activité d'utilisation est mise à
  jour tant qu'elle dure ; ces dates sont donc proches de sa fin, pas de son début.
- `ExpirationTime` est le moment où Windows supprime l'enregistrement. Il est généralement postérieur aux autres
  dates : 30 jours après l'activité pour les fichiers ouverts et les applications utilisées, 7 jours pour les
  copies et collages, des années pour les paramètres dans les échantillons. Les enregistrements expirés sont
  supprimés ; les fichiers ouverts et les applications utilisées couvrent donc environ les 30 derniers jours.
- Le shell enregistre chaque programme lancé et utilisé. Les fichiers et pages ouverts n'apparaissent que pour les
  applications qui les signalent, comme le Bloc-notes, Office et l'ancien Edge.
- Les activités `Clipboard` contiennent du texte copié, qui peut être un mot de passe ou d'autres données
  sensibles.
- `App` est l'identifiant de l'application tel qu'enregistré. Un chemin qui commence par le GUID d'un dossier connu
  (`{1AC14E77-…}\notepad.exe`) est résolu dans `AppPath` vers l'emplacement par défaut de ce dossier
  (`%windir%\system32\notepad.exe`) ; le dossier réel peut être différent.
- `ActivityStatus` à 3 et un `OperationType` 3 (`Deleted`) en attente enregistrent une suppression qui n'était pas
  encore terminée.
- Le fichier `-wal` conserve des versions plus anciennes des pages. Les lignes supprimées d'`Activity` et
  d'`ActivityOperation` qui y subsistent, ou dans l'espace libre, sont récupérées avec le `Status` `Deleted`, un
  niveau de confiance et l'endroit où elles ont été trouvées. Les versions antérieures d'activités encore présentes
  dans la table (une période d'utilisation avant qu'elle ne s'allonge) ne sont pas écrites. La confiance de la
  récupération est généralement `Low`, car les colonnes GUID contiennent des octets, ce que SQLite n'attend pas
  dans une colonne déclarée `GUID`.

## Analyser avec Juntei { #parse-with-juntei }

```text
Usage: juntei parse-sqlite activities-cache <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Directory to search recursively for Windows Timeline databases
                         (ActivitiesCache.db)
  -f, --file <FILE>      File path to one ActivitiesCache.db (its -wal file next to it is read too)

Output:
  -o, --output <FILE>       Save every record to this file
  -t, --output-type <TYPE>  csv (default), json or jsonl
  -C, --clobber             Overwrite the output file when saving
```

```bash
juntei parse-sqlite activities-cache -d Users -o timeline-activities.csv
juntei parse-sqlite activities-cache -f ActivitiesCache.db -t jsonl \
  | jq 'select(.ActivityTypeName == "Open") | {StartTime, App, DisplayText, Description}'
```

CSV est le format de fichier par défaut. Avec `-t csv`, `-t json` ou `-t jsonl` sans `-o`, les enregistrements sont
écrits sur stdout. Sans aucune de ces options, seul un résumé s'affiche. Ajoutez `-C` pour écraser une sortie
existante. La sortie n'est jamais écrite par-dessus la base de données ni par-dessus son fichier `-wal` ou `-shm`,
même avec `-C`.

Juntei lit la base de données sans SQLite et sans la modifier, en appliquant les trames validées de son fichier
`-wal` comme le ferait SQLite. Il écrit un enregistrement par ligne d'`Activity` et par ligne
d'`ActivityOperation`, avec les lignes `Activity_PackageId` de la même activité, puis les lignes supprimées
récupérées. Les tables et leurs colonnes sont trouvées par leur nom : les anciens schémas de Windows 10, avec moins
de colonnes, et les plus récents, avec davantage, sont donc lus ; les colonnes qu'il n'interprète pas conservent
leurs valeurs dans `OtherColumns`.

Le résumé compte les bases de données (et combien ont eu un fichier `-wal` appliqué), les comptes, les activités,
les opérations en attente et les lignes supprimées récupérées, les activités par type, les activités uniquement
locales, celles créées dans le cloud, les identifiants d'appareil, la plage des heures de début, les
enregistrements sans aucune date et les problèmes. Une base de données dont le fichier `-wal` est manquant,
illisible ou endommagé est signalée et lue dans la mesure du possible. Un fichier nommé `ActivitiesCache.db` qui
n'est pas une base de données de la Chronologie est signalé et ignoré ; les autres bases de données sont tout de
même lues.

## Champs de sortie { #output-fields }

| Champ | Interprétation |
|---|---|
| `SourceFile` | La base de données lue, relative au répertoire d'entrée, ou son nom avec `-f`. |
| `User`, `UserSource` | L'utilisateur : le dossier de profil dans le chemin de la base de données (`ProfilePath`), ou à défaut le nom dans un dossier de compte `L.<name>` (`AccountFolder`). |
| `AccountFolder` | Le dossier de `ConnectedDevicesPlatform` qui contient la base de données : `L.<name>`, `AAD.<identifier>` ou un identifiant de compte Microsoft. |
| `RecordType` | `Activity` ou `ActivityOperation` (une modification en attente d'envoi). |
| `Status` | `Live` désigne les lignes actuelles et `Deleted` les lignes supprimées récupérées. `Uncommitted` indique une transaction non validée et `InvalidWAL` une trame de journal invalide. Ces deux catégories restent dans l’export mais sont exclues du décompte des suppressions et de `super-timeline`. |
| `StartTime`, `EndTime` | Le début et la fin de l'activité (UTC). `EndTime` est vide lorsqu'il n'est pas renseigné. |
| `ActiveDurationSeconds` | L'`activeDurationSeconds` de la charge utile : les secondes pendant lesquelles l'utilisateur a été actif dans une application utilisée. |
| `ActivityType`, `ActivityTypeName` | Le numéro de type et, lorsqu'il est connu, son nom : 5 `Open`, 6 `AppInUse`, 10 `Clipboard`, 11 `Settings`, 16 `CopyPaste`. Les autres numéros n'ont pas de nom. |
| `App`, `AppPlatform` | L'application tirée d'`AppId` : la première entrée non vide par plateforme (`packageId`, `x_exe_path`, `windows_win32`, `windows_universal`, `alternateId`, puis toute autre), et cette plateforme. |
| `AppPath` | `App`, un GUID de dossier connu en tête étant résolu vers le chemin par défaut du dossier ; un chemin complet tel quel ; vide pour un nom d'application tel que `Microsoft.Windows.Explorer`. |
| `AppDisplayName`, `DisplayText`, `Description`, `ContentURI` | Les `appDisplayName`, `displayText`, `description` (souvent le chemin du document) et `contentUri` (le fichier ou la page, avec les identifiants de volume et d'objet pour un fichier) de la charge utile. |
| `PayloadType`, `UserTimezone` | Le `type` de la charge utile (`UserEngaged` pour une application utilisée) et `userTimezone`, le fuseau horaire configuré au moment de l'enregistrement. |
| `ClipboardText` | Le texte de `ClipboardPayload`, décodé du base64. |
| `Group`, `Tag` | `Group` (`Copy` ou `Paste` pour une copie ou un collage) et `Tag`, tels que stockés. |
| `ActivityStatus`, `ActivityStatusName` | 1 `Active`, 2 `Updated`, 3 `Deleted`, 4 `Ignored`. |
| `OperationType`, `OperationTypeName` | Pour une opération en attente, avec les mêmes noms : ce que fait l'envoi. |
| `OperationOrder` | La place d'une opération en attente dans la file d'envoi. SQLite réutilise les numéros une fois la file vide. |
| `IsLocalOnly` | 1 pour une activité conservée uniquement sur cet appareil. |
| `CreatedInCloud` | Le moment où le service cloud a créé l'enregistrement (UTC) ; vide pour un enregistrement qui n'est jamais passé par lui. |
| `PlatformDeviceID` | L'identifiant de l'appareil qui a enregistré l'activité. |
| `LastModifiedTime` | Le moment où le service a modifié l'enregistrement pour la dernière fois (UTC). |
| `LastModifiedOnClient`, `OriginalLastModifiedOnClient` | Le moment où l'enregistrement a été modifié pour la dernière fois sur l'appareil qui l'a enregistré, et la date antérieure du même type conservée avec lui (UTC). |
| `ExpirationTime`, `LocalExpirationTime` | Le moment où Windows supprime l'enregistrement, partout et sur cet appareil uniquement (UTC). |
| `CreatedTime`, `OperationExpirationTime` | Le moment où une opération en attente a été mise en file d'attente, et celui où elle expire (UTC). |
| `ID` | L'identifiant de l'activité, un GUID lu tel que Windows le stocke (les trois premiers groupes en little-endian). Les outils qui affichent les octets dans l'ordre du fichier montrent ces groupes inversés. |
| `ParentActivityID` | L'activité à laquelle celle-ci appartient, comme la période d'utilisation d'une copie ; vide s'il n'y en a pas. |
| `AppActivityID`, `GroupAppActivityID`, `MatchID`, `EnterpriseID` | Identifiants que l'application ou le service a donnés à l'activité, tels que stockés. |
| `PackageID-Hash` | `PackageIdHash`, un hachage de l'identité de l'application. |
| `Priority`, `ETag`, `UserActionState`, `IsRead` | Tels que stockés. `ETag` augmente à chaque modification de la base de données : les trous révèlent des lignes modifiées ou supprimées depuis. |
| `AppID` | Le JSON `AppId` tel que stocké. |
| `PackageIDs` | Les lignes `Activity_PackageId` de l'activité, sous la forme `platform: name`, jointes par ` \| ` en CSV. |
| `Payload`, `ClipboardPayload`, `OriginalPayload` | Les charges utiles telles que stockées (JSON, ou le texte base64 d'une activité de paramètres). |
| `OtherColumns` | Les colonnes de la ligne qui ne sont pas interprétées, avec leurs valeurs (par exemple `DdsDeviceId`, `CorrelationVector`, `ThrottleReleaseTime`). |
| `Confidence`, `RecoveredFrom`, `LostColumns` | Pour une ligne récupérée : le degré de certitude de la correspondance avec sa table, l'endroit où son enregistrement a été trouvé (page, décalage, espace libre ou une ancienne trame `-wal`), et les colonnes dont les valeurs ont été perdues. |
| `Problems` | Valeurs qui n'ont pas pu être décodées, dates qui n'en sont pas, et dommages. Ne les masquez pas. |

Les dates sont écrites telles que stockées : en secondes Unix, en UTC. Zéro signifie non renseigné et donne un
champ vide. Une valeur qui n'est pas une date (négative, ou trop grande pour être des secondes) est omise de son
champ et nommée dans `Problems`.

JSON et JSONL ont les mêmes champs dans le même ordre, avec des valeurs typées : les nombres restent des nombres et
les valeurs manquantes valent `null`. `PackageIDs` est une liste d'objets avec `Platform`, `PackageName` et
`ExpirationTime`, `OtherColumns` un objet et `LostColumns` une liste.

## Comportement dans la chronologie { #timeline-behavior }

`auto-parse` enregistre les données dans `ProcessExecution/ActivitiesCache.csv` (ou `.json`/`.jsonl`) et les ajoute
à la chronologie combinée `-j`. `super-timeline` crée un événement par date renseignée :

| Champ | Événement |
|---|---|
| `StartTime` | `Windows Timeline activity start (<type>)` |
| `EndTime` | `Windows Timeline activity end (<type>)` |
| `LastModifiedTime` | `Windows Timeline activity last modified` |
| `LastModifiedOnClient` | `Windows Timeline activity last modified on the client device` |
| `OriginalLastModifiedOnClient` | `Windows Timeline activity originally last modified on the client device` |
| `CreatedInCloud` | `Windows Timeline activity created in the cloud` |
| `ExpirationTime`, `LocalExpirationTime` | `Windows Timeline activity expiration (scheduled removal)`, `… local expiration (scheduled removal)` |
| `CreatedTime` | `Windows Timeline pending operation created` |
| `OperationExpirationTime` | `Windows Timeline pending operation expiration (scheduled removal)` |

`<type>` est le nom du type ou `type <number>`. Les dates d'activité d'une opération en attente sont libellées
`Windows Timeline pending operation: activity start (<type>)`, etc. Le début et la fin sont `recorded_activity` ;
les dates de modification et du cloud, `activity_metadata` ; les expirations, `configuration_metadata`, des dates
planifiées qui ne décrivent rien de ce qui s'est passé. Le chemin de l'événement est l'URI de contenu, sinon
l'application. Un enregistrement sans aucune date reste dans la sortie analysée et est compté comme non daté.

## Stratégie d'investigation { #investigation-strategy }

1. Vérifiez d'abord `AccountFolder` et `PlatformDeviceID` : comptez les identifiants d'appareil, et mettez de côté
   les activités des autres appareils et celles qui ont un `CreatedInCloud` avant de lire le reste comme une
   activité sur cet ordinateur.
2. Filtrez `ActivityTypeName` sur `Open` et lisez `Description` et `ContentURI` pour connaître les fichiers
   ouverts, avec l'application dans `App` ou `AppPath`.
3. Utilisez les périodes `AppInUse`, `ActiveDurationSeconds` et leur `EndTime` pour voir combien de temps un
   programme a été utilisé, puis rattachez le `ParentActivityID` des activités `CopyPaste` à la période à laquelle
   elles appartiennent.
4. Examinez les lignes dont le `Status` vaut `Deleted` et celles dont l'`ActivityStatusName` vaut `Deleted` : des
   activités retirées de la Chronologie ou par le service.
5. Corroborez avec [Prefetch](prefetch.md), [UserAssist](userassist.md), [Jump Lists](jump-lists.md), [LNK](lnk.md)
   et la `$MFT`. Les identifiants de volume et d'objet de l'URI de contenu peuvent être comparés aux identifiants
   d'objet qu'enregistrent les fichiers LNK.

## Versions testées { #tested-versions }

Les tests utilisent des bases de données publiques du DFIR Artifact Museum, dont les résultats ont été lus de
manière indépendante par le module `sqlite3` de Python, dissect.database et Plaso :

- Windows 10 (version de schéma 29) avec tout dans le fichier de base de données, et Windows 10 (version de
  schéma 28) avec la plupart des activités dans le fichier `-wal`.
- Windows 11 (version de schéma 29), dont le fichier de base de données est une page vide et dont toutes les tables
  se trouvent dans le fichier `-wal`.
- Des bases de données synthétiques : le schéma de Windows 10 1803, des opérations en attente, du texte du
  presse-papiers, des activités et opérations supprimées, des colonnes et types inconnus, et des fichiers
  endommagés, manquants et étrangers.

## Plus de détails { #further-details }

- [Microsoft — Historique des activités Windows et confidentialité](https://support.microsoft.com/en-us/windows/windows-activity-history-and-your-privacy-2b279964-44ec-8c2f-e0c2-6779b07d2cbd)
- [Microsoft — KNOWNFOLDERID](https://learn.microsoft.com/en-us/windows/win32/shell/knownfolderid)
- [SQLite — journalisation à écriture anticipée](https://www.sqlite.org/wal.html)
- [Plaso — parseur de la Chronologie Windows](https://github.com/log2timeline/plaso/blob/main/plaso/parsers/sqlite_plugins/windows_timeline.py)
- [Velociraptor — définition ActivitiesCache de SQLiteHunter](https://github.com/Velocidex/SQLiteHunter/blob/master/definitions/Windows_ActivitiesCache.yaml)
- [artifacts-kb — base de données ActivitiesCache](https://artifacts-kb.readthedocs.io/en/latest/sources/windows/ActivitiesCacheDatabase.html)
- [Salt4n6 — artefacts forensiques de la Chronologie de Windows 10](https://salt4n6.com/2018/05/03/windows-10-timeline-forensic-artefacts/)
- [kacos2000 — WindowsTimeline](https://github.com/kacos2000/WindowsTimeline)
