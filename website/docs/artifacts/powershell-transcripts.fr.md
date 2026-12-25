# Transcriptions PowerShell { #powershell-transcripts }

## Ce que les transcriptions enregistrent { #what-the-transcripts-record }

PowerShell écrit une transcription lorsqu'un utilisateur exécute `Start-Transcript`, et pour chaque session lorsque la
transcription est activée par une stratégie (le paramètre de stratégie de groupe **Turn on PowerShell Transcription**,
ou `powershell.config.json` pour PowerShell 7). Une transcription est un fichier texte qui contient :

- un en-tête pour chaque session : l'heure de début, l'utilisateur et l'utilisateur d'exécution (RunAs), la
  configuration de session, l'ordinateur et la version de son système d'exploitation, l'application hôte avec toute sa
  ligne de commande, l'ID de processus et la table des versions de PowerShell ;
- chaque commande, sous la forme de l'invite suivie du texte de la commande, et sa sortie telle que la console l'a
  affichée, erreurs comprises ;
- avec les en-têtes d'invocation (`Start-Transcript -IncludeInvocationHeader`, ou **Include invocation headers** dans la
  stratégie), l'heure de début de chaque commande ;
- un pied de page avec l'heure de fin lorsque la transcription est arrêtée.

<span class="evidence-strength">Meilleure conclusion :</span> l'utilisateur indiqué dans l'en-tête a exécuté une
session PowerShell sur l'ordinateur à partir de l'heure de début, et les commandes enregistrées y ont été exécutées avec
la sortie affichée. Avec les en-têtes d'invocation, chaque commande a démarré à l'heure enregistrée.

## Emplacements et collecte { #locations-and-collection }

```text
C:\Users\<user>\Documents\PowerShell_transcript.<computer>.<id>.<time>.txt
C:\Users\<user>\Documents\<yyyyMMdd>\PowerShell_transcript.<computer>.<id>.<time>.txt
<OutputDirectory>\<yyyyMMdd>\PowerShell_transcript.<computer>.<id>.<time>.txt
```

`Start-Transcript` sans `-Path` écrit dans le dossier Documents de l'utilisateur (`$HOME` sous Linux et macOS). La
transcription par stratégie écrit dans un dossier par jour (`yyyyMMdd`) sous le répertoire de sortie de la stratégie.
Si aucun n'est défini, elle écrit dans le dossier Documents de l'utilisateur, directement ou dans un dossier par jour.
Le répertoire de sortie est souvent un partage réseau : lisez son chemin dans `OutputDirectory` sous
`HKLM\SOFTWARE\Policies\Microsoft\Windows\PowerShell\Transcription` (`PowerShellCore` pour PowerShell 7) et collectez-le
aussi. Windows PowerShell 2.0 à 4.0 nommait le fichier `PowerShell_transcript.<time>.txt`.

L'entrée par répertoire et `auto-parse` trouvent les fichiers nommés `PowerShell_transcript.*.txt` dans n'importe quel
dossier, sans tenir compte de la casse. Une transcription enregistrée avec `-Path` peut porter n'importe quel nom :
analysez-la avec `-f`, qui lit tout fichier comportant un en-tête de transcription, un pied de page ou une heure de
début de commande. Kumade collecte les transcriptions avec `--command-output`.

## Précautions d'analyse { #analyst-cautions }

- **Les heures sont locales et sans décalage.** PowerShell écrit l'heure locale de l'ordinateur, à la seconde près.
  Déterminez le fuseau horaire de l'ordinateur (`TimeZoneInformation` dans la ruche `SYSTEM`) avant de comparer avec
  des artefacts en UTC.
- **Sans en-têtes d'invocation, les commandes n'ont pas d'heure.** Seuls le début et la fin de la session sont datés,
  et les commandes apparaissent dans l'ordre où elles ont été exécutées.
