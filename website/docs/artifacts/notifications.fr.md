# Notifications Windows (wpndatabase.db) { #windows-notifications-wpndatabasedb }

## Ce que la base de données enregistre { #what-the-database-records }

Les applications utilisent la plateforme de notifications push de Windows (Windows Push Notification Platform) pour
afficher des notifications toast, mettre à jour leurs vignettes du menu Démarrer et leurs badges, et recevoir des
notifications push brutes. Le service utilisateur de notifications Push Windows (`WpnUserService_<id>`) de chaque
utilisateur les conserve dans une base de données SQLite, `wpndatabase.db`, située dans le profil de l'utilisateur :

- `Notification` : une ligne par notification que Windows conserve, avec son type (`toast`, `tile`, `badge` ou
  `raw` ; `toastCondensed` marque un toast réduit à un espace réservé), la charge utile XML fournie par
  l'application (le titre et le texte qu'affichait un toast, son argument de lancement, ses images et ses boutons),
  le tag et le groupe que l'application lui a donnés, son heure d'arrivée et son heure d'expiration ;
- `NotificationHandler` : une ligne par application inscrite auprès de la plateforme (son identifiant
  d'application : un AppUserModelID, un nom de famille de package avec son application, ou le chemin d'un programme
  de bureau), avec son type et les dates de création et de dernière modification de la ligne ;
- `HandlerSettings` et `HandlerAssets` : les paramètres de notification et les ressources de chaque application ;
- `NotificationData` : des valeurs qu'une application a liées dans un toast, comme la valeur et le titre d'une
  barre de progression ;
- `WNSPushChannel` : les canaux push cloud que les applications ont ouverts auprès des services de notifications
  push Windows (WNS), avec leur URI et leurs dates ;
- `TimedNotification` (Windows 11) et `TransientTable` : des minuteurs et des détails de remise, généralement
  vides ;
- `Metadata` : le nombre de notifications de chaque type que Windows conserve par application.

Une notification reste dans la table jusqu'à son expiration, ou jusqu'à ce que l'utilisateur, l'application ou la
limite fixée pour l'application la supprime. Sur la VM de laboratoire, un toast expirait trois jours après son
arrivée, sauf si l'application fixait une autre date ; l'ignorer ou le supprimer effaçait sa ligne ; et au-delà de
20 toasts par application (`toast:maxCount`), Windows remplaçait les plus anciens par des lignes `toastCondensed`
qui conservent l'identifiant, le tag, le groupe et les dates, mais pas la charge utile. Remplacer un toast par un
autre ayant le même tag et le même groupe supprimait l'ancienne ligne et en écrivait une nouvelle, avec un nouvel
identifiant. Un toast planifié n'était écrit qu'au moment où Windows le remettait. Les vignettes et les badges des
applications de bureau non empaquetées n'étaient pas stockés.

<span class="evidence-strength">Meilleure conclusion :</span> Windows a reçu la notification de l'application à
l'heure d'arrivée, avec le texte et les actions que l'application lui a donnés. Sa présence ne montre pas que
l'utilisateur l'a vue, l'a lue ou y a donné suite, et le texte est celui que l'application a écrit.

## Emplacement et collecte { #location-and-collection }

```text
C:\Users\<user>\AppData\Local\Microsoft\Windows\Notifications\wpndatabase.db
C:\Users\<user>\AppData\Local\Microsoft\Windows\Notifications\wpndatabase.db-wal
C:\Users\<user>\AppData\Local\Microsoft\Windows\Notifications\wpndatabase.db-shm
```

