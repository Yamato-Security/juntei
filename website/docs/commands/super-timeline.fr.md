# Chronologie globale { #super-timeline }

`super-timeline` convertit les artefacts analysés en événements de schéma commun. La sortie n'est **pas triée par défaut** : elle suit l'ordre de découverte des fichiers d'entrée et l'ordre de projection de chaque parseur, quel que soit l'ordre dans lequel les threads se terminent. Ajoutez `--sort` pour un tri chronologique et la consolidation des doublons. Un enregistrement Prefetch peut contenir plusieurs heures d'exécution ; un enregistrement MFT peut contenir huit horodatages de fichier ou plus. Chacun devient un événement distinct, avec sa propre étiquette. Il est ainsi plus facile de comparer des preuves de sources différentes sans perdre ce que signifie réellement chaque horodatage.

Partez des résultats de [`auto-parse`](auto-parse.md) plutôt que du répertoire de preuves originales :

```bash
juntei auto-parse -d evidence/ -o parsed/
juntei super-timeline -d parsed/ -o SuperTimeline.csv
```

Conservez les fichiers analysés, les manifestes et les preuves originales. La chronologie est une projection destinée à l'analyse ; elle ne remplace pas ces enregistrements et ne crée pas de fichier de stockage Plaso natif.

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

`--hayabusa FILE` peut être répété ou utilisé seul. Il importe les horodatages d'événements et d'alertes existants et le contexte des règles sans exécuter Hayabusa. Les événements informatifs dont `Details` est une chaîne sont pris en charge. `--artifact mft,prefetch` restreint la projection aux identifiants d'artefact sélectionnés. Les bornes temporelles sont inclusives et exigent un décalage UTC explicite ou `Z`.

### Choisir une entrée { #choosing-an-input }

| Entrée | Identification |
|---|---|
| `-d DIR` | `manifest.json` fournit les tâches principales réussies, les identifiants d'artefact, les ordinateurs et les fichiers de sortie exacts. Les tâches secondaires `auto-parse -j` sont exclues pour ne pas importer les deux copies. Les lignes des tâches WMI principales marquées `partial` comptent aussi parmi les enregistrements sans horodatage. |
| `-f FILE` | Le JSON/JSONL natif utilise les champs `Artifact` et `Comp` qu'il contient. Les exports sans ces champs nécessitent `--input-artifact`, toujours obligatoire pour un CSV autonome. |
| `--computer NAME` | Nom utilisé lorsque l'enregistrement d'entrée n'a pas de nom d'ordinateur ; sans cette option, un ordinateur inconnu est explicitement `Unknown`. |
| `--hayabusa FILE` | JSONL contenant les horodatages Hayabusa, les métadonnées de règle, l'ordinateur et, s'il est présent, `EvtxFile`. |

Les manifestes actuels permettent de déplacer le répertoire analysé : les chemins de sortie absolus enregistrés sont résolus sous le nouveau répertoire. Les entrées doivent rester à l'intérieur, y compris les cibles des liens symboliques. Les anciens répertoires par artefact d'Amcache, de SRUM et des Jump Lists sont pris en charge ; les répertoires par catégorie exigent un `OutputFiles` explicite.

Les manifestes actuels avec des chemins relatifs à la sortie et des exports multi-tables aplatis sont pris en charge. La commande reconnaît tous les artefacts planifiés par l'analyse automatique, y compris les tables plus récentes des navigateurs, de WebCache, d'Outlook et d'UAL.

Pour une image VHDX ou E01 identifiée dans le manifeste, les références contiennent l'image et le chemin interne. Le nom de l'image reste dans le contexte ; le répertoire temporaire n'est plus nécessaire pour lire les résultats.

Une source brute est tirée de l'enregistrement ou d'une commande du manifeste sans ambiguïté. Avec `-d`, les références de source brute sont relatives au répertoire de preuves et `Details.ParsedFile` est relatif au répertoire analysé. Les tables SRUM CSV sont affectées à une base de données uniquement lorsque l'hôte possède un fichier SRUDB.dat collecté de manière unique et identifiable. Sinon, `SourceFile` pointe vers le fichier analysé et `Details.RawSourceAvailable` est `false`.

