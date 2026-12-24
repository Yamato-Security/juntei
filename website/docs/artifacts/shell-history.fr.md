# Historique des shells Unix et des REPL { #unix-shell-and-repl-history }

## Ce que les historiques enregistrent { #what-the-histories-record }

Les shells Unix et les invites (REPL) de Python et de Node.js enregistrent les commandes qui y sont saisies dans un
fichier du dossier personnel de l'utilisateur. Sous Windows, ces fichiers proviennent de Git Bash, de Python et de
Node.js exécutés sous Windows, et des systèmes de fichiers Linux des distributions WSL :

| Fichier | Écrit par | Heures |
|---|---|---|
| `.bash_history` | bash (Git Bash, WSL, Cygwin et MSYS2) | Seulement si `HISTTIMEFORMAT` était défini : une ligne `#<seconds>` avant chaque commande |
| `.sh_history` | ksh93 (un fichier binaire), ou bash en mode POSIX (texte) | Aucune |
| `.zsh_history`, `.zhistory` | zsh | Seulement avec `EXTENDED_HISTORY` : l'heure de début de chaque commande et sa durée d'exécution |
| `.local\share\fish\fish_history` | fish | La dernière exécution de chaque commande (`when`) et, à partir de fish 4.8, sa première exécution (`added_when`) lorsqu'elle a été exécutée plusieurs fois |
| `.python_history` | L'invite de Python : GNU readline, libedit (comme sous macOS) ou le nouveau REPL de Python 3.13 et versions ultérieures (y compris sous Windows) | Aucune |
| `.node_repl_history` | L'invite de Node.js (`node` sans script) | Aucune |

<span class="evidence-strength">Meilleure conclusion :</span> quelqu'un a saisi la commande à une invite de ce programme
dans le compte de l'utilisateur (ou de l'utilisateur WSL) et, si une heure figure, au moment où le shell l'a
enregistrée. Une entrée d'historique ne montre ni que la commande a réussi ni ce qu'elle a fait.

## Emplacements et collecte { #locations-and-collection }

```text
C:\Users\<user>\.bash_history                      Git Bash; also .python_history, .node_repl_history and the others
C:\Users\<user>\.local\share\fish\fish_history
C:\Users\<user>\AppData\Local\Packages\<distribution package>\LocalState\rootfs\home\<user>\.bash_history
C:\Users\<user>\AppData\Local\Packages\<distribution package>\LocalState\rootfs\root\.bash_history
C:\Users\<user>\AppData\Local\lxss\home\<user>\.bash_history       the first WSL release
C:\Users\<user>\AppData\Local\lxss\root\.bash_history
C:\Users\<user>\AppData\Local\wsl\<distribution>\rootfs\home\<user>\.bash_history
C:\WSL\<distribution>\rootfs\home\<user>\.bash_history              a distribution imported to a folder
```

Les mêmes noms sont lus dans chacun de ces dossiers personnels, ainsi que dans les profils de service et le profil
système (`C:\Windows\ServiceProfiles\<account>`, `C:\Windows\System32\config\systemprofile`). WSL 1 conserve les
fichiers de chaque distribution dans un dossier `rootfs`. WSL 2 les conserve dans un disque `ext4.vhdx`, que Juntei ne
lit pas : copiez-en les historiques (par exemple en le montant sous Linux) et analysez-les avec `-d` ou `-f`.

L'entrée par répertoire et `auto-parse` ne lisent que ces noms, sans tenir compte de la casse, dans un profil ou un
dossier personnel WSL : un `.bash_history` dans `Documents`, par exemple, n'est pas lu. `HISTFILE`, `PYTHON_HISTORY`,
`NODE_REPL_HISTORY` et la variable `fish_history` peuvent enregistrer un historique sous un autre nom ou à un autre
endroit, et Cygwin et MSYS2 ont leurs propres dossiers personnels (`C:\cygwin64\home\<user>`, `C:\msys64\home\<user>`) :
analysez ces fichiers avec `-f`, qui lit n'importe quel fichier et reconnaît le format d'après son contenu lorsque le
nom ne l'indique pas. Kumade collecte les historiques des profils utilisateur et des distributions WSL.

## Précautions d'analyse { #analyst-cautions }

- **La plupart des entrées n'ont pas d'heure.** bash n'écrit d'horodatages que si `HISTTIMEFORMAT` était défini dans le
  shell qui a enregistré le fichier (la plupart des distributions ne le définissent pas), zsh seulement avec
  `EXTENDED_HISTORY`, et Python, Node.js et ksh93 jamais. Les entrées non datées apparaissent dans l'ordre où elles ont
  été enregistrées. Servez-vous de la date de modification du fichier et d'autres artefacts pour les situer.
