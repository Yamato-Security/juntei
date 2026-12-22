# Journaux de protection Microsoft Defender { #microsoft-defender-protection-logs }

## Ce que les journaux enregistrent { #what-the-logs-record }

Microsoft Defender écrit ses propres journaux texte de dépannage, en dehors des journaux d'événements. Ils contiennent
souvent encore ce qui s'est exécuté et ce qui a été trouvé alors que les journaux d'événements ont déjà été écrasés ou
effacés. `parse-file defender-logs` lit :

- **Journaux de protection** (`MPLog-<date>-<time>.log`) :
  - les programmes pour lesquels Defender a analysé des fichiers, avec l'ID de processus de chaque programme et le
    fichier sur lequel Defender a passé le plus de temps (`EstimatedImpact`), ainsi que les compteurs d'une analyse de
    processus (`ProcessCounts`) ;
  - les détections (`DetectionAdd`, `DetectionEvent`), ce qui en a été fait (`DetectionClean`, `ThreatAction`) et les
    analyses qui les ont trouvées (`ResourceScan`) ;
  - les lignes de commande signalées par Defender (`Threat`, `Lowfi`), ainsi que les analyses et les détections dans la
    mémoire des processus (`EmsScan`, `EmsDetection`) ;
  - les fichiers recherchés dans le cloud, avec leurs SHA-1 et SHA-256 (`SdnQuery`), les fichiers que le filtre du
    système de fichiers a bloqués ou n'a pas pu analyser (`BlockedFile`, `UnsuccessfulScan`), les fichiers dont
    Defender a cessé de mettre le verdict en cache (`FilterCachingDisabled`) et les noms d'origine des fichiers
    (`OriginalFileName`) ;
  - la télémétrie de surveillance du comportement : un processus avec son ID, le chemin de son image, son SHA-256 et la
    signature de comportement à laquelle il correspondait (`BmTelemetry`) ;
  - les exclusions de chemins et de processus (`Exclusion`, `ProcessExclusion`), les paramètres et les modifications
    de la protection en temps réel (`RtpPerf`, `RtpConfigChange`) et les en-têtes des journaux du service
    (`LogHeader`).
- **Journaux de détection** (`MPDetection-<date>-<time>.log`) : les démarrages et arrêts du service et les versions du
  produit, du moteur et des signatures (`ServiceStarted`, `ServiceStopped`, `Version`).

La plupart des lignes de ces journaux sont des messages de dépannage propres à Defender. Juntei exporte les entrées
listées ci-dessus.

<span class="evidence-strength">Meilleure conclusion :</span> Defender a enregistré l'entrée à l'heure enregistrée. Un
programme figurant dans une entrée `EstimatedImpact` ou `BmTelemetry` était en cours d'exécution lorsque Defender a
effectué une analyse pour lui. Une détection est le verdict du produit ; elle ne montre pas que la menace s'est
exécutée, et une entrée de correction ne montre pas qu'elle a été entièrement supprimée.

## Emplacement et collecte { #location-and-collection }

```text
C:\ProgramData\Microsoft\Windows Defender\Support\MPLog-<date>-<time>.log
C:\ProgramData\Microsoft\Windows Defender\Support\MPDetection-<date>-<time>.log
```

L'entrée par répertoire et `auto-parse` trouvent les journaux d'après leur nom, dans n'importe quel dossier. Les autres
fichiers de Defender dans `Support`, comme `MpCmdRun.log`, sont dans d'autres formats et ne sont pas lus. Defender crée
de nouveaux journaux au fil du temps et n'en conserve qu'une partie ; la période qu'ils couvrent varie donc. Collectez
l'intégralité du dossier `Support`. Kumade le collecte par défaut avec le reste du dossier de Defender.

L'historique des détections et la quarantaine sont des artefacts distincts : voir
[Historique des détections Defender](defender-history.md) et [Quarantaine Defender](defender-quarantine.md).

## Précautions d'analyse { #analyst-cautions }

- **Heures.** `TimeZone` indique comment chaque `Time` a été écrit :
  - `UTC` : la ligne écrit une heure se terminant par `Z`, ou une heure avec un décalage, que Juntei convertit en UTC.
    Les journaux plus récents écrivent aussi des heures sans le `Z` : elles sont lues comme UTC dans un journal du
    service dont l'en-tête (`Current time: … UTC`) se situe à 60 secondes au plus de sa première ligne datée.
  - `Local` : les blocs d'analyse de ressource et d'action sur menace écrivent l'heure locale de l'ordinateur, le mois
    en premier (`03-10-2022 14:49:22`). `Time` n'a alors pas de décalage : `super-timeline` ne l'utilise qu'avec
    `--assume-offset`.
  - `Unknown` : une autre heure écrite sans son fuseau, comme celle d'un journal de détection ou celle d'une ligne d'un
    journal dont l'en-tête ne montre pas qu'il est en UTC.

  Juntei ne tire jamais une heure des dates propres au fichier.
