# Chronologie globale { #super-timeline }

`super-timeline` convertit les artefacts analysés en événements de schéma commun. La sortie n'est **pas triée par défaut** : elle suit l'ordre de découverte des fichiers d'entrée et l'ordre de projection de chaque parseur, quel que soit l'ordre dans lequel les threads se terminent. Ajoutez `--sort` pour un tri chronologique et la consolidation des doublons. Chaque heure d'exécution d'un enregistrement Prefetch et chacun des huit horodatages ou plus d'un enregistrement MFT devient un événement distinct. La comparaison entre sources conserve ainsi le sens de chaque date.

Partez des résultats de [`auto-parse`](auto-parse.md) plutôt que du répertoire de preuves originales :

```bash
juntei auto-parse -d evidence/ -o parsed/
juntei super-timeline -d parsed/ -o SuperTimeline.csv
```

Conservez les fichiers analysés, les manifestes et les originaux. Cette projection d'analyse ne les remplace pas et ne crée pas un stockage Plaso natif.

## Utilisation { #usage }

```bash
# Native CSV (default)
juntei super-timeline -d parsed/ -o SuperTimeline.csv

# Chronological CSV with duplicate consolidation
juntei super-timeline -d parsed/ -o SortedTimeline.csv --sort

# Native JSON Lines
juntei super-timeline -d parsed/ -o SuperTimeline.jsonl -t jsonl

# Combine native records and an existing Hayabusa JSONL timeline
juntei super-timeline -f NativeRecords.jsonl --hayabusa Hayabusa.jsonl \
  -o SuperTimeline.jsonl -t jsonl

# Timesketch import profile; also available with CSV
juntei super-timeline -d parsed/ -o Timesketch.jsonl -t jsonl --profile timesketch

# Default: compact rows, gzip output (SuperTimeline.csv.gz)
juntei super-timeline -d parsed/ -o SuperTimeline.csv.gz

# Full detail, plain CSV
juntei super-timeline -d parsed/ -o FullTimeline.csv --full --no-compression

# One row for a record's events at the same time, listing every meaning
juntei super-timeline -d parsed/ -o SuperTimeline.csv --merge-times

# One standalone CSV needs an artifact identifier and, if unavailable, a computer name
juntei super-timeline -f MFT.csv --input-artifact mft --computer HOST01 \
  -o Host01Timeline.csv

# Reduce the time range, memory used by sorting, or number of workers
juntei super-timeline -d parsed/ -o IncidentTimeline.jsonl -t jsonl \
  --timeline-start "2026-10-20T06:00:00Z" --timeline-end "2026-10-20T14:00:00Z" \
  --sort --memory-limit 64 -T 4 --temp-dir scratch/
```

`--hayabusa FILE` s'utilise seul ou plusieurs fois pour importer dates et contexte des alertes sans exécuter Hayabusa. Les événements informatifs dont `Details` est une chaîne sont acceptés. `--artifact mft,prefetch` limite les artefacts. Les bornes sont inclusives et exigent un décalage UTC explicite ou `Z`.

### Choisir une entrée { #choosing-an-input }

| Entrée | Identification |
|---|---|
| `-d DIR` | `manifest.json` fournit tâches principales réussies, identifiants, ordinateurs et fichiers exacts. Les tâches secondaires `auto-parse -j` sont exclues pour éviter les doublons. |
| `-f FILE` | Le format natif JSON/JSONL utilise `Artifact` et `Comp`. Les exports non identifiés nécessitent `--input-artifact`, toujours obligatoire pour un CSV autonome. |
| `--computer NAME` | Nom de secours en l'absence de nom d'ordinateur ; les ordinateurs inconnus sont explicitement `Unknown`. |
| `--hayabusa FILE` | JSONL contenant dates Hayabusa, métadonnées de règle, ordinateur et éventuellement `EvtxFile`. |

