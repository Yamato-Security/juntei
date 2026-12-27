# Données de diagnostic (EventTranscript.db) { #diagnostic-data-eventtranscriptdb }

## Ce que la base de données enregistre { #what-the-database-records }

Windows envoie des données de diagnostic à Microsoft par l'intermédiaire du service Expériences des utilisateurs
connectés et télémétrie (`DiagTrack`). Avec **Activer la Visionneuse de données de diagnostic** (Paramètres >
Confidentialité et sécurité > Diagnostics et commentaires, sous Afficher les données de diagnostic), le service
conserve aussi une copie de chaque événement dans une base de données SQLite, `EventTranscript.db`, que l'application
Visionneuse de données de diagnostic affiche. Ce paramètre est désactivé par défaut : la plupart des ordinateurs
n'ont donc pas cette base de données.

Chaque événement a un nom (comme `Win32kTraceLogging.AppInteractivitySummary` ou
`Microsoft.NotepadApp.ProcessLaunchStart`), une heure, le SID de l'utilisateur qu'il concerne (vide pour le
système), le binaire qui l'a journalisé, le producteur (Windows, Microsoft Edge et d'autres) et une charge utile
JSON : `data` contient les champs propres à l'événement, `ext` l'appareil, le système d'exploitation, l'application
et l'utilisateur dont il provient. Des balises de confidentialité classent les événements : Browsing History,
Product and Service Usage, Product and Service Performance, Software Setup and Inventory, Device Connectivity and
Configuration et d'autres (noms anglais, tels que la base de données les stocke). Parmi les événements utiles à une
investigation :

- `Win32kTraceLogging.AppInteractivitySummary` : une application au premier plan, avec son
  `AggregationStartTime`, la durée pendant laquelle elle a eu le focus et les secondes de saisie au clavier, à la
  souris et par d'autres moyens, par identifiant et version d'application ;
- les événements `…HistoryJournal…` de Microsoft Edge (balisés Browsing History) : les pages visitées, avec
  `navigationUrl`, le titre de la page, l'onglet et la page de provenance (referrer) ;
- les lancements d'applications (`Microsoft.NotepadApp.ProcessLaunchStart` et d'autres), les événements
  d'installation et de mise à jour de logiciels, les appareils et leurs pilotes.

<span class="evidence-strength">Meilleure conclusion :</span> le client de télémétrie a enregistré cet événement,
avec cette charge utile, à l'heure de l'événement selon sa propre horloge. Ce que montre un événement dépend de son
producteur et de sa charge utile : beaucoup d'événements sont des résumés périodiques ou des rapports d'état, et non
des actions.

## Emplacement et collecte { #location-and-collection }

```text
C:\ProgramData\Microsoft\Diagnosis\EventTranscript\EventTranscript.db
C:\ProgramData\Microsoft\Diagnosis\EventTranscript\EventTranscript.db-wal
C:\ProgramData\Microsoft\Diagnosis\EventTranscript\EventTranscript.db-shm
```

La base de données n'existe que tant que la visionneuse est activée : la désactiver supprime la base de données. Le
service la garde ouverte en mode journal à écriture anticipée (WAL) de SQLite ; ses événements les plus récents ne
se trouvent donc que dans `EventTranscript.db-wal` jusqu'à ce que SQLite les recopie dans le fichier de base de
données. Collectez toujours le fichier `-wal` ; le fichier `-shm` n'est qu'un index du journal et n'est pas
nécessaire. Copiez les fichiers depuis un cliché instantané de volume ou avec un collecteur capable de lire les
fichiers verrouillés. L'entrée par répertoire et `auto-parse` lisent chaque `EventTranscript.db` à n'importe quelle
profondeur, avec les fichiers situés à côté ; utilisez `-f` pour une seule base de données.

Les paramètres se trouvent dans le Registre : `HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Diagnostics\DiagTrack\EventTranscriptKey`
(`EnableEventTranscript` à 1 tant que la visionneuse est activée) et le niveau des données de diagnostic dans
`HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\DataCollection` (`AllowTelemetry` à 3 pour les données de
diagnostic facultatives). Juntei ne les lit pas.

