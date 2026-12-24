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

<span class="evidence-strength">Meilleure conclusion :</span> une tâche ayant cette définition a été inscrite sur
l'ordinateur : ces actions s'exécutent sous ce compte lorsque ces déclencheurs se produisent. Le fichier ne montre pas
si la tâche s'est exécutée, ni quand.

## Emplacement et collecte { #location-and-collection }

```text
C:\Windows\System32\Tasks\<folder>\<task name>
```

Collectez toute l'arborescence `Tasks` avec la ruche `SOFTWARE` (sa clé `TaskCache` contient le côté Registre de
chaque tâche et ses dernières heures d'exécution) et le journal d'événements
`Microsoft-Windows-TaskScheduler/Operational`. L'entrée par répertoire et `auto-parse` lisent tous les fichiers situés
sous chaque dossier `Windows\System32\Tasks`. Lorsque le dossier de `-d` s'appelle lui-même `Tasks` (un dossier
`Tasks` copié), tous les fichiers qu'il contient sont lus et les noms des tâches partent de ce dossier. `-f` lit un
seul fichier de tâche ou un fichier XML exporté, où qu'il se trouve ; hors d'un dossier `Tasks`, la tâche est nommée
d'après son URI.

Les fichiers `.job` du Planificateur de tâches 1.0 situés dans `C:\Windows\Tasks` ne sont pas encore lus.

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

## Analyser avec Juntei { #parse-with-juntei }

```text
Usage: juntei parse-file scheduled-tasks <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find Windows\System32\Tasks folders (or read a copied Tasks folder)
  -f, --file <FILE>      Parse one task file or exported task XML

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json or jsonl
  -C, --clobber             Overwrite an existing output
```

```bash
juntei parse-file scheduled-tasks -d evidence/ -o scheduled-tasks.csv
juntei parse-file scheduled-tasks -d evidence/ -t jsonl | jq 'select(.Hidden == true)'
juntei parse-file scheduled-tasks -f exported-task.xml -t json
```

CSV est le format de fichier par défaut. Avec `-t csv`, `-t json` ou `-t jsonl` sans `-o`, les enregistrements sont
écrits sur stdout. Sans aucune de ces options, seul un résumé s'affiche : les tâches (avec le nombre de tâches
désactivées et masquées), les actions et les déclencheurs par type, les comptes sous lesquels les tâches s'exécutent,
les tâches dont l'URI n'est pas leur chemin et ce qu'exécute chaque tâche située hors de `\Microsoft\`. Ajoutez `-C`
pour écraser une sortie existante. La sortie n'est jamais écrite par-dessus l'un des fichiers d'entrée, même avec
`-C`.

Juntei écrit **un enregistrement par action**, tâche par tâche dans l'ordre des chemins. Une tâche à trois actions
donne trois enregistrements, et une tâche sans action en donne tout de même un. Chaque enregistrement contient la
tâche entière : un filtre sur une commande, un compte ou un paramètre trouve donc la tâche sans jointure, et les
lignes correspondent à celles de TaskCache. Les déclencheurs figurent dans `Triggers` sous forme de phrases, comme
`Every 2 weeks on Monday and Friday from 2024-03-04T22:30:00-05:00` ou
`At logon of any user, delay 30 seconds`, et en détail dans `TriggerDetails`.

La lecture est bornée : les fichiers de plus de 8 Mio ne sont pas lus, et un fichier est lu jusqu'à 65 536 éléments,
128 niveaux de profondeur, 256 déclencheurs, 256 actions et 256 principaux, et 256 éléments inconnus de 16 384 caractères au
plus chacun. Une déclaration de type de document n'est pas utilisée et les entités ne sont jamais développées.

## Champs de sortie { #output-fields }

