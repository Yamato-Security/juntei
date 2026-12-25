# Journaux de l'Assistant Compatibilité des programmes { #program-compatibility-assistant-logs }

## Ce que les journaux enregistrent { #what-the-logs-record }

Le service de l'Assistant Compatibilité des programmes (PCA) (`PcaSvc`) surveille les problèmes de compatibilité des
programmes. Depuis Windows 11 22H2, il tient aussi trois fichiers texte. `parse-file pca` lit :

- **`PcaAppLaunchDic.txt`** : une ligne par programme, avec le chemin complet et l'heure du dernier lancement du
  programme (`LastLaunch`). Un programme exécuté de nouveau met à jour sa ligne. Les tests de Sygnia ont relevé les
  lancements depuis le bureau et depuis les fenêtres d'autres programmes (l'Explorateur, la page des téléchargements
  d'un navigateur, 7-Zip), y compris via RDP, mais pas les lancements depuis la ligne de commande, par une tâche
  planifiée ou avec PsExec.
- **`PcaGeneralDb0.txt` et `PcaGeneralDb1.txt`** : une ligne par événement de compatibilité, avec son heure, un type
  d'enregistrement, le chemin du programme, la description, l'éditeur et la version du fichier, son ID de programme et
  un message. Sygnia a identifié quatre types d'enregistrement :
  - `0`, un programme d'installation qui a échoué ou a été arrêté pendant l'installation (`InstallerFailed`) ;
  - `1`, un pilote que Windows a bloqué (`DriverBlocked`), avec une raison comme `BlockReasonHvci` ;
  - `2`, un programme qui s'est terminé avec un code de sortie non nul (`AbnormalExit`), avec ce code ;
  - `3`, un appel à un résolveur PCA (`PcaResolve`), avec son nom et son résultat.

<span class="evidence-strength">Meilleure conclusion :</span> le programme situé au chemin enregistré a été lancé à
l'heure enregistrée (`LastLaunch`), ou s'est exécuté et s'est terminé avec le code enregistré (`AbnormalExit`). Une
heure de lancement n'est que le dernier lancement enregistré par le dictionnaire des lancements. L'absence d'entrées
ne montre pas qu'un programme ne s'est jamais exécuté.

## Emplacement et collecte { #location-and-collection }

```text
C:\Windows\appcompat\pca\PcaAppLaunchDic.txt
C:\Windows\appcompat\pca\PcaGeneralDb0.txt
C:\Windows\appcompat\pca\PcaGeneralDb1.txt
```

L'entrée par répertoire et `auto-parse` trouvent les fichiers d'après leur nom, dans n'importe quel dossier. Windows
écrit dans une base de données générale jusqu'à ce qu'elle atteigne environ 2 Mo, puis vide l'autre et continue dans
celle-ci : entre 2 et 4 Mo d'événements sont donc conservés. Collectez tout le dossier `pca`. Kumade le collecte par
défaut.

Les données de registre de l'Assistant Compatibilité des programmes (`Compatibility Assistant\Store`) forment un
artefact distinct : voir [Compatibilité des applications](appcompat.md).

## Précautions d'analyse { #analyst-cautions }

- **Les heures sont en UTC.** Sygnia a constaté que les heures du dictionnaire des lancements sont en UTC. Les bases
  de données générales utilisent la même horloge : sur la VM de test publique, le dernier lancement de MusicBee est à
  16:07:48.304 et l'enregistrement de résolution PCA qu'il a provoqué à 16:07:48.536.
- **Seuls certains lancements sont enregistrés.** Un programme démarré depuis la ligne de commande, par un script, un
  service, une tâche planifiée ou à distance ne laisse aucune ligne de lancement. Sur la VM de test publique,
  FreeFileSync présente des fins anormales après son dernier lancement enregistré : il s'est de nouveau exécuté d'une
  manière que le dictionnaire des lancements n'a pas enregistrée.
- **Une ligne de lancement peut perdre son heure.** Windows écrit le dictionnaire des lancements dans la page de codes
  ANSI (CP-1252) et coupe une ligne au premier caractère qui n'en fait pas partie, comme une lettre cyrillique ou
  japonaise. Le chemin partiel est conservé sans `Time`, et `Problems` en indique la raison. Sygnia a aussi constaté
  que Windows cesse ensuite d'ajouter de nouveaux programmes au fichier.
- **Les bases de données générales modifient les chemins.** Leurs chemins sont en minuscules, la lettre de lecteur est
  supprimée, les dossiers sont souvent remplacés par des variables comme `%programfiles%` et `%USERPROFILE%`, et le nom
  d'utilisateur est remplacé (`%USERNAME%`, ou des caractères `x` après `\users\`). Rapprochez-les du dictionnaire des
  lancements et d'autres artefacts par leur fin.
- **`ProgramID` est l'ID de programme Amcache.** Recherchez-le dans `InventoryApplication` et
  `InventoryApplicationFile` d'Amcache.

## Analyser avec Juntei { #parse-with-juntei }

```text
Usage: juntei parse-file pca <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find PcaAppLaunchDic.txt and PcaGeneralDb<n>.txt
  -f, --file <FILE>      Parse one file

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json, or jsonl
  -C, --clobber             Overwrite an existing output
```

```bash
juntei parse-file pca -d evidence/ -o pca.csv
juntei parse-file pca -d evidence/ -t jsonl | jq 'select(.EventType == "LastLaunch")'
juntei parse-file pca -f PcaGeneralDb0.txt -o pca-db0.csv
```

