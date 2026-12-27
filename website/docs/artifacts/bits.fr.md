# Tâches BITS { #bits-jobs }

## Ce que la file d'attente enregistre { #what-the-queue-records }

Le Background Intelligent Transfer Service (BITS) télécharge et envoie des fichiers en arrière-plan pour le compte de
programmes : Windows Update, Microsoft Edge, Defender et bien d'autres programmes l'utilisent, tout comme `bitsadmin`
et le `Start-BitsTransfer` de PowerShell. Chaque transfert est une **tâche** comprenant un ou plusieurs **fichiers**.
BITS conserve sa file d'attente dans une base de données ESE, `qmgr.db` : une ligne par tâche dans la table `Jobs` et
une par fichier dans la table `Files`, chacune composée d'un GUID et d'un enregistrement binaire.

Une tâche contient son nom, sa description, son type (téléchargement, envoi ou envoi avec réponse), son état, sa
priorité, le SID de son propriétaire, le programme qui l'a créée, une ligne de commande de notification facultative
que BITS exécute sous le compte du propriétaire lorsque la tâche se termine ou échoue, les paramètres de proxy, les
erreurs, les paramètres de nouvelle tentative et trois heures : celles de la création de la tâche, de sa dernière
modification et de la fin de son transfert. Un fichier contient son URL, son chemin local, le nom de son fichier
temporaire, ses tailles, ses plages d'octets et l'heure du fichier à sa source.

