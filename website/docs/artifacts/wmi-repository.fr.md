# Référentiel WMI { #wmi-repository }

**Quel événement déclencherait une commande ou un script enregistré, et quelle action est prévue ?**

Windows Management Instrumentation (WMI) permet à un administrateur de définir une action lorsqu’une condition est remplie. Un changement d’état d’un service peut ainsi produire un message dans un journal. L’abonnement peut persister après un redémarrage. Examinez ensemble la condition, l’action et le compte pour juger si la configuration est attendue.

**Un abonnement indexé ne prouve ni son activation ni son exécution.**

## Recueillir une copie cohérente { #collection }

Réunissez le fichier de données, l’index et tous les fichiers de correspondance d’un même instantané de la machine. Il faut au moins une correspondance lisible. Une autre sauvegarde peut désigner des pages différentes. Travaillez sur une copie sans reconstruire le référentiel.

```text
Windows\System32\wbem\Repository\
├── OBJECTS.DATA
├── INDEX.BTR
├── MAPPING1.MAP
├── MAPPING2.MAP
└── MAPPING3.MAP
```

## Analyser avec Juntei { #parsing }

Utilisez `-d` pour la recherche récursive ou `-f` pour un fichier. Réservez `--computer` aux données d’une seule machine connue. Avec `-t` sans `-o`, les enregistrements vont sur la sortie standard. Le format de fichier par défaut est CSV. JSONL convient aux scripts sur plusieurs lignes.

```bash
juntei parse-file wmi-repository -d evidence/ -o wmi.csv
juntei parse-file wmi-repository -f Repository/OBJECTS.DATA --computer LAB01 -o wmi.jsonl -t jsonl
juntei auto-parse -d evidence/ -o parsed/ -j combined.jsonl
```

`auto-parse` → `parsed/<host>/Persistence/WMIRepository.csv` · `WMIRepository-logs.txt`

## Suivre un abonnement { #subscriptions }

Partez des lignes `Binding`. Dans le même fichier source du même hôte, rapprochez `FilterRecordID` et `ConsumerRecordID` de leur `RecordID` respectif. Le filtre indique ce que Windows surveillerait et le consommateur définit l’action. L’espace de noms surveillé peut différer de celui de l’abonnement.

```bash
jq -c 'select(.RecordType == "Binding") | {SourceFile, RecordID, FilterRecordID, ConsumerRecordID}' wmi.jsonl
```

`tests/wmi_repository_cli.rs` · `LAB01` · `root\Lab`

| `RecordType` | `RecordID` | Champ |
| --- | --- | --- |
| `Binding` | `9.108` | `FilterRecordID = 6.106` · `ConsumerRecordID = 7.107` |
| `Filter` | `6.106` | `EventNamespace = root\Other` · `Query = SELECT * FROM Example` |
| `Consumer` | `7.107` | `Name = Viewer` · `ScriptingEngine = Demo` |

`Resolved` · `Unresolved` · `Ambiguous` · `MissingReference` · `UnsupportedReference`

Si une référence est absente, distante, ambiguë ou non prise en charge, son texte d’origine est conservé. Une cible peut manquer en raison d’une collecte incomplète. Ne faites pas de rapprochement entre copies distinctes ou sur une simple ressemblance de noms.

Un groupe d’administrateurs peut être indiqué comme créateur. Le créateur, le compte d’exécution et l’utilisateur connecté peuvent différer.

Comparez l’action à l’inventaire logiciel attendu. Recherchez l’enregistrement dans le journal WMI Activity ou les événements Sysmon 19 à 21. Pour vérifier l’exécution, recherchez séparément une création de processus, par exemple Security 4688 ou Sysmon 1. Ne faites pas confiance au texte des scripts.

## Champs de sortie { #fields }

