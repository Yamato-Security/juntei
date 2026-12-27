# Rejeu des journaux ESE { #ese-log-replay }

SRUM (`SRUDB.dat`), le WebCache d'Internet Explorer et de l'ancien Edge (`WebCacheV01.dat`), l'index de
Windows Search (`Windows.edb`) et la journalisation des accès utilisateur (`Current.mdb` et les autres fichiers
`.mdb`) sont des bases de données Extensible Storage Engine (ESE). ESE écrit chaque modification d'abord dans ses
journaux de transactions, et seulement plus tard dans le fichier de base de données. Une base de données copiée
pendant que Windows la tenait ouverte est donc généralement dans un état « dirty » : son en-tête indique
Dirty Shutdown, et les modifications les plus récentes des transactions validées ne se trouvent encore que dans les
journaux.

Juntei lit ces journaux et les rejoue en mémoire, comme le fait la récupération logicielle (soft recovery) de
Windows (`esentutl /r`), sans modifier la base de données ni les journaux.

## Fichiers d'un flux de journaux { #files-of-a-log-stream }

Les journaux se trouvent à côté de la base de données et partagent un nom de base de trois caractères :

| Fichier | Contenu |
|---|---|
| `<base>.log` | La génération de journal en cours |
| `<base>XXXXX.log`, `<base>XXXXXXXX.log` | Les générations terminées, numérotées en hexadécimal |
| `<base>.chk` | Le point de contrôle : l'endroit où commence le rejeu |
| `<base>res00001.jrs`, `<base>tmp.log` | Les journaux de réserve, inutiles pour le rejeu |

| Base de données | Dossier | Nom de base |
|---|---|---|
| `SRUDB.dat` | `C:\Windows\System32\sru\` | `SRU` |
| `WebCacheV01.dat` | `%LOCALAPPDATA%\Microsoft\Windows\WebCache\` | `V01` |
| `Windows.edb` | `C:\ProgramData\Microsoft\Search\Data\Applications\Windows\` | `MSS`, `edb` (`*.jtx`, `*.jcp`) |
| `qmgr.db` | `C:\ProgramData\Microsoft\Network\Downloader\` | `edb` |
| `<CA name>.edb` | `C:\Windows\System32\CertLog\` | `edb` |
| `ntds.dit` | `C:\Windows\NTDS\`, `C:\Windows\Logs\` | `edb` |
| `Current.mdb`, `{GUID}.mdb`, `SystemIdentity.mdb` | `C:\Windows\System32\LogFiles\Sum\` | `Svc` |

Collectez chaque base de données avec tout son dossier, afin que ses fichiers journaux soient collectés avec elle. Si le dossier contient aussi les journaux d’une autre base de données, Juntei reconnaît les fichiers journaux de cette base à une signature qu’ils contiennent, quel que soit leur nom, et ignore les autres.

Pour lire un fichier de base de données sans ses journaux, utilisez `auto-parse --no-log-replay`. Les tables et la chronologie JSONL montrent alors uniquement ce que contient le fichier lui-même. Avec `ese-recover`, `-l` désigne le seul dossier où chercher les journaux. La copie récupérée ne remplace jamais la base de données d’origine ni ses journaux, même avec `-C`.

### Journaux d’un contrôleur de domaine dans un autre dossier { #domain-controller-logs-in-another-folder }

Un contrôleur de domaine enregistre sa base de données Active Directory dans `ntds.dit`, généralement dans `C:\Windows\NTDS` avec ses fichiers journaux. Un administrateur peut déplacer les fichiers journaux et le point de contrôle vers un autre dossier, souvent sur un autre lecteur, par exemple `D:\NTDS\Logs`. Juntei doit alors les trouver avant de pouvoir les rejouer.

La ruche de registre `SYSTEM` du contrôleur de domaine indique l’emplacement de ces fichiers dans trois valeurs sous `Services\NTDS\Parameters` :

| Valeur du registre | Emplacement de |
|---|---|
| `DSA Database file` | `ntds.dit` |
| `Database log files path` | Fichiers journaux (`edb.log`, `edb00001.log`, etc.) |
| `DSA Working Directory` | Point de contrôle (`edb.chk`) |

Si la collecte contient cette ruche et que `ntds.dit` a été collecté à l’emplacement qu’elle indique, Juntei cherche les journaux et le point de contrôle dans les dossiers qu’elle indique. Ces dossiers peuvent se trouver sur un autre lecteur de la même collecte. Juntei reconnaît les lecteurs au nom de leur dossier : une lettre de lecteur, comme `C` ou `D`, ou un numéro, comme `Volume2` ou `Volume-2`. Il n’utilise un dossier que si les fichiers journaux qu’il contient appartiennent à cette base de données.

Sans la ruche, Juntei cherche aussi dans le dossier `Windows\Logs` à côté de `Windows\NTDS`, où certains contrôleurs de domaine placent leurs journaux.

## Dans les parseurs { #in-the-parsers }

`parse-ese bits`, `parse-ese certlog`, `parse-ese ntds`, `parse-ese srum`, `parse-ese ual`, `parse-ese webcache` et `parse-ese windows-search` rejouent les journaux par
défaut lorsqu'une base de données est dans un état « dirty » et que ses journaux et son point de contrôle se
trouvent à côté. La console indique ce qui a été rejoué :

```text
SRUDB.dat: recovered the dirty database in memory with its transaction logs (SRU.chk and 12 log files): generations 0x7 to 0xC (2026-12-17 06:55:05.642 UTC to 2026-12-17 06:55:05.811 UTC), 3356 log records, 237 page changes redone (1415 already in the file), 61 transactions committed, 0 left open and rolled back.
```

Le résumé des résultats compte les bases de données récupérées de cette façon
(`Recovered with transaction logs (in memory)`) et celles qui restent dans un état « dirty ». Avec
[`auto-parse`](auto-parse.md), l'enregistrement de chaque tâche dans `manifest.json` liste les bases de données
« dirty » dans `EseLogReplay` : les fichiers utilisés, les générations, les nombres d'enregistrements et de
transactions, ou la raison pour laquelle le rejeu a été refusé. Avec `--vhdx` ou `--e01`, les fichiers du flux de
journaux situés à côté d'une base de données copiée sont copiés avec elle.

`--no-log-replay` lit une base de données « dirty » telle quelle, comme le faisaient les versions précédentes de
Juntei. Utilisez-le pour voir ce que contient le fichier seul, par exemple pour le comparer avec le résultat
rejoué.

## Lorsque le rejeu est refusé { #when-replay-is-refused }

Juntei préfère refuser plutôt que deviner. Il lit alors la base de données telle quelle, affiche la raison, la
signale comme un problème et compte la base de données comme laissée dans un état « dirty ». Il refuse lorsque :

- une génération de journal est absente, endommagée ou provient d'un autre flux de journaux (chaque génération doit
  suivre la précédente, avec des heures de création et des sommes de contrôle concordantes) ;
- la base de données a besoin d'une génération de journal plus récente que le plus récent des journaux trouvés ;
- un enregistrement de journal est d'un type que Juntei ne rejoue pas : réduction de la base de données,
  déplacements de pages, nettoyage (scrubbing) ou format de journal de Windows 7 ;
- une page n'est pas dans l'état attendu par les journaux ;
- le rejeu conserverait plus de 1 Gio de pages modifiées, lirait plus de 50 millions d'enregistrements de
  journal ou lirait plus de 4 Gio de journaux.

Une base de données « dirty » sans flux de journaux propre à côté d'elle est lue telle quelle et comptée comme
laissée dans un état « dirty », comme auparavant.

## `ese-recover` { #ese-recover }

`juntei ese-recover` écrit une copie récupérée d'une base de données « dirty » : ses journaux rejoués et son
en-tête marqué Clean Shutdown, pour les outils qui ne lisent que des bases de données cohérentes. La base de
données et les journaux sont uniquement lus, et la copie n'est jamais l'un d'eux, même avec `-C`.

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei ese-recover -f <FILE> -o <FILE> [OPTIONS]

Input:
  -f, --file <FILE>  The dirty ESE database (SRUDB.dat, WebCacheV01.dat, Windows.edb, Current.mdb, ntds.dit, ...)
  -l, --logs <DIR>   Override log discovery with this folder (.log/.chk or .jtx/.jcp)

Output:
  -o, --output <FILE>  The recovered copy to write (never one of the inputs, which are only read)
  -C, --clobber        Overwrite the output file

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei ese-recover -f SRUDB.dat -o SRUDB-recovered.dat
juntei ese-recover -f evidence/WebCacheV01.dat -l evidence/WebCache -o WebCacheV01-recovered.dat
```

