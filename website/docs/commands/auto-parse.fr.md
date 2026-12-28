# Analyse automatique des collectes { #automatic-collection-parsing }

`auto-parse` est le moyen le plus rapide de transformer une collecte de triage Windows portant sur plusieurs ordinateurs en un
répertoire d'analyse structuré. Indiquez-lui la racine des preuves et un nouveau répertoire de sortie. Il découvre
les systèmes collectés, identifie leurs noms d'ordinateur et exécute en parallèle tous les parseurs Juntei
compatibles.

```bash
juntei auto-parse -d <EVIDENCE> -o <OUTPUT>
```

La sortie par défaut est au format CSV. Ajoutez une chronologie JSONL pour `jq` ou pour l'importation dans un SIEM tout en conservant ces résultats
CSV :

```bash
juntei auto-parse -d <EVIDENCE> -o <OUTPUT> -j <OUTPUT>/timeline.jsonl
```

!!! warning "Séparez l'arborescence de sortie de celle des preuves"
    Juntei refuse un répertoire de sortie situé à l'intérieur de `<EVIDENCE>` ou contenant `<EVIDENCE>`. Cela
    évite que des données générées soient redécouvertes comme preuves et empêche `--clobber` de
    toucher aux fichiers de la collecte source.

## Images disque VHDX { #vhdx-disk-images }

Sur les volumes NTFS des images VHDX, E01 et Ex01, Juntei lit par blocs les fichiers Windows Overlay Filter (WOF) stockés localement (XPRESS4K, XPRESS8K, XPRESS16K et LZX). Il examine le contenu décompressé, ignore les alias d’exécution d’applications et les jonctions de répertoires et signale les fichiers illisibles dans `ImageErrors`. Les fichiers OneDrive téléchargés et les dossiers OneDrive sont lus comme les autres fichiers et dossiers. Les liens symboliques et les fichiers disponibles uniquement en ligne n’ont pas de données locales : ils deviennent des espaces réservés vides et ne sont signalés dans `ImageErrors` que si un parseur devait les lire.