| Champ | Interprétation |
| --- | --- |
| `RecordType`, `State` | Type de ligne et état du décodage. Une classe définit la structure, une instance contient les valeurs. |
| `Comp`, `CompSource` | Hôte et origine de son nom. L’analyse automatique en indique la méthode d’identification. Champ vide si l’hôte est inconnu. |
| `User`, `UserSource`, `CreatorSID` | SID du créateur et nom connu, le cas échéant. Un SID non résolu reste numérique. |
| `Namespace`, `NamespaceSource`, `ChildNamespace` | Espace de noms, origine de son identification et chemin complet de l’espace enfant. |
| `NamespaceOwnerSID`, `NamespaceDACL` | Propriétaire du descripteur de sécurité de l’espace de noms et droits discrétionnaires dans l’ordre enregistré. Les masques numériques représentent les droits WMI. Les octets d’origine restent dans les propriétés. |
| `Class`, `SuperClass`, `Name` | Classe, classe parente et nom éventuel de l’instance. |
| `EventNamespace`, `QueryLanguage`, `Query`, `EventAccess` | Source des événements, langage de requête, condition et restriction d’accès du filtre. |
| `ExecutablePath`, `CommandLineTemplate` | Fichier exécutable et modèle de commande enregistrés. Les arguments peuvent comporter des substitutions. |
| `ScriptingEngine`, `ScriptFileName`, `ScriptText` | Moteur de script, fichier référencé et contenu intégré. Le nom d’un fichier seul ne donne pas son contenu. |
| `Filter`, `Consumer`, `MaintainSecurityContext` | Chemins d’origine du filtre et du consommateur et maintien éventuel du contexte de sécurité. |
| `FilterStatus`, `FilterRecordID`, `ConsumerStatus`, `ConsumerRecordID` | Résolution de chaque référence et identifiant local en cas de correspondance unique. |
| `ClassTimeUTC`, `InstanceTime1UTC`, `InstanceTime2UTC` | Heures d’en-tête en UTC. Ce ne sont pas des heures de création. Voir [Chronologie](#timeline-behavior). |
| `Properties` | Types des propriétés déclarées ou valeurs typées de l’instance. En CSV, le même objet est écrit en JSON dans une cellule. `CIMObjectOffset` désigne une position dans la zone de données. Les objets imbriqués ne sont pas décodés récursivement. |
| `SourceFile`, `IndexFile`, `MappingFile`, `MappingGeneration` | Chemin relatif de la source et fichiers associés du même dossier. La génération de correspondance exploitable la plus récente est sélectionnée. |
| `IndexKey`, `IndexPage`, `RecordID` | Chemin dans l’index, page logique d’index et identifiant d’objet (page logique et identifiant d’entrée). Incluez le fichier source dans l’identification. |
| `LogicalPage`, `Offset`, `Size` | Page logique, décalage physique du premier fragment et longueur indexée en octets. Les pages suivantes peuvent être disjointes. |
| `Problems` | Erreurs de lecture ou de décodage à vérifier avant de conclure à l’absence d’une valeur. |

## Chronologie { #timeline-behavior }

Les heures d’en-tête n’indiquent pas quand un objet a été créé ou modifié. Lors de tests sous Windows 11, chaque classe et instance écrite pendant l’exécution du service WMI a reçu l’heure à laquelle le service a ouvert le référentiel, plus 100 nanosecondes par écriture. Un objet créé plusieurs jours après le démarrage du service affichait l’heure de démarrage. `InstanceTime2UTC` reprend le `ClassTimeUTC` de la classe de l’instance.

`ClassTimeUTC` et `InstanceTime1UTC` indiquent seulement que Windows a écrit l’objet pour la dernière fois à cette heure ou après. `super-timeline` ne place donc pas les lignes WMI dans la chronologie et les comptabilise comme non datées. Pour dater un enregistrement, consultez le journal WMI Activity ou les événements Sysmon 19 à 21.

## Périmètre et limites { #limits }

Juntei conserve ensemble les tables de correspondance des objets et de l’index d’un même fichier. Si les copies d’une même génération diffèrent, il privilégie une paire complète, puis celle qui permet de décoder le plus d’enregistrements. Il ne tente une génération antérieure que si aucun objet de la plus récente ne peut être décodé. Un fichier de correspondance illisible rend aussi l’inventaire incomplet, car sa génération est inconnue et il peut s’agir de la plus récente. Consultez `MappingFile` et `Problems` pour connaître le fichier retenu et le motif de ce choix.

Juntei vérifie les horodatages, les SID des créateurs et les autorisations des espaces de noms. À nombre égal d’enregistrements et de problèmes, il privilégie la copie pour laquelle il a pu identifier les deux extrémités du plus grand nombre de liaisons, puis celle qui compte le plus d’extrémités identifiées au total. Si l’égalité persiste, il choisit le premier fichier par ordre de nom et signale l’égalité.

`Indexed` indique un accès par l’index choisi. `IndexWithWarnings` signale un problème du référentiel. `Partial` conserve les champs exploitables. `Undecoded` indique un problème d’entrée ou d’objet. Ces états ne distinguent pas les abonnements actifs des abonnements supprimés.

[Persistence Hunter](../persistence-hunter/index.md#wmi_event_subscription) cherche séparément dans les données brutes des chaînes pouvant subsister après suppression. Une reconstruction ou la réutilisation des pages peut effacer ces traces. Aucune des méthodes n’énumère les fournisseurs WMI en direct.

Le lecteur prend en charge le format 2.2 introduit avec Vista et ses identifiants de 64 caractères. Le format XP est exclu. Les limites de parcours de l’index et de données décodées augmentent avec la taille des fichiers du référentiel, si bien qu’un grand référentiel de serveur est lu en entier. La profondeur d’héritage est également limitée. Toute limite atteinte est signalée dans la sortie.

Tests réalisés sur des données de Windows 7, Windows 10 22H2, Windows 11 et Windows Server 2016 et 2019.

## Pour aller plus loin { #further-details }

- [`parse-file wmi-repository`](../commands/execution.md#parse-file-wmi-repository) · [Référentiel WMI](../resources/validation.md#wmi-repository)
- Microsoft Learn · [WMI](https://learn.microsoft.com/en-us/windows/win32/wmisdk/receiving-events-at-all-times) · [`__EventFilter`](https://learn.microsoft.com/en-us/windows/win32/wmisdk/--eventfilter) · [`__FilterToConsumerBinding`](https://learn.microsoft.com/en-us/windows/win32/wmisdk/--filtertoconsumerbinding)
- [Sysmon 1, 19–21](https://learn.microsoft.com/en-us/sysinternals/downloads/sysmon) · [Security 4688](https://learn.microsoft.com/en-us/windows/security/threat-protection/auditing/event-4688)
- [Joachim Metz, dtformats](https://github.com/libyal/dtformats/blob/main/documentation/WMI%20repository%20file%20format.asciidoc) · [Mandiant FLARE, python-cim](https://github.com/mandiant/flare-wmi/tree/master/python-cim) · [Sootmark WMI](https://github.com/Sootmark/wmi/tree/68c85870619a2a081d96857ab4da584858ddf360/tests/oracle)