- **Toutes les commandes ne sont pas écrites.** Un script exécuté avec `-Command`, `-File` ou `-EncodedCommand` écrit sa
  sortie, mais pas ses commandes. Le script figure dans `HostApplication` pour `-Command`, et sous forme de texte
  UTF-16LE encodé en base64 pour `-EncodedCommand`. Les commandes saisies dans `Enter-PSSession` sont écrites avec
  l'invite distante (`[SRV01]: PS C:\>`) ; ce que `Invoke-Command` a exécuté sur l'autre ordinateur ne l'est pas.
- **Une session peut se terminer sans pied de page.** Fermer la fenêtre ou arrêter le processus ne laisse aucune heure
  de fin, et la sortie de la dernière commande peut être incomplète.
- **Les transcriptions peuvent être modifiées ou supprimées.** Ce sont des fichiers texte brut dans un dossier où
  l'utilisateur peut écrire, sauf si le répertoire de sortie est protégé. Windows PowerShell 2.0
  (`powershell.exe -Version 2`, là où il est installé) ignore la stratégie. L'absence de transcription ne montre pas que
  PowerShell n'a pas été exécuté.
- **Juntei reconnaît l'invite par défaut de PowerShell** (`PS <location>>`). Après une heure de début de commande, la
  ligne suivante est la commande, quelle que soit l'invite. Sans en-têtes d'invocation, une invite personnalisée laisse
  ses commandes dans la sortie, et une sortie qui commence par une invite par défaut (comme un exemple dans la sortie de
  `Get-Help`) est lue comme une commande.

## Analyser avec Juntei { #parse-with-juntei }

```text
Usage: juntei parse-file powershell-transcript <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find PowerShell_transcript.*.txt
  -f, --file <FILE>      Parse one transcript, with any name

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json, or jsonl
  -C, --clobber             Overwrite an existing output
```

```bash
juntei parse-file powershell-transcript -d evidence/ -o transcripts.csv
juntei parse-file powershell-transcript -d evidence/ -t jsonl | jq -r 'select(.EntryType == "Command") | .Command'
juntei parse-file powershell-transcript -f transcript-copy.txt -o transcript.csv
```

CSV est le format de fichier par défaut. Avec `-t csv`, `-t json` ou `-t jsonl` sans `-o`, les enregistrements sont
écrits sur stdout. Sans aucune de ces options, seul un résumé s'affiche : les fichiers, les sessions et les
enregistrements comptés, les sessions sans fin, ainsi que les utilisateurs, les ordinateurs et les applications hôtes.
Ajoutez `-C` pour écraser une sortie existante. La sortie n'est jamais écrite par-dessus l'un des fichiers d'entrée,
même avec `-C`.

Juntei écrit un enregistrement pour chaque début de session, commande, fin de session et bloc de texte hors session,
dans l'ordre du fichier :

- **Les en-têtes sont lus par position.** Windows PowerShell 5.1 écrit le titre et les libellés dans la langue du
  système (la version allemande écrit `Startzeit` et `Befehlsstartzeit`) ; les valeurs sont donc prises d'après leur
  place dans l'en-tête. L'en-tête plus court de Windows PowerShell 2.0 à 4.0 et `-UseMinimalHeader` sont aussi lus.
- **Une commande est conservée avec ses lignes de continuation.** Lorsque le texte de la commande est incomplet (une
  parenthèse, une accolade ou un crochet ouverts, une chaîne, une here-string ou un commentaire non fermés, ou une ligne
  qui se termine par un accent grave ou une barre verticale), les lignes suivantes en font partie jusqu'à ce qu'il soit
  complet. Un texte qui ne se complète jamais ne garde que sa première ligne. Les lignes qui commencent par `>> ` après
  une commande, que PowerShell écrit pour d'autres commandes avant la sortie, en font partie.
- **La sortie qui précède la première commande appartient au début de session** : la ligne qui nomme le fichier de
  transcription, ou toute la sortie d'un script.