- **Une heure indique quand le shell a enregistré la commande.** bash et fish notent l'heure à laquelle une commande est
  saisie, avant son exécution, et zsh son heure de début avec sa durée. Un élément fish exécuté plusieurs fois garde
  dans `when` l'heure de sa dernière exécution dès que fish réécrit le fichier, ce qu'il fait environ toutes les 25
  commandes. fish 4.8 et versions ultérieures conservent aussi la première exécution, dans le `added_when` de l'élément.
- **Les historiques sont enregistrés à la sortie du shell.** bash, Python, Node.js et zsh (sauf si l'option
  `INC_APPEND_HISTORY` ou `SHARE_HISTORY` est activée) écrivent leur historique à la fin de la session, et fish après
  chaque commande. Une fenêtre fermée ou un processus tué peut faire manquer une session, et les commandes d'une session
  encore en cours au moment de la collecte ne figurent pas dans le fichier.
- **Toutes les commandes ne sont pas enregistrées.** Les utilisateurs peuvent désactiver ou effacer l'historique
  (`unset HISTFILE`, `history -c`, `HISTFILE=/dev/null`, `fish --private`), omettre les commandes qui commencent par un
  espace (`HISTCONTROL` de bash, `HIST_IGNORE_SPACE` de zsh, fish par défaut) ou les commandes répétées, et modifier ou
  supprimer le fichier. Les shells ne gardent en outre que les entrées les plus récentes (500 par défaut pour bash, 1000
  pour Node.js). L'absence d'une commande ne prouve rien.
- **Les commandes sur plusieurs lignes de bash.** Avec des horodatages, les lignes qui suivent une ligne d'horodatage,
  jusqu'à la suivante, forment une seule entrée, comme bash les lit lorsque `HISTTIMEFORMAT` est défini. Les commandes
  qu'un shell sans `HISTTIMEFORMAT` a ajoutées plus tard à un tel fichier ont le même aspect et s'intègrent à l'entrée
  qui les précède : lisez les longues entrées ligne par ligne. Sans horodatages, bash enregistre une commande sur
  plusieurs lignes sur une seule ligne (`cmdhist`) ou, avec `lithist`, sur plusieurs lignes impossibles à distinguer de
  commandes séparées.
- **Node.js laisse de l'ancien texte derrière lui.** Node.js écrit son historique par-dessus le début du fichier sans le
  raccourcir ; lorsque l'historique raccourcit, la fin d'une ligne plus ancienne et plus longue reste donc après les
  nouvelles : la dernière ligne peut mêler deux commandes (les tests de Juntei en comportent une).
- **ksh93 écrit deux fois une commande exécutée avec `r` ou `hist -s`.** Il écrit ce qui a été saisi (`r print`), le
  marque comme annulé et écrit la commande réellement exécutée. Juntei conserve la commande annulée sous forme
  d'enregistrement sans `EntryNumber`.
- **L'utilisateur est un nom de dossier.** `User` est le dossier de profil Windows (`Users\<name>`) ou le dossier
  personnel Linux (`home\<name>`, ou `root`), qui correspond dans WSL au compte Linux, et non au compte Windows. Le nom
  d'un dossier de profil peut différer du nom du compte.

## Analyser avec Juntei { #parse-with-juntei }

```text
Usage: juntei parse-file shell-history <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find history files in profiles and WSL home folders
  -f, --file <FILE>      Parse one history file, with any name

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json, or jsonl
  -C, --clobber             Overwrite an existing output
```

```bash
juntei parse-file shell-history -d evidence/ -o shell-history.csv
juntei parse-file shell-history -d evidence/ -t jsonl | jq -r 'select(.Time != null) | [.Time, .User, .Command] | @tsv'
juntei parse-file shell-history -f copied/.zsh_history -o zsh-history.csv
```

CSV est le format de fichier par défaut. Avec `-t csv`, `-t json` ou `-t jsonl` sans `-o`, les enregistrements sont
écrits sur stdout. Sans aucune de ces options, seul un résumé s'affiche : les fichiers et les entrées de chaque shell,
le nombre d'entrées datées, les heures la plus ancienne et la plus récente, et les utilisateurs. Ajoutez `-C` pour
écraser une sortie existante. La sortie n'est jamais écrite par-dessus l'un des fichiers d'entrée, même avec `-C`.

Juntei écrit un enregistrement pour chaque entrée d'historique, dans l'ordre du fichier, et lit chaque format comme le
relit le programme qui l'écrit :

