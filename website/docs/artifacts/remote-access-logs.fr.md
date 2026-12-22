# Journaux des outils d'accès à distance { #remote-access-tool-logs }

## Ce que les journaux enregistrent { #what-the-logs-record }

Les outils d'accès à distance écrivent leurs propres journaux sur l'ordinateur où ils s'exécutent. Les attaquants
installent ces outils pour disposer d'un accès interactif et transférer des fichiers, car ils sont signés et souvent
autorisés. Leurs journaux enregistrent l'ID, le nom et l'adresse du poste distant, la manière dont une connexion a été
approuvée, quand elle a commencé et s'est terminée, quels fichiers ont été envoyés et quelles commandes ont été
exécutées. `parse-file remote-access` lit :

- **AnyDesk :**
  - `connection_trace.txt` : une ligne par demande de connexion, avec son sens, son issue
    (`User` pour une demande acceptée par l'utilisateur local, `Passwd` pour un mot de passe, `Token` pour des
    identifiants enregistrés et `REJECTED`) et l'ID AnyDesk du poste distant ;
  - `file_transfer_trace.txt` : le début et la fin de chaque transfert de fichier, avec le nom du fichier ;
  - les journaux de trace (`ad.trace`, `ad_svc.trace` et les journaux des versions personnalisées) : les demandes de
    session, l'ID, l'adresse, le système d'exploitation et la version du poste distant, les résultats
    d'authentification, la fin de chaque session, les dossiers d'où des fichiers ont été envoyés et les lignes de
    commande avec lesquelles AnyDesk a été lancé.
- **TeamViewer :**
  - `Connections_incoming.txt` : chaque connexion entrante terminée, avec l'ID et le nom du poste distant, le début et
    la fin, l'utilisateur local et le type de connexion ;
  - `Connections.txt` : chaque connexion sortante, avec les mêmes champs, sauf le nom ;
  - `TeamViewer<version>_Logfile.log` : les demandes de session entrantes et sortantes, les participants de chaque
    session, l'adresse du poste distant, les transferts de fichiers et la fin de chaque session.
- **Splashtop Streamer :**
  - `SPLog.txt` : les clients qui se connectent, avec leurs noms et adresses, les sessions, les transferts de fichiers
    et les déconnexions ;
  - `FTCLog.txt` : une ligne par transfert de fichier, avec le fichier, sa taille, le sens, le résultat, ainsi que le
    nom et l'adresse du poste distant.
- **RustDesk :** les journaux de son dossier `log` : l'adresse d'où venait chaque connexion, la manière dont elle a été
  authentifiée et la raison de sa fermeture.
- **Atera :** le `log.txt` de chaque paquet de l'agent. Le terminal de la console
  (`AgentPackageRunCommandInteractive`) y écrit chaque commande exécutée par le technicien, le dossier où elle s'est
  exécutée et sa sortie.
- **ScreenConnect :** le `user.config` du client : les hôtes relais auxquels le client s'est connecté, avec l'adresse
  vers laquelle chacun a été résolu (`HostToAddressMap`), et le dossier depuis lequel des fichiers ont été envoyés en
  dernier (`SendFilesDirectory`). Il ne contient aucune heure.

<span class="evidence-strength">Meilleure conclusion :</span> l'outil a enregistré, à l'heure indiquée, une connexion
avec l'ID ou l'adresse listés, ainsi que les transferts qu'il a journalisés. Un enregistrement de connexion ne montre ni
qui se trouvait au poste distant, ni ce qui a été fait pendant la session. Recoupez avec les ouvertures de session, la
création de processus et les traces du système de fichiers.

## Emplacement et collecte { #location-and-collection }