Une entrée autonome est référencée par son nom de fichier. Les entrées portant le même nom de fichier utilisent des références `./Inputs/<ID>/<filename>` distinctes. Les chemins absolus de source brute en dehors des racines de preuves connues utilisent des identifiants `./Sources/<ID>/<filename>`. Ces références opaques conservent les distinctions de source sans exporter les noms de répertoire absolus de l'analyste ; consultez l'enregistrement natif en utilisant `ParsedFile` et `InputRecord` pour la source originale. Les chemins enregistrés dans les preuves, tels que les chemins d'exécutables Windows, restent inchangés.

Les entrées Juntei actuelles utilisent des étiquettes abrégées telles que `Comp`, `Filename`, `Args` et `Attr`. Le CSV MFT accepte également les en-têtes actuels `File`, `SN`, `ParentEntryNum`, `ParentSN`, `Type`, `USN`, `LogfileSN` et `HasADS`, ce qui préserve les générations de numéros de séquence et les distinctions DOS/ADS. Les anciennes étiquettes exportées restent acceptées, et `SourceField` conserve l'orthographe de l'entrée réelle. L'entrée Hayabusa conserve son propre champ `Computer`. Les métadonnées du secteur de démarrage et des descripteurs de sécurité, qui n'ont pas d'horodatage d'événement, restent dans les résultats analysés d'origine ; elles ne créent pas d'événements de chronologie.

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
| `RecordID` | Identité de l'enregistrement propre à l'artefact. Ce n'est pas nécessairement un Record ID EVTX. |
| `Details` | Contexte structuré : horodatage d'origine, précision, base et rôle temporels, fichier analysé, enregistrement et emplacement d'entrée, et métadonnées de récupération/règle disponibles. Les valeurs égales à leur valeur par défaut sont omises, comme indiqué ci-dessous. |