- **bash** : une commande par ligne. Une ligne qui commence par `#` suivi d'un chiffre est un horodatage
  (`HIST_TIMESTAMP_START` de bash 5.3), et les lignes qui la suivent forment une commande. Un horodatage égal à 0, trop
  grand, antérieur à 2004 (année où bash a commencé à en écrire) ou contenant autre chose que des chiffres après `#` ne
  donne aucune heure, car il peut s'agir d'une ligne d'une commande, et `Problems` le signale. Un horodatage qui n'est
  suivi d'aucune commande donne un enregistrement sans commande. Le CR qui précède un saut de ligne est retiré. bash ne
  lit pas une dernière ligne sans saut de ligne ; Juntei l'affiche et le signale.
- **zsh** : une ligne qui se termine par `\` se poursuit sur la ligne suivante. `: <start>:<elapsed>;<command>` donne
  l'heure de début et la durée (une heure de fin, écrite par les anciennes versions, donne aussi la durée). Les octets «
  métafiés » de zsh sont décodés, et `\:` en début de ligne est un `:`. Une ligne qui commence par `:` sans avoir cette
  forme est affichée en entier (zsh en lit une commande vide).
- **fish** : chaque élément `- cmd:` avec ses lignes `when`, `added_when` et `paths` ; `\\` et `\n` sont les seules
  séquences d'échappement. Les lignes que fish ignore sont conservées comme enregistrements sans `EntryNumber`, avec la
  raison.
- **Python** : une commande par ligne. Le nouveau REPL termine par un CR chaque ligne d'une commande sur plusieurs
  lignes, sauf la dernière ; ces lignes forment une seule commande. Un fichier qui commence par `_HiStOrY_V2_` est celui
  de libedit, dont les séquences d'échappement (`\040`, `\M-`, `\^`) sont décodées.
- **Node.js** : une commande par ligne, la plus récente en premier : la première ligne a l'`EntryNumber` le plus élevé.
  Node.js 24 et versions ultérieures gardent une commande sur plusieurs lignes sur une seule ligne, avec ses lignes dans
  l'ordre inverse, séparées par des CR ; Juntei les affiche dans l'ordre de saisie.
- **ksh93** : un `.sh_history` qui commence par l'octet 0x81 est l'historique binaire de ksh93 : les commandes se
  terminent par NUL, entre des marques de numéro de commande et d'annulation. Un `.sh_history` sans cet octet est lu
  comme celui de bash.

Avec `-f`, un fichier dont le nom n'est pas l'un de ceux-ci est lu d'après son contenu : les lignes étendues de zsh, les
horodatages de bash, les éléments de fish, la première ligne de libedit ou le premier octet de ksh93. Tout autre texte
est lu à raison d'une commande par ligne, et `Problems` signale que le format n'a pas été reconnu.

Les dommages n'interrompent pas l'exécution. L'UTF-8 invalide devient U+FFFD, une commande de plus de 1 Mio est tronquée
et un fichier de plus de 256 Mio est lu jusqu'à cette taille, chaque fois avec une note dans `Problems`. Un fichier sans
entrées (vide, ou ne contenant qu'un en-tête) est signalé et ignoré.

## Champs de sortie { #output-fields }

| Champ | Interprétation |
|---|---|
| `Time` | Quand le shell a enregistré la commande (UTC) : l'horodatage de bash, l'heure de début de zsh ou le `when` de fish (sa dernière exécution). Vide lorsque le fichier n'a pas d'heure pour l'entrée. |
| `DurationSeconds` | La durée d'exécution de la commande, tirée de l'historique étendu de zsh. |
| `FirstRunTime` | Le `added_when` de fish : quand la commande a été exécutée pour la première fois, conservé lorsque fish fusionne des exécutions répétées en un seul élément (UTC). |
| `Shell` | `bash`, `sh` (le `.sh_history` texte de bash), `ksh`, `zsh`, `fish`, `python` ou `node`. Vide lorsqu'un fichier lu avec `-f` n'avait pas de format reconnaissable. |
| `Command` | La commande telle que le programme la relit, avec les sauts de ligne d'une commande sur plusieurs lignes. Vide pour un horodatage sans commande. |
| `EntryNumber` | Le numéro de l'entrée tel que le programme le compte, à partir de 1 pour la plus ancienne. Vide pour les enregistrements que le programme ne compte pas : un horodatage bash sans commande, les lignes que fish ignore, une commande ksh93 annulée ou tronquée. |
| `LineNumber` | La première ligne de l'entrée dans le fichier. Vide pour le fichier binaire de ksh93. |
| `Offset` | Le décalage en octets de la première ligne de l'entrée, ou de la commande ksh93. |
| `User` | L'utilisateur, tiré du dossier de profil (`Users\<name>`, `SYSTEM` pour le profil système) ou du dossier personnel WSL (`home\<name>`, `root`). |
| `UserSource` | `ProfilePath` (un dossier de profil Windows) ou `HomePath` (un dossier personnel Linux dans une distribution WSL). |
| `Profile` | Le dossier de profil Windows dans lequel se trouve le fichier, ou la distribution WSL. |
| `Distribution` | La distribution WSL : le nom du paquet (`CanonicalGroupLimited.Ubuntu_79rhkp1fndgsc`), le dossier sous `AppData\Local\wsl` ou sous un autre dossier `WSL`, ou `lxss` pour la première version de WSL. |
| `Paths` | Les chemins que fish a enregistrés avec la commande. Séparés par `; ` en CSV. |
| `SourceFile` | Le fichier lu, relatif au répertoire d'entrée, ou son nom avec `-f`. |
| `Problems` | Tout ce qui n'est pas tel que le programme l'écrit : un horodatage inhabituel, une ligne que le programme ignore, une commande annulée ou tronquée, une ligne sans saut de ligne à la fin du fichier, un texte invalide, un format reconnu d'après le contenu. Ne les masquez pas. |

JSON et JSONL conservent les mêmes champs : `DurationSeconds`, `EntryNumber`, `LineNumber` et `Offset` sont des nombres,
`Paths` et `Problems` sont des listes, et les valeurs vides valent `null`.

## Comportement dans la chronologie { #timeline-behavior }

`auto-parse` enregistre les données dans `ShellHistory/ShellHistory.csv` (ou `.json`/`.jsonl`) et les ajoute à la
chronologie combinée `-j`. `-Z` affiche les heures avec son décalage. `super-timeline` crée un événement pour chaque
entrée datée, `<shell> command (history)` (par exemple `bash command (history)`), avec la commande comme chemin, et pour
chaque `FirstRunTime`, `<shell> command first run (history)`. Un horodatage bash sans commande donne un événement
`Shell history time stamp without a command`. Les entrées sans heure ne créent aucun événement.

## Stratégie d'investigation { #investigation-strategy }

1. Collectez les historiques de chaque profil, des profils de service et du profil système, et de chaque distribution
   WSL, et copiez-les hors des disques WSL 2.
2. Recherchez les téléchargements (`curl`, `wget`), les accès à distance (`ssh`, `scp`), les archives, les fichiers
   d'identifiants, les modifications des paramètres de l'historique et les fichiers supprimés.
3. Situez les commandes non datées par rapport aux commandes datées, à la date de modification du fichier et à d'autres
   artefacts.
4. Recoupez avec l'[Historique PowerShell](powershell-history.md), les événements de création de processus,
   [Prefetch](prefetch.md) et [Amcache](amcache.md) pour les programmes exécutés sous Windows, ainsi qu'avec les
   fichiers créés par les commandes.

## Versions testées { #tested-versions }

Les tests utilisent des fichiers publics et des fichiers écrits pour eux :

- Les exemples bash, zsh et fish de plaso, vérifiés par rapport aux valeurs attendues par plaso lui-même.
- Des historiques écrits sous Linux par GNU bash 5.3 (avec et sans horodatages, et en mode POSIX), zsh 5.9 (avec et sans
  `EXTENDED_HISTORY`), fish 4.9, ksh 93u+m 1.0.10, Python 3.14 (le nouveau REPL et GNU readline), libedit 3.1 et Node.js
  22 et 24, chacun relu par le programme qui l'a écrit, qui donne les mêmes commandes et les mêmes heures que Juntei.
- Des fichiers écrits pour les tests : des fichiers endommagés et inhabituels dans chaque format.

## Plus de détails { #further-details }

- [Historique PowerShell](powershell-history.md) : l'historique PSReadLine de PowerShell
- [Manuel de GNU Bash : Bash History
  Facilities](https://www.gnu.org/software/bash/manual/html_node/Bash-History-Facilities.html)
- [Manuel de zsh : options de l'historique](https://zsh.sourceforge.io/Doc/Release/Options.html#History)
- [Documentation de fish : history](https://fishshell.com/docs/current/cmds/history.html)
- [Documentation de Python : l'historique de l'interpréteur
  interactif](https://docs.python.org/3/library/site.html#rlcompleter-config)
- [Documentation de Node.js : historique persistant du REPL](https://nodejs.org/api/repl.html#persistent-history)
- [Microsoft : systèmes de fichiers dans WSL](https://learn.microsoft.com/en-us/windows/wsl/filesystems)
- [Parseur d'historique bash de
  plaso](https://github.com/log2timeline/plaso/blob/main/plaso/parsers/text_plugins/bash_history.py)