La console liste les fichiers rejoués, les générations et leurs heures, les compteurs et le SHA-256 de la base de
données et de la copie. Une base de données déjà fermée proprement est copiée sans modification. Lorsqu'aucun
journal de la base de données n'est trouvé ou que le rejeu est refusé, `ese-recover` se termine avec le code de
sortie 1 et n'écrit rien.

## Comparaison avec `esentutl /r` { #comparison-with-esentutl-r }

| | Juntei | `esentutl /r` |
|---|---|---|
| Fichiers de preuve | Uniquement lus : le rejeu se fait en mémoire, ou le résultat est écrit dans un nouveau fichier par `ese-recover` | Modifie la base de données et les journaux sur place ; exécutez-le donc sur une copie |
| Plateforme | Linux, macOS et Windows | Windows uniquement |
| Versions de base de données | Journaux à partir de Windows 8 et Windows Server 2012 | Celles que prend en charge sa propre version d'ESE : une version plus ancienne de Windows peut refuser une base de données plus récente |
| Journaux absents ou endommagés | Refus avec la raison ; la base de données est lue telle quelle | S'arrête avec une erreur |
| Transactions laissées ouvertes | Annulées | Annulées |
| Journaux de Windows 7 | Refusés | Rejoués par une version de Windows qui les prend en charge |

## Validation { #validation }

Le rejeu est un portage du code de récupération de l'Extensible Storage Engine de Microsoft (licence MIT), dans
[ys-srum-parser](https://github.com/Yamato-Security/ys-srum-parser). Chaque table, index et valeur longue qu'il
produit est identique au résultat de la récupération de Windows elle-même sur 19 scénarios générés avec l'ESE de
Windows 11 (insertions, divisions de pages, mises à jour, suppressions et fusions, valeurs longues, index
secondaires, mises à jour de type escrow, transactions laissées ouvertes, pages de 4, 8 et 32 Ko et anciens formats
de base de données) et sur un `SRUDB.dat` de Windows 11 dans un état « dirty », provenant d'un système réel. Les
journaux de Windows 7 sont refusés, faute d'échantillons disponibles pour les tester.
