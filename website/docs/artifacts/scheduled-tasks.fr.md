# Fichiers des tâches planifiées { #scheduled-task-files }

## Ce que les fichiers enregistrent { #what-the-files-record }

Le Planificateur de tâches 2.0 (Windows Vista et versions ultérieures) conserve chaque tâche inscrite sous la forme
d'un fichier XML sous `C:\Windows\System32\Tasks`. Le fichier porte le nom de la tâche, sans extension, dans des
dossiers qui reproduisent ceux de la tâche : `\Microsoft\Windows\Defrag\ScheduledDefrag` correspond à
`Tasks\Microsoft\Windows\Defrag\ScheduledDefrag`. Les fichiers sont en UTF-16LE avec une marque d'ordre des octets.
`schtasks /query /xml` et la console du Planificateur de tâches exportent le même XML.

Chaque fichier suit le schéma du Planificateur de tâches de Microsoft :

- **`RegistrationInfo`** : l'URI de la tâche (son nom), l'auteur, la description, la date d'inscription, la source,
  la version, la documentation et le descripteur de sécurité.
- **`Triggers`** : quand la tâche démarre : à une heure donnée, selon une planification quotidienne, hebdomadaire ou
  mensuelle, au démarrage, à l'ouverture de session, en période d'inactivité, sur un événement d'un journal
  d'événements, lors de son inscription, lors d'un changement de session (connexion, déconnexion, verrouillage ou
  déverrouillage) et, dans des tâches intégrées de Windows 8 et versions ultérieures, lors d'un changement d'état WNF.
  Chaque déclencheur peut avoir des limites de début et de fin (le moment où il devient actif et celui où il expire),
  une répétition, des délais et une limite de durée.
- **`Principals`** : le compte sous lequel la tâche s'exécute (un utilisateur ou un groupe), son type d'ouverture de
  session et son niveau d'exécution.
- **`Settings`** : si la tâche est activée et masquée, sa limite de durée, ses paramètres d'inactivité, de réseau,
  d'alimentation et de redémarrage, entre autres.
- **`Actions`** : ce qu'elle exécute : des programmes avec leurs arguments et un répertoire de travail, des
  gestionnaires COM (un identifiant de classe et des données) et, sur les anciens systèmes, des e-mails et des boîtes
  de message.

Windows Vista et les versions ultérieures écrivent aussi un fichier binaire `.job` dans `C:\Windows\Tasks`, en plus du
XML de la tâche, pour chaque tâche inscrite par l'interface plus ancienne du Planificateur de tâches 1.0 : par
`at.exe` ou par un programme qui utilise cette ancienne interface, comme un ancien programme d'installation ou certains
programmes de mise à jour. Le fichier porte le nom de la tâche : `At1.job` correspond à la tâche `\At1`. La
spécification du format compte les versions de produit de Windows Vista, 7, 8, 8.1 et 10 parmi celles qui l'écrivent.
La section 2.4 de
[MS-TSCH](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-tsch/96446df7-7683-40e0-a713-b01933b93b18)
de Microsoft décrit le format :

- **Une section de longueur fixe** (68 octets) : la version de Windows qui a écrit le fichier (la version de produit),
  la version du format de fichier, l'UUID de la tâche, les décalages de ses chaînes et de ses déclencheurs, les
  paramètres de nouvelle tentative et d'inactivité, la priorité, la durée d'exécution maximale, ainsi que le code de
  sortie, l'état et l'heure de la **dernière exécution**.