Les manifestes actuels permettent de déplacer les résultats : les chemins absolus sont résolus sous le nouveau répertoire. Toutes les entrées, y compris les cibles des liens symboliques, doivent y rester. Les anciens répertoires Amcache, SRUM et Jump Lists sont acceptés ; les répertoires par catégorie exigent `OutputFiles` explicite.

Les chemins relatifs à la sortie et exports multi-tables aplatis sont acceptés. Tous les artefacts programmés par l'analyse automatique sont reconnus, dont navigateur, WebCache, Outlook et UAL.

Pour une image VHDX ou E01 identifiée dans le manifeste, les références contiennent l'image et le chemin interne. Le nom de l'image reste dans le contexte ; le répertoire temporaire n'est plus nécessaire pour lire les résultats.

Une source brute est extraite de l'enregistrement ou d'une commande manifeste sans ambiguïté. Avec `-d`, les références de source brute sont relatives au répertoire de preuves et `Details.ParsedFile` est relatif au répertoire analysé. Les tables SRUM CSV sont affectées à une base de données uniquement lorsque l'hôte possède un fichier SRUDB.dat collecté de manière unique et identifiable. Sinon, `SourceFile` pointe vers le fichier analysé et `Details.RawSourceAvailable` est `false`.

Une entrée autonome est référencée par son nom de fichier. Les entrées portant le même nom de fichier utilisent des références `./Inputs/<ID>/<filename>` distinctes. Les chemins absolus de source brute en dehors des racines de preuves connues utilisent des identifiants `./Sources/<ID>/<filename>`. Ces références opaques conservent les distinctions de source sans exporter les noms de répertoire absolus de l'analyste ; consultez l'enregistrement natif en utilisant `ParsedFile` et `InputRecord` pour la source originale. Les chemins enregistrés dans les preuves, tels que les chemins exécutables Windows, restent inchangés.

## Champs communs { #common-event-fields }

| Champ | Signification |
|---|---|
| `Timestamp` | UTC RFC 3339 avec neuf décimales pour un tri cohérent. Le remplissage ne crée pas de précision. |
| `Comp` | Ordinateur associé à l'enregistrement d'entrée. |
| `Artifact` | Identifiant stable : `mft`, `prefetch`, `srum` ou `hayabusa`, par exemple. |
| `TimestampType` | Sens de l'horodatage, par exemple `MFT SI Data modified`. |
| `User` | Compte ou SID enregistré si disponible ; peut être vide. |
| `Path` | Fichier, clé de registre ou autre objet propre à l'artefact. |
| `Message` | Description courte pour la visualisation. Le profil natif le laisse vide lorsqu'il ne ferait que répéter `TimestampType: Path` ; le profil Timesketch le remplit toujours. |
| `SourceFile` | Référence de source brute relative aux preuves, ou un identifiant de source relatif lorsque sa racine est inconnue ; sinon, la solution de secours du fichier analysé décrite ci-dessus. |
| `SourceField` | Champ exact ou emplacement imbriqué fournissant la date. |
| `RecordID` | Identité propre à l'artefact, pas nécessairement un identifiant d'enregistrement EVTX ID. |
| `Details` | Contexte structuré : date originale, précision, base et rôle temporels, fichier analysé, position et métadonnées de récupération/règle disponibles. Les valeurs par défaut sont omises, comme indiqué ci-dessous. |