Les attaquants utilisent BITS pour télécharger des outils et pour exécuter de nouveau un programme plus tard : la
ligne de commande de notification s'exécute chaque fois que la tâche se termine ou échoue, et une tâche peut attendre
des jours (MITRE ATT&CK [T1197](https://attack.mitre.org/techniques/T1197/)).

<span class="evidence-strength">Meilleure conclusion :</span> un programme exécuté sous le compte du propriétaire a mis
en file d'attente le transfert du fichier à l'heure de création, et lors du dernier enregistrement, BITS indiquait
l'état, les tailles et l'erreur affichés. Une ligne de commande de notification présente dans une tâche actuelle
s'exécutera à la fin de la tâche. La file d'attente n'indique pas si le programme de notification s'est déjà exécuté.

## Emplacement et collecte { #location-and-collection }

```text
C:\ProgramData\Microsoft\Network\Downloader\qmgr.db
C:\ProgramData\Microsoft\Network\Downloader\edb.log, edb00001.log, ..., edb.chk, edbres*.jrs
```

Collectez l'intégralité du dossier `Downloader`. BITS garde la base de données ouverte ; une copie prise sur un
ordinateur en cours d'exécution est donc généralement dans un état « dirty » : ses modifications les plus récentes ne
se trouvent que dans les journaux de transactions (`edb*.log`) et le fichier de point de contrôle (`edb.chk`) situés à
côté. `parse-ese bits` les rejoue en mémoire, comme toute commande `parse-ese` ; voir
[Rejeu des journaux ESE](../commands/ese-recover.md). L'entrée par répertoire et `auto-parse` trouvent tous les
fichiers `qmgr.db`, et la préparation des images disque copie les journaux avec eux.

Windows Vista à 8.1 (et Server 2008 à 2012 R2) conservaient la file d'attente dans `qmgr0.dat` et `qmgr1.dat`, dans
un autre format. `parse-ese bits` ne les lit pas encore : une recherche dans un répertoire les signale comme non lus et se poursuit.

## Précautions d'analyse { #analyst-cautions }

- **Les tâches terminées quittent la file d'attente.** Une tâche est supprimée lorsque le programme qui l'a créée la
  termine ou l'annule ; les tâches actuelles sont donc celles qui attendent encore, échouent, sont suspendues, ou ont
  été transférées sans avoir encore été acquittées. D'anciennes versions des tâches et les enregistrements de tâches
  supprimées peuvent subsister dans le fichier de la base de données : Juntei les récupère par carving et les écrit
  comme enregistrements `Carved`.
- **L'état est celui du dernier enregistrement.** BITS écrit une tâche lorsque son état change, et non à chaque
  modification d'une propriété : une nouvelle description peut manquer jusqu'à un enregistrement ultérieur. Une tâche
  en erreur temporaire a été enregistrée avec l'état `Queued` lors des tests : l'état d'erreur temporaire peut donc
  ne jamais apparaître.
- **La plupart des tâches sont légitimes.** Windows Update, Edge et d'autres programmes de mise à jour utilisent BITS
  tous les jours. Recherchez les lignes de commande de notification, les tâches créées par `bitsadmin.exe` ou
  `powershell.exe`, les URL vers des adresses IP ou des hôtes inconnus, et les chemins locaux dans les dossiers des
  utilisateurs, `Temp` ou `ProgramData`.
- **Le propriétaire est un SID.** Juntei indique le nom des comptes connus (SYSTEM, LOCAL SERVICE, NETWORK SERVICE)
  dans `User`. Recherchez les autres SID dans la SAM, la clé `ProfileList` ou Active Directory. La ligne de commande
  de notification s'exécute sous le compte du propriétaire.
- **Le créateur est le premier programme.** `CreatorProgram` est le programme qui a créé la tâche ; un programme qui
  l'a modifiée ensuite n'est pas enregistré.
- **Un enregistrement récupéré par carving est une version, pas la tâche.** Une tâche récupérée par carving montre
  les champs et les heures de cette version, et liste les GUID de ses fichiers à ce moment-là. Juntei ne la relie
  jamais aux fichiers par GUID : faites correspondre les valeurs `FileID` à la main, et comparez avec la tâche
  actuelle de même `JobID`.
- **L'espace libre contient des enregistrements d'autres programmes.** Les enregistrements de fichiers récupérés par
  carving sans tâche, par exemple d'anciennes mises à jour d'Edge, sont courants. Ils indiquent qu'un fichier a été
  transféré, mais pas quand.
- **Les en-têtes personnalisés sont chiffrés.** BITS protège les en-têtes HTTP personnalisés d'une tâche avec DPAPI ;
  `CustomHeaders` indique seulement si la tâche en possède.
- **L'heure de la source est celle du serveur.** `SourceFileTime` est l'heure que le serveur a donnée pour un fichier
  téléchargé, ou l'heure de dernière écriture du fichier local pour un envoi. Elle ne traduit aucune activité sur cet
  ordinateur.
- **Les heures sont en UTC.** Toutes les heures sont des FILETIME en UTC.
- **Testé sur Windows 11.** La structure des enregistrements n'est pas documentée. Elle a été déterminée et vérifiée
  sur Windows 11 (build 26300). Un champ disposé autrement sur une autre version arrête la lecture de cet
  enregistrement, qui conserve ce qui a été lu et indique dans `Problems` où la lecture s'est arrêtée.

## Analyser avec Juntei { #parse-with-juntei }

```text
Usage: juntei parse-ese bits <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find qmgr.db files
  -f, --file <FILE>      Parse one qmgr.db
      --no-log-replay    Read a dirty qmgr.db as it is

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json, or jsonl
  -C, --clobber             Overwrite an existing output
```

```bash
juntei parse-ese bits -d evidence/ -o bits.csv
juntei parse-ese bits -f qmgr.db -t jsonl | jq 'select(.NotifyCommandLine != null)'
juntei parse-ese bits -f qmgr.db -t jsonl | jq 'select(.Record == "Current") | {JobName, State, RemoteName, LocalName}'
```

Utilisez `-o` pour enregistrer le fichier au format CSV par défaut. Sans fichier de sortie,
`-t json` ou `-t jsonl` envoie les enregistrements vers la sortie standard. Sinon, le terminal
résume les tâches et fichiers actuels et récupérés, les tâches actuelles par état et propriétaire et
les 20 premières commandes de notification distinctes. Utilisez `-C` pour remplacer un rapport.
Juntei protège les bases sources, leurs journaux de transactions et les anciennes files trouvées
dans les répertoires. Si aucun enregistrement ne peut être lu, le rapport existant est conservé.

Juntei écrit un enregistrement par fichier de chaque tâche, en répétant les champs de la tâche, et un enregistrement
pour une tâche sans fichier. Les tâches actuelles viennent en premier, dans l'ordre de la table, avec leurs fichiers
dans l'ordre où la tâche les liste ; puis les tâches récupérées par carving dans l'ordre où elles apparaissent dans
le fichier de la base de données, les fichiers actuels qu'aucune tâche ne liste, et les fichiers récupérés par
carving dans l'ordre où ils apparaissent dans le fichier de la base de données.
Chaque enregistrement distinct récupéré par carving est écrit une seule fois, et les copies d'un enregistrement actuel
sont omises. Les dommages n'interrompent pas l'exécution : un enregistrement qui ne peut pas être lu jusqu'au bout
conserve ce qui a été lu, et `Problems` indique où la lecture s'est arrêtée.

## Champs de sortie { #output-fields }

| Champ | Interprétation |
|---|---|
| `CreationTime` | L'heure de création de la tâche (UTC, RFC 3339). |
| `ModificationTime` | L'heure de la dernière modification de la tâche (UTC). |
| `TransferCompletionTime` | L'heure à laquelle tous les fichiers de la tâche ont été transférés (UTC). Vide jusque-là. |
| `JobName` | Le nom d'affichage de la tâche, tel que le programme l'a défini. |
| `Description` | La description de la tâche. |
| `JobID` | Le GUID de la tâche, tel que `bitsadmin` l'affiche. |
| `JobType` | `Download`, `Upload` ou `UploadReply`. |
| `State` | `Queued`, `Connecting`, `Transferring`, `Suspended`, `Error`, `TransientError`, `Transferred`, `Acknowledged` ou `Cancelled`. |
| `Priority` | `Foreground`, `High`, `Normal` ou `Low`. |
| `OwnerSID` | Le SID du propriétaire de la tâche. |
| `User` | Le nom du propriétaire, pour un SID connu. |
| `OwnerIntegrity` | Le niveau d'intégrité que BITS a enregistré pour le jeton du propriétaire : `Low`, `Medium`, `High`, `System` et d'autres, ou le RID en hexadécimal. |
| `OwnerElevated` | Indique si le jeton du propriétaire était élevé. |
| `CreatorProgram` | Le programme qui a créé la tâche. |
| `NotifyCommandLine` | La commande que BITS exécute lorsque la tâche se termine ou échoue. BITS stocke souvent le programme une seconde fois au début des paramètres : il s'agit alors des seuls paramètres, sinon du programme suivi des paramètres. |
| `NotifyProgram`, `NotifyParameters` | Le programme de notification et ses paramètres, tels qu'ils sont stockés. |
| `NotifyFlags` | Quand la tâche envoie une notification : `JobTransferred`, `JobError`, `Disable`, `JobModification`, `FileTransferred`, `FileRangesTransferred` ou `None`. |
| `FileCount` | Le nombre de fichiers que liste la tâche. |
| `FileIndex` | La position du fichier dans la liste de la tâche, à partir de 1. |
| `FileID` | Le GUID du fichier. Pour un fichier récupéré par carving, seulement si la ligne de la base de données qui l'entoure existe encore. |
| `RemoteName` | L'URL ou le chemin UNC du fichier distant (la destination d'un envoi). |
| `LocalName` | Le fichier local. |
| `TempName` | Le fichier temporaire (`BIT*.tmp`) dans lequel BITS télécharge avant de le renommer. |
| `BytesTotal` | La taille du fichier. Vide tant que BITS ne la connaît pas. |
| `BytesTransferred` | Le nombre d'octets transférés. |
| `Ranges` | Les plages d'octets à télécharger, sous la forme `offset:length` (`eof` jusqu'à la fin). Vide pour le fichier entier. |
| `SourceFileTime` | L'heure de dernière écriture du fichier distant pour un téléchargement, celle du fichier local pour un envoi (UTC). |
| `VolumePath` | Le volume du fichier local, sous forme de chemin GUID de volume. |
| `ReplyFile` | Le fichier de réponse d'une tâche d'envoi avec réponse. |
| `HttpMethod` | `GET`, ou `BITS_POST` pour les envois. |
| `ProxyUsage` | `Preconfig` (les paramètres du système), `NoProxy`, `Override` ou `AutoDetect`. |
| `ProxyList`, `ProxyBypassList` | Les proxys et les hôtes qui les contournent, pour `Override`. |
| `CustomHeaders` | Indique si la tâche a des en-têtes HTTP personnalisés (stockés chiffrés, non affichés). |
| `ACL-Flags` | Les parties des descripteurs de sécurité des fichiers que BITS copie : `Owner`, `Group`, `Dacl`, `Sacl` ou `None`. |
| `ErrorCode` | La dernière erreur de la tâche, un HRESULT tel que `0x80072EE2` (délai d'attente dépassé). |
| `ErrorContext` | L'endroit où l'erreur s'est produite : `LocalFile`, `RemoteFile`, `GeneralTransport`, `RemoteApplication` et d'autres. |
| `TransientErrorCount` | Le nombre d'erreurs temporaires qu'a connues la tâche. |
| `RetryDelay` | Le nombre de secondes que BITS attend avant une nouvelle tentative après une erreur temporaire. |
| `NoProgressTimeout` | Le nombre de secondes sans progression au bout duquel une erreur temporaire devient une erreur. |
| `MaxDownloadTime` | Le nombre de secondes que la tâche peut consacrer au transfert. |
| `TransferPolicy` | Les coûts réseau sur lesquels la tâche peut transférer, sous forme d'indicateurs `BITS_COST_STATE` en hexadécimal (`0x800000FF` : toujours). |
| `Record` | `Current` pour une ligne de la table `Jobs` ou `Files`, `Carved` pour un enregistrement trouvé dans les octets du fichier. |
| `Page` | La page de la base de données qui contient la ligne ou l'enregistrement récupéré par carving. |
| `Offset` | La position de début d'un enregistrement récupéré par carving dans le fichier. |
| `SourceFile` | La base de données, relative au répertoire d'entrée. |
| `Problems` | Un enregistrement qui n'a pas pu être lu jusqu'au bout, une ligne dont le GUID diffère de celui de son enregistrement, un fichier qu'aucune tâche ne liste ou un fichier de tâche sans ligne. Ne les masquez pas. |

JSON et JSONL conservent les mêmes champs : les tailles, les nombres, les secondes, `Page` et `Offset` sont des
nombres, `OwnerElevated` et `CustomHeaders` des booléens, `Ranges` une liste, et les valeurs vides valent `null`.

## Comportement dans la chronologie { #timeline-behavior }

`auto-parse` enregistre les données dans `NetworkActivity/BitsJobs.csv` (ou `.json`/`.jsonl`) et les ajoute à la
chronologie combinée `-j`. `super-timeline` crée jusqu'à trois événements par enregistrement, aux heures
`CreationTime` (`BITS job created`), `ModificationTime` (`BITS job last modified`) et `TransferCompletionTime`
(`BITS job transfer completed`) de la tâche, avec l'URL comme chemin et le propriétaire comme utilisateur.
`SourceFileTime` reste dans les détails. Un enregistrement récupéré par carving garde sa position dans l'identifiant
de l'événement, si bien que ses événements ne fusionnent jamais avec ceux de la tâche actuelle.

## Stratégie d'investigation { #investigation-strategy }

1. Lisez, dans le résumé, les lignes de commande de notification, actuelles et récupérées par carving, et
   identifiez les programmes qu'elles exécutent.
2. Filtrez les tâches créées par `bitsadmin.exe`, `powershell.exe` ou d'autres programmes qui ne sont pas des
   programmes de mise à jour, ainsi que les URL vers des adresses IP ou des hôtes inhabituels.
3. Vérifiez où sont allés les fichiers (`LocalName`, `TempName`) dans la `$MFT`, le journal USN et l'historique de
   Defender, et calculez les empreintes de ce qui est encore présent.
4. Comparez les enregistrements récupérés par carving avec les tâches actuelles : une tâche supprimée, ou une URL ou
   une ligne de commande antérieure, peut s'y trouver.
5. Rapprochez les heures du journal d'événements `Microsoft-Windows-Bits-Client/Operational` (événements 3, 59 et 60 :
   tâche créée, transfert démarré et arrêté) et des événements de création de processus pour `bitsadmin.exe`.