CSV est le format de fichier par défaut. Avec `-t csv`, `-t json` ou `-t jsonl` sans `-o`, les enregistrements sont
écrits sur stdout. Sans aucune de ces options, seul un résumé s'affiche : les fichiers et les enregistrements comptés,
les derniers lancements et les programmes ayant le plus de fins anormales. Ajoutez `-C` pour écraser une sortie
existante. La sortie n'est jamais écrite par-dessus l'un des fichiers d'entrée, même avec `-C`.

Juntei écrit un enregistrement par ligne, dans l'ordre du fichier. Les dommages n'interrompent pas l'exécution. Un
fichier vide, ou un fichier qui porte le bon nom mais ne contient aucune ligne dans son format, est signalé et ignoré.
Une ligne tronquée ou dont la date n'existe pas conserve son enregistrement, et `Problems` indique ce qui n'allait pas.

## Champs de sortie { #output-fields }

| Champ | Interprétation |
|---|---|
| `Time` | L'heure écrite, en UTC (RFC 3339, terminée par `Z`), à la milliseconde près. Vide lorsque la ligne n'a pas d'heure valide. |
| `TimeZone` | `UTC` lorsqu'il y a un `Time`. |
| `Log` | `PcaAppLaunchDic`, `PcaGeneralDb0` ou `PcaGeneralDb1`. |
| `EventType` | `LastLaunch`, `InstallerFailed`, `DriverBlocked`, `AbnormalExit`, `PcaResolve`, ou `Other` pour un autre type d'enregistrement. |
| `RecordType` | Le type d'enregistrement de la base de données générale, tel qu'il est écrit (`0` à `4`). D'autres outils l'appellent l'état d'exécution (run status). |
| `Path` | Le chemin du programme, tel qu'il est écrit. |
| `PathUser` | Dossier de profil sous `Users` à la racine du volume. Vide si le nom est masqué, si le chemin désigne un partage réseau ou si le dossier est imbriqué ailleurs. Le chemin seul ne permet pas d’identifier la personne qui a lancé le programme. |
| `Description` | La description du fichier, issue de la base de données générale. |
| `Vendor` | L'éditeur (la société) du fichier, issu de la base de données générale. |
| `Version` | La version du fichier, issue de la base de données générale. |
| `ProgramID` | L'ID de programme Amcache, issu de la base de données générale. |
| `ExitCode` | Le code de sortie d'une fin anormale, tiré du message (`0xc0000005`). |
| `Message` | Le message de la base de données générale, tel qu'il est écrit. |
| `SourceFile` | Le fichier lu, relatif au répertoire d'entrée, ou son nom avec `-f`. |
| `Line` | Le numéro de la ligne dans le fichier. |
| `Problems` | Une ligne coupée ou endommagée, un texte invalide ou un chemin non Unicode. Ne les masquez pas. |

JSON et JSONL conservent les mêmes champs : `Line` est un nombre, `Problems` une liste, et les valeurs vides valent
`null`.

## Comportement dans la chronologie { #timeline-behavior }

`auto-parse` enregistre les données dans `ProcessExecution/PCA.csv` (ou `.json`/`.jsonl`) et les ajoute à la
chronologie combinée `-j`. Avec `-Z`, les heures sont affichées avec ce décalage. `super-timeline` crée un événement à
partir du `Time` de chaque enregistrement : `PCA last launch`, `PCA abnormal process exit`, `PCA installer failed`,
`PCA driver blocked` ou `PCA resolve called`.

## Stratégie d'investigation { #investigation-strategy }

1. Listez les enregistrements `LastLaunch` situés dans des dossiers accessibles en écriture par l'utilisateur
   (`Downloads`, `AppData`, `Temp`) et sur des lecteurs amovibles ou réseau, avec leurs heures.
2. Recherchez les programmes qui n'existent plus sur le disque : la ligne de lancement reste après la suppression du
   fichier.
3. Lisez les enregistrements `AbnormalExit` pour repérer les outils qui ont planté ou ont été arrêtés, et les
   enregistrements `DriverBlocked` pour repérer les pilotes vulnérables qu'un attaquant a tenté de charger.
4. Joignez `ProgramID` à Amcache pour obtenir les hachages du fichier, et comparez les heures avec Prefetch, BAM et
   les journaux d'événements.

## Versions testées { #tested-versions }

Les tests utilisent des fichiers publics dont d'autres outils ont lu les résultats de manière indépendante :

- Des fichiers de Windows 11 Pro 22H2 provenant de DFIRArtifactMuseum, issus de la VM de l'article d'Andrew Rathbun,
  vérifiés par rapport à son PCAParser : les 231 lignes, chaque champ identique.
- Les fichiers de test de plaso, vérifiés par rapport aux parseurs PCA de plaso.
- Des fichiers écrits pour les tests d'après les recherches de Sygnia : un chemin en CP-1252, une ligne coupée à un
  caractère hors de CP-1252, des fins de ligne CRLF, un enregistrement de base de données générale de chaque type, des
  lignes tronquées, des dates qui n'existent pas et un fichier vide.

## Plus de détails { #further-details }

- [Compatibilité des applications](appcompat.md) : les données de registre de l'Assistant Compatibilité des programmes
- [Amcache](amcache.md) : les ID de programme, avec les hachages
- [Sygnia : Diving into the new Windows 11 PCA artifact](https://www.sygnia.co/blog/new-windows-11-pca-artifact/)
- [AboutDFIR : New Windows 11 Pro (22H2) Evidence of Execution Artifact](https://aboutdfir.com/new-windows-11-pro-22h2-evidence-of-execution-artifact/)
- [PCAParser](https://github.com/AndrewRathbun/PCAParser)
- [Parseurs PCA de plaso](https://github.com/log2timeline/plaso/blob/main/plaso/parsers/winpca.py)