La base de données est en mode journal à écriture anticipée (WAL) de SQLite, et le service la garde ouverte tant
que l'utilisateur a une session ouverte. Ses modifications les plus récentes ne se trouvent que dans
`wpndatabase.db-wal` jusqu'à ce que SQLite les recopie dans le fichier de base de données, ce qui se produit par
défaut dès que le journal contient environ 1 000 pages : sur la VM de laboratoire, tous les toasts d'une session
de test ne se trouvaient encore que dans le fichier `-wal`. Collectez toujours le fichier `-wal` situé à côté de la
base de données ; le fichier `-shm` n'est qu'un index du journal. Les dates du système de fichiers des fichiers
ouverts peuvent être en retard sur leur contenu : ne datez donc pas les notifications d'après elles. L'entrée par
répertoire et `auto-parse` lisent chaque `wpndatabase.db` à n'importe quelle profondeur, avec les fichiers situés à
côté ; utilisez `-f` pour une seule base de données.

Les premières builds de Windows 10 conservaient les notifications dans un autre fichier, `appdb.dat`, situé dans le
même dossier. Juntei ne le lit pas.

## Précautions d'analyse { #analyst-cautions }

- `ArrivalTime` est le moment où Windows a stocké la notification : sur la VM de laboratoire, il se situait entre
  les heures journalisées juste avant et juste après l'appel de l'application. Pour un toast planifié, c'est
  l'heure de remise.
- `ExpiryTime` est une échéance planifiée : l'`ExpirationTime` fixé par l'application, ou à défaut (sur la VM de
  laboratoire) trois jours après l'arrivée. Une date déjà passée au moment de la collecte signifie que Windows
  n'avait pas encore supprimé la ligne.