## Versions testées { #tested-versions }

Les tests utilisent une vraie file d'attente de Windows 11 (build 26300) contenant 16 tâches créées à cet effet :
tâches de SYSTEM et de NETWORK SERVICE, envois et envois avec réponse, une ligne de commande de notification,
plusieurs fichiers via un proxy, tâches transférées, en échec et suspendues, et noms non ASCII, avec d'anciennes
versions des tâches et d'anciens téléchargements d'Edge dans l'espace libre. 568 valeurs étaient identiques à ce
que `Get-BitsTransfer` et `bitsadmin` ont indiqué pour les mêmes tâches, et une lecture indépendante a donné les
mêmes enregistrements. Une file d'attente « dirty » synthétique, créée avec l'ESE de Windows lui-même, est lue comme
la lit la récupération de Windows. Le BitsParser de Mandiant lit les mêmes valeurs dans la limite de ce que couvre sa
disposition. Les files d'attente de Windows 10 n'ont pas été testées. Voir
[Validation des parseurs](../resources/validation.md#bits-jobs).

## Plus de détails { #further-details }

- [CryptnetUrlCache](cryptnet-url-cache.md) : ce que CryptoAPI et `certutil` ont téléchargé
- [Persistence Hunter](../commands/persistence-hunter.md) : récupère par carving les lignes de commande de notification de BITS
- [Microsoft : Background Intelligent Transfer Service](https://learn.microsoft.com/en-us/windows/win32/bits/background-intelligent-transfer-service-portal)
- [Microsoft : BG_JOB_STATE](https://learn.microsoft.com/en-us/windows/win32/api/bits/ne-bits-bg_job_state)
- [Microsoft : IBackgroundCopyJob2::SetNotifyCmdLine](https://learn.microsoft.com/en-us/windows/win32/api/bits1_5/nf-bits1_5-ibackgroundcopyjob2-setnotifycmdline)
- [Microsoft : bitsadmin](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/bitsadmin)
- [MITRE ATT&CK : BITS Jobs (T1197)](https://attack.mitre.org/techniques/T1197/)
- [BitsParser](https://github.com/fireeye/BitsParser)