- **Une section de longueur variable** : le nombre d'instances en cours d'exécution, le programme (le nom de
  l'application), ses paramètres et son répertoire de travail, l'auteur, un commentaire, des données stockées par le
  programme qui a créé la tâche, des données réservées (la dernière erreur de démarrage), les déclencheurs et une
  signature de tâche facultative. Les déclencheurs démarrent la tâche une fois, chaque jour, chaque semaine, chaque
  mois à certaines dates ou certains jours de la semaine, en période d'inactivité, au démarrage ou à l'ouverture de
  session, à partir d'une date et d'une heure de début, avec une date de fin, une durée et un intervalle de répétition
  facultatifs.

<span class="evidence-strength">Meilleure conclusion :</span> une tâche ayant cette définition a été inscrite sur
l'ordinateur : ces actions s'exécutent sous ce compte lorsque ces déclencheurs se produisent. Le XML de la tâche ne
montre pas si la tâche s'est exécutée, ni quand. Un fichier `.job` qui a une dernière heure d'exécution montre que le
service Planificateur de tâches a démarré la tâche pour la dernière fois à cette heure locale, avec cet état et ce code
de sortie ; les exécutions antérieures ne sont pas conservées.

## Emplacement et collecte { #location-and-collection }

```text
C:\Windows\System32\Tasks\<folder>\<task name>
C:\Windows\Tasks\<task name>.job
```

Collectez toute l'arborescence `System32\Tasks` et les fichiers `.job` de `Windows\Tasks` avec la ruche `SOFTWARE`
(sa clé `TaskCache` contient le côté Registre de chaque tâche et ses dernières heures d'exécution) et le journal
d'événements `Microsoft-Windows-TaskScheduler/Operational`. L'entrée par répertoire et `auto-parse` lisent tous les
fichiers situés sous chaque dossier `Windows\System32\Tasks` et les fichiers `.job` situés directement dans chaque
dossier `Windows\Tasks`. `SA.DAT` (le fichier d'état du service) et `desktop.ini` dans `Windows\Tasks` ne sont pas
des fichiers de tâches.
Lorsque le dossier de `-d` s'appelle lui-même `Tasks` (un dossier `Tasks` copié), tous les fichiers qu'il contient
sont lus et les noms des tâches partent de ce dossier ; les fichiers `.job` situés directement dans ce dossier sont lus
comme des fichiers `.job`. `-f` lit un seul fichier de tâche, fichier `.job` ou fichier XML exporté, où qu'il se
trouve ; hors d'un dossier `Tasks`, une tâche est nommée d'après son URI, et un fichier `.job` d'après son nom de
fichier sans `.job` (`\At1`). Chaque fichier est lu selon son contenu : un XML de tâche enregistré sous un nom `.job`
est lu comme du XML, et un fichier `.job` portant un autre nom, comme un fichier `.job`.

## Précautions d'analyse { #analyst-cautions }

- **La date d'inscription est celle qu'a écrite le programme qui a inscrit la tâche.** `RegistrationInfo/Date`
  provient du XML, et non du système de fichiers. La console et `schtasks /create` écrivent normalement l'heure de
  l'inscription, mais un programme d'installation ou l'outil d'un attaquant peut l'omettre ou écrire n'importe quelle
  valeur, et les tâches intégrées portent souvent des dates anciennes (2005 à 2010), de l'époque où Microsoft les a
  écrites.
- **La plupart des heures n'ont pas de décalage.** La date d'inscription et les limites des déclencheurs sont écrites
  sous forme de dates XML. Sans décalage, elles sont à l'heure locale de l'ordinateur ; `Z` signifie UTC, et certaines
  ont un décalage comme `-08:00`. Juntei conserve chaque valeur telle qu'elle est écrite et indique sa référence dans
  `RegistrationTimeZone` et, pour chaque limite, dans `StartBoundaryTimeZone` ou `EndBoundaryTimeZone` (`Local`,
  `UTC` ou le décalage).
- **Un déclencheur est une planification, pas une exécution.** Une limite de début est le moment où un déclencheur
  devient actif, et elle peut se situer bien avant ou bien après l'inscription de la tâche. Elle ne montre pas que la
  tâche s'est exécutée. La dernière heure d'exécution et son résultat se trouvent dans [TaskCache](taskcache.md) ; le
  journal du Planificateur de tâches enregistre chaque exécution (événements 100, 102, 200 et 201).
- **Le fichier et le Registre peuvent diverger.** Le Planificateur de tâches conserve une copie de chaque tâche dans
  `TaskCache`. Après une altération, une inscription incomplète ou des dommages, une tâche peut se trouver dans l'un et
  pas dans l'autre, ou avoir des actions différentes dans chacun. Comparez les deux : les lignes d'action de cette
  commande et celles de `parse-registry taskcache` partagent `TaskName` et `ActionIndex`, numéroté à partir de zéro.
- **`Hidden` désigne ici le paramètre de la tâche.** `Settings/Hidden` masque une tâche dans la console, sauf si
  « Afficher les tâches masquées » est coché. De nombreuses tâches intégrées l'utilisent. Le `Hidden` de TaskCache
  est autre chose : une tâche dont les entrées de Registre ont été modifiées pour la masquer.
- **Les noms, auteurs et descriptions sont du texte libre.** Les tâches intégrées utilisent des chaînes de ressources
  comme `$(@%SystemRoot%\system32\defragsvc.dll,-801)`. Quiconque inscrit une tâche peut écrire n'importe quel
  auteur : une tâche peut donc se présenter comme une tâche de Microsoft et se trouver dans le dossier `\Microsoft\`.
- **Un URI qui ne correspond pas au chemin du fichier** signifie que le fichier a été renommé ou copié à cet endroit
  sous un autre nom. `PathMatchesURI` vaut `false` et le résumé liste ces tâches. Certaines tâches intégrées ont un URI
  sans barre oblique inverse initiale, ce qui n'est pas compté comme une différence.
- **Le compte est celui du principal.** Les actions s'exécutent sous le principal que nomme leur `Context`, ou sous le
  seul principal en l'absence de `Context`. `User` est l'utilisateur de ce principal, ou son groupe s'il n'en a pas
  (`UserSource` indique lequel). Juntei nomme les SID connus comme `S-1-5-18` (`NT AUTHORITY\SYSTEM`) et `S-1-5-4`
  (`INTERACTIVE`) ; les autres SID restent tels qu'ils sont écrits. `LogonType` `Password` signifie qu'un mot de
  passe a été enregistré lors de l'inscription de la tâche, et `RunLevel` `HighestAvailable` exécute la tâche avec les
  droits les plus élevés du compte (avec élévation, pour un administrateur).
- **Une action de gestionnaire COM exécute une DLL.** Recherchez son identifiant de classe dans la ruche `SOFTWARE`
  (`Classes\CLSID\{…}\InprocServer32`) pour savoir laquelle.
- **Les actions d'e-mail et de message sont anciennes.** Windows 8 et les versions ultérieures ne les prennent plus
  en charge ; en trouver une dans une tâche inscrite récemment est inhabituel.
- **En cas de dommages, ce qui a été lu est conservé.** Un fichier tronqué ou au XML cassé donne un enregistrement
  avec les valeurs lues avant les dommages, et `Problems` indique où la lecture s'est arrêtée. Les éléments et
  attributs que le schéma ne prévoit pas sont conservés tels qu'ils sont écrits dans `UnknownXML`. Les fichiers qui ne
  sont pas du XML de tâche (un fichier vide, un autre type de XML) sont signalés comme non lus dans la sortie et
  comptés dans le résumé.

Pour les fichiers `.job` :

- **Un fichier `.job` ne conserve que la dernière exécution.** Chaque exécution écrase `LastRunTime`, `ExitCode` et
  `Status`. Les exécutions antérieures figurent dans le journal d'événements du Planificateur de tâches. Une tâche
  qui ne s'est jamais exécutée n'a pas de dernière heure d'exécution et a l'état `SCHED_S_TASK_HAS_NOT_RUN`.
- **La dernière heure d'exécution est à l'heure locale.** C'est un SYSTEMTIME sans fuseau horaire : l'heure locale de
  l'ordinateur au moment où le service l'a écrite. `LastRunTimeZone` vaut `Local`. Vérifiez le fuseau horaire de
  l'ordinateur (ruche `SYSTEM`) à cette date avant de la convertir, et passez `--assume-offset` à `super-timeline`.
  Juntei vérifie le jour de la semaine enregistré par rapport à la date et signale toute incohérence.
- **Le code de sortie est celui de la dernière exécution.** `ExitCode` est le code de sortie du programme lorsque la
  dernière exécution est terminée (`SCHED_S_TASK_READY`) ; pendant qu'elle est en cours, ou si la tâche ne s'est jamais
  exécutée, il n'indique rien. Une erreur qui a empêché le programme de démarrer est transmise par le code de sortie.
  `Status` est l'état de la tâche : prête, en cours d'exécution, désactivée, jamais exécutée, arrêtée (l'exécution a
  été interrompue) ou une autre valeur `SCHED_S_*` ou `SCHED_E_*`. `JobDetails.StartError` contient la dernière erreur
  de démarrage. Les valeurs qui ont un nom l'affichent, comme `SCHED_S_TASK_RUNNING (0x00041301)`.
- **Un fichier `.job` n'a pas de compte d'exécution.** Le compte est stocké par le service, et non dans le fichier :
  `User` est donc vide. `Author` est du texte libre écrit par le programme qui a créé la tâche (souvent l'utilisateur
  qui l'a créée). Le XML de tâche du même nom contient le compte.
- **La même tâche peut apparaître deux fois.** Une tâche inscrite par l'interface 1.0 a à la fois un fichier `.job`
  et un XML de tâche. Les deux enregistrements ont le même `TaskName` (`\At1`) ; `Format` permet de les distinguer.
  Le XML contient le compte et les informations d'inscription, le fichier `.job` la dernière exécution. Un fichier
  `.job` sans XML de tâche, ou l'inverse, peut signifier que l'un des deux a été supprimé ou copié à cet endroit.
- **La signature n'est pas vérifiée.** Windows peut signer un fichier `.job` avec un hachage du SID de son
  propriétaire, de l'UUID et du programme. La signature est conservée dans `JobDetails.Signature`, mais ne peut pas
  être vérifiée sans la clé de l'ordinateur.
- **Les bits d'indicateur non définis sont normaux.** Les fichiers écrits par Windows peuvent activer des bits
  d'indicateurs de tâche que la spécification ne nomme pas ; le fichier de test Windows 7 de plaso active
  `0x20800000`. Ils sont conservés dans `Settings.UndefinedFlags` et ne sont pas, à eux seuls, un signe d'altération.
- **Les décalages et les longueurs sont vérifiés.** Chaque décalage, longueur de chaîne et nombre de déclencheurs est
  vérifié par rapport au fichier. Un fichier endommagé conserve ce qui a pu être lu : une chaîne qui dépasse la fin du
  fichier conserve sa partie lisible, les déclencheurs sont trouvés par leur décalage lorsque les données qui les
  précèdent ne peuvent pas être lues, et 256 déclencheurs au plus sont décodés. Les versions de produit ou de fichier,
  les types de déclencheurs et les priorités inconnus sont signalés dans `Problems`, et le fichier est tout de même
  lu.

## Analyser avec Juntei { #parse-with-juntei }

```text
Usage: juntei parse-file scheduled-tasks <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find Windows\System32\Tasks folders and Windows\Tasks\*.job files (or read a copied Tasks folder)
  -f, --file <FILE>      Parse one task file, .job file or exported task XML

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json or jsonl
  -C, --clobber             Overwrite an existing output
```

```bash
juntei parse-file scheduled-tasks -d evidence/ -o scheduled-tasks.csv
juntei parse-file scheduled-tasks -d evidence/ -t jsonl | jq 'select(.Hidden == true)'
juntei parse-file scheduled-tasks -f exported-task.xml -t json
juntei parse-file scheduled-tasks -f At1.job -t json
```

CSV est le format de fichier par défaut. Avec `-t csv`, `-t json` ou `-t jsonl` sans `-o`, les enregistrements sont
écrits sur stdout. Sans aucune de ces options, seul un résumé s'affiche : les tâches (avec le nombre de tâches
désactivées et masquées), les formats (lorsqu'il y a des fichiers `.job`, avec le nombre de ceux qui ont une dernière
heure d'exécution), les actions et les déclencheurs par type, les comptes sous lesquels les tâches s'exécutent, les
tâches dont l'URI n'est pas leur chemin et ce qu'exécute chaque tâche située hors de `\Microsoft\` (avec la dernière
exécution d'un fichier `.job`). Ajoutez `-C` pour écraser une sortie existante. La sortie n'est jamais écrite par-dessus
l'un des fichiers d'entrée, même avec `-C`.

Juntei écrit **un enregistrement par action**, tâche par tâche dans l'ordre des chemins. Une tâche à trois actions
donne trois enregistrements, et une tâche sans action en donne tout de même un. Chaque enregistrement contient la
tâche entière : un filtre sur une commande, un compte ou un paramètre trouve donc la tâche sans jointure, et les
lignes correspondent à celles de TaskCache. Les déclencheurs figurent dans `Triggers` sous forme de phrases, comme
`Every 2 weeks on Monday and Friday from 2024-03-04T22:30:00-05:00` ou
`At logon of any user, delay 30 seconds`, et en détail dans `TriggerDetails`. Un fichier `.job` contient un seul
programme et donne donc un seul enregistrement : le nom de son application va dans `Command`, ses paramètres dans
`Args` et son commentaire dans `Description`, et ses déclencheurs sont décrits avec les mêmes mots que ceux du XML de
tâche (`Every 3 days from 2024-03-05T09:00:00 (local time)`).

La lecture est bornée : les fichiers de plus de 8 Mio ne sont pas lus, et un fichier est lu jusqu'à 65 536 éléments,
128 niveaux de profondeur, 256 déclencheurs, 256 actions et 256 principaux, et 256 éléments inconnus de 16 384 caractères au
plus chacun. Une déclaration de type de document n'est pas utilisée et les entités ne sont jamais développées. Un
fichier `.job` est lu jusqu'à 256 déclencheurs et 4 096 octets de données après ceux-ci.

## Champs de sortie { #output-fields }

| Champ | Interprétation |
|---|---|
| `RegistrationDate` | `RegistrationInfo/Date` tel qu'il est écrit. Vide lorsque la tâche n'en a pas. Ce n'est ni une heure du système de fichiers ni une preuve du moment où la tâche a été créée. |
| `RegistrationTimeZone` | La référence de la date : `Local` (pas de décalage ; l'heure locale de l'ordinateur), `UTC` ou le décalage (`+09:00`). Vide lorsque la valeur n'est pas une date. |
| `LastRunTime` | La dernière exécution d'un fichier `.job` telle qu'elle est écrite (`2024-03-05T09:14:22.123`), à l'heure locale de l'ordinateur. Vide lorsque la tâche ne s'est pas exécutée, pour le XML de tâche et lorsque la valeur n'est pas une date et une heure (les valeurs brutes se trouvent dans `JobDetails.LastRunSystemTime`). |
| `LastRunTimeZone` | `Local` lorsqu'il y a une dernière heure d'exécution. |
| `TaskName` | Le chemin de la tâche sous le dossier `Tasks` (`\Microsoft\Windows\Defrag\ScheduledDefrag`), ou le nom d'un fichier `.job` sans `.job` (`\At1`). Hors d'un dossier `Tasks`, l'URI du XML de tâche (le nom du fichier lorsqu'il n'en a pas). |
| `Enabled`, `Hidden` | `Settings/Enabled` et `Settings/Hidden` de la tâche, avec les valeurs par défaut du schéma (activée, non masquée) lorsque le fichier ne les précise pas ; pour un fichier `.job`, ses indicateurs `TASK_FLAG_DISABLED` et `TASK_FLAG_HIDDEN`. Vide lorsque la valeur n'est ni true ni false. |
| `ActionIndex` | La position de l'action dans la tâche, à partir de 0. Vide pour une tâche sans action. |
| `ActionCount` | Le nombre d'actions de la tâche. |
| `ActionType` | `Exec`, `ComHandler`, `SendEmail` ou `ShowMessage` (un autre nom uniquement dans un fichier endommagé ou fabriqué, et `Problems` le signale). |
| `Command`, `Args`, `WorkingDirectory` | La commande, les arguments et le répertoire de travail d'une action de programme (le nom de l'application, les paramètres et le répertoire de travail d'un fichier `.job`), tels qu'ils sont écrits : les variables d'environnement ne sont pas développées. |
| `COM-ClassID` | L'identifiant de classe d'un gestionnaire COM. |
| `ActionData` | Les données d'un gestionnaire COM (son XML tel qu'il est écrit lorsqu'elles contiennent des éléments), le `From -> To: Subject` d'un e-mail ou le `Title: Body` d'un message. |
| `User` | Le compte sous lequel les actions s'exécutent, avec le nom des SID connus. Vide pour un fichier `.job`, qui ne l'enregistre pas. |
| `UserSource` | `Principal UserId` ou `Principal GroupId`. |
| `LogonType`, `RunLevel` | Le type d'ouverture de session du principal (`InteractiveToken`, `Password`, `S4U`, …) et son niveau d'exécution (`LeastPrivilege` ou `HighestAvailable`). |
| `Triggers` | Chaque déclencheur en toutes lettres, dans l'ordre du fichier. Les limites sans décalage sont marquées `(local time)`, de même que toutes les dates d'un fichier `.job`. |
| `ExitCode` | Le code de sortie de la dernière exécution d'un fichier `.job`, en hexadécimal, avec son nom lorsqu'il s'agit d'une valeur `SCHED_*`. |
| `Status` | L'état d'un fichier `.job` : `SCHED_S_TASK_READY (0x00041300)`, `SCHED_S_TASK_RUNNING`, `SCHED_S_TASK_HAS_NOT_RUN`, `SCHED_S_TASK_DISABLED`, `SCHED_S_TASK_TERMINATED` ou une autre valeur. |
| `Author`, `Description`, `URI` | Les informations d'inscription telles qu'elles sont écrites (l'auteur et le commentaire d'un fichier `.job`, qui n'a pas d'URI). |
| `PathMatchesURI` | Indique si l'URI est le chemin de la tâche (sans tenir compte d'une barre oblique inverse initiale ni de la casse). Vide avec `-f` hors d'un dossier `Tasks` ou lorsqu'il n'y a pas d'URI. |
| `TaskSource`, `TaskVersion`, `Documentation` | `RegistrationInfo/Source`, `Version` et `Documentation`. |
| `SecurityDescriptor` | `RegistrationInfo/SecurityDescriptor`, une chaîne SDDL telle qu'elle est écrite. |
| `Context` | L'ID du principal que nomme le `Context` des actions. |
| `UserID`, `GroupID` | Le `UserId` et le `GroupId` de ce principal, tels qu'ils sont écrits. |
| `Settings` | Chaque paramètre tel qu'il est écrit (`"true"`, `"PT72H"`), les paramètres imbriqués (`IdleSettings`, `NetworkSettings`, `RestartOnFailure`, `MaintenanceSettings`) sous forme d'objets. Pour un fichier `.job` : `ErrorRetryCount`, `ErrorRetryIntervalMinutes`, `IdleDeadlineMinutes`, `IdleWaitMinutes`, `Priority` (la classe de priorité), `MaximumRunTimeMilliseconds`, `Flags` avec `FlagNames` et `UndefinedFlags`. |
| `TriggerDetails` | Un objet par déclencheur : `Type`, `ID` et chaque valeur telle qu'elle est écrite, `StartBoundaryTimeZone` et `EndBoundaryTimeZone`, les planifications, la répétition, ainsi que la `Subscription` et les `ValueQueries` d'un déclencheur sur événement. Un `UserID` est accompagné de son nom `User`. Pour un fichier `.job` : `Type` (`ONCE`, `DAILY`, `WEEKLY`, `MONTHLYDATE`, `MONTHLYDOW`, `EVENT_ON_IDLE`, `EVENT_AT_SYSTEMSTART`, `EVENT_AT_LOGON`), `BeginDate`, `StartTime`, `EndDate`, `DurationMinutes`, `IntervalMinutes`, `Flags` avec `FlagNames`, les valeurs propres au type `DaysInterval`, `WeeksInterval`, `DaysOfWeek`, `DaysOfMonth`, `WhichWeek` et `Months`, les valeurs brutes `TriggerSpecific` et `TriggerSize`. |
| `PrincipalDetails` | Un objet par principal, avec chaque valeur et le nom `User` ou `Group`. |
| `ActionDetails` | Chaque valeur de l'action de l'enregistrement (y compris les `HeaderFields` et les `Attachments` d'un e-mail). |
| `TaskData` | L'élément `Data` propre à la tâche, ou les données utilisateur d'un fichier `.job` en hexadécimal. |
| `JobDetails` | Le reste d'un fichier `.job` : `ProductVersion` et `ProductName` (la version de Windows qui l'a écrit), `FileVersion`, `UUID`, `ApplicationNameOffset`, `TriggerOffset`, `LastRunSystemTime` (les champs bruts), `RunningInstanceCount`, `UserDataSize`, `ReservedDataSize` avec `StartError` et `TaskFlags`, `TriggerCount`, `Signature` et les données qui suivent les déclencheurs. Vide pour le XML de tâche. |
| `UnknownXML` | Les éléments et attributs que le schéma ne prévoit pas, ou qui appartiennent à un autre espace de noms, tels qu'ils sont écrits, avec leur emplacement (`Task/Settings: <Shiny>true</Shiny>`). |
| `Format`, `FormatVersion` | `XML` et l'attribut `version` de `<Task>` (la version du schéma pour laquelle la tâche a été enregistrée), ou `JOB` et la version du format du fichier `.job` (`1`). |
| `SourceFile` | Le fichier de tâche, relatif au répertoire d'entrée (son nom avec `-f`). |
| `Problems` | Les erreurs XML et l'endroit où la lecture s'est arrêtée, les valeurs qui ne sont ni des dates ni des booléens, les commandes ou identifiants de classe manquants, un `Context` qui ne nomme aucun principal, la présence de plusieurs principaux et le texte qui n'est pas de l'UTF-16 ou de l'UTF-8 valide. Pour un fichier `.job` : les décalages, longueurs et nombres qui ne tiennent pas dans le fichier, les versions, priorités et types de déclencheurs inconnus, les dates et heures non valides et les données après les déclencheurs qui ne sont pas une signature. Ne les masquez pas. |

En CSV, les listes de texte sont jointes par `; ` et les détails sont en JSON compact. JSON et JSONL conservent les
mêmes champs : `Enabled`, `Hidden` et `PathMatchesURI` sont des booléens, `ActionIndex` et `ActionCount` des nombres,
`Triggers`, `UnknownXML` et `Problems` des listes, les détails (`JobDetails` compris) des objets et des listes, et les
valeurs vides valent `null`.

## Comportement dans la chronologie { #timeline-behavior }

`auto-parse` enregistre les données dans `Persistence/ScheduledTasks.csv` (ou `.json`/`.jsonl`) et les ajoute à la
chronologie combinée `-j`. `super-timeline` crée un événement par action, au `RegistrationDate` de sa tâche :
`Scheduled task registration date (as written in the task)`, avec le nom de la tâche comme chemin, le compte comme
utilisateur et la commande ou l'identifiant de classe dans les détails. Une date sans décalage est à l'heure locale
et nécessite `--assume-offset`. La tâche d'un fichier `.job` devient un événement à son `LastRunTime` :
`Scheduled task last recorded run (.job file)`, avec la commande, le code de sortie et l'état dans les détails ; c'est
une exécution enregistrée par le service Planificateur de tâches, et seulement la plus récente. Cette heure est
toujours locale et nécessite donc `--assume-offset`. Une tâche qui n'a ni l'une ni l'autre de ces heures reste
uniquement dans la sortie analysée. Les limites et les dates des déclencheurs ne deviennent jamais des événements : ce
sont des planifications, et non des faits qui se sont produits.

## Stratégie d'investigation { #investigation-strategy }

1. Lisez, dans le résumé, la liste des commandes qu'exécutent les tâches situées hors de `\Microsoft\`, puis
   recherchez les tâches situées dans `\Microsoft\` dont la commande n'est pas un programme Windows.
2. Filtrez sur les tâches masquées, `LogonType` `Password` ou `S4U`, `RunLevel` `HighestAvailable`, et sur les
   commandes situées dans des dossiers où les utilisateurs peuvent écrire (`AppData`, `ProgramData`,
   `Users\Public`, `Temp`) ou qui lancent des hôtes de script (`powershell -enc`, `cmd /c`, `mshta`, `rundll32`,
   `regsvr32`, `wscript`).
3. Vérifiez les intervalles de répétition courts et les déclencheurs d'ouverture de session, de démarrage et
   d'événement, qui maintiennent un programme en cours d'exécution.
4. Comparez avec `parse-registry taskcache` par `TaskName` et `ActionIndex`, et vérifiez sa dernière heure
   d'exécution et son résultat.
5. Corrélez le nom de la tâche avec les événements Security 4698 à 4702 et les événements du Planificateur de tâches
   106 (inscrite), 140 (mise à jour), 141 (supprimée), 200 et 201 (action démarrée et terminée), ainsi qu'avec
   Prefetch et les événements de création de processus pour la commande.
6. Un fichier `.job` révèle une tâche inscrite par l'ancienne interface (une tâche `at` ou un ancien programme
   d'installation) ; comparez-le avec le XML de tâche du même `TaskName`.

## Versions testées { #tested-versions }

Les fichiers de tâches de Windows 10 et de Windows Server 2022 du DFIR Artifact Museum (les 204, dont 15 figurent
dans les tests de Juntei) et des fichiers synthétiques couvrant tous les types de déclencheurs et d'actions, tous les
paramètres, l'UTF-16 dans les deux ordres d'octets, l'UTF-8, le remplissage, les éléments inconnus et les fichiers
endommagés. Une lecture indépendante avec ElementTree de Python trouve les mêmes valeurs dans les 204 fichiers publics.

Fichiers `.job` : le fichier Windows 7 des données de test de plaso (`wintask.job`) et des fichiers synthétiques écrits
à partir de la spécification avec les versions de produit de Windows Vista, 7, 8, 8.1 et 10, couvrant tous les
champs, tous les types de déclencheurs, les codes d'état, la signature de la tâche et les fichiers endommagés. Une
lecture indépendante avec le module `struct` de Python trouve les mêmes valeurs dans tous ces fichiers, et
`wintask.job` donne les valeurs qu'attendent les tests de plaso. Aucun autre fichier `.job` public sous une licence
compatible n'a été trouvé : les fichiers écrits par Windows Vista, 8, 8.1 et 10 n'ont donc pas été testés.

## Plus de détails { #further-details }

- [Cache du Planificateur de tâches](taskcache.md) : le côté Registre de chaque tâche, avec les dernières heures
  d'exécution
- [Persistence Hunter](../commands/persistence-hunter.md) : évalue les actions des tâches avec les autres mécanismes
  de persistance
- [Microsoft : schéma du Planificateur de tâches](https://learn.microsoft.com/en-us/windows/win32/taskschd/task-scheduler-schema)
- [Microsoft : MS-TSCH section 2.4, format de fichier .JOB](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-tsch/96446df7-7683-40e0-a713-b01933b93b18)
- [Microsoft : constantes d'erreur et de succès du Planificateur de tâches](https://learn.microsoft.com/en-us/windows/win32/taskschd/task-scheduler-error-and-success-constants)
- [plaso : parseur des fichiers .job du Planificateur de tâches de Windows](https://github.com/log2timeline/plaso/blob/main/plaso/parsers/winjob.py)
- [Microsoft : schtasks](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/schtasks)
- [MITRE ATT&CK T1053.005 Scheduled Task](https://attack.mitre.org/techniques/T1053/005/)
- [DFIR Artifact Museum](https://github.com/AndrewRathbun/DFIRArtifactMuseum)