- `BootTime` est le démarrage pendant lequel la notification est arrivée (`BootId`, un FILETIME qui correspondait
  à l'heure de démarrage signalée par WMI sur la VM de laboratoire). `ExpiresOnReboot` est défini lorsque
  l'application a demandé que la notification quitte le centre de notifications au prochain redémarrage.
- Le `HandlerCreatedTime` d'un gestionnaire est le moment où l'application s'est inscrite pour la première fois
  auprès de la plateforme (sur la VM de laboratoire, le premier toast d'un nouvel identifiant d'application), et
  `HandlerModifiedTime` celui de la dernière modification de sa ligne. Ces dates sont écrites sous forme de texte,
  en UTC. Un gestionnaire survit à ses notifications : il peut donc montrer qu'une application a envoyé des
  notifications longtemps après leur disparition.
- Le titre, le corps et les images sont ce que l'application a placé dans la charge utile. Un identifiant
  d'application est choisi par le programme qui a déclenché la notification : n'importe quel programme peut
  déclencher des toasts sous l'identifiant de PowerShell ou sous un identifiant inventé, comme le font les données
  de test du laboratoire.
- `DisplayTimestamp` est une date que l'application a choisi d'afficher, pas le moment où la notification est
  arrivée. Une valeur sans fuseau horaire est conservée telle qu'elle est écrite.
- Les lignes `toastCondensed` n'ont pas de texte. Le toast complet qu'elles ont remplacé peut subsister sous la
  forme d'une ligne supprimée.
- Les notifications supprimées par l'utilisateur ou par l'application ne figurent pas dans la table. Les lignes
  supprimées qui subsistent dans l'espace libre ou dans des pages plus anciennes du fichier `-wal` sont récupérées
  avec le `Status` `Deleted`, un niveau de confiance et l'endroit où elles ont été trouvées. Leur confiance est
  généralement `Low` ; une structure qui a la forme d'une ligne mais ne contient aucune date valide le signale dans
  `Problems`. Les versions antérieures de lignes encore présentes (même identifiant et même type) ne sont pas
  écrites.
- Les clés de `HandlerSettings` ne sont pas documentées par Microsoft et sont conservées telles que stockées. Sur
  la VM de laboratoire, une nouvelle application de bureau avait `s:toast` et `s:banner` à 1.
- Les URI des canaux push contiennent des jetons d'accès au service cloud de l'application. Traitez-les comme des
  données sensibles.
- `DataVersion` est conservé tel que stocké. Sur la VM de laboratoire, Windows l'a réécrit sur chaque ligne après
  un toast contenant des données liées.

## Analyser avec Juntei { #parse-with-juntei }

```text
Usage: juntei parse-sqlite notifications <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Directory to search recursively for Windows notification databases
                         (wpndatabase.db)
  -f, --file <FILE>      File path to one wpndatabase.db (its -wal file next to it is read too)

Output:
  -o, --output <FILE>       Save every record to this file
  -t, --output-type <TYPE>  csv (default), json or jsonl
  -C, --clobber             Overwrite the output file when saving
```

```bash
juntei parse-sqlite notifications -d Users -o notifications.csv
juntei parse-sqlite notifications -f wpndatabase.db -t jsonl \
  | jq 'select(.RecordType == "Notification") | {ArrivalTime, AppID, Title, Body, Launch}'
```

CSV est le format de fichier par défaut. Avec `-t csv`, `-t json` ou `-t jsonl` sans `-o`, les enregistrements sont
écrits sur stdout. Sans aucune de ces options, seul un résumé s'affiche. Ajoutez `-C` pour écraser une sortie
existante. La sortie n'est jamais écrite par-dessus la base de données ni par-dessus son fichier `-wal` ou `-shm`,
même avec `-C`.

Juntei lit la base de données sans SQLite et sans la modifier, en appliquant les trames validées de son fichier
`-wal` comme le ferait SQLite. Il écrit un seul fichier avec une colonne `RecordType` :

- `Notification` : un enregistrement par ligne de `Notification`, avec l'identifiant d'application, le type et les
  dates de son gestionnaire, ainsi que ses valeurs `NotificationData` ;
- `Handler` : un enregistrement par ligne de `NotificationHandler`, y compris pour les applications sans
  notification, avec le nombre de ses notifications actuelles, ses paramètres et ses ressources ;
- `PushChannel` et `TimedNotification` : un enregistrement par ligne de ces tables, avec l'identifiant
  d'application du gestionnaire ;

puis les lignes supprimées récupérées. Les gestionnaires et les canaux sont peu nombreux, et les garder dans le
même fichier que les notifications réunit le contexte de chaque application dans une seule table ; filtrez sur
`RecordType` pour les séparer. Les tables et leurs colonnes sont trouvées par leur nom : les schémas de Windows 10
et de Windows 11 sont donc lus tous les deux ; les colonnes qu'il n'interprète pas conservent leurs valeurs dans
`OtherColumns`.

Le XML de la charge utile est lu sans sa déclaration de type de document, dans des limites de taille, de profondeur
et de nombre d'éléments. Le titre est le premier texte du premier élément binding qui contient du texte, et le
corps le reste du texte de cet élément ; un texte placé en attribution est conservé à part. Une vignette répète son
texte dans un élément binding par taille : seul le premier est donc lu, mais les modèles de tous sont listés. Une
charge utile mal formée conserve ce qui a été lu avant le dommage, avec une note dans `Problems`. Les notifications
brutes transportent les données propres à l'application, qui sont conservées telles que stockées et ne sont pas
lues comme du XML.

Le résumé compte les bases de données (et combien ont eu un fichier `-wal` appliqué), les utilisateurs, les
versions de schéma, les notifications par type, les applications ayant des notifications, les gestionnaires, les
canaux push, les lignes supprimées récupérées, la plage des heures d'arrivée, les enregistrements sans aucune date
et les problèmes. Une base de données dont le fichier `-wal` est manquant, illisible ou endommagé est signalée et
lue dans la mesure du possible. Un fichier nommé `wpndatabase.db` qui n'est pas une base de données de
notifications est signalé et ignoré ; les autres bases de données sont tout de même lues.

## Champs de sortie { #output-fields }

| Champ | Interprétation |
|---|---|
| `SourceFile` | La base de données lue, relative au répertoire d'entrée, ou son nom avec `-f`. |
| `User`, `UserSource` | L'utilisateur : le dossier de profil dans le chemin de la base de données (`ProfilePath`). Vide pour une base de données située hors d'un dossier de profil. |
| `RecordType` | `Notification`, `Handler`, `PushChannel` ou `TimedNotification`. |
| `Status` | `Live` désigne les lignes actuelles et `Deleted` les lignes supprimées récupérées. `Uncommitted` indique une transaction non validée et `InvalidWAL` une trame de journal invalide. Ces deux catégories restent dans l’export mais sont exclues du décompte des suppressions et de `super-timeline`. |
| `ArrivalTime`, `ExpiryTime` | L'arrivée de la notification et son expiration (UTC). |
| `NotificationType` | `toast`, `tile`, `badge`, `raw` ou `toastCondensed`, tel que stocké. |
| `AppID`, `HandlerType` | L'identifiant d'application et le type du gestionnaire : `app:desktop` (un programme de bureau ou un identifiant d'application qu'il a inscrit), `app:immersive` (une application empaquetée) ou `app:system` (un composant de Windows). |
| `Title`, `Body`, `Attribution` | Le texte de la charge utile : la première ligne ; les autres lignes, jointes par des sauts de ligne ; le texte placé en attribution. |
| `Launch`, `ActivationType`, `Scenario` | L'argument `launch` de l'élément racine (ce qu'un clic sur le toast ouvre ou transmet à l'application), `activationType` et `scenario` (comme `reminder`, `alarm` ou `incomingCall`). |
| `Template` | Le modèle de chaque élément binding, joints par `, ` : `ToastGeneric` pour la plupart des toasts, et les tailles d'une vignette, comme `TileSmall, TileMedium, TileWide`. |
| `ImageSources` | Le `src` de chaque image, joints par ` \| ` en CSV. |
| `Actions` | Le `Content`, les `Args` (ses `arguments`) et l'`ActivationType` de chaque bouton ou élément de menu ; `content (arguments)` joints par ` \| ` en CSV. |
| `BadgeValue` | La `value` d'un badge : un nombre ou un nom de glyphe. |
| `DisplayTimestamp` | Le `displayTimestamp` de la charge utile, en UTC, ou tel qu'il est écrit lorsqu'il n'a pas de fuseau horaire. |
| `Tag`, `Group` | Le tag et le groupe que l'application a donnés à la notification, tels que stockés. Une nouvelle notification ayant le même tag et le même groupe remplace l'ancienne. |
| `NotificationData` | Les valeurs liées aux `{placeholders}` de la charge utile, par clé. |
| `ExpiresOnReboot` | Indique si la notification est supprimée au prochain démarrage. |
| `BootTime` | `BootId` : le début du démarrage pendant lequel la notification est arrivée (UTC). |
| `HandlerCreatedTime`, `HandlerModifiedTime` | La création et la dernière modification de la ligne du gestionnaire (UTC). Sur les enregistrements de notification et de canal, elles décrivent le gestionnaire de l'enregistrement. |
| `NotificationCount` | Sur les enregistrements de gestionnaire : les notifications actuelles du gestionnaire. |
| `HandlerSettings`, `HandlerAssets` | Sur les enregistrements de gestionnaire : les lignes `HandlerSettings` et `HandlerAssets` du gestionnaire, par clé. |
| `WNSID`, `ParentID` | Le `WNSId` du gestionnaire (dans les échantillons, `NonImmersivePackage` pour un programme de bureau ; `System` ou un nom de package pour un composant de Windows ; vide pour les applications empaquetées) et `ParentId`. |
| `ChannelID`, `ChannelURI` | L'identifiant et l'URI d'un canal push. |
| `ChannelCreatedTime`, `ChannelExpiryTime` | L'ouverture du canal push et son expiration (UTC). |
| `URL` | L'`Url` d'une notification minutée. |
| `NotificationID`, `Order` | L'`Id` de la notification (conservé lorsque Windows la condense) et `Order`, la clé de la ligne (une nouvelle pour chaque nouvelle ligne). |
| `HandlerID` | Le `RecordId` du gestionnaire. |
| `ActivityID` | Le GUID `ActivityId` de la notification ; vide lorsqu'il ne contient que des zéros. |
| `PayloadType`, `DataVersion` | Tels que stockés. |
| `TransientTable` | Les lignes `TransientTable` de la notification, sous forme d'objets. |
| `Payload` | La charge utile telle que stockée : texte XML, texte UTF-16 décodé lorsqu'il commence par une marque d'ordre des octets, ou chiffres hexadécimaux pour les autres octets. |
| `OtherColumns` | Les colonnes de la ligne qui ne sont pas interprétées, avec leurs valeurs (par exemple `WNFEventName` et `ContainerSid` d'un gestionnaire, `DeviceVersion` d'un canal push, et `TimerEventId` et `WnfStateName` d'une notification minutée). |
| `Confidence`, `RecoveredFrom`, `LostColumns` | Pour une ligne récupérée : le degré de certitude de la correspondance avec sa table, l'endroit où son enregistrement a été trouvé (page, décalage, espace libre ou une ancienne trame `-wal`), et les colonnes dont les valeurs ont été perdues. |
| `Problems` | Valeurs qui n'ont pas pu être décodées, dates qui n'en sont pas, dommages de la charge utile, gestionnaires manquants et autres dommages. Ne les masquez pas. |

`ArrivalTime`, `ExpiryTime`, `BootTime` et les dates des canaux push sont stockés sous forme de FILETIME et écrits en
UTC avec leur précision de 100 nanosecondes. Les dates d'un gestionnaire sont stockées sous forme de texte que
SQLite écrit en UTC (`YYYY-MM-DD HH:MM:SS`). Zéro signifie non renseigné et donne un champ vide. Une valeur qui
n'est pas une date est omise de son champ et nommée dans `Problems`.

JSON et JSONL ont les mêmes champs dans le même ordre, avec des valeurs typées : les nombres restent des nombres,
`ExpiresOnReboot` vaut `true` ou `false` et les valeurs manquantes valent `null`. `ImageSources`, `Actions`,
`TransientTable` et `LostColumns` sont des listes, et `NotificationData`, `HandlerSettings`, `HandlerAssets` et
`OtherColumns` des objets dont les clés sont conservées telles que stockées.

## Comportement dans la chronologie { #timeline-behavior }

`auto-parse` enregistre les données dans `Communication/Notifications.csv` (ou `.json`/`.jsonl`) et les ajoute à la
chronologie combinée `-j`. `super-timeline` crée un événement par date renseignée :

| Enregistrement | Champ | Événement |
|---|---|---|
| `Notification` | `ArrivalTime` | `Windows notification arrived (<type>)` |
| `Notification` | `ExpiryTime` | `Windows notification expiration (<type>, scheduled removal)` |
| `Handler` | `HandlerCreatedTime` | `Windows notification handler created (app registered for notifications)` |
| `Handler` | `HandlerModifiedTime` | `Windows notification handler last modified` (seulement si elle diffère de la création) |
| `PushChannel` | `ChannelCreatedTime` | `Windows push notification channel created` |
| `PushChannel` | `ChannelExpiryTime` | `Windows push notification channel expiration (scheduled)` |

`<type>` est le type de notification. L'arrivée est `recorded_activity` ; la création et la dernière modification
d'un gestionnaire et la création d'un canal, `activity_metadata` ; les expirations, `configuration_metadata`, des dates planifiées
qui ne décrivent rien de ce qui s'est passé. Le chemin de l'événement est l'identifiant d'application. Les dates
d'un gestionnaire n'apparaissent qu'une fois, sur son propre enregistrement, et non sur chaque notification.
`BootTime` et `DisplayTimestamp` ne produisent aucun événement. Un enregistrement sans aucune date reste dans la
sortie analysée et est compté comme non daté.

## Stratégie d'investigation { #investigation-strategy }

1. Listez les enregistrements `Handler` : quelles applications étaient inscrites aux notifications, et depuis
   quand. Un programme de bureau inattendu ou un identifiant d'application qui semble inventé mérite un examen plus
   attentif.
2. Lisez les enregistrements `Notification` par `ArrivalTime` : aperçus de conversations et d'e-mails, alertes des
   produits de sécurité, notifications des navigateurs, rappels et arguments de lancement que les toasts auraient
   ouverts.
3. Examinez les lignes dont le `Status` vaut `Deleted` pour retrouver les notifications supprimées depuis, et les
   lignes `toastCondensed` pour repérer les applications qui ont envoyé beaucoup de toasts.
4. Comparez `ExpiryTime` à l'heure de la collecte : la table ne contient que les notifications qui n'avaient pas
   encore expiré ni été supprimées, et seulement les plus récentes de chaque application.
5. Corroborez avec les données propres aux applications, la table des notifications push de [SRUM](srum.md), les
   journaux d'événements et [Prefetch](prefetch.md) pour les programmes nommés dans `AppID`.

## Versions testées { #tested-versions }

Les tests utilisent la base de données publique de Windows 10 de Plaso (version de schéma 7) et des bases de
données créées pour eux. Deux d'entre elles rejouent les lignes que Windows 11 build 26300 (version de schéma 8) a
stockées sur une VM de laboratoire pour des toasts fictifs déclenchés depuis PowerShell sous trois identifiants
d'application : l'une avec les modifications encore dans le fichier `-wal`, l'autre après condensation,
suppressions et un point de contrôle. Des bases de données synthétiques contiennent tous les types de
notifications, des valeurs inhabituelles et des charges utiles endommagées, une transaction annulée, une table
minimale et la base de données d'un autre programme ; les tests endommagent aussi des pages, tronquent des fichiers
et cassent des journaux. Les résultats ont été vérifiés par rapport à une lecture indépendante avec le module
`sqlite3` de Python et ElementTree, par rapport à chaque état validé de chaque fichier `-wal` et aux valeurs de
test de Plaso, et, sur la VM de laboratoire, par rapport aux heures auxquelles les toasts ont été déclenchés et à
l'heure de démarrage.

## Plus de détails { #further-details }

- [Microsoft — Schémas des vignettes, toasts et badges](https://learn.microsoft.com/en-us/uwp/schemas/tiles/tiles-xml-schema-portal)
- [Microsoft — Schéma des toasts](https://learn.microsoft.com/en-us/uwp/schemas/tiles/toastschema/schema-root)
- [Microsoft — Schéma du contenu des notifications d'application](https://learn.microsoft.com/en-us/windows/apps/develop/notifications/app-notifications/app-notifications-schema)
- [Microsoft — Barre de progression et liaison de données des toasts](https://learn.microsoft.com/en-us/windows/apps/design/shell/tiles-and-notifications/toast-progress-bar)
- [Microsoft — ToastNotification.ExpirationTime](https://learn.microsoft.com/en-us/uwp/api/windows.ui.notifications.toastnotification.expirationtime)
- [Microsoft — Vue d'ensemble des services de notifications push Windows (WNS)](https://learn.microsoft.com/en-us/windows/apps/design/shell/tiles-and-notifications/windows-push-notification-services--wns--overview)
- [SQLite — journalisation à écriture anticipée](https://www.sqlite.org/wal.html)
- [Plaso — parseur des notifications push Windows](https://github.com/log2timeline/plaso/blob/main/plaso/parsers/sqlite_plugins/windows_push_notification.py)
- [Velociraptor — définition du service de notification de SQLiteHunter](https://github.com/Velocidex/SQLiteHunter/blob/master/definitions/Windows_Notification_Service.yaml)
- [Velociraptor — Windows.Forensics.NotificationsDatabase](https://github.com/Velocidex/velociraptor-docs/blob/master/content/exchange/artifacts/Windows.Forensics.NotificationsDatabase.yaml)