- **Une entrée de surveillance du comportement est datée par la création de son processus**, à partir du FILETIME que
  Defender écrit (`ProcessCreationTime`). Le bloc conserve aussi l'heure locale écrite par Defender (`CreationTime`
  dans `Details`).
- **Les compteurs d'une analyse de processus n'ont pas d'heure propre.** `ProcessCounts` prend l'heure de la ligne
  datée qui le précède, c'est-à-dire le début de l'analyse.
- **Les lignes d'exclusion listent aussi les exclusions propres à Defender.** À chaque démarrage de la protection en
  temps réel, Defender écrit ses exclusions, y compris celles intégrées pour ses propres programmes et pour Windows Error
  Reporting. L'heure d'une ligne d'exclusion est le moment où Defender l'a écrite, et non celui où l'exclusion a été
  ajoutée.
- **Les chemins sont conservés tels que Defender les a écrits** : un chemin avec lettre de lecteur, un chemin
  `\Device\HarddiskVolume<n>` ou un chemin `\\?\`, parfois avec un membre d'archive (`->`).

## Analyser avec Juntei { #parse-with-juntei }

```text
Usage: juntei parse-file defender-logs <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find MPLog-*.log and MPDetection-*.log
  -f, --file <FILE>      Parse one log

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json, or jsonl
  -C, --clobber             Overwrite an existing output
```

```bash
juntei parse-file defender-logs -d evidence/ -o defender-logs.csv
juntei parse-file defender-logs -d evidence/ -t jsonl \
  | jq 'select(.EntryType == "DetectionAdd" or .EntryType == "Threat")'