| Champ | Interprétation |
|---|---|
| `RegistrationDate` | `RegistrationInfo/Date` tel qu'il est écrit. Vide lorsque la tâche n'en a pas. Ce n'est ni une heure du système de fichiers ni une preuve du moment où la tâche a été créée. |
| `RegistrationTimeZone` | La référence de la date : `Local` (pas de décalage ; l'heure locale de l'ordinateur), `UTC` ou le décalage (`+09:00`). Vide lorsque la valeur n'est pas une date. |
| `TaskName` | Le chemin de la tâche sous le dossier `Tasks` (`\Microsoft\Windows\Defrag\ScheduledDefrag`). Hors d'un dossier `Tasks`, son URI (le nom du fichier lorsqu'elle n'en a pas). |
| `Enabled`, `Hidden` | `Settings/Enabled` et `Settings/Hidden` de la tâche, avec les valeurs par défaut du schéma (activée, non masquée) lorsque le fichier ne les précise pas. Vide lorsque la valeur n'est ni true ni false. |
| `ActionIndex` | La position de l'action dans la tâche, à partir de 0. Vide pour une tâche sans action. |
| `ActionCount` | Le nombre d'actions de la tâche. |
| `ActionType` | `Exec`, `ComHandler`, `SendEmail` ou `ShowMessage` (un autre nom uniquement dans un fichier endommagé ou fabriqué, et `Problems` le signale). |
| `Command`, `Args`, `WorkingDirectory` | La commande, les arguments et le répertoire de travail d'une action de programme, tels qu'ils sont écrits : les variables d'environnement ne sont pas développées. |
| `COM-ClassID` | L'identifiant de classe d'un gestionnaire COM. |
| `ActionData` | Les données d'un gestionnaire COM (son XML tel qu'il est écrit lorsqu'elles contiennent des éléments), le `From -> To: Subject` d'un e-mail ou le `Title: Body` d'un message. |
| `User` | Le compte sous lequel les actions s'exécutent, avec le nom des SID connus. |
| `UserSource` | `Principal UserId` ou `Principal GroupId`. |
| `LogonType`, `RunLevel` | Le type d'ouverture de session du principal (`InteractiveToken`, `Password`, `S4U`, …) et son niveau d'exécution (`LeastPrivilege` ou `HighestAvailable`). |
| `Triggers` | Chaque déclencheur en toutes lettres, dans l'ordre du fichier. Les limites sans décalage sont marquées `(local time)`. |
| `Author`, `Description`, `URI` | Les informations d'inscription telles qu'elles sont écrites. |
| `PathMatchesURI` | Indique si l'URI est le chemin de la tâche (sans tenir compte d'une barre oblique inverse initiale ni de la casse). Vide avec `-f` hors d'un dossier `Tasks` ou lorsqu'il n'y a pas d'URI. |
| `TaskSource`, `TaskVersion`, `Documentation` | `RegistrationInfo/Source`, `Version` et `Documentation`. |
| `SecurityDescriptor` | `RegistrationInfo/SecurityDescriptor`, une chaîne SDDL telle qu'elle est écrite. |
| `Context` | L'ID du principal que nomme le `Context` des actions. |
| `UserID`, `GroupID` | Le `UserId` et le `GroupId` de ce principal, tels qu'ils sont écrits. |
| `Settings` | Chaque paramètre tel qu'il est écrit (`"true"`, `"PT72H"`), les paramètres imbriqués (`IdleSettings`, `NetworkSettings`, `RestartOnFailure`, `MaintenanceSettings`) sous forme d'objets. |
| `TriggerDetails` | Un objet par déclencheur : `Type`, `ID` et chaque valeur telle qu'elle est écrite, `StartBoundaryTimeZone` et `EndBoundaryTimeZone`, les planifications, la répétition, ainsi que la `Subscription` et les `ValueQueries` d'un déclencheur sur événement. Un `UserID` est accompagné de son nom `User`. |
| `PrincipalDetails` | Un objet par principal, avec chaque valeur et le nom `User` ou `Group`. |
| `ActionDetails` | Chaque valeur de l'action de l'enregistrement (y compris les `HeaderFields` et les `Attachments` d'un e-mail). |
| `TaskData` | L'élément `Data` propre à la tâche. |
| `UnknownXML` | Les éléments et attributs que le schéma ne prévoit pas, ou qui appartiennent à un autre espace de noms, tels qu'ils sont écrits, avec leur emplacement (`Task/Settings: <Shiny>true</Shiny>`). |
| `Format`, `FormatVersion` | `XML` et l'attribut `version` de `<Task>` : la version du schéma pour laquelle la tâche a été enregistrée. |
| `SourceFile` | Le fichier de tâche, relatif au répertoire d'entrée (son nom avec `-f`). |
| `Problems` | Les erreurs XML et l'endroit où la lecture s'est arrêtée, les valeurs qui ne sont ni des dates ni des booléens, les commandes ou identifiants de classe manquants, un `Context` qui ne nomme aucun principal, la présence de plusieurs principaux et le texte qui n'est pas de l'UTF-16 ou de l'UTF-8 valide. Ne les masquez pas. |

En CSV, les listes de texte sont jointes par `; ` et les détails sont en JSON compact. JSON et JSONL conservent les
mêmes champs : `Enabled`, `Hidden` et `PathMatchesURI` sont des booléens, `ActionIndex` et `ActionCount` des nombres,
`Triggers`, `UnknownXML` et `Problems` des listes, les détails des objets et des listes, et les valeurs vides valent
`null`.

## Comportement dans la chronologie { #timeline-behavior }

`auto-parse` enregistre les données dans `Persistence/ScheduledTasks.csv` (ou `.json`/`.jsonl`) et les ajoute à la
chronologie combinée `-j`. `super-timeline` crée un événement par action, au `RegistrationDate` de sa tâche :
`Scheduled task registration date (as written in the task)`, avec le nom de la tâche comme chemin, le compte comme
utilisateur et la commande ou l'identifiant de classe dans les détails. Une date sans décalage est à l'heure locale
et nécessite `--assume-offset`. Une tâche sans date d'inscription reste uniquement dans la sortie analysée. Les
limites des déclencheurs ne deviennent jamais des événements : ce sont des planifications, et non des faits qui se
sont produits.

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

## Versions testées { #tested-versions }

Les fichiers de tâches de Windows 10 et de Windows Server 2022 du DFIR Artifact Museum (les 204, dont 15 figurent
dans les tests de Juntei) et des fichiers synthétiques couvrant tous les types de déclencheurs et d'actions, tous les
paramètres, l'UTF-16 dans les deux ordres d'octets, l'UTF-8, le remplissage, les éléments inconnus et les fichiers
endommagés. Une lecture indépendante avec ElementTree de Python trouve les mêmes valeurs dans les 204 fichiers publics.

## Plus de détails { #further-details }

- [Cache du Planificateur de tâches](taskcache.md) : le côté Registre de chaque tâche, avec les dernières heures
  d'exécution
- [Persistence Hunter](../commands/persistence-hunter.md) : évalue les actions des tâches avec les autres mécanismes
  de persistance
- [Microsoft : schéma du Planificateur de tâches](https://learn.microsoft.com/en-us/windows/win32/taskschd/task-scheduler-schema)
- [Microsoft : schtasks](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/schtasks)
- [MITRE ATT&CK T1053.005 Scheduled Task](https://attack.mitre.org/techniques/T1053/005/)
- [DFIR Artifact Museum](https://github.com/AndrewRathbun/DFIRArtifactMuseum)