Avec `--vhdx`, `auto-parse` lit VHDX nativement sous **Linux, macOS et Windows**, via [ys-vhdx-parser](https://github.com/Yamato-Security/ys-vhdx-parser). Aucun montage système, FUSE ou droit administrateur n’est nécessaire.

```bash
# A directory of images, searched recursively
juntei auto-parse -d /cases/vhdx --vhdx -o parsed
# One image
juntei auto-parse -d host1.vhdx --vhdx -o parsed -j timeline.jsonl
```

Avec `--image-layout auto`, un volume dont la racine contient un dossier `Windows` et aucun marqueur de collecte est traité comme un disque pour la récupération des index de répertoire. Utilisez `--image-layout collection` pour une collecte logique, en particulier si elle a été aplatie à la racine du volume : seuls les index exportés sont alors lus. Utilisez `--image-layout disk` pour récupérer explicitement les index natifs. Les sources natives se terminent par `:$INDEX_ALLOCATION:$I30`.

Juntei copie les fichiers nécessaires à l’analyse depuis les volumes NTFS de l’image vers un espace de travail privé. Il s’agit par exemple des ruches du registre, des métadonnées NTFS, des bases de données, des journaux d’IIS et d’autres serveurs web, des journaux du pare-feu Windows, des transcriptions PowerShell, des historiques de commandes, des caches de miniatures et des tâches planifiées. Pour les bases ESE, Juntei copie aussi les journaux de transactions et les fichiers de point de contrôle du même répertoire pour le [Rejeu des journaux ESE](ese-recover.md). Les autres fichiers ordinaires sont généralement représentés par des fichiers vides qui conservent leur date de modification. Si `persistence-hunter` a besoin du contenu d’un fichier, par exemple un programme lancé au démarrage, il le lit directement dans l’image.

**Prévoyez de la place pour les fichiers copiés**, en plus des résultats. Les zones nulles sont écrites comme des trous si le système le permet. Noms, structure, liens physiques et dates de modification sont préservés. Les dates de modification sources de l’historique PowerShell et les dates de création, de modification et d’accès sources des LNK et des Jump Lists proviennent d’un instantané des métadonnées NTFS originales, jamais des copies temporaires. Une fin normale, même avec erreurs de parsing, supprime les copies ; un arrêt forcé peut les laisser. La source reste en lecture seule ; les journaux VHDX en attente sont appliqués en mémoire uniquement.

La découverte des hôtes, CSV/JSON/JSONL et `-j` utilisent le traitement habituel. `Image` dans `manifest.json` identifie l’image originale, `EvidenceRoot` son chemin relatif dans l’arborescence préparée de l’image. Les images, volumes et fichiers illisibles, ainsi que les noms de fichiers qui ne peuvent pas être représentés sans risque, figurent dans `ImageErrors` et dans les lignes en échec de `manifest.csv`. Les preuves lisibles sont tout de même analysées, et le processus se termine avec le code 1 si une image en entrée était incomplète. Les noms dangereux ou ambigus sont rejetés plutôt que renommés en silence. Hormis les index de répertoire préparés comme indiqué plus haut, les flux NTFS nommés, comme le flux de données alternatif `Zone.Identifier`, ne sont pas extraits ; les artefacts déjà collectés et stockés comme fichiers ordinaires dans une image de triage restent disponibles.

La [commande `mount`](mount.md) expose un système de fichiers aux autres programmes et nécessite toujours Linux FUSE. `auto-parse --vhdx` ne l’utilise pas.

La préparation utilise par défaut un répertoire privé sur le système de fichiers de sortie. Utilisez `--temp-dir` pour choisir un répertoire existant sur un autre disque. Les métadonnées source restent séparées sur le volume de sortie ; un disque de préparation plein ne bloque donc pas l’analyse des fichiers déjà lisibles. Prévoyez de la place pour les copies et les résultats ; si le volume de sortie est plein, les résultats ne peuvent pas être enregistrés. Ctrl+C arrête les parseurs, nettoie l’espace privé et termine avec le code 130. SIGKILL ou une coupure de courant peuvent laisser des copies. La recherche ignore les sous-répertoires illisibles, mais une racine d’entrée illisible reste une erreur.

Le répertoire de préparation doit se trouver hors du répertoire de sortie. Sous Linux et macOS, SIGTERM et SIGHUP arrêtent également les processus d’analyse et nettoient l’espace de travail.

```bash
juntei auto-parse --vhdx -d evidence.vhdx -o parsed --temp-dir /large-disk/work
```

## Images disque E01 et Ex01 { #e01-and-ex01-disk-images }

`--e01` lit nativement les images physiques EWF1 (`.E01`) et EWF2 (`.Ex01`) sous **Linux, macOS et Windows**, sans FUSE, montage système ni droits administrateur. Il utilise [ys-e01-parser](https://github.com/Yamato-Security/ys-e01-parser) et le même traitement NTFS que ci-dessus.

Indiquez le premier segment d’une image fractionnée. Conservez tous les fichiers associés, dont `.E02`, à côté avec leurs noms d’origine. Les disques entiers (MBR/GPT) et les volumes NTFS seuls sont pris en charge. Utilisez `--vhdx --e01` pour un répertoire mixte.

Les mêmes exigences d’espace temporaire et de métadonnées source s’appliquent. Les images E01 contiennent généralement des disques entiers, et toutes les images sont préparées avant le début de l’analyse, mais seuls les fichiers que lisent les parseurs sont copiés, généralement une petite partie de l’espace utilisé. Les images sont en lecture seule. Les lacunes d’acquisition et les dommages découverts à l’ouverture ou à la lecture figurent dans `ImageErrors` et `manifest.csv` ; les résultats lisibles sont conservés avec un code de sortie 1. Seules les données consultées sont vérifiées, pas tous les blocs ni le hachage du support entier. Les fichiers logiques `.L01` et `.Lx01` sont refusés ; aucune option de mot de passe n’est proposée.

La commande distincte `mount` nécessite toujours Linux FUSE ; l’analyse native automatique n’en a pas besoin.

```bash
juntei auto-parse --e01 -d evidence -o parsed
juntei auto-parse --e01 -d disk.E01 -o parsed
juntei auto-parse --vhdx --e01 -d evidence -o parsed -j timeline.jsonl
```

Pour les images VHDX et E01, Juntei compare `SYSTEM\MountedDevices` aux GUID de partition GPT ou aux signatures de disque MBR associées aux décalages en octets. Seules les correspondances uniques reçoivent une lettre. Cela permet de retrouver une base Active Directory et ses journaux sur des volumes distincts. Consultez `ImageDriveMappings` dans `manifest.json` pour connaître chaque attribution et son origine.

Pour une seule image, si d’autres indices identifient le troisième volume NTFS lisible comme lecteur D, vérifiez le décalage affiché en octets puis utilisez `--map-drive D=Volume-3`. Répétez cette option pour les autres lecteurs. Chaque lettre et chaque volume ne peuvent être indiqués qu’une fois. Les attributions manuelles sont prioritaires.

```bash
juntei auto-parse --e01 -d disk.E01 --map-drive D=Volume-3 -o parsed
```

## Fuseau horaire de sortie { #output-time-zone }

Les horodatages analysés sont par défaut en UTC, indépendamment du fuseau horaire local de l'ordinateur de l'analyste. L'UTC
utilise la forme des journaux d'événements Windows `2026-10-20T08:46:38.2001668Z` : une date/heure ISO 8601, `T`
entre la date et l'heure, et `Z` pour UTC. Les chiffres fractionnaires disponibles sont conservés.
Le champ `GeneratedUTC` de `manifest.json` utilise également cette forme. Les valeurs `Start time` et `End time` de la console
sont exprimées dans l'heure locale de l'ordinateur de l'analyste, par exemple `2026-11-04 09:15:02`, quel que soit le fuseau horaire
de sortie.

Choisissez un décalage d'affichage fixe avec `-Z, --timezone` :

```bash
juntei auto-parse -d evidence/ -o parsed-jst/ --timezone "+09:00"
juntei auto-parse -d evidence/ -o parsed-offset/ -Z "-01:00"
juntei auto-parse -d evidence/ -o parsed-half-hour/ -Z "+02:30"
```

Un décalage est une valeur `HH:MM` signée à deux chiffres (heures `00–23`, minutes `00–59`). Les noms tels que
`JST`, les valeurs abrégées telles que `+9` et les plages invalides produisent une erreur accompagnée d'un exemple de syntaxe.
Omettez l'option ou utilisez `--timezone "+00:00"` pour l'UTC. Un décalage fixe n'applique pas les règles
d'heure d'été.

L'option s'applique aux horodatages analysés des résultats CSV, JSON et JSONL par artefact, ainsi qu'à
l'export JSONL supplémentaire `-j`. Par exemple, `2026-10-20T08:46:38.2001668Z` devient
`2026-10-20T17:46:38.2001668+09:00` ; les deux décrivent le même instant.

Les noms de champs restent stables, y compris les noms existants se terminant par `UTC`. Les valeurs converties portent
explicitement le décalage sélectionné. `OutputTimeZone` dans les deux manifestes enregistre le décalage d'affichage
demandé, tandis que `GeneratedUTC` reste une métadonnée d'exécution en UTC. Les journaux par parseur conservent les résumés natifs en UTC des parseurs.

Les nombres FILETIME/epoch bruts, les dictionnaires de valeurs du Registre, la configuration du fuseau horaire source, les métadonnées
textuelles, les valeurs ne comportant qu'une date et les valeurs d'horloge locale sans décalage connu sont conservés. Juntei
n'ajoute pas `Z` à une heure locale inconnue. Les horloges des éléments du shell issues de FAT (`Item*UTC` dans
ShellBags/OpenSaveMRU et les `TargetItems` des LNK/Jump Lists) n'ont pas de décalage enregistré ; leurs anciens libellés
UTC ou le suffixe `Z` affiché ne prouvent pas qu'il s'agit d'UTC, et l'option de décalage les conserve donc.
Les colonnes CSV contenant des résumés en texte libre conservent
leur texte enregistré ; le JSON/JSONL conserve les horodatages analysés imbriqués sous forme de champs structurés.

L'UTC utilise directement la sortie existante du parseur. Un décalage explicite non nul ajoute une passe de
formatage en flux dans chaque worker de parseur ; il modifie les valeurs affichées sans modifier les preuves.

Si un décalage devait faire sortir un horodatage des années `0000–9999`, cette valeur conserve son décalage
explicite d'origine. Les valeurs comportant plus de neuf chiffres fractionnaires restent également inchangées plutôt que
d'être arrondies. Juntei consigne un avertissement dans le fichier `*-logs.txt` du parseur et convertit les autres
horodatages. Un CSV/JSON mal formé ou une erreur de sortie fait tout de même échouer la tâche et laisse inchangé le fichier
de résultat d'origine concerné.

## Ce qu'il découvre { #what-it-discovers }

Juntei recherche de manière récursive les répertoires nommés `Windows` qui contiennent un répertoire `System32`, `Prefetch`
ou `AppCompat`, sans tenir compte de la casse. La reconnaissance des deux derniers prend également en charge les collectes ciblées
qui ne contiennent que Prefetch ou Amcache. Cela exclut les répertoires de profil utilisateur tels que
`AppData\Roaming\Microsoft\Windows`. Les anciennes installations imbriquées telles que
`C:\Windows.old\Windows` sont rattachées au volume collecté englobant au lieu de devenir des ordinateurs
en double. La profondeur maximale par défaut est de 10. Cela couvre les chemins Velociraptor courants tels que :

```text
<EVIDENCE>/<collection>/uploads/auto/C%3A/Windows
```

Ne modifiez la limite que lorsque la collecte est imbriquée plus profondément :

```bash
juntei auto-parse -d evidence -o parsed --max-depth 15
```

Pour chaque système découvert, le nom d'ordinateur est choisi dans cet ordre :

1. `hostname` dans le `client_info.json` ancêtre le plus proche (sa valeur étant conservée comme `FQDN` dans le manifeste).
2. `ComputerName` dans une ruche du Registre `SYSTEM` collectée.
3. Le nom de répertoire de collecte utile le plus proche, en ignorant le lecteur et l'arborescence `uploads/auto`
   de Velociraptor, et en supprimant un suffixe tel que `_F.…`.

Les noms sont rendus sûrs pour être utilisés comme noms de répertoire. Les noms en double reçoivent un suffixe numérique à la fois dans
leur répertoire de sortie et dans leur valeur `Comp`, afin que les systèmes distincts restent différenciables en JSON.
Le manifeste conserve le nom d'hôte exactement tel qu'il a été découvert dans un champ `Hostname` distinct.

Après avoir listé les systèmes, `auto-parse` affiche une ligne `Timezone:` juste au-dessus de
`Parser tasks`. Elle indique le fuseau horaire de sortie sélectionné : `UTC` par défaut, ou une valeur telle que
`UTC+09:00` lorsque `--timezone "+09:00"` est utilisé. Le libellé est en vert et la valeur utilise la
couleur de texte par défaut du terminal, comme les autres valeurs du résumé. `-K, --no-color` laisse la ligne sans mise en forme.
La configuration du fuseau horaire des systèmes collectés est disponible dans les résultats
[Informations système](../artifacts/system-info.md).

## Parseurs exécutés { #parsers-it-runs }

[**295 artefacts répartis en 72 familles**](../overview/supported-evidence.md#individual-artifacts)

L'échec d'un parseur n'arrête pas les autres. `auto-parse` exécute ces tâches pour chaque ordinateur
découvert. Les tâches utilisent les mêmes commandes regroupées par source que l'analyse manuelle, telles que
`parse-ntfs mft`, `parse-registry amcache`, `parse-ese srum` et `parse-file prefetch` :

- Amcache
- [Fichiers de stratégie de groupe](../artifacts/group-policy.md#files) (`parse-file group-policy`)
- [État des stratégies dans le registre](../artifacts/group-policy.md#registry) (`parse-registry group-policy`)
- `$MFT`
- Enregistrements redo/undo NTFS de `$LogFile`
- Enregistrements Prefetch et une chronologie d'exécution Prefetch distincte
- Journal USN
- Index de répertoires `$I30`
- Secteurs de démarrage `$Boot` et descripteurs de sécurité `$Secure:$SDS`
- SRUM
- Journalisation des accès utilisateur (UAL)
- [Base de données de l'autorité de certification AD CS](../artifacts/certlog.md) : chaque demande de certificat
  d'une AC, avec son certificat et des notes lorsqu'elle désigne une identité autre que celle du demandeur
- [Listes de révocation de certificats](../artifacts/certlog.md#crls)
- Analyse des stratégies de groupe du `ntds.dit` d'un contrôleur de domaine, avec SYSVOL et chaque ordinateur collecté
- Comptes Active Directory du `ntds.dit` d'un contrôleur de domaine : utilisateurs, ordinateurs, groupes, comptes
  de service administrés et comptes d'approbation, avec leurs indicateurs, leur délégation, leurs heures et leurs
  appartenances aux groupes
- Chronologie Windows (`ActivitiesCache.db`) : activités, envois en attente et lignes supprimées récupérées
- [Capability Access Manager](../artifacts/capability-access.md) (`CapabilityAccessManager.db`,
  `CapabilityConsentStorage.db`) : utilisations de la caméra, du microphone, de la localisation et d'autres
  fonctionnalités, demandes d'autorisation et paramètres de confidentialité
- [Données de diagnostic](../artifacts/event-transcript.md) (`EventTranscript.db`) : les événements que Windows a
  conservés pour la Visionneuse de données de diagnostic
- Notifications Windows (`wpndatabase.db`) : toasts, vignettes, badges et notifications brutes avec leur texte, les
  applications inscrites aux notifications, les canaux push et les notifications supprimées récupérées
- Historique, téléchargements, cookies et historique des formulaires des navigateurs web (navigateurs basés sur Chromium et sur Firefox)
- WebCache d'Internet Explorer et de l'ancien Edge : historique, téléchargements, cookies et entrées du cache
- Tâches BITS (`qmgr.db`) : chaque téléchargement et envoi mis en file d'attente, avec son URL, son chemin local, son
  propriétaire, son état, ses erreurs et sa ligne de commande de notification, ainsi que des enregistrements plus
  anciens récupérés par carving dans la base de données
- Index de Windows Search : chaque fichier, dossier, e-mail et page web indexé, avec ses métadonnées et son extrait de texte,
  depuis `Windows.edb` et depuis les bases de données SQLite de Windows 11 22H2 et des versions ultérieures, dans une seule
  table
- Fichiers PST, OST, MSG et OFT d'Outlook : dossiers, éléments, destinataires, pièces jointes, contacts, éléments de calendrier et tâches
- Raccourcis LNK
- Jump Lists
- [Onglets du Bloc-notes](../artifacts/notepad-tabs.md) : les onglets du Bloc-notes de Windows 11 avec leurs fichiers,
  leurs paramètres et leur texte (modifications non enregistrées rejouées), et l'ordre des onglets de ses fenêtres
- Corbeille : chemins d'origine, tailles, dates de suppression et utilisateurs des éléments supprimés
- [Caches de miniatures](../artifacts/thumbcache.md) : chaque miniature mise en cache par l'Explorateur, avec son ID de
  cache, son type d'image, sa taille et son SHA-256 (les images ne sont pas enregistrées)
- Fichiers des tâches planifiées (`Windows\System32\Tasks` et `Windows\Tasks\*.job`) : actions, compte,
  déclencheurs, paramètres et informations d'inscription de chaque tâche, et dernière exécution d'un fichier `.job`
- Caches bitmap RDP : les tuiles des écrans distants qu'un utilisateur a vus, avec une image de collage de chaque
  fichier de cache
- Journaux d'AnyDesk, de TeamViewer, de Splashtop, de RustDesk, d'Atera et de ScreenConnect : connexions, demandes de
  session, ID et adresses distants, authentifications, transferts de fichiers, commandes et fins de session
- ShimCache
- Persistence Hunter (131 vérifications de persistance multi-sources avec des profils d'autorisation/de blocage)
- Historique des détections de Defender : chaque détection avec son statut, son utilisateur, son processus et ses ressources,
  y compris les menaces qui n'ont jamais été mises en quarantaine
- Métadonnées de quarantaine de Defender
- Historique des boîtes de dialogue Ouvrir et Enregistrer sous
- toutes les clés et valeurs du Registre, y compris les données supprimées récupérables
- services, RecentDocs, TaskCache, comptes SAM, emplacements de démarrage automatique du Registre, UserAssist, BAM,
  programmes installés, MuiCache, ShellBags et périphériques USB
- informations système : noms, version de Windows, fuseau horaire, dernier arrêt, profils et SID
- la stratégie d'audit : quels événements de sécurité le système était configuré pour journaliser
- configuration de démarrage (BCD et BCD-Template)
- profils réseau, interfaces, partages, proxys de ports et routes
- noms et horodatages des secrets LSA, et ouvertures de session de domaine mises en cache en cours d'utilisation (rien n'est déchiffré)
- [Identifiants et clés DPAPI](../artifacts/dpapi.md) : clés maîtresses, CREDHIST, fichiers du Gestionnaire
  d'identification, coffres, profils Wi-Fi et clés des navigateurs Chromium, avec ce qu'ouvre le propre
  `DPAPI_SYSTEM` de l'ordinateur (aucun mot de passe n'est accepté et aucun secret n'est révélé)
- [Journaux de l'Assistant Compatibilité des programmes](../artifacts/pca.md)
- [Journaux d'utilisation du CLR .NET](../artifacts/clr-usage-logs.md)
- [Référentiel WMI](../artifacts/wmi-repository.md)
- [Historique PowerShell](../artifacts/powershell-history.md), [Transcriptions PowerShell](../artifacts/powershell-transcripts.md), [Historique des shells Unix et des REPL](../artifacts/shell-history.md)
- [CryptnetUrlCache](../artifacts/cryptnet-url-cache.md)
- [Journaux du Pare-feu Windows](../artifacts/firewall.md)
- [Journaux W3C d’IIS et HTTPERR](execution.md#parse-file-iis)
- [Journaux d'accès web](../artifacts/web-access-logs.md) (Apache, Nginx et Tomcat)
- [Journaux de protection Defender](../artifacts/defender-logs.md)
- [Compatibilité des applications](../artifacts/appcompat.md), [FeatureUsage, RecentApps et éléments épinglés de la barre des tâches](../artifacts/featureusage.md), [Historique des applications](../artifacts/app-history.md)
- [Listes MRU (éléments récemment utilisés)](../artifacts/mru.md), [Microsoft Office](../artifacts/office.md), [Paramètres de sécurité](../artifacts/security-settings.md)

Persistence Hunter conserve toutes les sévérités (`--min-severity info`), y compris les correspondances partielles d'autorisation.
`LOW` est une classification à examiner ; l'absence de métadonnées de signature peut également la produire pour des commandes
malveillantes. L'inventaire automatique n'écarte pas ces entrées en appliquant le seuil moyen par défaut
de la commande manuelle.

Le hunter utilise un seul worker dans chaque processus de parseur automatique. Cela évite que `auto-parse -T <N>`
ne multiplie son budget de processus par un autre pool dimensionné selon le nombre de CPU dans chaque processus enfant. La commande autonome
`persistence-hunter -T <N>` contrôle les threads de travail propres au hunter.

La sortie CSV de `$MFT` inclut tous les horodatages et les noms courts. La sortie du Registre inclut les données brutes et une
interprétation FILETIME des valeurs `REG_QWORD`. La sortie SRUM JSON et JSONL inclut les métadonnées d'état
des valeurs. Les fichiers Defender et les flux résidents de `$MFT` ne sont **pas extraits** automatiquement.

Avec `--mft-slack`, la sortie de `$MFT` inclut aussi les noms de fichiers restés dans le slack des enregistrements FILE, comme les écrit [`parse-ntfs mft -x`](../artifacts/mft.md) : des lignes marquées `FromSlack` en CSV, et `SlackFileNames` en JSON et JSONL. `--code-page` s'applique aux fichiers LNK, aux Jump Lists, aux ShellBags et à OpenSaveMRU.

Un artefact qui n'a pas été collecté constitue une tâche `skipped` normale, et non un échec.

## Organisation de la sortie { #output-layout }

Les résultats sont organisés par ordinateur et par catégorie d'investigation. Les répertoires de catégorie utilisent le
PascalCase, par exemple `Accounts` et `FileAndFolderOpening`. Les tables Amcache et Jump Lists se trouvent
directement dans leurs catégories, avec des préfixes de nom de fichier. Les noms des répertoires d'ordinateur conservent l'orthographe découverte. Les répertoires de sortie
existants ne sont pas migrés ; choisissez un nouveau répertoire de sortie lorsque vous passez de l'ancien nommage au nouveau. Chaque parseur écrit un
fichier `<artifact>-logs.txt` à côté de ses résultats, y compris lorsque l'artefact n'a pas été collecté.
Le format CSV conserve des tables séparées, car chaque artefact possède des colonnes différentes :

```text
<OUTPUT>/
├── manifest.json
├── manifest.csv
├── HOST1/
│   ├── Accounts/
│   │   ├── CertLog.csv
│   │   ├── CertLog-CRLs.csv
│   │   ├── CertLog-logs.txt
│   │   ├── DPAPI.csv
│   │   ├── DPAPI-logs.txt
│   │   ├── Registry-LsaSecrets.csv
│   │   ├── Registry-LsaSecrets-logs.txt
│   │   ├── Registry-SAM.csv
│   │   └── Registry-SAM-logs.txt
│   ├── Applications/
│   │   ├── Registry-AppHistory.csv
│   │   ├── Registry-AppHistory-logs.txt
│   │   ├── Registry-InstalledPrograms.csv
│   │   └── Registry-InstalledPrograms-logs.txt
│   ├── BrowserActivity/
│   │   ├── Browser-Cookies.csv
│   │   ├── Browser-Downloads.csv
│   │   ├── Browser-FormHistory.csv
│   │   ├── Browser-History.csv
│   │   ├── Browser-logs.txt
│   │   ├── WebCache-Containers.csv
│   │   ├── WebCache-Cookies.csv
│   │   ├── WebCache-Downloads.csv
│   │   ├── WebCache-Entries.csv
│   │   ├── WebCache-History.csv
│   │   └── WebCache-logs.txt
│   ├── Communication/
│   │   ├── Notifications.csv
│   │   ├── Notifications-logs.txt
│   │   ├── Outlook-Attachments.csv
│   │   ├── Outlook-Calendar.csv
│   │   ├── Outlook-Contacts.csv
│   │   ├── Outlook-Files.csv
│   │   ├── Outlook-Folders.csv
│   │   ├── Outlook-Items.csv
│   │   ├── Outlook-Recipients.csv
│   │   ├── Outlook-Tasks.csv
│   │   └── Outlook-logs.txt
│   ├── ExternalDevices/
│   │   ├── Registry-USB.csv
│   │   └── Registry-USB-logs.txt
│   ├── FileAndFolderOpening/
│   │   ├── JumpLists-AutomaticDestinations.csv
│   │   ├── JumpLists-CustomDestinations.csv
│   │   ├── JumpLists-logs.txt
│   │   ├── LNK.csv
│   │   ├── LNK-logs.txt
│   │   ├── NotepadTabs.csv
│   │   ├── NotepadTabs-logs.txt
│   │   ├── Registry-Office.csv
│   │   ├── Registry-Office-logs.txt
│   │   ├── Registry-MRU.csv
│   │   ├── Registry-MRU-logs.txt
│   │   ├── Registry-OpenSaveMRU.csv
│   │   ├── Registry-OpenSaveMRU-logs.txt
│   │   ├── Registry-RecentDocs.csv
│   │   ├── Registry-RecentDocs-logs.txt
│   │   ├── Registry-ShellBags.csv
│   │   └── Registry-ShellBags-logs.txt
│   ├── FileExistence/
│   │   ├── RecycleBin.csv
│   │   ├── RecycleBin-logs.txt
│   │   ├── Registry-Amcache-Devices.csv
│   │   ├── Registry-Amcache-Files.csv
│   │   ├── Registry-Amcache-Summary.csv
│   │   ├── Registry-Amcache-logs.txt
│   │   ├── Registry-ShimCache.csv
│   │   ├── Registry-ShimCache-logs.txt
│   │   ├── Thumbcache.csv
│   │   ├── Thumbcache-logs.txt
│   │   ├── WindowsSearch.csv
│   │   └── WindowsSearch-logs.txt
│   ├── FileSystem/
│   │   ├── Boot.csv
│   │   ├── Boot-logs.txt
│   │   ├── I30.csv
│   │   ├── I30-logs.txt
│   │   ├── LogFile.csv
│   │   ├── LogFile-logs.txt
│   │   ├── MFT.csv
│   │   ├── MFT-logs.txt
│   │   ├── SecureSDS.csv
│   │   ├── SecureSDS-logs.txt
│   │   ├── UsnJournal.csv
│   │   └── UsnJournal-logs.txt
│   ├── NetworkActivity/
│   │   ├── BitsJobs.csv
│   │   ├── BitsJobs-logs.txt
│   │   ├── CryptnetUrlCache.csv
│   │   ├── CryptnetUrlCache-logs.txt
│   │   ├── FirewallLogs.csv
│   │   ├── FirewallLogs-logs.txt
│   │   ├── IIS-Requests.csv  # when IIS logs are found
│   │   ├── IIS-SigmaAlerts.csv  # with --sigma or --sigma-rules
│   │   ├── IIS-logs.txt
│   │   ├── Registry-Networks.csv
│   │   ├── Registry-Networks-logs.txt
│   │   ├── SRUM-NetworkConnections.csv
│   │   ├── SRUM-NetworkUsages.csv
│   │   ├── SRUM-PushNotifications.csv
│   │   ├── WebAccessLogs-Requests.csv
│   │   ├── WebAccessLogs-SigmaAlerts.csv
│   │   └── WebAccessLogs-logs.txt
│   ├── LateralMovement/
│   │   ├── GPO-GPOs.csv  # and the other GPO-<Table>.csv tables, from a domain controller
│   │   ├── GPO-logs.txt
│   │   ├── NTDS.csv  # accounts, computers and groups, from a domain controller
│   │   ├── NTDS-logs.txt
│   │   ├── RdpCache/  # collages; also every tile with --extract-rdp-tiles
│   │   ├── RdpCache.csv
│   │   ├── RdpCache-logs.txt
│   │   ├── Registry-RemoteAccess.csv
│   │   ├── Registry-RemoteAccess-logs.txt
│   │   ├── RemoteAccessLogs.csv
│   │   ├── RemoteAccessLogs-logs.txt
│   │   ├── UAL-Clients.csv
│   │   ├── UAL-RoleAccess.csv
│   │   ├── UAL-SystemIdentity.csv
│   │   └── UAL-logs.txt
│   ├── Persistence/
│   │   ├── PersistenceHunter.csv
│   │   ├── PersistenceHunter-logs.txt
│   │   ├── Registry-BCD.csv
│   │   ├── Registry-BCD-logs.txt
│   │   ├── Registry-Persistence.csv
│   │   ├── Registry-Persistence-logs.txt
│   │   ├── Registry-Services.csv
│   │   ├── Registry-Services-logs.txt
│   │   ├── Registry-TaskCache.csv
│   │   ├── Registry-TaskCache-logs.txt
│   │   ├── ScheduledTasks.csv
│   │   ├── ScheduledTasks-logs.txt
│   │   ├── WMIRepository.csv
│   │   └── WMIRepository-logs.txt
│   ├── ProcessExecution/
│   │   ├── ActivitiesCache.csv
│   │   ├── ActivitiesCache-logs.txt
│   │   ├── CapabilityAccess.csv
│   │   ├── CapabilityAccess-logs.txt
│   │   ├── Registry-AppCompat.csv
│   │   ├── Registry-AppCompat-logs.txt
│   │   ├── Registry-FeatureUsage.csv
│   │   ├── Registry-FeatureUsage-logs.txt
│   │   ├── Registry-BAM.csv
│   │   ├── Registry-BAM-logs.txt
│   │   ├── Registry-MuiCache.csv
│   │   ├── Registry-MuiCache-logs.txt
│   │   ├── Prefetch.csv
│   │   ├── Prefetch-logs.txt
│   │   ├── PrefetchTimeline.csv
│   │   ├── PrefetchTimeline-logs.txt
│   │   ├── PCA.csv
│   │   ├── PCA-logs.txt
│   │   ├── CLRUsageLogs.csv
│   │   ├── CLRUsageLogs-logs.txt
│   │   ├── SRUM-AppResourceUseInfo.csv
│   │   ├── SRUM-AppTimelineProvider.csv
│   │   ├── Registry-UserAssist.csv
│   │   └── Registry-UserAssist-logs.txt
│   ├── Registry/
│   │   ├── Registry-Dump.csv
│   │   └── Registry-Dump-logs.txt
│   ├── SecurityProducts/
│   │   ├── Registry-SecuritySettings.csv
│   │   ├── Registry-SecuritySettings-logs.txt
│   │   ├── DefenderHistory.csv
│   │   ├── DefenderHistory-logs.txt
│   │   ├── DefenderLogs.csv
│   │   ├── DefenderLogs-logs.txt
│   │   ├── DefenderQuarantine.csv
│   │   ├── DefenderQuarantine-logs.txt
│   │   └── DefenderQuarantined/  # only with -x
│   ├── ShellHistory/
│   │   ├── PowerShellHistory.csv
│   │   ├── PowerShellHistory-logs.txt
│   │   ├── PowerShellTranscripts.csv
│   │   ├── PowerShellTranscripts-logs.txt
│   │   ├── ShellHistory.csv
│   │   └── ShellHistory-logs.txt
│   └── SystemInformation/
│       ├── EventTranscript.csv
│       ├── EventTranscript-logs.txt
│       ├── GroupPolicy.csv
│       ├── GroupPolicy-logs.txt
│       ├── Registry-AuditPolicy.csv
│       ├── Registry-AuditPolicy-logs.txt
│       ├── Registry-GroupPolicy.csv
│       ├── Registry-GroupPolicy-logs.txt
│       ├── Registry-SystemInfo.csv
│       ├── Registry-SystemInfo-logs.txt
│       ├── SRUM-IdentityMap.csv
│       ├── SRUM-VfuProvider.csv
│       └── SRUM-logs.txt
└── HOST2/
    └── …
```

| Catégorie | Artefacts |
|---|---|
| `Accounts` | Comptes locaux SAM, noms et horodatages des secrets LSA, clés maîtresses, identifiants, coffres, profils Wi-Fi et clés de navigateur DPAPI, demandes de certificat AD CS |
| `Applications` | Historique des applications (traces d'outils tiers) |
| `Applications` | Programmes installés |
| `BrowserActivity` | Historique, téléchargements, cookies et historique des formulaires des navigateurs web, avec les entrées supprimées récupérées ; WebCache d'Internet Explorer et de l'ancien Edge |
| `Communication` | Fichiers PST, OST, MSG et OFT d'Outlook : dossiers, éléments, destinataires, pièces jointes, contacts, éléments de calendrier et tâches ; notifications Windows (`wpndatabase.db`) |
| `ExternalDevices` | Périphériques et volumes USB |
| `FileAndFolderOpening` | Jump Lists, raccourcis LNK, Microsoft Office, listes MRU, onglets du Bloc-notes, boîtes de dialogue Ouvrir et Enregistrer sous, RecentDocs, ShellBags |
| `FileExistence` | Amcache, Corbeille, ShimCache, caches de miniatures, index de Windows Search |
| `FileSystem` | `$Boot`, `$I30`, `$LogFile`, `$MFT`, `$Secure:$SDS`, Journal USN |
| `NetworkActivity` | Tâches BITS (téléchargements et envois mis en file d'attente) ; cache d'URL de CryptoAPI (téléchargements `certutil -urlcache`, CRL et réponses OCSP) ; journaux du Pare-feu Windows (connexions autorisées et paquets rejetés) ; requêtes IIS et, avec `--sigma`, leurs alertes Sigma ; profils réseau, interfaces, partages, proxys de ports et routes ; connexions, trafic et notifications push SRUM ; journaux d'accès d'Apache, de Nginx et de Tomcat avec leurs alertes Sigma |
| `LateralMovement` | Connexions sortantes Bureau à distance, PuTTY et WinSCP des utilisateurs, lecteurs mappés et partages ; journaux d'AnyDesk, de TeamViewer, de Splashtop, de RustDesk, d'Atera et de ScreenConnect ; caches bitmap RDP (les tuiles des écrans distants) ; journalisation des accès utilisateur (les clients des rôles d'un serveur) ; stratégies de groupe issues du `ntds.dit` et de SYSVOL d'un contrôleur de domaine ; comptes, ordinateurs et groupes Active Directory issus du `ntds.dit` |
| `Persistence` | Résultats de Persistence Hunter, configuration de démarrage (BCD), démarrages automatiques du Registre, services, TaskCache, fichiers des tâches planifiées (`Windows\System32\Tasks` et `Windows\Tasks\*.job`), Référentiel WMI |
| `ProcessExecution` | Compatibilité des applications, BAM et DAM, Capability Access Manager (utilisations de la caméra, du microphone et de la localisation), journaux d'utilisation du CLR .NET, FeatureUsage et éléments épinglés, MuiCache, Prefetch, chronologie Prefetch, activité des applications/du CPU SRUM, UserAssist, Chronologie Windows (`ActivitiesCache.db`) |
| `Registry` | Clés et valeurs générales des ruches, y compris les enregistrements récupérés |
| `SecurityProducts` | Historique des détections de Defender ; métadonnées de quarantaine de Defender et contenu extrait facultatif ; paramètres de sécurité (Defender, UAC, protection des identifiants, RDP, pare-feu, journalisation) |
| `ShellHistory` | Historique des commandes PowerShell PSReadLine ; la date de modification du fichier est une métadonnée, sans dates d’exécution des commandes ; historiques des shells Unix (Git Bash et WSL) et des invites de Python et de Node.js |
| `SystemInformation` | Noms, version de Windows, fuseau horaire, dernier arrêt, profils, SID et stratégie d'audit ; données de diagnostic (`EventTranscript.db`) ; énergie/capacité SRUM, tables de correspondance des identités et fournisseurs inconnus |

Les catégories aident à organiser les investigations ; elles ne prouvent pas une activité particulière. Par exemple,
les entrées Amcache et ShimCache n'établissent pas à elles seules une exécution. SRUM enregistre l'utilisation des ressources ;
consultez le guide des artefacts avant de tirer des conclusions sur l'exécution d'un programme.

Les formats CSV, JSON et JSONL utilisent les mêmes catégories. Un fichier `<artifact>-logs.txt` par tâche de parseur contient sa
commande exacte et ses messages ; par exemple, `HOST1/FileSystem/MFT-logs.txt` et
`HOST1/ProcessExecution/Prefetch-logs.txt`. Les formats JSON et JSONL utilisent les mêmes noms de fichiers journaux.
Amcache et Jump Lists disposent chacun d'un journal partagé à côté de leurs tables préfixées. Les tables des fournisseurs SRUM sont placées directement
dans `NetworkActivity`, `ProcessExecution` et `SystemInformation`, avec un fichier partagé
`SystemInformation/SRUM-logs.txt`. Aucun sous-répertoire `logs/` n'est créé.

Les noms de fichiers CSV par défaut sont `Registry-SAM.csv`, `LNK.csv`, `RecycleBin.csv`, `RdpCache.csv`, `Registry-RecentDocs.csv`, `Registry-ShimCache.csv`, `LogFile.csv`,
`I30.csv`, `MFT.csv`, `UsnJournal.csv`, `Boot.csv`, `SecureSDS.csv`, `Registry-Networks.csv`, `Registry-Persistence.csv`, `Registry-Services.csv`, `Registry-TaskCache.csv`, `Registry-BCD.csv`,
`PersistenceHunter.csv`,
`PCA.csv`,
`CLRUsageLogs.csv`,
`BitsJobs.csv`,
`CryptnetUrlCache.csv`,
`FirewallLogs.csv`,
`NotepadTabs.csv`,
`WebAccessLogs-Requests.csv`, `WebAccessLogs-SigmaAlerts.csv`,
`NTDS.csv`,
`PowerShellHistory.csv`, `PowerShellTranscripts.csv`,
`ShellHistory.csv`,
`ScheduledTasks.csv`, `WMIRepository.csv`,
`Registry-LsaSecrets.csv`,
`DPAPI.csv`,
`GroupPolicy.csv`, `Registry-GroupPolicy.csv`,
`PrefetchTimeline.csv`, `Prefetch.csv`, `Registry-UserAssist.csv`, `Registry-AppCompat.csv`, `Registry-Office.csv`, `Registry-FeatureUsage.csv`, `Registry-AppHistory.csv`, `Registry-MRU.csv`, `Registry-SystemInfo.csv`, `Registry-RemoteAccess.csv`, `RemoteAccessLogs.csv`, `Registry-OpenSaveMRU.csv`, `Registry-InstalledPrograms.csv`, `Registry-BAM.csv`, `Registry-MuiCache.csv`, `Registry-ShellBags.csv`, `Registry-USB.csv`, `Registry-SecuritySettings.csv`, `Registry-AuditPolicy.csv`, `Registry-Dump.csv`,
`DefenderHistory.csv`, `DefenderLogs.csv`, `DefenderQuarantine.csv`, `Thumbcache.csv`, `WindowsSearch.csv`, `ActivitiesCache.csv`, `Notifications.csv`, `CapabilityAccess.csv` et `EventTranscript.csv`. Les tables issues du Registre utilisent le préfixe `Registry-`, notamment
`Registry-ShimCache.csv`, `Registry-UserAssist.csv`, `Registry-BAM.csv` et `Registry-SystemInfo.csv`.
Les clés et valeurs générales des ruches se trouvent dans `Registry-Dump.csv`. Les tables Amcache sont
`FileExistence/Registry-Amcache-Devices.csv`, `Registry-Amcache-Files.csv`
et `Registry-Amcache-Summary.csv`. Les Jump Lists utilisent
`FileAndFolderOpening/JumpLists-AutomaticDestinations.csv` et
`JumpLists-CustomDestinations.csv`. Il n'existe pas de sous-répertoires Amcache ou Jump Lists.
Les tables SRUM utilisent des noms de fichiers `SRUM-` directement sous leur catégorie, par exemple
`NetworkActivity/SRUM-NetworkConnections.csv`.
Les requêtes IIS se trouvent dans `NetworkActivity/IIS-Requests.csv`, avec `IIS-logs.txt`. Avec `--sigma` ou
`--sigma-rules`, les correspondances avec les règles se trouvent dans `IIS-SigmaAlerts.csv` ; consultez
[Journaux W3C d’IIS et HTTPERR](execution.md#parse-file-iis).
Les tables de la journalisation des accès utilisateur se trouvent dans `LateralMovement`, à raison d'un fichier par
table, par exemple `UAL-Clients.csv` et `UAL-SystemIdentity.csv`, avec `UAL-logs.txt` ; consultez
[Journalisation des accès utilisateur (UAL)](../artifacts/ual.md#automatic-parsing).
Les tables des stratégies de groupe se trouvent dans `LateralMovement`, à raison d'un fichier par table, par
exemple `GPO-GPOs.csv` et `GPO-Affected.csv`, avec `GPO-logs.txt` ; consultez
[Analyse des stratégies de groupe](gpo-analysis.md#in-auto-parse-and-super-timeline).
Les comptes Active Directory se trouvent dans `LateralMovement/NTDS.csv`, à côté des tables des stratégies de
groupe, avec `NTDS-logs.txt` ; consultez [Comptes Active Directory](../artifacts/ntds.md#automatic-parsing).
Les enregistrements DPAPI se trouvent dans `Accounts/DPAPI.csv`, avec `DPAPI-logs.txt`. Ils contiennent les
métadonnées et ce qu'ouvre le propre `DPAPI_SYSTEM` de l'ordinateur, avec seulement la longueur des secrets ;
consultez [Identifiants et clés DPAPI](../artifacts/dpapi.md#automatic-parsing).
Les enregistrements du cache bitmap RDP se trouvent dans `LateralMovement/RdpCache.csv`, et le collage de chaque
fichier de cache dans `LateralMovement/RdpCache/<user>/<cache file>/`, avec chaque tuile à côté lorsque
`--extract-rdp-tiles` est indiqué ; consultez [Cache bitmap RDP](../artifacts/rdp-cache.md#automatic-parsing).
Les tables des navigateurs web se trouvent dans `BrowserActivity` : `Browser-History.csv`, `Browser-Downloads.csv`,
`Browser-Cookies.csv` et `Browser-FormHistory.csv`, avec `Browser-logs.txt` ; consultez
[Navigateurs web](../artifacts/browser.md#automatic-parsing). Les tables WebCache d'Internet Explorer et de
l'ancien Edge s'y trouvent aussi : `WebCache-History.csv`, `WebCache-Downloads.csv`,
`WebCache-Cookies.csv`, `WebCache-Entries.csv` et `WebCache-Containers.csv`, avec
`WebCache-logs.txt` ; consultez [Internet Explorer et l'ancien Edge](../artifacts/webcache.md#automatic-parsing).
Les tables d'Outlook se trouvent dans `Communication` : `Outlook-Files.csv`, `Outlook-Folders.csv`,
`Outlook-Items.csv`, `Outlook-Recipients.csv`, `Outlook-Attachments.csv`, `Outlook-Contacts.csv`,
`Outlook-Calendar.csv` et `Outlook-Tasks.csv`, avec `Outlook-logs.txt` ; consultez
[Outlook](../artifacts/outlook.md#automatic-parsing). Les notifications Windows se trouvent dans
`Communication/Notifications.csv`, avec `Notifications-logs.txt` ; consultez
[Notifications Windows](../artifacts/notifications.md#timeline-behavior).
Consultez le [tableau complet de placement des tables SRUM](../artifacts/srum.md#categorized-auto-parse-output).

Les journaux reprennent le nom de l'artefact avec ses majuscules, par exemple `Registry-SAM-logs.txt`, `PrefetchTimeline-logs.txt`
et `Registry-UserAssist-logs.txt`. Les fichiers JSON/JSONL utilisent les mêmes radicaux, par exemple `MFT.jsonl` ; l'identifiant
`Artifact` de l'enregistrement est `mft` pour les requêtes. Les sorties à plusieurs tables ont
`Registry-Amcache-logs.txt` ou `JumpLists-logs.txt` à côté de leurs tables. Le journal SRUM partagé se trouve
dans `SystemInformation`.


`manifest.json` enregistre le `Hostname` d'origine découvert, l'identité unique `Comp` de sortie/des enregistrements,
la provenance du nom d'hôte, les chemins des preuves, la `Category` de l'artefact, les lignes de commande, la durée, le code
de sortie, le chemin du résultat, le chemin du journal, la chronologie JSONL demandée et toute erreur d'export, si l'extraction Defender a été demandée,
et si chaque tâche
a réussi, a fourni des résultats partiels, a été ignorée ou a échoué. Une tâche qui a lu des bases de données ESE « dirty » les liste dans
`EseLogReplay`, avec les journaux de transactions rejoués ou la raison pour laquelle ils ne l'ont pas été.

Auto-parse n'écrit aucun chemin absolu ; les résultats peuvent donc être partagés sans révéler où se trouvent les preuves,
les résultats ou Juntei sur le système d'analyse :

- Les chemins des preuves sont relatifs au répertoire des preuves. Le terminal répertorie chaque ordinateur avec son
  répertoire dans les preuves (`HOST1: ./HOST1_F`), et les parseurs s'exécutent dans le répertoire des preuves et
  reçoivent de tels chemins. Les colonnes de chemin source des résultats (`SourceFile`, `SourcePath`, …), les journaux
  ainsi que les champs `EvidenceRoot` et `WindowsDirectories` des manifestes indiquent où se trouve chaque fichier dans les
  preuves (`./HOST1_F/C/Windows/Prefetch/CMD.EXE-6D6290C5.pf`).
- Les chemins des résultats dans les manifestes et les journaux (`Output`, `OutputFiles`, `Log`, `JSON-Timeline`, les
  chemins de sortie dans `Command`) ainsi que `ExtractedFile` de Defender sont relatifs au répertoire de sortie
  (`./HOST1/ProcessExecution/Prefetch.csv`, `../siem.jsonl` pour une chronologie placée à côté). `Command`
  commence par le nom du programme (`juntei`) ; ses chemins de preuves sont relatifs au répertoire des
  preuves et ses chemins de sortie au répertoire de sortie.
- `EvidenceDirectory` et `OutputDirectory` sont les noms des deux répertoires. `ManifestVersion` 2
  identifie les manifestes qui enregistrent les chemins des résultats à partir du répertoire de sortie ; les manifestes antérieurs n'ont pas de
  `ManifestVersion` et les enregistrent tels qu'ils ont été fournis à `-o`. Une réexécution avec `-C` lit les deux.
- Le terminal affiche un chemin de sortie ou de chronologie tel qu'il a été fourni lorsqu'il est relatif, et à partir du
  répertoire courant lorsqu'il est absolu (`../results/`).

Après le nombre de processus parallèles, le terminal affiche la taille totale des fichiers des
systèmes Windows trouvés (`Total filesize: 26.1 MiB`).

Le message de progression indique l'ordinateur et l'artefact en cours, suivis d'une taille d'entrée
approximative, par exemple `HOST1 / prefetch (~2.0 MiB)`. Un groupe de fichiers utilise leur taille combinée ; chaque
tâche MFT, LogFile ou Journal USN affiche sa propre taille d'entrée. Les estimations excluent les journaux de transactions
auxiliaires et les fichiers d'enrichissement, et ne prédisent pas la taille de la sortie analysée.

`manifest.csv` fournit le même index des tâches sous la forme d'une table adaptée aux tableurs, avec une ligne par
tâche de parseur. Il inclut `Comp`, le `Hostname` d'origine, `FQDN`, `HostnameSource`, `EvidenceRoot`,
`Artifact`, `Category`, `OutputType`, `Purpose`, `Status`, `DurationMs`, `ExitCode`, `Output`, `OutputFiles`, `Log`,
`Error` et `Command`. `Purpose` vaut `artifact` pour les résultats catégorisés ou `json_timeline` pour
la passe JSONL native supplémentaire utilisée avec le CSV. `OutputType` est le format de sortie réel du parseur.
`Command` est un tableau JSON contenant l'exécutable et ses arguments, en préservant les espaces et les guillemets.
Pour SRUM, `Output` est le répertoire de l'ordinateur, `OutputFiles` est un tableau JSON de ses chemins de sortie
exacts par fournisseur, et `Category` nomme l'emplacement du journal partagé (`SystemInformation`).
Les fichiers sont catégorisés individuellement ; `OutputFiles` apparaît également dans le manifeste JSON.

Filtrez `Status` sur `skipped` ou `failed` pour trouver les tâches nécessitant un examen ; l'`Error` d'une tâche ignorée
peut être vide, l'explication figurant dans son fichier `Log`.

Vérifiez aussi les tâches WMI marquées `partial`. Si le décodage laisse des lacunes ou nécessite une génération antérieure, `auto-parse` conserve les lignes lisibles, les inclut dans l’export JSONL combiné si demandé et se termine avec le code 1. Une récupération complète à partir d’une autre copie de la même génération ne produit qu’un avertissement.

Le résumé du terminal inclut le nombre total et la taille des fichiers ordinaires actuellement présents sous le
répertoire de sortie, y compris les deux manifestes, les journaux des parseurs et les fichiers extraits. Les liens symboliques ne sont
pas suivis. Les tailles s'adaptent automatiquement à l'aide du même formateur que `Total filesize`, avec
des unités telles que `KiB`, `MiB` et `GiB` :

```text
Results saved: output/ ( 125 files / 40.5 MiB )
```

Les tables Amcache et SRUM utilisent `-Source1`, `-Source2`, etc. lorsque plusieurs bases de données sources
ont été collectées. Le journal partagé du parseur enregistre la correspondance entre les chemins d'origine et les chemins finaux, et les enregistrements JSON/JSONL
conservent la provenance de la source. Les tâches CSV Amcache/Jump Lists répertorient les chemins exacts de leurs tables dans le champ
`OutputFiles` du manifeste ; leur `Output` est le répertoire de la catégorie d'investigation. Les exports JSON et JSONL
d'Amcache et des Jump Lists sont déjà des fichiers uniques nommés `Registry-Amcache.json[l]` et
`JumpLists.json[l]`. La chronologie combinée `-j` conserve le même contenu d'enregistrement et les mêmes valeurs `Artifact`.
`--clobber` utilise le manifeste précédent pour effacer les sorties enregistrées, y compris les anciens noms,
tout en préservant les fichiers de catégorie sans rapport. Une collecte normale d'un seul volume écrit les enregistrements `$MFT` et du Journal USN directement dans
`FileSystem/MFT.csv` et `FileSystem/UsnJournal.csv`. Les volumes collectés supplémentaires utilisent des fichiers voisins
numérotés tels que `FileSystem/MFT-2.csv` et `FileSystem/MFT-2-logs.txt`.

## Clichés instantanés de Kumade { #kumade-shadow-copies }

Passez l’export complet de Kumade à `-d`. Conservez `Plan.json` ou `Manifest.jsonl` avec les
dossiers des volumes. Aucun cliché n’est créé ni monté. L’ancienne arborescence `C/VSS1_…` nécessite
de l’espace temporaire dans le répertoire de sortie pour isoler une copie des fichiers actuels.

Chaque source a son inventaire. `SourceVolume` et `KumadeSourceID` désignent le volume et le dossier
source. `SourceKind` distingue la collecte directe (`Live`), le cliché pris pendant la collecte
(`CollectorSnapshot`) et les clichés antérieurs (`Historical`). `ShadowCopyID` et
`ShadowCopyCreatedUTC` indiquent l’identifiant et la date de création du cliché lorsqu’ils sont
connus.

Dans le dossier historique, ouvrez `SystemInformation/ShadowCopyFindings.csv` pour trouver les
événements EVTX et clés de registre présents uniquement dans l’ancien cliché, ainsi que les valeurs
absentes ou modifiées. `ComparisonUnavailable` signale une comparaison impossible. La conservation,
la rotation et le périmètre de collecte expliquent aussi des écarts. L’heure de l’événement ou de la
dernière écriture de la clé ne date pas une disparition.

## Ingestion JSON et SIEM { #json-and-siem-ingestion }

Chaque enregistrement JSON ou JSONL reçoit deux champs de premier niveau :

- `Comp` : le système source.
- `Artifact` : le parseur Juntei qui a produit l'enregistrement, par exemple `mft` ou `prefetch-timeline`.

`-j, --json-timeline <FILE>` crée un fichier JSONL supplémentaire, quel que soit le format des résultats
individuels. Toutes les sorties catégorisées et leurs journaux sont conservés :

```bash
# Default CSV tables plus a SIEM timeline
juntei auto-parse -d evidence -o parsed -j parsed/timeline.jsonl

# Pretty JSON results plus a SIEM timeline
juntei auto-parse -d evidence -o parsed-json -t json -j parsed-json/timeline.jsonl

# Individual JSONL results plus a consolidated JSONL timeline
juntei auto-parse -d evidence -o parsed-jsonl -t jsonl -j parsed-jsonl/timeline.jsonl
```

Le nom de fichier est utilisé tel qu'il est fourni ; les chemins relatifs sont relatifs au répertoire de travail courant.
Il peut se trouver à la racine de la sortie, dans un autre sous-répertoire de sortie non réservé, ou en dehors du répertoire
de sortie. Les preuves, les manifestes, les résultats/journaux par ordinateur et les répertoires temporaires des parseurs ne peuvent pas
servir de destination. Un fichier existant nécessite `-C` ; un export qui échoue le laisse intact.

En **mode CSV**, Juntei effectue une passe JSONL native supplémentaire afin que le fichier SIEM préserve les types
numériques et booléens, les données imbriquées, les champs bruts et les métadonnées que les tables CSV peuvent omettre. Les
tâches supplémentaires partagent la même limite de concurrence `-T`, n'extraient pas une nouvelle fois le contenu de la quarantaine et
disposent de journaux annexes `*-json-timeline-logs.txt` distincts. Les deux manifestes distinguent leur finalité et
leur format de sortie. Les fichiers JSONL temporaires sont supprimés après une exécution réussie ; ils sont conservés si un
parseur ou l'export échoue. Prévoyez le temps de traitement et l'espace disque temporaire supplémentaires.

En **mode JSON**, Juntei transforme en flux les résultats existants en JSONL compact sans réanalyser les
preuves. Les rapports Amcache sont développés en enregistrements individuels de résumé, de fichier et de périphérique,
identiques à ceux du JSONL natif. En **mode JSONL**, les enregistrements annotés existants sont combinés directement.
Tous les modes utilisent la même structure d'enregistrement SIEM. Le jeu de données conserve les horodatages natifs et les champs
des artefacts ; il n'invente pas d'horodatage d'événement commun et ne trie pas globalement des artefacts hétérogènes.

Une table `Findings` est conservée uniquement si elle figure dans un ancien rapport ; les nouvelles sorties du parseur n’en créent pas.

```bash
jq -c 'select(.Comp == "HOST1" and .Artifact == "prefetch")' parsed/timeline.jsonl
jq -r 'select(.Artifact == "mft") | .FullPath? // empty' parsed/timeline.jsonl
```

`manifest.json` enregistre le chemin `JSON-Timeline` demandé et toute `JSON-TimelineError`. Ses enregistrements
de tâches, ainsi que `manifest.csv`, pointent toujours vers les sorties d'artefacts conservées. Les tâches CSV réussies destinées uniquement à la chronologie
référencent le fichier JSONL final au lieu des fichiers temporaires supprimés. Si un parseur échoue, l'exécution
se termine en échec et la chronologie ne contient que les résultats réussis ; examinez les manifestes
et les journaux des catégories avant de la considérer comme complète. Le résumé du nombre et de la taille des fichiers couvre les fichiers situés dans
le répertoire de sortie ; une chronologie externe est signalée séparément sous la forme `JSONL timeline: <FILE>`.

## Performances { #performance }

Les tâches des parseurs sont des processus distincts ; les artefacts gourmands en CPU peuvent donc s'exécuter en même temps, et un dommage dans
un parseur ne peut pas interrompre l'ensemble de l'exécution. Par défaut, Juntei utilise le nombre de CPU logiques. Limitez la
concurrence lorsque les preuves se trouvent sur un disque lent ou que le système dispose de peu de mémoire :

```bash
juntei auto-parse -d evidence -o parsed -T 4
```

## Utilisation { #usage }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei auto-parse -d <EVIDENCE> -o <OUTPUT> [OPTIONS]

Web Server Sigma:
      --sigma               Scan IIS, Apache, Nginx and Tomcat requests with the bundled webserver Sigma rules
      --sigma-rules <PATH>  Also load webserver rules from a YAML file or directory (enables the scan)

Input:
  -d, --directory <EVIDENCE>       Evidence directory containing one or more collected Windows systems
      --max-depth <DEPTH>          Maximum directory depth at which to discover a Windows directory [default: 10]
      --vhdx                       Parse VHDX images natively on Linux, macOS and Windows (read-only; temporary disk space required)
      --e01                        Parse E01/Ex01 images natively (split images from their first segment; temporary disk space required)
      --temp-dir <DIR>             Directory for private image staging (default: output filesystem)
      --image-layout <LAYOUT>      Source layout for native directory indexes (auto detects Windows at the volume root) [default: auto] [possible values: auto, disk, collection]
      --map-drive <LETTER=VOLUME>  Assign a drive letter in one image, e.g. D=Volume-3 (repeatable)
      --no-log-replay              Read ESE databases without replaying transaction logs

Output:
  -o, --output <DIR>                  New directory in which to create per-computer results
  -t, --output-type <TYPE>            Output type: csv (default), json, or jsonl [default: csv]
  -j, --json-timeline <FILE>          Create a single JSONL timeline to import into a SIEM
  -Z, --timezone <OFFSET>             Display parsed timestamps using a fixed UTC offset (UTC by default) [default: +00:00]
  -C, --clobber                       Overwrite outputs in an existing directory (never deletes unrelated files)
  -x, --extract-defender-quarantined  Extract Defender-quarantined files
      --extract-rdp-tiles             Save each RDP bitmap cache tile as a BMP image too, not only the collages

Performance:
  -T, --threads <N>  Parser processes to run at once (default: logical CPU count)

Parsing:
      --code-page <NUMBER>  Windows code page for ANSI strings in LNK files, Jump Lists, ShellBags and OpenSaveMRU [default: 1252]
      --mft-slack           Recover the file names left in the slack of $MFT records

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

Utilisez un nouveau répertoire de sortie lorsque c'est possible. `-C` supprime ou écrase uniquement les cibles générées exactes
de cette exécution, de sorte qu'un artefact désormais absent ne peut pas laisser un résultat obsolète. Il ne supprime pas
les fichiers sans rapport ni l'arborescence de sortie complète. Il supprime également, avant l'analyse, les répertoires
`SecurityProducts/DefenderQuarantined/` et `LateralMovement/RdpCache/` de chaque ordinateur, ainsi que le répertoire
réservé `defender-quarantined/` de l'ancienne organisation à plat, que la nouvelle exécution utilise ou non `-x` ou
`--extract-rdp-tiles`.

Utilisez un nouveau répertoire de sortie lorsque vous abandonnez une ancienne organisation à plat. Les anciens fichiers CSV/JSON
ne sont ni déplacés ni supprimés automatiquement.

!!! danger "Traitez le contenu Defender extrait comme un logiciel malveillant"
    `-x, --extract-defender-quarantined` écrit le contenu mis en quarantaine sur le disque, dans le répertoire
    `SecurityProducts/DefenderQuarantined/` de chaque ordinateur. Les flux binaires récupérés se terminent par `.quarantined`, et Juntei
    supprime l'autorisation d'exécution. Chaque descripteur de sécurité binaire reçoit également un rapport lisible `.security_descriptor.txt`
    indiquant le propriétaire, les autorisations et le SDDL. N'exécutez jamais les charges utiles récupérées. Utilisez un système d'analyse
    isolé et attendez-vous à ce que les logiciels antivirus ou EDR émettent une alerte sur le contenu récupéré ou le suppriment.

Consultez la section [lire le descripteur de sécurité récupéré](../artifacts/defender-quarantine.md#reading-the-recovered-security-descriptor)
pour connaître les champs du rapport et leurs limites forensiques.

Auto-parse lit également les connexions à distance des utilisateurs (RDP, PuTTY, WinSCP et lecteurs mappés).

## Construire une chronologie globale { #build-a-chronological-super-timeline }

Après l'analyse, [`super-timeline`](super-timeline.md) développe les horodatages en événements étiquetés. Ajoutez `--sort` pour les trier entre ordinateurs et artefacts :

```bash
juntei super-timeline -d output/ -o SuperTimeline.csv --sort
```

L'export `-j, --json-timeline` reste un fichier JSONL de données natives : il conserve les schémas sans développer ni trier les dates. Conservez-le avec les résultats individuels pour examiner les preuves.

## Historique PowerShell { #powershell-history }

Les fichiers `<Host>_history.txt` directement dans un dossier `PSReadLine` sont découverts récursivement et copiés lors de la préparation des images VHDX/E01. Les fichiers portant le même suffixe hors de ce dossier sont exclus ; analysez explicitement les copies renommées ou à un emplacement personnalisé avec `parse-file powershell-history -f <FILE>`.

Les résultats sont enregistrés dans `ShellHistory/PowerShellHistory.csv` (ou `.json`/`.jsonl` selon le format choisi), avec les entrées habituelles du manifeste et du journal du parseur. `FileLastWriteTime` est la date de modification du fichier source, y compris les métadonnées d’image originales, jamais une date d’exécution de commande. `auto-parse -Z` change son décalage d’affichage avec les autres dates de sortie ; le parseur autonome n’a pas d’option `-Z`. La chronologie combinée `-j` inclut les lignes de l’historique. Elles n’ont pas de dates ; `super-timeline` n’en produit donc aucun événement et les compte comme des enregistrements sans date. Voir [Historique PowerShell](../artifacts/powershell-history.md).

## Transcriptions PowerShell { #powershell-transcripts }

Les fichiers nommés `PowerShell_transcript.*.txt` sont découverts dans n'importe quel dossier et copiés lors de la préparation des images VHDX/E01. Les résultats sont enregistrés dans `ShellHistory/PowerShellTranscripts.csv` (ou `.json`/`.jsonl` selon le format choisi). Les heures sont l'heure locale de l'ordinateur, sans décalage : `-Z` les laisse telles qu'elles sont écrites, et `super-timeline` a besoin de `--assume-offset` pour les placer. Les commandes sans heure de début restent uniquement dans les résultats de l'analyse. Voir [Transcriptions PowerShell](../artifacts/powershell-transcripts.md).

## Historiques des shells Unix et des REPL { #unix-shell-and-repl-histories }

Les fichiers `.bash_history`, `.sh_history`, `.zsh_history`, `.zhistory`, `.local\share\fish\fish_history`, `.python_history` et `.node_repl_history` sont découverts dans les profils utilisateur, de service et système, ainsi que dans les dossiers personnels des distributions WSL (`rootfs\home\<user>` et `rootfs\root`, et, pour la première version de WSL, `lxss\home\<user>` et `lxss\root`), et copiés lors de la préparation des images VHDX/E01. Les mêmes noms dans d'autres dossiers sont ignorés. Les résultats sont enregistrés dans `ShellHistory/ShellHistory.csv` (ou `.json`/`.jsonl` selon le format choisi). Les heures sont en UTC : `-Z` les affiche avec son décalage, et `super-timeline` crée un événement pour chaque entrée datée. La plupart des entrées n'ont pas d'heure et restent uniquement dans les résultats de l'analyse. Voir [Historique des shells Unix et des REPL](../artifacts/shell-history.md).

## Onglets du Bloc-notes { #notepad-tabs }

Les fichiers nommés d'après un GUID (`<GUID>.bin`, `<GUID>.0.bin` et `<GUID>.1.bin`) dans les dossiers `TabState` et `WindowState` sont découverts dans n'importe quel profil et copiés lors de la préparation des images VHDX/E01. Les mêmes noms dans d'autres dossiers sont ignorés. Les résultats sont enregistrés dans `FileAndFolderOpening/NotepadTabs.csv` (ou `.json`/`.jsonl` selon le format choisi). Les dates de fichier stockées sont en UTC : `-Z` les affiche avec son décalage, et `super-timeline` crée un événement à partir de la date de fichier stockée de chaque onglet. Voir [Onglets du Bloc-notes](../artifacts/notepad-tabs.md).

## Caches de miniatures { #thumbnail-caches }

Les fichiers `thumbcache_*.db`, y compris `thumbcache_idx.db`, sont découverts dans n'importe quel dossier et copiés
lors de la préparation des images VHDX/E01. Les résultats sont enregistrés dans `FileExistence/Thumbcache.csv` (ou
`.json`/`.jsonl` selon le format choisi), avec une ligne par miniature mise en cache. Les images ne sont pas
enregistrées ; pour les obtenir, exécutez `parse-file thumbcache --extract <DIR>` sur les dossiers `Explorer`
collectés. Seul l'index de Windows Vista contient des dates, celles de la dernière modification des fichiers sources :
`-Z` les affiche avec son décalage, et `super-timeline` crée un événement pour chacune. Voir
[Cache des miniatures](../artifacts/thumbcache.md).