## Précautions d'analyse { #analyst-cautions }

- `Time` est la colonne `timestamp` de l'événement, un FILETIME en UTC. Elle désigne le même instant que le `time`
  de la charge utile dans toutes les bases de données testées. C'est toutefois l'horloge du client de télémétrie,
  qui peut différer de l'horloge système : sur une VM de laboratoire mise en pause puis reprise, chaque heure
  d'événement avait 4 jours et 10 heures de retard sur l'horloge système, car Windows avançait l'horloge système
  après chaque reprise et l'horloge du client de télémétrie ne suivait pas. Comparez quelques événements à d'autres
  sources avant de vous fier aux heures. Un événement `AppInteractivitySummary` y aide : son heure est la fin de
  son agrégation, donc son `AggregationStartTime` plus `AggregationDurationMS` doit être proche de l'heure de
  l'événement, et son `AggregationStartTime` provenait de l'horloge système dans la base de données de la VM de
  laboratoire.
- Par défaut, la base de données conserve jusqu'à 1 Go ou 30 jours d'événements, selon la limite atteinte en
  premier, et les événements plus anciens sont supprimés (d'après la documentation de Microsoft sur la Visionneuse
  de données de diagnostic ; l'application peut modifier ces limites).
  `TelClientSynthetic.EventTranscriptEnabled_0` enregistre le moment où la visionneuse a été activée : c'était le
  premier événement sur la VM de laboratoire.
- `UserSID` est vide pour les événements système. Les SID connus sont nommés dans `User` ; le SID d'un compte local
  ou de domaine n'est pas résolu en nom, car la base de données n'en contient pas. Les `ext.user.localId` et
  `ext.device.localId` de la charge utile sont des identifiants de l'utilisateur et de l'appareil pour la
  télémétrie, pas des noms.
- `LoggingBinary` est le programme ou la DLL qui a journalisé l'événement (`svchost_?<dll>?` pour un service
  hébergé dans `svchost.exe`, un nom complet de package pour une application empaquetée, `?unknown?` lorsque
  Windows ne le connaissait pas). Ce n'est pas toujours le programme dont parle l'événement : lisez la charge
  utile.
- Les balises proviennent des propres tables de la base de données (`event_tags` et `tag_descriptions`), en anglais
  lorsque la base de données leur donne un nom anglais.
- Une charge utile est conservée telle quelle, en tant qu'objet JSON. Une charge utile qui n'est pas un objet JSON,
  ou qui dépasse 1 Mio, est conservée sous forme de texte (tronqué à 1 Mio) et signalée dans `Problems`.