juntei parse-file defender-logs -f MPLog-20220310-113238.log -o mplog.csv
```

CSV est le format de fichier par défaut. Avec `-t csv`, `-t json` ou `-t jsonl` sans `-o`, les enregistrements sont
écrits sur stdout. Sans aucune de ces options, seul un résumé s'affiche : les journaux et les entrées comptés, les
menaces les plus souvent nommées et les exclusions journalisées. Ajoutez `-C` pour écraser une sortie existante. La
sortie n'est jamais écrite par-dessus l'un des fichiers d'entrée, même avec `-C`.

Juntei écrit un enregistrement par entrée, dans l'ordre des fichiers et des lignes. Les dommages n'interrompent pas
l'exécution. Un journal vide, comme un journal de détection qui ne contient que sa marque d'ordre des octets, est
signalé et ignoré. Un bloc tronqué, ou un texte qui n'est pas de l'UTF-16 ou de l'UTF-8 valide, conserve ses
enregistrements, et `Problems` indique ce qui n'allait pas.

## Champs de sortie { #output-fields }

| Champ | Interprétation |
|---|---|
| `Time` | L'heure de l'entrée : UTC (RFC 3339, se terminant par `Z`), ou une heure sans décalage (`YYYY-MM-DD HH:MM:SS`) lorsque le journal n'écrit pas son fuseau. La précision est celle qui est écrite. Vide lorsque l'entrée n'a pas d'heure, comme un journal de la protection en temps réel écrit avant le démarrage de la protection (`RTP Start:N/A`). |
| `TimeZone` | `UTC`, `Local` ou `Unknown`. Voir les précautions ci-dessus. |
| `Log` | `MPLog` ou `MPDetection`. |
| `EntryType` | `EstimatedImpact`, `ProcessCounts`, `DetectionAdd`, `DetectionEvent`, `DetectionClean`, `ThreatAction`, `ResourceScan`, `Threat`, `Lowfi`, `EmsScan`, `EmsDetection`, `SdnQuery`, `BlockedFile`, `UnsuccessfulScan`, `FilterCachingDisabled`, `OriginalFileName`, `BmTelemetry`, `Exclusion`, `ProcessExclusion`, `RtpPerf`, `RtpConfigChange`, `LogHeader`, `ServiceStarted`, `ServiceStopped` ou `Version`. |
| `ThreatName` | Le nom de la menace ou de la signature, comme `Trojan:BAT/Vigorf.A`. |
| `Process` | Le processus : le programme pour lequel Defender a effectué l'analyse, le processus qui a ouvert un fichier bloqué, le processus analysé en mémoire, ou le chemin de l'image d'une entrée de surveillance du comportement. |
| `ProcessID` | L'ID de processus écrit par Defender. |
| `Path` | Le fichier dont parle l'entrée : le fichier détecté, analysé, bloqué, recherché ou exclu. |
| `CommandLine` | La ligne de commande d'une entrée `Threat` ou `Lowfi`. Si la cible de détection commence par `CmdLine:`, ce champ indique aussi la commande jusqu’au marqueur facultatif `;internalCmdLine:`. La cible complète reste dans `Details`. |
| `SHA1` | Le SHA-1 d'un fichier : celui d'une recherche dans le cloud, ou celui du fichier visé par une action sur menace. |
| `SHA256` | Le SHA-256 d'un fichier : celui d'une recherche dans le cloud, ou celui de l'image d'une entrée de surveillance du comportement. |
| `Action` | Ce qui a été fait, comme `MP_THREAT_ACTION_QUARANTINE` ou `quarantine`. |
| `Details` | Toutes les autres valeurs, sous l'étiquette écrite par Defender, dans l'ordre d'écriture (`Label: value; …` en CSV). En JSON, un objet contenant ces valeurs ; une étiquette écrite plusieurs fois, comme les ressources d'un bloc, a toutes ses valeurs dans une liste. |
| `SourceFile` | Le fichier lu, relatif au répertoire d'entrée, ou son nom avec `-f`. |
| `Line` | La ligne où commence l'entrée. |
| `Problems` | Un bloc tronqué, un texte invalide ou un chemin non Unicode. Ne les masquez pas. |

Une valeur qui a sa propre colonne n'est pas répétée dans `Details`. Lorsqu'une entrée écrit une étiquette plusieurs
fois, la première valeur figure dans la colonne et les autres restent dans `Details`. JSON et JSONL conservent les
mêmes champs : `Line` est un nombre, `Problems` une liste, et les valeurs vides valent `null`.

## Comportement dans la chronologie { #timeline-behavior }

`auto-parse` enregistre les données dans `SecurityProducts/DefenderLogs.csv` (ou `.json`/`.jsonl`) et les ajoute à la
chronologie combinée `-j`. Avec `-Z`, les heures UTC sont affichées avec ce décalage ; les heures locales et inconnues
restent telles quelles. `super-timeline` crée un événement à partir du `Time` de chaque enregistrement, étiqueté avec ce
que Defender a enregistré, par exemple `Defender detection added`, `Defender scanned files for a process` ou
`Process created (Defender behavior monitoring)`. Une heure sans décalage ne devient un événement qu'avec
`--assume-offset`.

## Stratégie d'investigation { #investigation-strategy }

1. Listez les détections (`DetectionAdd`, `DetectionEvent`), leurs menaces et leurs chemins, et ce qui en a été fait
   (`DetectionClean`, `ThreatAction`). Comparez-les avec l'[historique des détections](defender-history.md) : les
   journaux peuvent conserver des détections dont les fichiers d'historique ont disparu.
2. Lisez les lignes de commande `Threat` et `Lowfi` : Defender signale des lignes de commande suspectes, comme le
   vidage d'identifiants ou la création d'une tâche planifiée. Un signalement à faible fiabilité (`Lowfi`) ne bloque
   rien.
3. Listez les programmes des entrées `EstimatedImpact` et `BmTelemetry` : chacun était en cours d'exécution à ce
   moment-là, avec son ID de processus. Recherchez les outils qui n'ont laissé aucune autre trace.
4. Prenez les valeurs SHA-1 et SHA-256 des entrées `SdnQuery` et `BmTelemetry` comme indicateurs, et recherchez-les
   dans les journaux d'autres ordinateurs.
5. Vérifiez si les entrées `Exclusion` et `ProcessExclusion` contiennent des chemins qui n'appartiennent pas à Defender
   lui-même : une exclusion ajoutée par un attaquant empêche l'analyse de ses outils.
6. Recoupez avec les journaux d'événements de Defender, Prefetch, Amcache et le journal USN.

## Versions testées { #tested-versions }

Les tests utilisent des fichiers publics et comptent les entrées dans le texte même des journaux :

- Des journaux de protection de Windows 10 et de Windows Server 2022 après des exécutions d'APT Simulator, et les
  journaux du CTF de Belkasoft, issus de DFIRArtifactMuseum. Le parseur lit chaque ligne que le `mplog_parser`
  d'Intrinsec lit dans les trois journaux de protection, ainsi que les entrées qui lui échappent (lignes
  `DETECTION_ADD#1` numérotées, événements de détection d'autres sources, analyses infructueuses et analyses EMS
  supplémentaires).
- Un journal de détection du même CTF, et un journal vide.
- Un journal de protection écrit pour les tests du parseur dans les formes de ligne que documentent CrowdStrike,
  Intrinsec et artefacts.help, avec les entrées absentes des journaux publics.
- Des blocs tronqués, un dernier octet isolé en UTF-16, et d'autres fichiers du dossier `Support`.

## Plus de détails { #further-details }

- [Historique des détections Defender](defender-history.md) : un fichier pour chaque détection
- [Quarantaine Defender](defender-quarantine.md) : les fichiers mis en quarantaine
- [CrowdStrike : How to Use Microsoft Protection Logging for Forensic Investigations](https://www.crowdstrike.com/en-us/blog/how-to-use-microsoft-protection-logging-for-forensic-investigations/)
- [mplog_parser d'Intrinsec](https://github.com/Intrinsec/mplog_parser)
- [ys-defender-history-parser](https://github.com/Yamato-Security/ys-defender-history-parser)