- **Un fichier peut avoir plusieurs en-têtes.** `-Append` ajoute des sessions au même fichier, et un processus peut
  réécrire son en-tête (PowerShell 7 l'a fait dans les tests avec la transcription par stratégie) : chaque en-tête
  commence un nouveau numéro de session.

Les dommages n'interrompent pas l'exécution. Un fichier vide, ou un fichier sans en-tête de transcription, pied de page
ni heure de début de commande, est signalé et ignoré. Un fichier de plus de 256 Mio n'est pas lu.

## Encodage { #encoding }

PowerShell écrit en UTF-8 (Windows PowerShell avec une marque d'ordre des octets) ou conserve l'encodage du fichier
auquel il ajoute du contenu. Juntei lit l'UTF-8 avec ou sans marque d'ordre des octets, l'UTF-16LE et l'UTF-16BE avec
une marque d'ordre des octets, et l'UTF-16LE sans. Les octets invalides deviennent U+FFFD, et `Problems` le signale.
Les fins de ligne CRLF et LF sont retirées.

## Champs de sortie { #output-fields }

| Champ | Interprétation |
|---|---|
| `Time` | L'heure écrite : l'heure de début de la session, l'heure de début de la commande (avec les en-têtes d'invocation) ou l'heure de fin, au format `YYYY-MM-DD HH:MM:SS` dans l'heure locale de l'ordinateur. Vide pour une commande sans heure de début et pour un texte hors session. |
| `TimeZone` | `Local` lorsqu'il y a un `Time`. La transcription n'indique pas le décalage. |
| `EntryType` | `TranscriptStart`, `Command`, `TranscriptEnd`, ou `Output` pour un texte hors de toute session. `InvocationHeader` indique une heure de début sans texte de commande. |
| `Session` | Le numéro de la session dans le fichier, à partir de 1. Vide hors session. |
| `SessionStart` | L'heure de début de la session. |
| `Prompt` | L'invite qui précède la commande, telle qu'elle est écrite : `PS C:\Users\alice>`, `PS>`, `PS C:\>>` (une invite imbriquée) ou `[SRV01]: PS C:\>`. |
| `Location` | Le dossier courant indiqué dans l'invite. |
| `RemoteComputer` | L'ordinateur d'une session à distance, tiré de l'invite. |
| `Command` | La commande telle qu'elle est écrite, avec ses lignes de continuation et ses lignes `>> `. |
| `Output` | La sortie qui suit, jusqu'à la commande, l'en-tête ou le pied de page suivant, sans les lignes vides qui la précèdent et la suivent. Pour `TranscriptStart`, la sortie qui précède la première commande. |
| `User` | L'utilisateur indiqué dans l'en-tête (`Username`). |
| `RunAsUser` | L'utilisateur d'exécution indiqué dans l'en-tête. |
| `ConfigurationName` | La configuration de session, par exemple un point de terminaison JEA. Généralement vide. |
| `Machine` | Le nom de l'ordinateur. |
| `OperatingSystem` | La version du système d'exploitation qui suit le nom de l'ordinateur, par exemple `Microsoft Windows NT 10.0.19045.0`. |
| `HostApplication` | Le programme et sa ligne de commande, sur autant de lignes qu'elle en compte. |
| `ProcessID` | L'ID de processus de la session. |
| `PowerShellVersion` | `PSVersion` dans l'en-tête. |
| `PowerShellEdition` | `Desktop` (Windows PowerShell) ou `Core` (PowerShell 7). |
| `Details` | Pour `TranscriptStart`, le titre et les autres valeurs de version (`BuildVersion`, `CLRVersion`, `GitCommitId`, `OS`, `Platform` et d'autres) ; pour `TranscriptEnd`, le titre. Des paires `Label: value` séparées par `; ` en CSV, un objet en JSON. |
| `SourceFile` | Le fichier lu, relatif au répertoire d'entrée, ou son nom avec `-f`. |
| `FirstLine`, `LastLine` | La première et la dernière ligne de l'enregistrement dans le fichier. |
| `Problems` | Une heure qui n'est pas une date, un en-tête tronqué, du texte avant le premier en-tête du fichier, une heure de début de commande sans sa commande, un texte invalide ou un chemin non Unicode. Ne les masquez pas. |

Chaque enregistrement d'une session reprend les valeurs de son en-tête, de `User` à `PowerShellEdition`. JSON et JSONL
conservent les mêmes champs : `Session`, `FirstLine` et `LastLine` sont des nombres, `Problems` est une liste,
`Details` un objet, et les valeurs vides valent `null`.

## Comportement dans la chronologie { #timeline-behavior }

`auto-parse` enregistre les données dans `ShellHistory/PowerShellTranscripts.csv` (ou `.json`/`.jsonl`) et les ajoute
à la chronologie combinée `-j`. `-Z` ne modifie pas ces heures : elles n'ont pas de décalage à convertir.
`super-timeline` avec `--assume-offset` crée un événement à partir de chaque `Time` : `PowerShell transcript start`,
`PowerShell command (transcript)` et `PowerShell transcript end`. Les commandes sans heure de début ne créent aucun
événement et sont comptées comme des enregistrements non datés.

Si seul l’en-tête d’appel subsiste, `PowerShell invocation header (command missing)` en conserve l’heure. Cela ne suffit pas pour établir quelle commande a été exécutée ni si elle a abouti.

## Stratégie d'investigation { #investigation-strategy }

1. Collectez les transcriptions du dossier Documents de chaque profil, du répertoire de sortie de la stratégie et des
   dossiers désignés par `$Transcript` ou `-Path`.
2. Lisez `HostApplication` pour retrouver les scripts exécutés avec `-Command`, et décodez `-EncodedCommand`.
3. Recherchez dans les commandes les téléchargements, les commandes encodées, les modifications de Defender et d'autres
   paramètres de sécurité, l'accès aux identifiants et les sessions à distance, et lisez la sortie pour savoir ce qui a
   réussi et ce qui a échoué.
4. Recoupez avec les journaux d'événements PowerShell (journalisation des blocs de script, événement 4104),
   l'[Historique PowerShell](powershell-history.md), les événements de création de processus et Prefetch.

## Versions testées { #tested-versions }

Les tests utilisent des fichiers publics et des transcriptions écrites pour eux :

- Les transcriptions Windows PowerShell 5.1 de plaso en anglais et en allemand, vérifiées par rapport aux valeurs
  attendues par plaso lui-même : les valeurs de l'en-tête, ainsi que les commandes et la sortie.
- Des transcriptions écrites par PowerShell 7.6.6 sous Linux : une session interactive avec en-têtes d'invocation, une
  exécution avec `-Command`, un en-tête minimal suivi d'une session ajoutée, une session terminée en tuant le processus,
  et une transcription par stratégie.
- Des fichiers écrits pour les tests selon la disposition de Windows PowerShell : des commandes sur plusieurs lignes,
  des invites distantes et imbriquées, une session ajoutée avec une date qui n'existe pas, une transcription de
  stratégie en UTF-16LE d'un script exécuté en tant que SYSTEM, l'en-tête de Windows PowerShell 2.0 à 4.0, un fichier
  sans son début et un autre tronqué dans son en-tête.

## Plus de détails { #further-details }

- [Historique PowerShell](powershell-history.md) : l'historique PSReadLine des commandes saisies
- [Microsoft — Start-Transcript](https://learn.microsoft.com/en-us/powershell/module/microsoft.powershell.host/start-transcript)
- [Microsoft — about_Group_Policy_Settings : Turn on PowerShell Transcription](https://learn.microsoft.com/en-us/powershell/module/microsoft.powershell.core/about/about_group_policy_settings)
- [Microsoft — about_PowerShell_Config : transcription](https://learn.microsoft.com/en-us/powershell/module/microsoft.powershell.core/about/about_powershell_config)
- [Microsoft — about_Logging_Windows : journalisation des blocs de script](https://learn.microsoft.com/en-us/powershell/module/microsoft.powershell.core/about/about_logging_windows)
- [Parseur de transcriptions PowerShell de plaso](https://github.com/log2timeline/plaso/blob/main/plaso/parsers/text_plugins/powershell_transcript.py)