```text
C:\ProgramData\AnyDesk\connection_trace.txt
C:\ProgramData\AnyDesk\file_transfer_trace.txt
C:\ProgramData\AnyDesk\ad_svc.trace
C:\Users\<user>\AppData\Roaming\AnyDesk\ad.trace
C:\Users\<user>\AppData\Roaming\AnyDesk\connection_trace.txt
C:\Program Files\TeamViewer\Connections_incoming.txt
C:\Program Files\TeamViewer\TeamViewer15_Logfile.log
C:\Users\<user>\AppData\Roaming\TeamViewer\Connections.txt
C:\Program Files (x86)\Splashtop\Splashtop Remote\Server\log\SPLog.txt
C:\Program Files (x86)\Splashtop\Splashtop Remote\Server\log\FTCLog.txt
C:\Windows\ServiceProfiles\LocalService\AppData\Roaming\RustDesk\log\server\
C:\Users\<user>\AppData\Roaming\RustDesk\log\
C:\Program Files\ATERA Networks\AteraAgent\Packages\AgentPackageRunCommandInteractive\log.txt
C:\ProgramData\ScreenConnect Client (<id>)\user.config
C:\Windows\SysWOW64\config\systemprofile\AppData\Local\ScreenConnect Client (<id>)\user.config
```

Un AnyDesk installé écrit ses fichiers de service dans `ProgramData` ; une copie portable écrit dans l'`AppData` de
l'utilisateur. Les versions personnalisées d'AnyDesk utilisent des sous-dossiers `ad_<name>`. TeamViewer écrit
`TeamViewer<version>_Logfile.log` à côté du programme, et aussi dans l'`AppData` de l'utilisateur lorsqu'il s'exécute
sans installation. L'entrée par répertoire et `auto-parse` trouvent ces journaux d'après leur nom : `Connections.txt`
uniquement dans un dossier `TeamViewer`, et les journaux de RustDesk uniquement dans un dossier `RustDesk`, car d'autres
programmes utilisent les mêmes noms. Le `log.txt` d'Atera n'est lu que dans un dossier `AgentPackage<name>`, et
`user.config` uniquement dans un dossier `ScreenConnect Client`. Utilisez `-f` pour un fichier isolé ; ce sont toujours
son nom et ses dossiers qui déterminent la façon dont il est lu.

Les outils font une rotation de leurs journaux (`ad.trace.old`, `TeamViewer15_Logfile_OLD.log`) et ne conservent que
les plus récents. Collectez les dossiers entiers, avec les copies issues de la rotation. Kumade collecte par défaut les
journaux d'AnyDesk, de TeamViewer, de Splashtop et de RustDesk. Son groupe optionnel `--remote-logs` ajoute les
journaux des paquets d'Atera, et `--remote-profiles` ajoute le `user.config` de ScreenConnect, y compris depuis les
profils utilisateur et système.

Le client ScreenConnect écrit ses connexions, ses commandes et ses transferts de fichiers dans le journal d'événements
Application, et non dans des fichiers ; lisez-les avec Hayabusa. Un serveur ScreenConnect auto-hébergé conserve ses
sessions dans `App_Data\Session.db`, que cette commande ne lit pas encore.

## Précautions d'analyse { #analyst-cautions }

