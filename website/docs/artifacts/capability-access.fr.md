# Capability Access Manager (CapabilityAccessManager.db) { #capability-access-manager-capabilityaccessmanagerdb }

## Ce que les bases de données enregistrent { #what-the-databases-record }

Les paramètres de confidentialité de Windows déterminent quelles applications peuvent utiliser la caméra, le
microphone, la localisation et d'autres fonctionnalités sensibles. Le service Capability Access Manager (`camsvc`)
les fait appliquer et, dans les versions récentes de Windows 11, enregistre chaque utilisation dans une base de
données SQLite :

- **`CapabilityAccessManager.db`** conserve une ligne par utilisation d'une fonctionnalité : par une application
  empaquetée (`PackagedUsageHistory`, avec son nom de famille du package) ou par un programme de bureau
  (`NonPackagedUsageHistory`, avec son chemin, la description de son fichier et le SHA-1 du fichier), avec le SID
  de l'utilisateur et les heures de début et de fin. Elle conserve aussi les programmes qui ont demandé une
  fonctionnalité alors qu'elle était désactivée pour tout le monde (`NonPackagedGlobalPromptHistory`,
  `PackagedGlobalPromptHistory`) et les identifiants de fichier et de programme vus pour chaque chemin de programme
  (`NonPackagedIdentityRelationship`). Toutes les autres valeurs se trouvent dans des tables de correspondance
  (`Capabilities`, `BinaryFullPaths`, `Users`, `AppNames` et d'autres), et les lignes n'en contiennent que les
  identifiants.
- **`CapabilityConsentStorage.db`** conserve les paramètres de confidentialité : le commutateur de tout l'ordinateur
  (`SystemGlobal`), le commutateur de chaque utilisateur (`UserGlobal`), le commutateur de chaque utilisateur pour
  les applications de bureau (`ClassicGlobal`) et le réglage de chaque utilisateur pour chaque application
  empaquetée (`App`).

Sur une VM de laboratoire (Windows 11 build 26300), Windows n'a écrit une ligne d'utilisation qu'à la fin de
l'utilisation, à raison d'une ligne par utilisation : un programme qui a utilisé la localisation deux fois a obtenu
deux lignes. Une utilisation encore en cours au moment où la base de données a été copiée n'y figure pas.

<span class="evidence-strength">Meilleure conclusion :</span> le programme situé à ce chemin, ou l'application
empaquetée, a utilisé la fonctionnalité entre les heures de début et de fin, sous le SID de l'utilisateur. La ligne
ne dit pas ce que le programme a fait de la caméra, du microphone ou de la localisation, ni qui était devant le
clavier.

### Les clés ConsentStore du Registre { #the-registrys-consentstore-keys }

Les mêmes paramètres se trouvent dans le Registre, sous
`Software\Microsoft\Windows\CurrentVersion\CapabilityAccessManager\ConsentStore\<capability>` : dans `HKLM` pour
tout l'ordinateur, et dans le `NTUSER.DAT` de chaque utilisateur pour le commutateur de l'utilisateur, avec sa
sous-clé `NonPackaged` pour les applications de bureau et une sous-clé par famille de packages. Leur `Value` vaut
`Allow`, `Deny` ou `Prompt`, soit les valeurs 1, 2 et 3 de la base de données. Avant l'arrivée de la base de
données, Windows n'y conservait que la dernière utilisation de chaque application, sous forme de FILETIME dans les
valeurs `LastUsedTimeStart` et `LastUsedTimeStop` d'une sous-clé par famille de packages ou par chemin de programme
de bureau (`#` à la place de `\`).

`parse-sqlite capability-access` ne lit pas les clés `ConsentStore`. Lisez-les avec
[`parse-registry read`](registry.md) :

```bash
juntei parse-registry read -f NTUSER.DAT --key-regex 'CapabilityAccessManager\\ConsentStore' \
  --qword-as-filetime -o consentstore.csv
```

## Emplacement et collecte { #location-and-collection }

```text
C:\ProgramData\Microsoft\Windows\CapabilityAccessManager\CapabilityAccessManager.db
C:\ProgramData\Microsoft\Windows\CapabilityAccessManager\CapabilityAccessManager.db-wal
C:\ProgramData\Microsoft\Windows\CapabilityAccessManager\CapabilityAccessManager.db-shm
C:\ProgramData\Microsoft\Windows\CapabilityAccessManager\CapabilityConsentStorage.db
C:\ProgramData\Microsoft\Windows\CapabilityAccessManager\CapabilityConsentStorage.db-wal
C:\ProgramData\Microsoft\Windows\CapabilityAccessManager\CapabilityConsentStorage.db-shm
```

Une seule paire de bases de données contient tous les utilisateurs de l'ordinateur. Elles sont en mode journal à
écriture anticipée (WAL) de SQLite, et le service les garde ouvertes. Sur la VM de laboratoire, toutes les lignes
du test se trouvaient uniquement dans `CapabilityAccessManager.db-wal` : sans ce fichier, les tables de la base de
données étaient vides. Collectez toujours les fichiers `-wal` ; les fichiers `-shm` ne sont qu'un index du journal
et ne sont pas nécessaires. Comme le service garde les fichiers ouverts, copiez-les depuis un cliché instantané de
volume ou avec un collecteur capable de lire les fichiers verrouillés. L'entrée par répertoire et `auto-parse`
lisent les deux bases de données à n'importe quelle profondeur, avec les fichiers situés à côté ; utilisez `-f`
pour une seule base de données.

## Précautions d'analyse { #analyst-cautions }

- Les heures sont des FILETIME en UTC. `StartTime` est le début de l'utilisation et `StopTime` sa fin ;
  `DurationSeconds` en est la différence. Une fin antérieure au début est conservée et signalée dans `Problems`.
- Une ligne est écrite à la fin de l'utilisation. Un programme qui enregistrait encore au moment de la collecte n'a
  pas de ligne pour cette utilisation, et un programme qui s'est terminé brutalement peut ne pas en avoir non plus.
- `AccessBlocked` à 1 marque une utilisation que les paramètres ont bloquée : dans les tests, une telle ligne n'a
  qu'une heure de fin, et pas de durée.
- Une utilisation en tant que SYSTEM, comme celle d'un service, a un `UserSid` à 0 dans la base de données de la
  VM de laboratoire ; son enregistrement n'a donc pas de SID d'utilisateur. Le nom du service figure dans
  `ServiceName` lorsque Windows l'a écrit. Les SID connus sont nommés dans `User` ; le SID d'un compte local ou de
  domaine n'est pas résolu en nom, car la base de données n'en contient pas.
- `AppName` est la description de fichier du programme, telle que Windows l'a lue dans le fichier ; elle peut être
  modifiée dans un fichier renommé ou falsifié. `SHA1` (tiré de `FileID`) identifie le fichier qui s'est exécuté.
- Une ligne de demande globale signifie que le programme a demandé l'accès alors que la fonctionnalité était
  désactivée pour tout le monde. Sur la VM de laboratoire, une demande faite alors que la localisation était
  désactivée pour tout l'ordinateur a écrit une ligne sans `ShownTime` : aucune invite n'a été affichée.
- Refuser l'accès aux applications de bureau n'a pas empêché un programme de le demander : sur la VM de
  laboratoire, la demande n'a écrit que les chaînes du programme dans les tables de correspondance, sans ligne
  d'utilisation ni de demande.
- `Label`, `Context`, `AccessGUID` et `ProgramID` sont conservés tels que stockés. Leur signification n'est pas
  documentée ; ils valaient 0 pour les utilisations de la VM de laboratoire. `ProgramID` a la forme des
  identifiants de programme d'Amcache.
- Les tables dont le nom se termine par `WithConsentID` et `ShowGlobalPrompts` étaient vides sur la VM de
  laboratoire : leurs valeurs sont conservées sous forme de nombres, sans portée ni nom de paramètre.
- Le fichier `-wal` conserve des versions plus anciennes des pages. Les lignes supprimées qui y subsistent, ou dans
  l'espace libre, sont récupérées avec le `Status` `Deleted`, un niveau de confiance et l'endroit où elles ont été
  trouvées. Les versions antérieures de lignes encore présentes dans les tables, comme un paramètre avant sa
  modification, ne sont pas écrites. Les enregistrements récupérés par carving (reconstruits d'après la structure
  de la table) dont la table ne peut pas contenir les valeurs sont écartés et comptés dans les problèmes de la base
  de données.

## Analyser avec Juntei { #parse-with-juntei }

```text
Usage: juntei parse-sqlite capability-access <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Directory to search recursively for CapabilityAccessManager.db and
                         CapabilityConsentStorage.db
  -f, --file <FILE>      File path to one of the databases (its -wal file next to it is read too)

Output:
  -o, --output <FILE>       Save every record to this file
  -t, --output-type <TYPE>  csv (default), json or jsonl
  -C, --clobber             Overwrite the output file when saving
```

```bash
juntei parse-sqlite capability-access -d CapabilityAccessManager -o capability-access.csv
juntei parse-sqlite capability-access -f CapabilityAccessManager.db -t jsonl \
  | jq 'select(.RecordType == "Usage") | {StartTime, StopTime, Capability, BinaryPath, PackageFamilyName, UserSID}'
```

CSV est le format de fichier par défaut. Avec `-t csv`, `-t json` ou `-t jsonl` sans `-o`, les enregistrements sont
écrits sur stdout. Sans aucune de ces options, seul un résumé s'affiche. Ajoutez `-C` pour écraser une sortie
existante. La sortie n'est jamais écrite par-dessus les bases de données ni par-dessus leurs fichiers `-wal` ou
`-shm`, même avec `-C`.

Juntei lit les bases de données sans SQLite et sans les modifier, en appliquant les trames validées de chaque
fichier `-wal` comme le ferait SQLite. Il écrit un enregistrement par ligne d'utilisation, de demande et d'identité
et par paramètre, chaque identifiant étant remplacé par la valeur de sa table de correspondance, puis les lignes
supprimées récupérées. Les tables et les colonnes sont trouvées par leur nom : l'ancien schéma (sans les colonnes
`Context` et `BinaryName` ni les tables `PackagedGlobalPromptHistory` et `BinaryNames`) est donc lu lui aussi ;
les colonnes qu'il n'interprète pas conservent leurs valeurs dans `OtherColumns`.

Le résumé compte les bases de données (et combien ont eu un fichier `-wal` appliqué), les utilisations, les
utilisations par fonctionnalité, les applications et programmes, les SID d'utilisateur, les utilisations bloquées,
la plage des heures d'utilisation, les lignes de demande et d'identité, les paramètres, les lignes supprimées
récupérées, les lignes issues de trames de journal non validées ou invalides et les problèmes. Une base de données
dont le fichier `-wal` est manquant, illisible ou endommagé est signalée et lue dans la mesure du possible. Un
fichier qui porte l'un de ces noms sans être l'une de ces bases de données est signalé et ignoré ; les autres sont
tout de même lus.

## Champs de sortie { #output-fields }

| Champ | Interprétation |
|---|---|
| `SourceFile` | La base de données lue, relative au répertoire d'entrée, ou son nom avec `-f`. |
| `RecordType` | `Usage` (une utilisation d'une fonctionnalité), `GlobalPrompt` (une demande alors que la fonctionnalité était désactivée pour tout le monde), `Identity` (les identifiants de fichier et de programme d'un chemin de programme) ou `Consent` (un paramètre de confidentialité). |
| `Table` | La table qui contient la ligne. |
| `Status` | `Live` désigne les lignes actuelles et `Deleted` les lignes supprimées récupérées. `Uncommitted` indique une transaction non validée et `InvalidWAL` une trame de journal invalide. Ces deux catégories restent dans l’export mais sont exclues du décompte des suppressions et de `super-timeline`. |
| `StartTime`, `StopTime` | Le début et la fin de l'utilisation (UTC), tirés de `LastUsedTimeStart` et `LastUsedTimeStop`. Vides lorsqu'ils valent 0. |
| `DurationSeconds` | `StopTime` moins `StartTime`, en secondes, lorsque les deux sont renseignés et que la fin n'est pas antérieure au début. |
| `ShownTime` | Le `ShownTime` d'une ligne de demande (UTC) : le moment où l'invite a été affichée. Vide lorsqu'il vaut 0 (aucune invite n'a été affichée). |
| `LastObservedTime` | Le `LastObservedTime` d'une ligne d'identité (UTC). |
| `Capability` | La fonctionnalité, telle que Windows la nomme : `webcam`, `microphone`, `location`, `humanPresence`, `systemAIModels` et d'autres. |
| `AppType` | `Packaged` (une application empaquetée) ou `NonPackaged` (un programme de bureau). |
| `PackageFamilyName` | Le nom de famille du package d'une application empaquetée. |
| `BinaryPath`, `BinaryName` | Le chemin complet d'un programme de bureau ; le nom de fichier du programme dans une ligne de demande. |
| `AppName` | Le nom de l'application : la description de fichier d'un programme de bureau, le nom d'affichage d'une application empaquetée. |
| `ServiceName` | Le service qui a utilisé la fonctionnalité, lorsque Windows l'a écrit. |
| `UserSID`, `User`, `UserSource` | Le SID de l'utilisateur, tel que stocké. `User` nomme uniquement les SID connus (`UserSource` `WellKnownSID`) ; vide pour tout autre SID. |
| `AccessBlocked` | 1 lorsque les paramètres ont bloqué l'utilisation, 0 sinon. |
| `Scope`, `Setting`, `SettingValue` | La portée d'un paramètre (`System`, `User`, `DesktopApps` pour toutes les applications de bureau de l'utilisateur, `App` pour une application empaquetée), son nom (`Allow`, `Deny`, `Prompt`) et son numéro. Les autres numéros n'ont pas de nom. |
| `ConsentID` | L'identifiant de consentement d'une ligne des tables `WithConsentID`. |
| `FileID`, `SHA1` | L'identifiant du fichier du programme (`0000` suivi du SHA-1 du fichier) et ce SHA-1. |
| `ProgramID`, `AccessGUID`, `Label`, `Context` | Tels que stockés ; vides lorsqu'ils valent 0 pour les colonnes d'identifiants. |
| `RowID` | L'identifiant de la ligne dans sa table. Les tables des paramètres n'ont pas d'identifiant de ligne. |
| `OtherColumns` | Les colonnes de la ligne qui ne sont pas interprétées, avec leurs valeurs. |
| `Confidence`, `RecoveredFrom`, `LostColumns` | Pour une ligne récupérée : le degré de certitude de la correspondance avec sa table, l'endroit où son enregistrement a été trouvé (page, décalage, espace libre ou une ancienne trame `-wal`), et les colonnes dont les valeurs ont été perdues. |
| `Problems` | Identifiants absents de leur table de correspondance, heures qui n'en sont pas, fin antérieure au début, et dommages. Ne les masquez pas. |

Une heure qui n'est pas un FILETIME postérieur à 1980 est omise de son champ et nommée dans `Problems`. JSON et
JSONL ont les mêmes champs dans le même ordre, avec des valeurs typées : les nombres restent des nombres et les
valeurs manquantes valent `null`. `OtherColumns` est un objet et `LostColumns` une liste.

## Comportement dans la chronologie { #timeline-behavior }

`auto-parse` enregistre les données dans `ProcessExecution/CapabilityAccess.csv` (ou `.json`/`.jsonl`) et les
ajoute à la chronologie combinée `-j`. `super-timeline` crée un événement par heure d'une utilisation :

| Champ | Événement |
|---|---|
| `StartTime` | `Capability use started (<capability>)` |
| `StopTime` | `Capability use stopped (<capability>)` |

Les deux sont `recorded_activity`. Le chemin de l'événement est le chemin du programme, sinon le nom de famille du
package, et son utilisateur le nom connu, sinon le SID. Les enregistrements de demande, d'identité et de paramètre
restent uniquement dans la sortie analysée.

## Stratégie d'investigation { #investigation-strategy }

1. Filtrez `RecordType` sur `Usage` et triez par `StartTime` : quels programmes ont utilisé la caméra, le
   microphone ou la localisation pendant l'incident, pendant combien de temps et sous quel SID.
2. Recherchez des programmes de bureau dans des dossiers inhabituels (`Users\<name>\AppData`, `ProgramData`,
   `Temp`) et des outils d'accès à distance qui utilisent le microphone ou la caméra. Comparez `SHA1` à Amcache et
   à des fichiers connus.
3. Lisez les enregistrements `Consent` pour connaître les paramètres au moment de la collecte, et les
   enregistrements `GlobalPrompt` pour repérer les programmes qui ont demandé l'accès alors qu'il était désactivé.
4. Examinez les lignes dont le `Status` vaut `Deleted` : des utilisations plus anciennes que Windows a retirées des
   tables.
5. Corroborez avec [Prefetch](prefetch.md), [BAM](bam.md), [Amcache](amcache.md), [SRUM](srum.md) et les
   événements de création de processus.

## Versions testées { #tested-versions }

- Les bases de données d'une VM de laboratoire sous Windows 11 build 26300 (versions de schéma 1538 et 257) :
  utilisations de la localisation par PowerShell et par un programme de test, en tant qu'utilisateur et en tant que
  SYSTEM, une demande alors que la localisation était désactivée, et 14 paramètres vérifiés par rapport aux clés
  `ConsentStore` du Registre. Les lignes sont reconstruites dans les définitions de tables de la VM, toutes dans les
  fichiers `-wal` comme sur la VM.
- Des bases de données synthétiques : chaque table, des applications empaquetées, des références qui ne pointent
  vers rien, une utilisation bloquée, l'utilisation d'un service, des lignes supprimées et non validées, l'ancien
  schéma (1537), et des fichiers endommagés, manquants et étrangers.
- La base de données de test de dissect.target (utilisations par Edge et par l'Enregistreur vocal), utilisée
  localement : les valeurs correspondent à son test.

Les résultats ont été comparés à une lecture indépendante faite avec le module `sqlite3` de Python. Voir
[Validation](../resources/validation.md#capability-access-manager).

## Plus de détails { #further-details }

- [Microsoft — Policy CSP : Privacy (les paramètres d'accès des applications par fonctionnalité)](https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-privacy)
- [SQLite — journalisation à écriture anticipée](https://www.sqlite.org/wal.html)
- [dissect.target — plugin Capability Access Manager](https://github.com/fox-it/dissect.target/blob/main/dissect/target/plugins/os/windows/cam.py)