En CSV, `Details` est une cellule JSON entre guillemets ; en JSONL, un objet. Le profil Timesketch renomme `Timestamp`, `TimestampType` et `Message` en `datetime`, `timestamp_desc` et `message` sans perdre les autres références. Ce sont les [trois champs requis par Timesketch](https://timesketch.org/guides/user/import-from-json-csv/).

`Details` contient un contexte sélectionné, pas toutes les données natives ou binaires. Les chaînes et structures longues sont limitées et marquées `ProjectionOmitted`. Consultez `Details.ParsedFile`, `InputRecord` et, s'il est présent, `Location` pour retrouver l'original. En CSV, le numéro compte les enregistrements CSV après l'en-tête, pas les lignes internes des cellules ; en JSONL, les lignes ; en JSON, le document et la position imbriquée.

### Valeurs omises dans `Details` { #values-left-out-of-details }

Pour limiter la taille de la chronologie, `Details` omet une valeur égale à sa valeur par défaut ou qui répète une autre colonne. Une clé absente signifie :

| Clé | En cas d'absence |
|---|---|
| `Location` | Vide. |
| `RawSourceAvailable` | `true`. |
| `TimeBasis` | `Explicit UTC offset` : la valeur originale comportait un décalage UTC ou `Z`. |
| `Image` | L'image nommée au début de `SourceFile`, avant `!/`. |
| `OriginalTimestamp` | `Timestamp` avec autant de décimales que l'indique `TimePrecision`, terminé par `Z`. |
| MFT `EntryNum`, `SN` | Les numéros d'entrée et de séquence contenus dans `RecordID` (`MFT:<entry>:<sequence>`). |
| MFT `HasADS`, `uSecZeros`, `SI<FN`, `Copied` | `False`. |
| MFT `InUse` | `True`. |
| MFT `SI-Flags` | `None`. |

Ces valeurs par défaut MFT s'appliquent au CSV MFT de Juntei, qui contient toujours ces colonnes. Les enregistrements MFT JSON natifs n'ont pas ces champs ; leurs événements ne les mentionnent donc jamais.

`TimePrecision` indique l'unité du dernier chiffre enregistré : `1s`, `100ms`, `10ms`, `1ms`, `100us`, `10us`, `1us`, `100ns`, `10ns` ou `1ns`, ou `day` pour une date. Elle décrit la valeur enregistrée, pas la résolution de l'horloge qui l'a écrite.

## Interpréter les dates { #what-the-times-mean }

[Stratégie de groupe](../artifacts/group-policy.md#timeline) (`group-policy`, `registry-group-policy`) — La chronologie distingue la modification de la préférence en UTC, la dernière écriture de la clé et le début et la fin du traitement. Elle écarte la date d’actualisation sans décalage fiable et les scripts déclarés sans horodatage.

Une date renseigne sur un objet enregistré ; elle ne prouve seule ni exécution ni attaque. Les adaptateurs distinguent :

| Artefacts | Interprétation chronologique |
|---|---|
| MFT | Dates SI et FN de modification, accès, changement de métadonnées et création ; les attributs FN nommés restent distincts. Avec `--sort`, les SI répétés sont consolidés. Les dates partagées du fichier de base des lignes ADS sont exclues dans les deux modes. Les noms récupérés dans le slack d'enregistrements FILE conservent leurs événements FN récupérés. Un nom court 8.3 dont toutes les dates FN correspondent à celles de son nom long dans le même répertoire est écrit comme `Details.ShortName` sur les événements du nom long, au lieu de produire ses propres événements. Un nom court dont une date diffère conserve ses propres événements, de même que chaque nom court lorsque le répertoire contient plusieurs liens physiques de l'entrée dotés de noms courts. |
| I30 | Métadonnées FN/index avec contexte de récupération ou slack, pas dates d'écriture de l'index de répertoire. |
| Journal USN | Date du journal et motifs de changement : plusieurs modifications peuvent partager une entrée sans heure de début exacte. |
| LogFile | Instantanés temporels et noms des opérations redo/undo, conservés séparément. LSN et positions de fichier sont des identifiants, jamais des dates. |
| Prefetch | Exécutions enregistrées. Avec `--sort`, elles sont consolidées avec la chronologie Prefetch correspondante. La création du volume est étiquetée séparément. |
| Bases SQLite des navigateurs | Visites, dernières visites récupérées, débuts/fins de téléchargements, dates des cookies et première/dernière utilisation ou suppression des formulaires. Une fin ne prouve ni réussite ni exécution ; l'expiration est une échéance configurée. Récupération, confiance et origine sont conservées. |
| Internet Explorer / ancien Edge WebCache | Accès, création/modification, expiration, synchronisation, téléchargements, cookies et entretien des conteneurs. La gestion du cache ne prouve pas automatiquement une visite de l'utilisateur. |
| Outlook PST, OST, MSG et OFT | Envoi/réception ; création/modification des dossiers, éléments et pièces jointes ; dates de calendrier, tâches, rappels et propriétés temporelles typées. Une date planifiée ne prouve ni réunion, ni rappel déclenché, ni exécution. La réception ne prouve pas la lecture. |
| Journalisation des accès utilisateur (UAL) | Métadonnées du premier/dernier accès, insertion/création de base de données, premier/dernier temps de démarrage du système d'exploitation vu et stocké. Le rôle, le compte, l'adresse source et les compteurs quotidiens restent contextuels. Les dates/comptes quotidiens ne sont pas des connexions inventées à minuit ; l'identité non chronométrée et les lignes DNS restent dans les résultats analysés d'origine. |
| Analyse des stratégies de groupe | Création et modification des GPO et des filtres WMI et dernière modification de chaque attribut de GPO, de lien et de filtre WMI d'après les métadonnées de réplication (avec sa version et son contrôleur de domaine). Les modifications de préférences et le traitement de la stratégie de groupe sont des événements des fichiers de stratégie de groupe et de l'état des stratégies dans le registre. Une heure de modification n'indique pas qui a fait la modification ; les heures des fichiers de SYSVOL sont laissées à la `$MFT`. |
| Amcache | Écritures des clés d'inventaire, contexte du volume parent, installation et liaison PE. La présence dans l'inventaire ou LinkDate ne prouve pas l'exécution. |
| ShimCache | Modification de fichier, mise à jour du cache et écriture de clé : aucune n'est automatiquement une heure d'exécution. |
| SRUM | Date/intervalle du fournisseur, début de connexion, bornes explicites et métadonnées d'application. Octets, durées et compteurs ne sont pas des dates. |
| LNK | Dates MAC de la cible, création des identifiants de suivi et éléments shell : métadonnées stockées, pas forcément ouverture du raccourci. |
| Jump Lists | Dernière utilisation, identifiant de suivi et dates de cible LNK intégrées. Les dates du conteneur sur le système de collecte sont omises par défaut. |
| Cache bitmap RDP | Aucun événement : les tuiles mises en cache n'ont pas de dates. Leurs enregistrements restent dans les entrées analysées. |
| Chronologie Windows | Le début et la fin d'une activité, le moment où le service et l'appareil qui l'a enregistrée l'ont modifiée pour la dernière fois, celui où le cloud l'a créée, son expiration planifiée, ainsi que la création et l'expiration d'un envoi en attente, chacun libellé selon ce qu'il signifie. Une activité synchronisée peut provenir d'un autre appareil du compte et ne montre donc pas à elle seule que quoi que ce soit s'est exécuté sur cet ordinateur ; les expirations sont des échéances planifiées. |
| Historique PowerShell | Aucun événement : les lignes de l'historique n'ont pas de dates, et `FileLastWriteTime` est la date du fichier, pas celle d'une commande. Leurs enregistrements restent dans les entrées analysées. |
| Corbeille | Date à laquelle chaque élément a été déplacé dans la Corbeille, avec l'utilisateur de la corbeille, le chemin d'origine et la présence ou non du contenu supprimé dans la collecte. Ce n'est ni la date à laquelle la Corbeille a été vidée, ni les dates de fichier propres à l'élément. |
| Journaux des outils d'accès à distance | L'heure de chaque événement, étiquetée avec l'outil et l'événement (`AnyDesk session request`, `TeamViewer connection`), et la fin d'une connexion. Une heure locale sans décalage nécessite `--assume-offset` ; le `SPLog.txt` de Splashtop n'écrit pas l'année et le `user.config` de ScreenConnect aucune heure, leurs enregistrements restent donc non datés. |
| Index de Windows Search | Les dates de création, de modification et d'accès que l'indexeur a copiées depuis chaque élément, le moment où il a indexé l'élément, la date de visite d'un élément de l'historique d'Internet Explorer et le début et la fin d'une activité ; la date de modification du collecteur uniquement pour un élément dont le magasin de propriétés ne contient aucune date de modification. Il en va de même pour l'index ESE et l'index SQLite. Une date d'indexation est le moment où l'indexeur a lu l'élément, pas celui où un utilisateur l'a ouvert. |
| Historique des détections Defender | Dates de première détection, de dernier changement de statut et de correction, sur l'enregistrement de chaque ressource. La date de début du suivi est un entier lu comme un FILETIME, utilisé uniquement avec `--include-interpreted-times`. |
| Quarantaine Defender | Date de l'entrée et création/accès/écriture de la ressource. L'extraction n'est pas une activité du poste d'origine. |
| BAM, UserAssist, FeatureUsage | Activité enregistrée et écriture de clé distinguées. Un compteur sans date ne produit aucun événement. |
| RecentDocs, MRU, ouverture/enregistrement MRU, ShellBags, Office | Utilisation, confiance, éléments shell et contexte de clé. La date de la clé d'une liste n'est pas la dernière utilisation de chaque élément. |
| SAM et secrets LSA | Connexions, mots de passe, expiration, secrets et dates de clés ; ces métadonnées ne remplacent pas les journaux d'authentification. |
| Services, TaskCache, persistance du registre, BCD | Configuration, clés et dates explicites des tâches. Une écriture de clé de service ne prouve pas son exécution. |
| Réseaux et USB | Profils/baux réseau, installation/arrivée/retrait des périphériques et clés. Les dates natives USB des MountPoints2 utilisateur conservent leur ruche utilisateur d'origine. |
| Informations système, programmes installés, AppCompat, historique applicatif | Installation, arrêt, inventaire/activité et clés. Les tableaux natifs de profils/versions conservent leurs dates imbriquées. |
| Audit, paramètres de sécurité, MuiCache, registre générique | Dernière écriture de clé si disponible ; valeurs et compteurs sans date restent dans l'entrée native. |
| Persistence Hunter | Écriture de clé et changement corrélé. Un résultat ne prouve seul ni installation datée ni compromission. |
| Journaux du Pare-feu Windows | L'heure de chaque ligne, étiquetée avec ce qu'a fait le pare-feu (`Windows Firewall allowed inbound connection`, `Windows Firewall dropped inbound packet`) ou, pour une ligne `INFO-EVENTS-LOST`, avec `Windows Firewall could not log every event` ; le protocole, les adresses et les ports servent de chemin. Les heures sont locales sans décalage et nécessitent donc `--assume-offset`. Une connexion autorisée ne montre pas que la session a abouti. |
| IIS | Heure journalisée de chaque requête correspondant à une règle Sigma ; le titre de la règle sert de type d'horodatage. L’option `--include-iis-requests` ajoute toutes les lignes de `IIS-Requests` aux alertes. Une correspondance peut venir d'une sonde ou d'une tentative infructueuse : vérifiez le statut HTTP. |
| Journaux d'accès d'Apache, de Nginx et de Tomcat | De même pour `WebAccessLogs-SigmaAlerts` : chaque correspondance à l'heure de sa requête, convertie en UTC à partir du décalage journalisé. L'option `--include-web-requests` ajoute toutes les lignes de `WebAccessLogs-Requests` ; les lignes qui ne sont pas des lignes de journal d'accès n'ont pas d'heure et sont laissées de côté. |
| Hayabusa | Date d'événement/alerte, règle, niveau, canal, ID et contexte. Les règles et lignes de corrélation distinctes restent séparées. |

L'export par défaut conserve toutes les projections de dates, y compris les métadonnées répétées ; seules les dates FN d'un nom court 8.3 qui répètent celles de son nom long sont écrites une seule fois, comme décrit ci-dessus. Il n'effectue ni tri global ni consolidation des doublons. Avec `--sort`, les projections en double sont consolidées ; un export trié peut donc compter moins de lignes qu'un export non trié des mêmes entrées. Les dates égales de sens ou de sources différents restent distinctes dans les deux modes. L'identité des doublons inclut ordinateur, source, artefact, enregistrement, sens et récupération. Les consolidations indiquent `DuplicateCount` et des références alternatives limitées. Des sources différentes ne fusionnent jamais sur la seule similarité des chemins/dates. Sans source brute, l'identité d'entrée protège les captures distinctes.

`--merge-times` écrit une seule ligne pour les événements d'un enregistrement qui partagent le même horodatage, lorsque seuls leur sens et leur champ source diffèrent. `TimestampType` et `SourceField` listent alors chaque valeur fusionnée dans l'ordre de projection, séparées par ` | `, par exemple `MFT SI Data modified | MFT SI Metadata changed | MFT SI Created`. Un filtre portant sur un seul sens doit le rechercher dans la liste. Les événements dont le chemin, la source ou `Details` diffèrent restent sur leurs propres lignes.

### Précision, heure locale et hypothèses { #precision-local-times-and-assumptions }

Les champs UTC connus et décalages explicites sont normalisés en UTC. Originaux et précision, dont FILETIME à 100 ns, restent conservés ; une précision déjà arrondie ne peut être restaurée.

Certains champs shell/FAT sont locaux même sérialisés avec `Z`. La valeur et l'origine sont conservées, mais pas le fuseau manquant ni une conversion antérieure vérifiable. Contrôlez l'artefact et le poste avant corrélation temporelle précise.

Un horodatage naïf sans fuseau horaire défini par un artefact est considéré comme non résolu, plutôt que traité silencieusement comme UTC. Si les éléments de preuve le justifient, fournir une compensation forfaitaire signée :

```bash
juntei super-timeline -f Amcache.jsonl --input-artifact amcache \
  --assume-offset "+09:00" -o Timeline.csv
```

Les dates seules exigent aussi cette option : leur minuit est une hypothèse de **précision journalière**, pas un événement observé. Noms de fuseaux et heure d'été sont refusés. Absence, zéro, erreur ou dépassement ne créent pas d'événement d'époque artificiel ; une vraie date 1970 reste acceptée.

Quatre catégories sont exclues par défaut :

- `--include-collection-times` : métadonnées des fichiers sources LNK/Jump List sur le système de collecte/analyse, étiquetées `collection_filesystem` et séparées de l'activité du poste.
- `--include-interpreted-times` : valeurs QWORD du registre générique interprétées en FILETIME. Elles portent `interpreted_value` car beaucoup sont des compteurs.
- `--include-iis-requests` : toutes les requêtes IIS, y compris celles qui ont déclenché une alerte, étiquetées `IIS HTTP request`. Un serveur web très sollicité peut en journaliser des millions.
- `--include-web-requests` : toutes les requêtes Apache, Nginx et Tomcat, y compris celles qui ont déclenché une
  alerte, étiquetées `Apache HTTP request`, `Nginx HTTP request` ou `Tomcat HTTP request`
  (`Web server HTTP request` lorsque le serveur n'est pas connu).

## Sortie et enregistrements ignorés { #output-and-skipped-records }

La commande écrit **uniquement la timeline** sélectionnée avec `-o`, au format choisi avec `-t` (`csv` par défaut, ou `jsonl`). Il ne crée pas de fichiers compagnons non chronométrés, de diagnostic ou de résumé, ni de spools de diagnostic par enregistrement. Les fichiers compagnon existants des exécutions précédentes restent intacts.

Par défaut, la sortie est compacte et compressée avec gzip. `-o SuperTimeline.csv` crée `SuperTimeline.csv.gz`. Pour un fichier non compressé, utilisez `--no-compression` avec un nom sans suffixe `.gz`. `--full` conserve les messages, les détails et les lignes distinctes des noms courts de la MFT. Les deux options sont indépendantes.

Un nom court de la MFT est regroupé uniquement si la correspondance est unique dans les deux sens et si les horodatages FN concordent avant le filtrage par date. Les noms ambigus conservent leurs propres lignes.

Si la référence du nom court diffère de celle du nom long, consultez `ShortNameInputRecord`, `ShortNameLocation` ou `ShortNameSourceField` dans `Details`.

Le résumé du terminal indique le nombre d'événements chronologiques et d'enregistrements non chronométrés. L'horodatage non valide différent de zéro et le nombre de fuseaux horaires non résolus sont affichés séparément. Avec `--sort`, il indique également le nombre de doublons consolidés. Il indique aussi combien de dates de noms courts ont été conservées sur le nom long et, avec `--merge-times`, combien d'événements ont été fusionnés dans la ligne d'un autre événement. Conservez les résultats analysés d'origine pour les enregistrements qui ne produisent pas d'événement de chronologie et pour le contexte complet de l'artefact.

Les dates valides en attente d'une hypothèse de fuseau horaire justifiée comptent comme des fuseaux horaires non résolus, plutôt que comme des horodatages invalides. Aucun horodatage n'est inventé et les enregistrements sans heure cartographiée utilisable ne sont pas insérés dans la chronologie en tant qu'événements d'époque synthétiques.

Les enregistrements dont les heures valides se situent en dehors de la plage demandée sont comptés comme filtrés et non comme non chronométrés. Une exportation réussie signifie que les entrées analysées sélectionnées ont été traitées avec succès ; cela ne signifie pas que chaque artefact a été collecté, que chaque champ a un horodatage ou que chaque attaque est détectable.

CSV peut aplatir profils système, montages utilisateur USB et éléments shell ; JSON/JSONL natifs sont plus riches. Les données omises par CSV ne se reconstruisent pas. Un artefact inconnu ou fichier malformé provoque une erreur, pas un succès partiel.

## Performances et protection des sorties { #performance-and-output-safety }

Les entrées sont lues en flux et traitées en parallèle. Par défaut, chaque thread écrit un fragment d'événements formatés ; les fragments sont concaténés dans l'ordre des fichiers d'entrée, sans tri ni relecture de leurs structures d'événements. Le CSV n'a qu'un en-tête, même avec plusieurs fichiers. L'ordre de sortie est déterministe quel que soit le nombre de threads, mais n'implique aucune chronologie.

`Input files` affiche la taille combinée des entrées analysées sélectionnées et des chronologies Hayabusa. `Results saved` indique la taille du fichier de chronologie enregistré. Les deux utilisent les mêmes unités `KiB`/`MiB`/`GiB` lisibles par l'homme que `auto-parse`.

Avec `--sort`, les tampons débordent dans un répertoire temporaire privé, puis des passes de fusion bornées produisent une sortie chronologique. Le tri utilise secondes et nanosecondes entières, dates antérieures à 1970 comprises. L'ordre des égalités reste stable entre budgets et nombres de threads. Une barre de progression avance à chaque événement traité pendant les fusions intermédiaires et finales, passes répétées comprises. Elle s'affiche dans un terminal et est masquée quand la sortie est redirigée.

`--memory-limit` ne s'applique qu'avec `--sort` : c'est le **budget total des tampons de tri**, pas une limite de mémoire RSS du processus. Enregistrements, objets/chaînes JSON, tampons CSV et fusions ajoutent de la mémoire ; les petits budgets réduisent les threads. `--max-record-size` limite un enregistrement à 16 MiB par défaut. Un tableau JSON formaté compte comme un document entier ; augmentez la limite ou préférez JSONL. La lecture anticipée CSV compte aussi.

L'espace temporaire doit contenir les fragments d'événements formatés (par défaut) ou les enregistrements de tri développés et les passes de fusion (`--sort`), en plus des résultats. Les deux modes préparent les sorties dans un espace temporaire et empêchent toute publication si une entrée échoue. Un enregistrement peut produire beaucoup d'événements : la chronologie peut largement dépasser l'entrée. Filtrez la période ou les artefacts si nécessaire et choisissez un volume temporaire assez libre.

Ctrl+C annule de manière coopérative, supprime les répertoires de tri/mise en scène privés et quitte avec le code `130`. Sur Linux et macOS, cela s'applique également à SIGTERM et SIGHUP. L'annulation est vérifiée lors de la lecture, de la normalisation, de la fusion et de l'écriture de la timeline, avant le début de la publication. Une interruption irrécupérable ou une coupure de courant peut toujours laisser des fichiers temporaires.

Les sorties existantes nécessitent `-C`. La chronologie ne doit pas écraser les entrées, les manifestes, les preuves locales référencées ou leurs répertoires de preuves protégées. Les erreurs de saisie ou les échecs de tri laissent la chronologie existante intacte. La chronologie terminée est mise en scène à côté de sa destination et la remplace de manière atomique. Utilisez un nouveau nom de fichier de sortie pour chaque exécution lorsque la conservation d’une exportation complète antérieure est importante.

## Pour approfondir { #further-details }

- [Import Timesketch CSV/JSONL](https://timesketch.org/guides/user/import-from-json-csv/)
- [Développement des dates Plaso et ancien CSV](https://plaso.readthedocs.io/en/latest/sources/user/Output-format-l2tcsv.html)
- [Sortie et formatage Plaso](https://plaso.readthedocs.io/en/latest/sources/user/Output-and-formatting.html)
- [Preuves et interprétation](../overview/evidence-model.md)
- [Formats de sortie](../getting-started/output-formats.md)

Les entrées Juntei actuelles utilisent des étiquettes abrégées telles que `Comp`, `Filename`, `Args` et `Attr`. MFT CSV accepte également les versions actuelles `File`, `SN`, `ParentEntryNum`, `ParentSN`, `Type`, `USN`, `LogfileSN` et En-têtes `HasADS`, conservant intactes les générations de numéros de séquence et les distinctions DOS/ADS. Les anciennes étiquettes exportées restent acceptées et `SourceField` conserve l'orthographe dans l'entrée réelle. L'entrée Hayabusa conserve son propre champ `Computer`. Les métadonnées du secteur de démarrage et du descripteur de sécurité sans horodatage d'événement restent dans les résultats analysés d'origine ; il ne crée pas d'événements de chronologie.

## Nouveaux parseurs multi-tables { #newer-multi-table-parsers }

Le JSON/JSONL natif contient le nom de table. En CSV autonome, navigateurs, WebCache et Outlook utilisent le schéma des colonnes : renommer le CSV ou ses suffixes ne change pas l'interprétation. UAL utilise ses champs temporels connus sans deviner des dates à partir des compteurs ou du texte.

Les propriétés Outlook ne sont projetées que si leur type déclaré est temporel, simple ou multiple. Une date textuelle reste du texte. Les messages intégrés gardent identifiants et parents ; les dates d'extraction ne remplacent pas celles des pièces jointes. Les lignes sans date restent traçables dans les données natives et le rapport complémentaire.

Les schémas CSV/JSONL restent les mêmes ; un nouvel artefact n'ajoute pas des centaines de colonnes CSV. Le contexte spécifique reste dans `Details`.