- **Les horloges diffèrent selon les outils et les journaux.** `TimeZone` indique comment chaque `Time` a été obtenu :
  - `UTC` : l'outil écrit en UTC. C'est le cas des journaux de trace d'AnyDesk et, sous Windows, des deux listes
    d'AnyDesk. Les deux listes de connexions de TeamViewer écrivent aussi en UTC.
  - Un décalage comme `+09:00` : le journal l'écrit. RustDesk l'écrit sur chaque ligne. TeamViewer écrit le décalage de
    l'ordinateur dans les lignes `Start:` de son journal : chaque ligne prend le décalage de la ligne `Start:` qui la
    précède, ou celui de la première pour les lignes situées avant elles toutes. Un changement d'heure en cours
    d'exécution (heure d'été) décale les heures d'une heure jusqu'à la ligne `Start:` suivante.
  - `Local` : l'heure locale de l'ordinateur, sans décalage écrit (le `FTCLog.txt` de Splashtop, les journaux d'Atera,
    les listes d'AnyDesk sous Linux et macOS, un journal TeamViewer sans ligne `Start:`). `Time` n'a alors pas de
    décalage non plus : `super-timeline` ne l'utilise qu'avec `--assume-offset`.
  - `Local (no year)` : le `SPLog.txt` de Splashtop écrit le mois et le jour sans l'année, donc `Time` est vide.
    `TimeWritten` conserve l'heure telle qu'elle est écrite.

  Juntei ne tire jamais une heure des dates propres au fichier.
- **Atera écrit les dates au format régional de l'ordinateur**, par exemple `2022/12/27` sur un ordinateur japonais et
  `01/09/2022` sur un ordinateur français. Juntei déduit l'ordre du jour et du mois de l'ensemble du fichier : un jour
  supérieur à 12 le révèle. Lorsqu'aucune date ne le révèle, `Time` est vide et `Problems` en indique la raison ; lisez
  alors `TimeWritten` selon les paramètres régionaux de l'ordinateur.
- **Les listes d'AnyDesk sont à la minute près et omettent les tentatives échouées.** Sous Windows, les tentatives de
  mot de passe refusées n'ont pas de ligne à elles. Lisez les journaux de trace pour voir les tentatives
  (`AuthenticationFailed`) et la seconde exacte du début et de la fin de chaque session.
- **À qui appartient l'adresse ?** La ligne `Logged in from` d'AnyDesk (`RemoteAddress` avec `relay` dans `Detail`)
  donne l'adresse depuis laquelle le poste distant s'est connecté via le relais d'AnyDesk. Lorsque les deux ordinateurs
  partagent une adresse publique, elle est identique des deux côtés. `External address` (`LocalAddress`) est l'adresse
  publique de cet ordinateur. `[address] Incoming connection` est l'adresse du poste distant lors d'une connexion
  directe, souvent une adresse privée.
- **Le sens est celui du côté qui a écrit le journal.** Dans `file_transfer_trace.txt`, un fichier envoyé vers cet
  ordinateur est `download`, et un fichier envoyé depuis celui-ci est `upload`. Avec TeamViewer, `Send file` envoie
  depuis cet ordinateur ; `Write file` écrit ici un fichier reçu.
- **L'ID du poste distant ne désigne pas une personne.** Il identifie une installation. Un attaquant peut installer
  l'outil sur n'importe quel ordinateur, et certaines versions permettent à l'utilisateur de définir un alias.
- **Les participants TeamViewer incluent cet ordinateur.** Un `Participant` dont l'ID est celui avec lequel TeamViewer
  s'est connecté porte cet ID dans `LocalID`, et non dans `RemoteID`.
- **Les connexions de Splashtop depuis `127.0.0.1`** proviennent de ses propres processus et sont exclues des
  événements. Chaque ligne reste disponible avec `--all-lines`.
- **Tous les messages ne sont pas des événements.** Juntei signale les messages listés sous `EventType`. Les outils
  modifient leurs messages d'une version à l'autre : ajoutez `--all-lines` pour conserver chaque ligne, et cherchez
  dans `Message`.

## Analyser avec Juntei { #parse-with-juntei }

```text
Usage: juntei parse-file remote-access <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find AnyDesk, TeamViewer, Splashtop and RustDesk logs
  -f, --file <FILE>      Parse one log
  -a, --all-lines        Keep every log line, not only the events

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json, or jsonl
  -C, --clobber             Overwrite an existing output
```

```bash
juntei parse-file remote-access -d evidence/ -o remote-access-logs.csv
juntei parse-file remote-access -d evidence/ -t jsonl \
  | jq 'select(.EventType == "Connection" or .EventType == "FileTransfer")'
juntei parse-file remote-access -f TeamViewer15_Logfile.log --all-lines -o teamviewer.csv
```

CSV est le format de fichier par défaut. Avec `-t csv`, `-t json` ou `-t jsonl` sans `-o`, les enregistrements sont
écrits sur stdout. Sans aucune de ces options, seul un résumé s'affiche : les journaux et les événements comptés, ainsi
que les ID distants, les adresses distantes et les fichiers les plus fréquents. Ajoutez `-C` pour écraser une sortie
existante. La sortie n'est jamais écrite par-dessus l'un des fichiers d'entrée, même avec `-C`.

Juntei écrit un enregistrement par événement, dans l'ordre des fichiers et des lignes. Avec `--all-lines`, chaque autre
ligne devient aussi un enregistrement, avec `Line` comme `EventType`. Une ligne sans heure propre, comme le bloc que
TeamViewer écrit après chaque ligne `Start:` ou la suite d'un message réparti sur plusieurs lignes, est ajoutée au
`Message` de la ligne précédente.

Les dommages n'interrompent pas l'exécution. Un fichier ne contenant aucune ligne au format de son journal, comme un
journal vide, est signalé et ignoré. Une ligne dont la date n'existe pas conserve son enregistrement sans `Time`, et
`Problems` en indique la raison. Un fichier qui n'est pas en UTF-8 ou UTF-16 valide est lu en remplaçant ses octets
invalides, et `Problems` le signale.

## Champs de sortie { #output-fields }

| Champ | Interprétation |
|---|---|
| `Time` | L'heure de l'événement : UTC (RFC 3339, terminée par `Z`) lorsque l'outil écrit en UTC ou avec un décalage, une heure locale sans décalage lorsqu'il n'écrit ni l'un ni l'autre, ou vide lorsqu'il n'y a pas de date complète (le `SPLog.txt` de Splashtop), aucune heure (le `user.config` de ScreenConnect) ou aucun moyen de distinguer le jour du mois (Atera). La précision est celle qui est écrite. |
| `EndTime` | La fin de la connexion, pour les listes de connexions de TeamViewer (UTC). |
| `TimeWritten` | La date et l'heure exactement telles que le journal les écrit. |
| `TimeZone` | Comment `Time` a été obtenu : `UTC`, un décalage écrit comme `+09:00`, `Local` ou `Local (no year)`. Si le décalage horaire est invalide, `Time` reste vide. Voir `Problems`. |
| `Tool` | `AnyDesk`, `TeamViewer`, `Splashtop`, `RustDesk`, `Atera` ou `ScreenConnect`. |
| `EventType` | `Connection`, `ConnectionRequest`, `ConnectionAccepted`, `SessionRequest`, `SessionStart`, `SessionEnd`, `Participant`, `ParticipantRemoved`, `RemoteID`, `RemoteAddress`, `RemoteInfo`, `LocalID`, `LocalAddress`, `Authentication`, `AuthenticationFailed`, `FileTransfer`, `CommandLine`, `Command`, `CommandOutput`, `WorkingDirectory`, `Setting`, ou `Line` avec `--all-lines`. |
| `Direction` | `Incoming` ou `Outgoing`, du point de vue du côté qui a écrit le journal, lorsque le journal l'indique. |
| `RemoteID` | L’identifiant AnyDesk ou TeamViewer du poste distant. Pour `RemoteAddress` d’AnyDesk, Juntei utilise une seule fois l’identifiant immédiatement précédent du même processus et du même thread. Si la fibre est enregistrée, elle doit aussi correspondre. |
| `RemoteName` | Le nom du poste distant, tel qu'il l'a donné : un nom d'ordinateur, un nom de compte TeamViewer ou un nom d'affichage Splashtop. Pour ScreenConnect, l'hôte relais. |
| `RemoteAddress` | L'adresse et le port du poste distant, tels qu'ils sont écrits. |
| `LocalID` | L'ID AnyDesk ou TeamViewer de cet ordinateur, d'après les lignes précédentes du même journal. |
| `LocalAddress` | L'adresse publique de cet ordinateur, telle qu'AnyDesk l'a vue (`External address`). |
| `LocalUser` | L'utilisateur Windows que TeamViewer a enregistré pour une connexion. |
| `ProfileUser` | Le profil dans lequel se trouve le journal : le dossier situé au-dessus d'`AppData`, comme `LocalService` pour le service de RustDesk. Vide pour les journaux situés hors d'un profil. |
| `Authentication` | La manière dont une connexion a été approuvée, telle qu'elle est écrite : `User`, `Passwd`, `Token` ou `REJECTED` pour AnyDesk, `Authenticated by local user`, `Passphrase not accepted`, `ok` pour Splashtop. |
| `ConnectionType` | Le type de connexion de TeamViewer, comme `RemoteControl` ou `FileTransfer`. |
| `ConnectionID` | Le GUID de connexion de TeamViewer, l'ID de session de Splashtop ou le numéro de connexion de RustDesk (`#7`). |
| `File` | Le fichier ou le dossier d'un transfert, le dossier de travail d'Atera ou le `SendFilesDirectory` de ScreenConnect, tel qu'il est écrit. |
| `FileAction` | Ce qui lui est arrivé, par exemple `download start`, `upload finish`, `prepare`, `send`, `write` ou `upload completed`. |
| `Detail` | Le reste de l'événement : le relais, une empreinte, le système d'exploitation ou la version, la raison de la fermeture d'une session, la méthode et la taille du transfert, la ligne de commande, une commande Atera ou sa sortie, un paramètre ScreenConnect. |
| `Message` | L’entrée d’origine avec ses lignes de suite. Si ScreenConnect utilise plusieurs relais, `Setting` conserve l’entrée XML complète et chaque `RemoteAddress` conserve sa propre association entre hôte et adresse. |
| `Log` | Lequel des journaux de l'outil : `connection_trace`, `file_transfer_trace`, `trace`, `Connections_incoming`, `Connections`, `Logfile`, `SPLog`, `FTCLog`, `log`, `package log` ou `user.config`. |
| `SourceFile` | Le fichier lu, relatif au répertoire d'entrée, ou son nom avec `-f`. |
| `Line` | Le numéro de la ligne dans le fichier ; pour `user.config`, la ligne où commence le paramètre. |
| `Problems` | Une date qui n'existe pas, un texte invalide ou un chemin non Unicode. Ne les masquez pas. |

JSON et JSONL conservent les mêmes champs : `Line` est un nombre, `Problems` une liste, et les valeurs vides valent
`null`.

## Comportement dans la chronologie { #timeline-behavior }

`auto-parse` enregistre les données dans `LateralMovement/RemoteAccessLogs.csv` (ou `.json`/`.jsonl`) et les ajoute à
la chronologie combinée `-j`. Avec `-Z`, les heures UTC sont affichées avec ce décalage ; `TimeWritten` et les heures
locales restent telles quelles. `super-timeline` crée un événement à partir du `Time` de chaque enregistrement,
étiqueté avec l'outil et l'événement, par exemple `AnyDesk session request`, et un second à partir de l'`EndTime` d'une
connexion. Une heure locale sans décalage ne devient un événement qu'avec `--assume-offset`, et un enregistrement sans
date complète est compté comme non daté.

## Stratégie d'investigation { #investigation-strategy }

1. Listez les enregistrements `Connection` : les ID des postes distants, la manière dont chaque demande a été approuvée
   (`Authentication`) et à quel moment. Une connexion `Passwd` ou `Token` n'exigeait personne devant le clavier.
2. Recherchez ces ID dans les journaux de trace et dans le journal de TeamViewer pour trouver les adresses depuis
   lesquelles ils se sont connectés (`RemoteAddress`) ainsi que le début et la fin exacts de la session.
3. Listez les enregistrements `FileTransfer` pour repérer les outils introduits ou les données exfiltrées, et pivotez
   sur les noms de fichiers vers `$MFT`, le journal USN et Defender.
4. Cherchez dans les enregistrements `CommandLine` les options `--install`, `--set-password` ou `--start-with-win` :
   elles signalent une installation sans surveillance. Lisez les enregistrements `Command` et `CommandOutput` d'Atera pour
   savoir ce qui a été exécuté et ce que cela a renvoyé.
5. Prenez les hôtes relais et les adresses de ScreenConnect comme indicateurs : la même instance sur d'autres ordinateurs
   désigne le même opérateur.
6. Recoupez avec les événements de création de service et d'ouverture de session, avec Prefetch et Amcache pour la
   première exécution de l'outil, et avec les journaux du pare-feu ou du proxy pour les adresses.

## Versions testées { #tested-versions }

Les tests utilisent des fichiers publics dont d'autres outils ont lu les résultats de manière indépendante :

- AnyDesk 9.8.3 sous Windows 11 et AnyDesk 8.1.0 sous Ubuntu, issus des données de laboratoire de DLEAPP, vérifiés
  par rapport aux résultats attendus de DLEAPP.
- TeamViewer 15.50.5 sous Windows 10, issu des fichiers de test de plaso, vérifié par rapport aux parseurs TeamViewer
  de plaso. La session du journal, en UTC, correspond au début et à la fin de la connexion entrante.
- Des extraits de journaux d'AnyDesk 7.0 et de Splashtop 3.52 provenant de DFIRArtifactMuseum, issus du laboratoire de
  Synacktiv.
- Un journal RustDesk écrit pour les tests au format de RustDesk.
- Des journaux de commandes Atera écrits pour les tests à partir des lignes publiées par Synacktiv (un ordinateur
  français) ainsi que par JPCERT/CC et Trend Micro (un ordinateur japonais), lus avec le jour en premier et avec l'année
  en premier.
- Un `user.config` de ScreenConnect écrit pour les tests ; aucun fichier public n'a été trouvé pour comparer.
- Des fichiers vides, des fichiers au contenu différent, du texte qui n'est pas en UTF-8 ou UTF-16 valide, et des
  dates qui n'existent pas.

La disposition plus récente du journal de Splashtop et TeamViewer 10 ont été vérifiés avec des lignes tirées
d'articles publics. La base de données du serveur ScreenConnect (`Session.db`) n'est pas encore lue : aucun
échantillon public ne montre comment elle stocke ses heures.

## Plus de détails { #further-details }

- [Accès à distance (côté utilisateur)](remote-access.md) : les connexions qu'un utilisateur a établies depuis cet
  ordinateur
- [Synacktiv : Legitimate RATs: a comprehensive forensic analysis of the usual suspects](https://www.synacktiv.com/en/publications/legitimate-rats-a-comprehensive-forensic-analysis-of-the-usual-suspects)
- [AnyDesk : que sont les fichiers de trace ?](https://support.anydesk.com/docs/what-are-trace-files)
- [TeamViewer : trouver vos fichiers journaux](https://www.teamviewer.com/en/global/support/knowledge-base/teamviewer-classic/contact-support/find-your-log-files/)
- [Artefacts AnyDesk de DLEAPP](https://github.com/abrignoni/DLEAPP/blob/main/scripts/artifacts/anyDesk.py)
- [Parseurs TeamViewer de plaso](https://github.com/log2timeline/plaso/blob/main/plaso/parsers/text_plugins/teamviewer.py)
- [RustDesk](https://github.com/rustdesk/rustdesk)
- [JPCERT/CC et Trend Micro : Analysis on legit tools abused in human operated ransomware (JSAC 2023)](https://jsac.jpcert.or.jp/archive/2023/pdf/JSAC2023_1_1_yamashige-nakatani-tanaka_en.pdf)