En CSV, `Details` est une cellule JSON entre guillemets ; en JSONL, un objet. Le profil Timesketch renomme `Timestamp`, `TimestampType` et `Message` en `datetime`, `timestamp_desc` et `message` tout en conservant les autres champs de provenance. Ce sont les [trois champs requis pour l'import dans Timesketch](https://timesketch.org/guides/user/import-from-json-csv/).

`Details` contient délibérément un contexte sélectionné, et non les données binaires complètes ni tous les champs de l'enregistrement natif. Les chaînes, tableaux et objets longs sont tronqués et marqués `ProjectionOmitted`. Consultez `Details.ParsedFile`, `InputRecord` et, s'il est présent, `Location` pour examiner l'enregistrement natif complet. En CSV, le numéro d'enregistrement compte les enregistrements CSV après l'en-tête, et non les lignes physiques à l'intérieur des cellules entre guillemets. En JSONL, c'est le numéro de ligne ; en JSON, c'est le numéro du document de premier niveau, avec un emplacement imbriqué.

La sortie consolidée de `-j` et `super-timeline -d` regroupent les enregistrements identiques du
même chemin et volume d’une collecte. La version actuelle prime, puis le cliché antérieur le plus
récent. `AlsoInShadowCopies` énumère les autres sources et `DuplicateOf` désigne la source retenue
dans les tables individuelles. Ouvrez une table avec `-f` pour voir toutes les lignes.
`--include-collection-times` conserve les heures propres aux fichiers de raccourcis et de listes de
raccourcis de contenu identique.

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

Une date renseigne sur un objet enregistré ; elle ne prouve seule ni exécution ni attaque. Les adaptateurs distinguent :

| Artefacts | Interprétation chronologique |
|---|---|
| MFT | Dates SI et FN de modification, accès, changement de métadonnées et création ; les attributs FN nommés restent distincts. Avec `--sort`, les champs SI répétés sur les lignes de nom de fichier sont consolidés. Les dates partagées du fichier de base des lignes ADS sont exclues dans les deux modes. Les noms récupérés dans le slack d'enregistrements FILE conservent leurs événements FN récupérés. Un nom court 8.3 dont toutes les dates FN correspondent à celles de son nom long dans le même répertoire est écrit comme `Details.ShortName` sur les événements du nom long, au lieu de produire ses propres événements. Un nom court dont une date diffère conserve ses propres événements, de même que chaque nom court lorsque le répertoire contient plusieurs liens physiques de l'entrée dotés de noms courts. |
| I30 | Métadonnées FN/d'index stockées, avec le contexte de slack/récupération lorsqu'il est disponible. Ce ne sont pas des dates d'écriture de l'index de répertoire. |
| Journal USN | Horodatage de l'enregistrement du journal et motifs de mise à jour. Un enregistrement peut décrire plusieurs modifications ; il n'enregistre pas nécessairement leur heure de début précise. |
| LogFile | Instantanés d'horodatages redo/undo stockés et métadonnées de nom de fichier. Redo et undo restent séparés. Les LSN et les décalages de fichier sont des identifiants, jamais convertis en dates. |
| Prefetch | Heures d'exécution enregistrées. Avec `--sort`, elles sont consolidées avec l'export de chronologie Prefetch correspondant. Les métadonnées de création des volumes référencés sont étiquetées séparément. |
| Bases SQLite des navigateurs | Visites enregistrées, métadonnées de dernière visite des pages récupérées, début/fin des téléchargements, création/accès/expiration des cookies, et première/dernière utilisation de l'historique des formulaires ou marqueurs de suppression. La fin d'un téléchargement ne prouve pas à elle seule sa réussite ni une exécution ; l'expiration d'un cookie est une échéance configurée. L'état de récupération, la confiance et l'origine restent dans le contexte. |
| Internet Explorer / ancien Edge WebCache | Accès, création/modification, expiration et synchronisation des entrées stockées, débuts de téléchargement, métadonnées des cookies, et accès/nettoyage des conteneurs. La tenue du cache ne prouve pas automatiquement qu'un utilisateur a ouvert une page. |
| Outlook PST, OST, MSG et OFT | Envoi/remise des messages ; création/modification des dossiers, éléments et pièces jointes ; début/fin/rappels du calendrier ; début/échéance/achèvement/rappels des tâches ; et propriétés temporelles explicitement typées. Une date planifiée ne prouve pas qu'une réunion a eu lieu, qu'un rappel s'est déclenché ou qu'un programme s'est exécuté. Une date de remise stockée ne prouve pas que le message a été lu. |
| Journalisation des accès utilisateur (UAL) | Métadonnées de premier/dernier accès, insertion/création dans la base de données, première/dernière observation et heure de démarrage du système d'exploitation stockée. Le rôle, le compte, l'adresse source et les compteurs quotidiens restent du contexte. Les dates et compteurs quotidiens ne deviennent pas des connexions fictives à minuit ; les lignes d'identité et DNS sans heure restent dans les résultats analysés d'origine. |
| Analyse des stratégies de groupe | Création et modification des GPO et des filtres WMI et dernière modification de chaque attribut de GPO, de lien et de filtre WMI d'après les métadonnées de réplication (avec sa version et son contrôleur de domaine). Les modifications de préférences et le traitement de la stratégie de groupe sont des événements des fichiers de stratégie de groupe et de l'état des stratégies dans le registre. Une heure de modification n'indique pas qui a fait la modification ; les heures des fichiers de SYSVOL sont laissées à la `$MFT`. |
| [Stratégie de groupe](../artifacts/group-policy.md#timeline) (`group-policy`, `registry-group-policy`) | La chronologie distingue la modification de la préférence en UTC, la dernière écriture de la clé et le début et la fin du traitement. Elle écarte la date d’actualisation sans décalage fiable et les scripts déclarés sans horodatage. |
| [Active Directory (NTDS)](../artifacts/ntds.md#timeline-behavior) | Création et suppression d’objets, changements de mot de passe, expiration des comptes, changements d’appartenance aux groupes et dernière connexion, sur ce contrôleur de domaine et répliquée. La dernière connexion répliquée peut avoir jusqu’à 14 jours de retard. |
| [AD CS (CertLog)](../artifacts/certlog.md#timeline-behavior) | Dépôt de la demande, décision, révocation et première tentative de publication de la CRL, ainsi que la dernière si elle a eu lieu à un autre moment. La période de validité du certificat ne prouve pas quand il a été utilisé. |
| [BITS](../artifacts/bits.md#timeline-behavior) | Création de la tâche, dernière modification et fin du transfert. L’horodatage du fichier source reste dans les détails. |
| Amcache | Dernières écritures des clés d'inventaire, contexte de la clé du volume parent, dates d'installation enregistrées et métadonnées de liaison PE. La présence dans l'inventaire ou LinkDate ne prouve pas à elle seule l'exécution. |
| ShimCache | Modification de fichier stockée, métadonnées de mise à jour du cache et dernière écriture de la clé du cache. Aucune n'est automatiquement une heure d'exécution. |
| SRUM | Horodatage/intervalle du fournisseur, début de connexion, champs explicites de début/fin d'intervalle et métadonnées d'identifiant d'application. Les octets, les durées et les autres compteurs ne sont pas des dates. |
| LNK | Dates MAC de la cible, création des identifiants de suivi et dates des éléments shell. Elles décrivent les métadonnées stockées de la cible, pas forcément le moment où le raccourci a été ouvert. |
| Jump Lists | Métadonnées de dernière utilisation des entrées, création des identifiants de suivi et dates des cibles LNK intégrées. Par défaut, les dates de fichier du conteneur côté collecte sont omises. |
| Onglets du Bloc-notes | La date de fichier stockée de chaque onglet, étiquetée `Notepad tab stored file modification`, avec le chemin du fichier : la date de dernière écriture du fichier au moment où le Bloc-notes l'a lu ou enregistré, que le Bloc-notes conserve tant que l'onglet a des modifications non enregistrées. Ce n'est pas le moment où le texte a été saisi, et les dates propres des fichiers d'onglet proviennent du `$MFT`. |
| Cache bitmap RDP | Aucun événement : les tuiles mises en cache n'ont pas de dates. Leurs enregistrements restent dans les entrées analysées. |
| Notifications Windows | L'arrivée de chaque notification et la date à laquelle elle doit expirer ; la création du gestionnaire d'une application (l'application s'est inscrite aux notifications) et sa dernière modification ; l'ouverture d'un canal push et son expiration. Une arrivée montre que Windows a reçu la notification, pas que l'utilisateur l'a vue ; les expirations sont des échéances planifiées. |
| Chronologie Windows | Le début et la fin d'une activité, le moment où le service et l'appareil qui l'a enregistrée l'ont modifiée pour la dernière fois, celui où le cloud l'a créée, son expiration planifiée, ainsi que la création et l'expiration d'un envoi en attente, chacun libellé selon ce qu'il signifie. Une activité synchronisée peut provenir d'un autre appareil du compte et ne montre donc pas à elle seule que quoi que ce soit s'est exécuté sur cet ordinateur ; les expirations sont des échéances planifiées. |
| [Capability Access Manager](../artifacts/capability-access.md#timeline-behavior) | Le début et la fin de chaque utilisation (`Capability use started (webcam)`, `Capability use stopped (webcam)`), avec comme chemin le chemin du programme ou le nom de famille du package. Les lignes de demande d'autorisation, d'identité et de paramètre restent dans les entrées analysées. Une utilisation ne montre pas ce que le programme a enregistré. |
| [Données de diagnostic](../artifacts/event-transcript.md#timeline-behavior) | L'heure de chaque événement, libellée `Diagnostic data event (<event name>)`, avec comme chemin le binaire qui l'a journalisé ; la charge utile reste dans les entrées analysées. L'heure est celle de l'horloge du client de télémétrie, qui peut différer de l'horloge système. |
| Journaux d'utilisation du CLR .NET | Aucun événement : les journaux ne contiennent aucune heure. Utilisez les enregistrements `$MFT` et du journal USN de chaque fichier journal. Leurs enregistrements restent dans les entrées analysées. |
| Historique PowerShell | Aucun événement : les lignes de l'historique n'ont pas de dates, et `FileLastWriteTime` est la date du fichier, pas celle d'une commande. Leurs enregistrements restent dans les entrées analysées. |
| Corbeille | Date à laquelle chaque élément a été déplacé dans la Corbeille, avec l'utilisateur de la corbeille, le chemin d'origine et la présence ou non du contenu supprimé dans la collecte. Ce n'est ni la date à laquelle la Corbeille a été vidée, ni les dates de fichier propres à l'élément. |
| Journaux des outils d'accès à distance | L'heure de chaque événement, étiquetée avec l'outil et l'événement (`AnyDesk session request`, `TeamViewer connection`), et la fin d'une connexion. Une heure locale sans décalage nécessite `--assume-offset` ; le `SPLog.txt` de Splashtop n'écrit pas l'année et le `user.config` de ScreenConnect aucune heure, leurs enregistrements restent donc non datés. |
| Index de Windows Search | Les dates de création, de modification et d'accès que l'indexeur a copiées depuis chaque élément, le moment où il a indexé l'élément, la date de visite d'un élément de l'historique d'Internet Explorer et le début et la fin d'une activité ; la date de modification du collecteur uniquement pour un élément dont le magasin de propriétés ne contient aucune date de modification. Il en va de même pour l'index ESE et l'index SQLite. Une date d'indexation est le moment où l'indexeur a lu l'élément, pas celui où un utilisateur l'a ouvert. |
| [Caches de miniatures](../artifacts/thumbcache.md#timeline-behavior) | Seul l'index de Windows Vista contient des dates : la dernière modification du fichier source, une fois pour chaque cache qui contient la miniature. Ce n'est pas le moment où la miniature a été créée ou affichée. Les caches de Windows 7 et des versions ultérieures ne produisent aucun événement. |
| Historique des détections Defender | Dates de première détection, de dernier changement de statut et de correction, sur l'enregistrement de chaque ressource. La date de début du suivi est un entier lu comme un FILETIME, utilisé uniquement avec `--include-interpreted-times`. |
| Quarantaine Defender | Horodatage de l'entrée et dates de création/accès/écriture stockées de la ressource. Les heures d'extraction ne prouvent aucune activité sur le poste. |
| BAM, UserAssist, FeatureUsage | Champs d'activité enregistrés lorsqu'ils sont présents, le contexte de dernière écriture de la clé restant distinct. Un compteur sans heure ne crée pas d'événement. |
| RecentDocs, MRU, ouverture/enregistrement MRU, ShellBags, Office | Dates d'utilisation, d'approbation et d'éléments shell enregistrées, et contexte de clé. L'heure de la clé d'une liste n'est pas l'heure de dernière utilisation de chacun de ses éléments. |
| SAM et secrets LSA | Métadonnées enregistrées d'ouverture de session, de mot de passe et d'expiration des comptes ou de définition des secrets, et heures des clés associées. Elles ne remplacent pas les journaux d'événements d'authentification. |
| [DPAPI](../artifacts/dpapi.md#timeline-behavior) | Dernière écriture d'un identifiant du Gestionnaire d'identification (seulement une fois ouvert : son heure est chiffrée), dernière écriture d'un identifiant du coffre et expiration de la clé maîtresse préférée, avec la cible ou le fichier comme chemin. Aucun événement ne contient de secret, même à partir d'une sortie produite avec `--reveal`. Les clés maîtresses et les entrées CREDHIST ne contiennent aucune heure qui leur soit propre. |
| [Référentiel WMI](../artifacts/wmi-repository.md#timeline-behavior) | Non placées dans la chronologie. Les heures d’en-tête du référentiel indiquent quand le service WMI a ouvert le référentiel, pas quand un objet a été créé ou modifié. Les lignes sont comptabilisées comme non datées. |
| Services, TaskCache, persistance du registre, BCD | Métadonnées des clés et de la configuration, et heures de tâches explicitement enregistrées. Les écritures de clé de service ne prouvent pas à elles seules que le service s'est exécuté. |
| Réseaux et USB | Champs de profils/baux réseau et d'installation/arrivée/retrait des périphériques, avec le contexte des clés de registre. Les heures natives des MountPoints2 des utilisateurs pour l'USB conservent comme source la ruche utilisateur correspondante. |
| Informations système, programmes installés, AppCompat, historique applicatif | Champs explicites d'installation, d'arrêt, d'inventaire/activité et métadonnées de clé. Les tableaux natifs de profils/versions des informations système conservent leurs dates imbriquées. |
| Stratégie d'audit, paramètres de sécurité, MuiCache, registre générique | Heures de dernière écriture des clés lorsqu'elles sont fournies ; les valeurs et compteurs sans heure restent disponibles dans l'entrée native. |
| Persistence Hunter | Dernière écriture de la clé à l'appui et heure de la modification corrélée. Un résultat n'est en soi ni une installation datée ni un verdict de compromission. |
| Journaux du Pare-feu Windows | L'heure de chaque ligne, étiquetée avec ce qu'a fait le pare-feu (`Windows Firewall allowed inbound connection`, `Windows Firewall dropped inbound packet`) ou, pour une ligne `INFO-EVENTS-LOST`, avec `Windows Firewall could not log every event` ; le protocole, les adresses et les ports servent de chemin. Les heures sont locales sans décalage et nécessitent donc `--assume-offset`. Une connexion autorisée ne montre pas que la session a abouti. |
| IIS | Heure journalisée de chaque requête correspondant à une règle Sigma ; le titre de la règle sert de type d'horodatage. L’option `--include-iis-requests` ajoute toutes les lignes de `IIS-Requests` aux alertes. Une correspondance peut venir d'une sonde ou d'une tentative infructueuse : vérifiez le statut HTTP. |
| Journaux d'accès d'Apache, de Nginx et de Tomcat | De même pour `WebAccessLogs-SigmaAlerts` : chaque correspondance à l'heure de sa requête, convertie en UTC à partir du décalage journalisé. L'option `--include-web-requests` ajoute toutes les lignes de `WebAccessLogs-Requests` ; les lignes qui ne sont pas des lignes de journal d'accès n'ont pas d'heure et sont laissées de côté. |
| Hayabusa | Horodatage de l'événement/alerte avec la règle, le niveau, le canal, l'ID d'événement et le contexte détaillé disponible. Les règles multiples et les lignes de corrélation distinctes restent séparées. |

L'export par défaut conserve toutes les projections de dates, y compris les métadonnées répétées ; seules les dates FN d'un nom court 8.3 qui répètent celles de son nom long sont écrites une seule fois, comme décrit ci-dessus. Il n'effectue ni tri global ni consolidation des doublons. Avec `--sort`, les projections en double sont consolidées ; un export trié peut donc compter moins de lignes qu'un export non trié des mêmes entrées. Les dates égales de sens ou de sources différents restent distinctes dans les deux modes. L'identité d'un doublon comprend l'ordinateur, la source, l'artefact, l'enregistrement, le sens de l'heure et l'état de récupération. Les lignes consolidées indiquent `DuplicateCount` et un nombre limité de chemins et champs source alternatifs. Des sources distinctes ne sont jamais fusionnées au seul motif que leurs chemins et horodatages se ressemblent. Lorsque la source brute ne peut pas être résolue, l'identité de l'enregistrement d'entrée est conservée pour ne pas confondre des captures différentes.

`--merge-times` écrit une seule ligne pour les événements d'un enregistrement qui partagent le même horodatage, lorsque seuls leur sens et leur champ source diffèrent. `TimestampType` et `SourceField` listent alors chaque valeur fusionnée dans l'ordre de projection, séparées par ` | `, par exemple `MFT SI Data modified | MFT SI Metadata changed | MFT SI Created`. Un filtre portant sur un seul sens doit le rechercher dans la liste. Les événements dont le chemin, la source ou `Details` diffèrent restent sur leurs propres lignes.

### Précision, heure locale et hypothèses { #precision-local-times-and-assumptions }

Les champs UTC connus et les horodatages avec un décalage explicite sont normalisés en UTC. Les valeurs d'origine et leur précision enregistrée sont conservées, y compris les FILETIME à 100 ns. Un parseur source ou une visionneuse en aval peut avoir déjà arrondi une heure ; cette commande ne peut pas restaurer la précision perdue.

Certains champs d'éléments shell/FAT contiennent des heures locales, même lorsqu'un parseur en amont les sérialise avec `Z`. La chronologie conserve la valeur analysée et l'origine du champ ; elle ne peut ni retrouver le fuseau horaire manquant du poste ni valider une conversion faite en amont. Vérifiez l'artefact brut et les paramètres du poste avant d'utiliser une telle heure pour une corrélation précise entre hôtes.

Un horodatage naïf sans fuseau horaire défini par un artefact est considéré comme non résolu, plutôt que traité silencieusement comme UTC. Si les preuves le justifient, indiquez un décalage fixe signé :

```bash
juntei super-timeline -f Amcache.jsonl --input-artifact amcache \
  --assume-offset "+09:00" -o Timeline.csv
```

Les valeurs ne comportant qu'une date exigent aussi cette option. Leur ancrage à minuit est étiqueté comme une hypothèse de **précision journalière** ; ce n'est pas un événement observé à minuit. Les noms de fuseaux horaires et les règles d'heure d'été ne sont pas acceptés. Les valeurs manquantes, nulles, non valides ou hors plage ne produisent pas d'événements synthétiques à l'epoch Unix. Une date de 1970 valide et explicitement enregistrée est conservée.

Quatre catégories sont exclues par défaut :

- `--include-collection-times` : métadonnées des fichiers sources LNK/Jump List sur le système de collecte/analyse, étiquetées `collection_filesystem` et séparées de l'activité du poste.
- `--include-interpreted-times` : valeurs QWORD du registre générique interprétées en FILETIME. Elles portent `interpreted_value` car beaucoup sont des compteurs.
- `--include-iis-requests` : toutes les requêtes IIS, y compris celles qui ont déclenché une alerte, étiquetées `IIS HTTP request`. Un serveur web très sollicité peut en journaliser des millions.
- `--include-web-requests` : toutes les requêtes Apache, Nginx et Tomcat, y compris celles qui ont déclenché une
  alerte, étiquetées `Apache HTTP request`, `Nginx HTTP request` ou `Tomcat HTTP request`
  (`Web server HTTP request` lorsque le serveur n'est pas connu).

## Sortie et enregistrements ignorés { #output-and-skipped-records }

La commande écrit **uniquement la chronologie** sélectionnée avec `-o`, au format choisi avec `-t` (`csv` par défaut, ou `jsonl`). Elle ne crée pas de fichiers annexes d'enregistrements sans date, de diagnostic ou de résumé, ni de fichiers de diagnostic intermédiaires par enregistrement. Les fichiers annexes existants issus d'exécutions précédentes restent intacts.

Par défaut, la sortie est compacte et compressée avec gzip. `-o SuperTimeline.csv` crée `SuperTimeline.csv.gz`. Pour un fichier non compressé, utilisez `--no-compression` avec un nom sans suffixe `.gz`. `--full` conserve les messages, les détails et les lignes distinctes des noms courts de la MFT. Les deux options sont indépendantes.

Un nom court de la MFT est regroupé uniquement si la correspondance est unique dans les deux sens et si les horodatages FN concordent avant le filtrage par date. Les noms ambigus conservent leurs propres lignes.

Un nom regroupé utilise le fichier analysé, l'enregistrement d'entrée, l'emplacement et le champ source de la ligne du nom long. Lorsqu'une référence diffère, consultez `ShortNameInputRecord`, `ShortNameLocation` ou `ShortNameSourceField` dans `Details` pour retrouver le nom court. Timesketch conserve son message obligatoire dans les deux modes.

Le résumé du terminal indique le nombre d'événements chronologiques et d'enregistrements sans date. Les nombres d'horodatages non valides et de fuseaux horaires non résolus sont affichés séparément lorsqu'ils ne sont pas nuls. Avec `--sort`, il indique également le nombre de doublons consolidés. Il indique aussi combien de dates de noms courts ont été conservées sur le nom long et, avec `--merge-times`, combien d'événements ont été fusionnés dans la ligne d'un autre événement. Conservez les résultats analysés d'origine pour les enregistrements qui ne produisent pas d'événement de chronologie et pour le contexte complet de l'artefact.

Les dates valides en attente d'une hypothèse de fuseau horaire justifiée comptent comme des fuseaux horaires non résolus, plutôt que comme des horodatages invalides. Aucun horodatage n'est inventé, et les enregistrements sans heure exploitable associée ne sont pas insérés dans la chronologie sous forme d'événements synthétiques à l'epoch Unix.

Les enregistrements dont les heures valides se situent en dehors de la plage demandée sont comptés comme filtrés et non comme sans date. Une exportation réussie signifie que les entrées analysées sélectionnées ont été traitées avec succès ; cela ne signifie pas que chaque artefact a été collecté, que chaque champ a un horodatage ou que chaque attaque est détectable.

Les exports CSV peuvent aplatir les métadonnées imbriquées : les profils des informations système, les points de montage USB des utilisateurs, les éléments shell et d'autres contextes structurés peuvent être plus riches en JSON/JSONL natif. Utilisez l'entrée native lorsque ces champs comptent. La chronologie ne peut pas reconstruire des données omises par un export CSV. Les identifiants d'artefact non pris en charge et les fichiers d'entrée mal formés provoquent une erreur au lieu d'un succès contenant des résultats partiels.

## Performances et protection des sorties { #performance-and-output-safety }

Les entrées sont lues en flux et traitées en parallèle. Par défaut, chaque thread écrit un fragment d'événements formatés ; les fragments sont concaténés dans l'ordre des fichiers d'entrée, sans tri ni relecture de leurs structures d'événements. Le CSV n'a qu'un en-tête, même avec plusieurs fichiers. L'ordre de sortie est déterministe quel que soit le nombre de threads, mais n'implique aucune chronologie.

`Input files` affiche la taille combinée des entrées analysées sélectionnées et des chronologies Hayabusa. `Results saved` indique la taille du fichier de chronologie enregistré. Les deux utilisent les mêmes unités `KiB`/`MiB`/`GiB` lisibles par l'homme que `auto-parse`.

Avec `--sort`, les tampons débordent dans un répertoire temporaire privé, puis des passes de fusion bornées produisent une sortie chronologique. Le tri utilise les secondes entières et les nanosecondes, y compris pour les dates antérieures à 1970. L'ordre des événements de même heure est déterministe, quels que soient le nombre de threads et le budget de tri. Une barre de progression avance à chaque événement traité pendant les fusions intermédiaires et finales, passes répétées comprises. Elle s'affiche dans un terminal et est masquée quand la sortie est redirigée.

`--memory-limit` ne s'applique qu'avec `--sort` : c'est le **budget total des tampons de tri**, pas une limite de mémoire RSS du processus. Les enregistrements d'entrée, le surcoût des objets et chaînes JSON, les tampons CSV et les enregistrements de fusion demandent de la mémoire supplémentaire. Le nombre de threads est réduit pour les petits budgets. `--max-record-size` limite la taille d'un enregistrement d'entrée analysé (16 MiB par défaut) ; un tableau ou rapport JSON indenté compte comme un seul document d'entrée de premier niveau. Les documents plus grands peuvent exiger une limite plus élevée ou, de préférence, JSONL. La lecture anticipée du parseur CSV compte aussi dans cette limite.

L'espace temporaire doit contenir les fragments d'événements formatés (par défaut) ou les enregistrements de tri développés et les passes de fusion (`--sort`), en plus des résultats. Les deux modes préparent les sorties dans un espace temporaire et empêchent toute publication si une entrée échoue. Un enregistrement peut produire beaucoup d'événements : la chronologie peut largement dépasser l'entrée. Filtrez la période ou les artefacts si nécessaire et choisissez un volume temporaire disposant d'assez d'espace libre.

Ctrl+C annule de manière coopérative, supprime les répertoires privés de tri et de préparation et quitte avec le code `130`. Sur Linux et macOS, cela s'applique également à SIGTERM et SIGHUP. L'annulation est vérifiée lors de la lecture, de la normalisation, de la fusion et de l'écriture de la chronologie, avant le début de la publication. Un arrêt impossible à intercepter ou une coupure de courant peut toujours laisser des fichiers temporaires.

Les sorties existantes nécessitent `-C`. La chronologie ne doit pas écraser les entrées, les manifestes, les preuves locales référencées ou leurs répertoires de preuves protégés. Les erreurs d'entrée ou les échecs de tri laissent la chronologie existante intacte. La chronologie terminée est préparée à côté de sa destination et la remplace de manière atomique. Utilisez un nouveau nom de fichier de sortie pour chaque exécution lorsque la conservation d’une exportation complète antérieure est importante.

## Nouveaux parseurs multi-tables { #newer-multi-table-parsers }

Le JSON/JSONL natif contient le nom de chaque table. Pour un CSV autonome, les adaptateurs des navigateurs, de WebCache et d'Outlook identifient sa table d'après le schéma des colonnes : renommer le CSV ou utiliser les suffixes de source de l'analyse automatique ne change donc pas l'interprétation des horodatages. UAL conserve ses champs d'horodatage connus et explicites ; les compteurs d'accès et les textes sans rapport qui ressemblent à des dates ne sont pas interprétés comme des dates.

Les propriétés Outlook ne sont projetées que si leur type déclaré est temporel, simple ou multiple. Une date textuelle reste du texte. Les messages intégrés conservent leurs identifiants d'élément et leurs références parentes, et les heures d'extraction des pièces jointes ne remplacent pas leurs horodatages stockés. Les lignes de fichiers, destinataires, contacts ou propriétés sans date restent dans les données natives, et le résumé du terminal les compte comme enregistrements sans date.

Les mêmes schémas de sortie CSV et JSONL s'appliquent à ces parseurs ; l'ajout d'un nouvel artefact n'ajoute pas des centaines de colonnes CSV. Le contexte propre à chaque artefact reste dans `Details`.

## Pour approfondir { #further-details }

- [Import Timesketch CSV/JSONL](https://timesketch.org/guides/user/import-from-json-csv/)
- [Expansion des horodatages Plaso et ancien format CSV](https://plaso.readthedocs.io/en/latest/sources/user/Output-format-l2tcsv.html)
- [Sortie et formatage Plaso](https://plaso.readthedocs.io/en/latest/sources/user/Output-and-formatting.html)
- [Preuves et interprétation](../overview/evidence-model.md)
- [Formats de sortie](../getting-started/output-formats.md)