- Le fichier `-wal` conserve des versions plus anciennes des pages. Les événements supprimés qui y subsistent, ou
  dans l'espace libre, sont récupérés avec le `Status` `Deleted`, un niveau de confiance et l'endroit où ils ont
  été trouvés. Les copies d'événements encore présents dans la table ne sont pas écrites ; les enregistrements
  récupérés par carving (reconstruits d'après la structure de la table) qui n'ont pas d'heure sont écartés et
  comptés dans les problèmes de la base de données.

## Analyser avec Juntei { #parse-with-juntei }

```text
Usage: juntei parse-sqlite event-transcript <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Directory to search recursively for EventTranscript.db
  -f, --file <FILE>      File path to EventTranscript.db (its -wal file next to it is read too)

Output:
  -o, --output <FILE>       Save every record to this file
  -t, --output-type <TYPE>  csv (default), json or jsonl
  -C, --clobber             Overwrite the output file when saving
```

```bash
juntei parse-sqlite event-transcript -d EventTranscript -o event-transcript.csv
juntei parse-sqlite event-transcript -f EventTranscript.db -t jsonl \
  | jq 'select(.EventName | test("HistoryJournal")) | {Time, url: .Payload.data.navigationUrl}'
```

CSV est le format de fichier par défaut. Avec `-t csv`, `-t json` ou `-t jsonl` sans `-o`, les enregistrements sont
écrits sur stdout. Sans aucune de ces options, seul un résumé s'affiche. Ajoutez `-C` pour écraser une sortie
existante. La sortie n'est jamais écrite par-dessus la base de données ni par-dessus son fichier `-wal` ou `-shm`,
même avec `-C`.

Juntei lit la base de données sans SQLite et sans la modifier, en appliquant les trames validées de son fichier
`-wal` comme le ferait SQLite. Il écrit un enregistrement par ligne de `events_persisted`, avec son producteur, son
groupe de fournisseurs, ses balises et ses catégories tirés de leurs tables, puis les événements supprimés
récupérés. Les colonnes sont trouvées par leur nom : les noms de producteur du `user_version` 11
(`producer_id_text`) et 12 (`producer_id_name`) sont donc lus tous les deux, et une base de données sans les tables
de correspondance conserve ses identifiants. Jusqu'à 5 000 000 d'événements sont lus dans une même base de données.

Le résumé compte les bases de données (et combien ont eu un fichier `-wal` appliqué), les événements, les noms
d'événements, les événements par producteur, les SID d'utilisateur, la plage des heures des événements, les
événements sans heure, les événements supprimés récupérés, les lignes issues de trames de journal non validées ou
invalides et les problèmes. Une base de données dont le fichier `-wal` est manquant, illisible ou endommagé est
signalée et lue dans la mesure du possible. Un fichier nommé `EventTranscript.db` qui n'est pas cette base de
données est signalé et ignoré ; les autres bases de données sont tout de même lues.

## Champs de sortie { #output-fields }

| Champ | Interprétation |
|---|---|
| `SourceFile` | La base de données lue, relative au répertoire d'entrée, ou son nom avec `-f`. |
| `Status` | `Live` désigne les lignes actuelles et `Deleted` les lignes supprimées récupérées. `Uncommitted` indique une transaction non validée et `InvalidWAL` une trame de journal invalide. Ces deux catégories restent dans l’export mais sont exclues du décompte des suppressions et de `super-timeline`. |
| `Time` | L'heure de l'événement (UTC), tirée de `timestamp`, selon l'horloge du client de télémétrie. |
| `EventName`, `EventNameHash` | `full_event_name` (le nom du fournisseur et celui de l'événement) et son hachage, que les tables de balises utilisent. |
| `Producer`, `ProducerID` | Le nom du producteur tiré de `producers` (Windows, Microsoft Edge et d'autres) et son identifiant. |
| `ProviderGroupGUID`, `ProviderGroupID` | Le GUID du groupe de fournisseurs tiré de `provider_groups`, et son identifiant. |
| `LoggingBinary`, `FriendlyLoggingBinary` | Le binaire qui a journalisé l'événement et son nom convivial, sans les caractères NUL par lesquels se terminent certaines lignes. |
| `UserSID`, `User`, `UserSource` | Le SID que l'événement concerne, tel que stocké. `User` nomme uniquement les SID connus (`UserSource` `WellKnownSID`) ; vide pour tout autre SID. |
| `Tags` | Les balises de confidentialité de l'événement, tirées de `event_tags` et `tag_descriptions` (séparées par `, ` en CSV). Une balise sans description conserve son numéro. |
| `Categories` | Les catégories de l'événement, tirées de `event_categories` et `categories`, lorsque la base de données en contient. |
| `EventKeywords`, `IsCore`, `CompressedPayloadSize` | Tels que stockés : les bits de mots-clés de l'événement, s'il s'agit d'un événement principal et la taille compressée de la charge utile lors de l'envoi. |
| `Payload` | La charge utile JSON : du texte JSON compact en CSV, l'objet lui-même en JSON et JSONL. Du texte lorsqu'elle n'est pas un objet JSON ou qu'elle est trop longue (voir `Problems`). |
| `RowID` | L'identifiant de ligne de l'événement. |
| `OtherColumns` | Les colonnes de la ligne qui ne sont pas interprétées et qui ont une valeur (`extra1` à `extra3`). |
| `Confidence`, `RecoveredFrom`, `LostColumns` | Pour une ligne récupérée : le degré de certitude de la correspondance avec sa table, l'endroit où son enregistrement a été trouvé (page, décalage, espace libre ou une ancienne trame `-wal`), et les colonnes dont les valeurs ont été perdues. |
| `Problems` | Heures qui n'en sont pas, identifiants absents de leur table, charges utiles qui ne sont pas des objets JSON ou qui ont été tronquées, et dommages. Ne les masquez pas. |

Une heure à 0 donne un champ vide ; une heure qui n'est pas un FILETIME postérieur à 1980 est omise de son champ et
nommée dans `Problems`. JSON et JSONL ont les mêmes champs dans le même ordre, avec des valeurs typées : les nombres
restent des nombres et les valeurs manquantes valent `null`. `Tags`, `Categories` et `LostColumns` sont des listes,
`Payload` et `OtherColumns` des objets. `auto-parse -Z` convertit `Time` et laisse la charge utile telle que
stockée.

## Comportement dans la chronologie { #timeline-behavior }

`auto-parse` enregistre les données dans `SystemInformation/EventTranscript.csv` (ou `.json`/`.jsonl`) et les
ajoute à la chronologie combinée `-j`. `super-timeline` crée un événement de chronologie par événement daté :

| Champ | Événement |
|---|---|
| `Time` | `Diagnostic data event (<event name>)` |

Il est `recorded_activity`. Le chemin de l'événement est le binaire qui l'a journalisé, et son utilisateur le nom
connu, sinon le SID. La charge utile reste uniquement dans la sortie analysée. Un événement sans heure reste dans
la sortie analysée et est compté comme non daté.

## Stratégie d'investigation { #investigation-strategy }

1. Vérifiez d'abord l'horloge : comparez les heures du premier et du dernier événement avec l'heure de la collecte,
   et le `AggregationStartTime` d'un événement `AppInteractivitySummary` avec l'heure de cet événement.
2. Filtrez `Tags` sur Browsing History et lisez `Payload.data.navigationUrl` pour connaître les pages qu'Edge a
   ouvertes.
3. Lisez les événements `AppInteractivitySummary` pour connaître les applications au premier plan, pendant combien
   de temps et avec quelle quantité de saisie, et les événements de lancement d'application pour les programmes
   démarrés.
4. Examinez les `Tags` Software Setup and Inventory pour repérer les logiciels installés, mis à jour ou supprimés.
5. Corroborez avec [Navigateurs web](browser.md), [Chronologie Windows](activities-cache.md), [SRUM](srum.md),
   [Prefetch](prefetch.md) et les journaux d'événements.

## Versions testées { #tested-versions }

- La base de données publique de Plaso : Windows 10 build 19041, `user_version` 11, 2 526 événements de Windows
  et de Microsoft Edge ; les valeurs correspondent au test de Plaso.
- La base de données d'une VM de laboratoire : Windows 11 build 26300, `user_version` 12, avec son fichier `-wal`.
  Six de ses événements sont conservés dans les tests, avec leurs identifiants remplacés.
- Des bases de données synthétiques : des balises en deux langues, des catégories, des producteurs et des groupes
  de fournisseurs qui ne pointent vers rien, des charges utiles qui ne sont pas du JSON ou qui sont trop longues,
  des heures manquantes, des événements supprimés et non validés, la table des événements sans ses tables de
  correspondance, et des fichiers endommagés, manquants et étrangers.

Les résultats ont été comparés à une lecture indépendante faite avec le module `sqlite3` de Python. Voir
[Validation](../resources/validation.md#diagnostic-data).

## Plus de détails { #further-details }

- [Microsoft — Vue d'ensemble de la Visionneuse de données de diagnostic](https://learn.microsoft.com/en-us/windows/privacy/diagnostic-data-viewer-overview)
- [SQLite — journalisation à écriture anticipée](https://www.sqlite.org/wal.html)
- [Plaso — parseur EventTranscript](https://github.com/log2timeline/plaso/blob/main/plaso/parsers/sqlite_plugins/windows_eventtranscript.py)
