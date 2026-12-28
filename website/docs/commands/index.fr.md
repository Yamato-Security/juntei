# Liste des commandes { #command-list }

Les parseurs individuels sont regroupés par type de source. Exécutez `juntei --help`,
`juntei <SOURCE> --help` ou `juntei <SOURCE> <ARTIFACT> --help` pour les explorer :

```bash
juntei parse-ntfs --help
juntei parse-registry amcache --help
juntei parse-file prefetch -d evidence/ -o prefetch.csv
```

Pour une collecte de preuves Windows portant sur plusieurs ordinateurs, utilisez
[`juntei auto-parse -d <EVIDENCE> -o <OUTPUT>`](auto-parse.md). Elle invoque les mêmes commandes regroupées
et organise les résultats et les journaux par ordinateur et par catégorie d'investigation.

Pour une chronologie des artefacts analysés, utilisez [`juntei super-timeline -d <PARSED> -o SuperTimeline.csv`](super-timeline.md). La commande développe les dates et en étiquette la signification. La sortie n'est pas triée par défaut ; ajoutez `--sort` pour l'ordre chronologique et la consolidation des doublons. `auto-parse -j` conserve toujours les données natives.

## [Images disque](mount.md) { #disk-images }

| Commande | Entrée | Guide détaillé |
|---|---|---|
| `mount` | Image disque VHDX / E01 / Ex01 | [Monter des images disque](mount.md) |

## [Commandes ESE](user-activity.md) { #ese-commands }

| Commande | Artefact d'entrée | Guide détaillé |
|---|---|---|
| `parse-ese bits` | ESE `qmgr.db` (Windows 10 et versions ultérieures) | [Tâches BITS](../artifacts/bits.md) |
| `parse-ese certlog` | ESE `<CA name>.edb` dans `Windows\System32\CertLog` | [Base de données de l'autorité de certification AD CS](../artifacts/certlog.md) |
| `parse-ese ntds` | ESE `ntds.dit` (la base de données Active Directory d'un contrôleur de domaine) | [Comptes Active Directory](../artifacts/ntds.md) |
| `parse-ese srum` | ESE `SRUDB.dat` | [SRUM](../artifacts/srum.md) |
| `parse-ese ual` | ESE `Current.mdb`, `{GUID}.mdb`, `SystemIdentity.mdb` | [Journalisation des accès utilisateur (UAL)](../artifacts/ual.md) |
| `parse-ese webcache` | ESE `WebCacheV01.dat` | [Internet Explorer et l'ancien Edge](../artifacts/webcache.md) |
| `parse-ese windows-search` | ESE `Windows.edb` (de Windows 7 à Windows 11 21H2) | [Index de Windows Search](../artifacts/windows-search.md) |

Les commandes `parse-ese` rejouent en mémoire les journaux de transactions situés à côté d'une base de données
« dirty ». `juntei ese-recover -f <FILE> -o <FILE>` écrit une copie récupérée d'une base de données « dirty » pour
d'autres outils. Voir [Rejeu des journaux ESE](ese-recover.md).

## [Commandes de fichiers](execution.md) { #file-commands }

| Commande | Artefact d'entrée | Guide détaillé |
|---|---|---|
| `parse-file clr-usage-logs` | `CLR_v4.0*\UsageLogs\<program>.log` | [Journaux d'utilisation du CLR .NET](../artifacts/clr-usage-logs.md) |
| `parse-file cryptnet-url-cache` | `CryptnetUrlCache\MetaData` et `Content` | [CryptnetUrlCache](../artifacts/cryptnet-url-cache.md) |
| `parse-file defender-history` | `DetectionHistory\<nn>\<GUID>` | [Historique des détections Defender](../artifacts/defender-history.md) |
| `parse-file defender-logs` | `MPLog-*.log`, `MPDetection-*.log` | [Journaux de protection Defender](../artifacts/defender-logs.md) |
| `parse-file defender-quarantine` | Arborescence ou entrée de quarantaine Defender | [Quarantaine Defender](../artifacts/defender-quarantine.md) |
| `parse-file firewall` | `pfirewall.log`, `pfirewall.log.old` et journaux situés à d'autres chemins | [Journaux du Pare-feu Windows](../artifacts/firewall.md) |
| `parse-file group-policy` | `Registry.pol`, `GPT.ini`, `GptTmpl.inf`, `scripts.ini`, `psscripts.ini`, XML | [Fichiers de stratégie de groupe](../artifacts/group-policy.md#files) |
| `parse-file iis` | IIS W3C / HTTPERR | [Journaux W3C d’IIS et HTTPERR](execution.md#parse-file-iis) |
| `parse-file jump-lists` | `*.automaticDestinations-ms`, `*.customDestinations-ms` | [Jump Lists](../artifacts/jump-lists.md) |
| `parse-file lnk` | `*.lnk` | [Raccourcis LNK](../artifacts/lnk.md) |
| `parse-file notepad-tabs` | Fichiers `TabState` et `WindowState` du Bloc-notes | [Onglets du Bloc-notes](../artifacts/notepad-tabs.md) |
| `parse-file outlook` | `*.pst`, `*.ost`, `*.msg`, `*.oft` | [Outlook](../artifacts/outlook.md) |
| `parse-file powershell-history` | `PSReadLine\*_history.txt` | [Historique PowerShell](../artifacts/powershell-history.md) |
| `parse-file powershell-transcript` | `PowerShell_transcript.*.txt` | [Transcriptions PowerShell](../artifacts/powershell-transcripts.md) |
| `parse-file pca` | `PcaAppLaunchDic.txt`, `PcaGeneralDb*.txt` | [Journaux de l'Assistant Compatibilité des programmes](../artifacts/pca.md) |
| `parse-file prefetch` | `*.pf` | [Prefetch](../artifacts/prefetch.md) |
| `parse-file rdp-cache` | `Cache????.bin`, `bcache*.bmc` | [Cache bitmap RDP](../artifacts/rdp-cache.md) |
| `parse-file recycle-bin` | `$Recycle.Bin\<SID>\$I*` | [Corbeille](../artifacts/recycle-bin.md) |
| `parse-file remote-access` | `connection_trace.txt`, `file_transfer_trace.txt`, `*.trace`, `Connections_incoming.txt`, `Connections.txt`, `TeamViewer*_Logfile.log`, `SPLog.txt`, `FTCLog.txt`, journaux de RustDesk, `log.txt` d'Atera, `user.config` de ScreenConnect | [Journaux des outils d'accès à distance](../artifacts/remote-access-logs.md) |
| `parse-file scheduled-tasks` | `Windows\System32\Tasks\...`, `Windows\Tasks\*.job`, XML de tâche exporté | [Fichiers des tâches planifiées](../artifacts/scheduled-tasks.md) |
| `parse-file shell-history` | `.bash_history`, `.sh_history`, `.zsh_history`, `.zhistory`, `fish_history`, `.python_history`, `.node_repl_history` | [Historique des shells Unix et des REPL](../artifacts/shell-history.md) |
| `parse-file thumbcache` | `thumbcache_*.db`, `thumbcache_idx.db` | [Cache des miniatures](../artifacts/thumbcache.md) |
| `parse-file web-access-logs` | `access.log`, `access_log`, `localhost_access_log.*.txt` et leurs copies issues de la rotation ou compressées avec gzip | [Journaux d'accès web](../artifacts/web-access-logs.md) |
| `parse-file wmi-repository` | `OBJECTS.DATA`, `INDEX.BTR`, `MAPPING*.MAP` | [Référentiel WMI](../artifacts/wmi-repository.md) |

## [Commandes NTFS](filesystem.md) { #ntfs-commands }

| Commande | Artefact d'entrée | Guide détaillé |
|---|---|---|
| `parse-ntfs boot` | `$Boot`, ou une image de volume NTFS | [Secteur de démarrage ($Boot)](../artifacts/boot.md) |
| `parse-ntfs i30` | `$I30` (`$INDEX_ALLOCATION`), ou une image de disque | [Index de répertoires ($I30)](../artifacts/i30.md) |
| `parse-ntfs logfile` | `$LogFile` NTFS | [Journal des transactions NTFS](../artifacts/logfile.md) |
| `parse-ntfs mft` | `$MFT` NTFS | [Table de fichiers principale](../artifacts/mft.md) |
| `parse-ntfs secure-sds` | `$Secure:$SDS` (`$Secure_$SDS`) | [Descripteurs de sécurité ($Secure:$SDS)](../artifacts/secure-sds.md) |
| `parse-ntfs usn-journal` | `$UsnJrnl:$J` | [Journal USN](../artifacts/usn-journal.md) |

## [Commandes du Registre](security-registry.md) { #registry-commands }

| Commande | Artefact d'entrée | Guide détaillé |
|---|---|---|
| `parse-registry amcache` | `Amcache.hve` | [Amcache](../artifacts/amcache.md) |
| `parse-registry networks` | `SOFTWARE`, `SYSTEM` | [Réseaux](../artifacts/networks.md) |
| `parse-registry lsa-secrets` | `SECURITY` | [Secrets LSA](../artifacts/lsa-secrets.md) |
| `parse-registry bcd` | `BCD` (et `BCD-Template`) | [Configuration de démarrage (BCD)](../artifacts/bcd.md) |
| `parse-registry app-compat` | `SOFTWARE`, `NTUSER.DAT` | [Compatibilité des applications](../artifacts/appcompat.md) |
| `parse-registry auditpol` | `SECURITY` | [Stratégie d’audit](../artifacts/auditpol.md) |
| `parse-registry office` | `NTUSER.DAT` | [Microsoft Office](../artifacts/office.md) |
| `parse-registry feature-usage` | `NTUSER.DAT` | [FeatureUsage, RecentApps et éléments épinglés de la barre des tâches](../artifacts/featureusage.md) |
| `parse-registry group-policy` | `SOFTWARE`, `NTUSER.DAT` | [État des stratégies dans le registre](../artifacts/group-policy.md#registry) |
| `parse-registry app-history` | `NTUSER.DAT` | [Historique des applications](../artifacts/app-history.md) |
| `parse-registry mru` | `NTUSER.DAT` | [Listes MRU (éléments récemment utilisés)](../artifacts/mru.md) |
| `parse-registry bam` | `SYSTEM` (avec `SAM`, `SOFTWARE` pour les noms d'utilisateur) | [BAM / DAM](../artifacts/bam.md) |
| `parse-registry muicache` | `UsrClass.dat` | [MuiCache](../artifacts/muicache.md) |
| `parse-registry installed-programs` | `SOFTWARE`, `NTUSER.DAT` | [Programmes installés](../artifacts/installed-programs.md) |
| `parse-registry open-save-mru` | `NTUSER.DAT` | [Boîtes de dialogue Ouvrir et Enregistrer sous](../artifacts/opensavemru.md) |
| `parse-registry persistence` | `SOFTWARE`, `SYSTEM`, `NTUSER.DAT`, `UsrClass.dat` | [Démarrages automatiques du Registre](../artifacts/persistence.md) |
| `parse-registry read` | Toute ruche principale du Registre | [Ruches du Registre](../artifacts/registry.md) |
| `parse-registry recent-docs` | `NTUSER.DAT` | [RecentDocs](../artifacts/recentdocs.md) |
| `parse-registry remote-access` | `NTUSER.DAT` (avec `SOFTWARE` pour les SID des utilisateurs) | [Accès à distance (côté utilisateur)](../artifacts/remote-access.md) |
| `parse-registry sam` | `SAM` | [Comptes locaux SAM](../artifacts/sam.md) |
| `parse-registry security-settings` | `SOFTWARE`, `SYSTEM`, `NTUSER.DAT` | [Paramètres de sécurité](../artifacts/security-settings.md) |
| `parse-registry services` | `SYSTEM` | [Services Windows](../artifacts/services.md) |
| `parse-registry shimcache` | `SYSTEM` ou une valeur AppCompatCache exportée | [ShimCache](../artifacts/shimcache.md) |
| `parse-registry system-info` | `SYSTEM`, `SOFTWARE`, `SAM`, `SECURITY` d'un même système | [Informations système](../artifacts/system-info.md) |
| `parse-registry taskcache` | `SOFTWARE` | [Cache du Planificateur de tâches](../artifacts/taskcache.md) |
| `parse-registry usb` | `SYSTEM`, avec `SOFTWARE` et `NTUSER.DAT` | [Périphériques USB](../artifacts/usb.md) |
| `parse-registry user-assist` | `NTUSER.DAT` | [UserAssist](../artifacts/userassist.md) |
| `parse-registry shell-bags` | `UsrClass.dat`, `NTUSER.DAT` | [ShellBags](../artifacts/shellbags.md) |

## [Commandes SQLite](sqlite.md) { #sqlite-commands }

| Commande | Artefact d'entrée | Guide détaillé |
|---|---|---|
| `parse-sqlite activities-cache` | `ActivitiesCache.db` (avec son fichier `-wal`) | [Chronologie Windows](../artifacts/activities-cache.md) |
| `parse-sqlite notifications` | `wpndatabase.db` (avec son fichier `-wal`) | [Notifications Windows](../artifacts/notifications.md) |
| `parse-sqlite browser` | `History`, `Cookies`, `Web Data`, `places.sqlite`, `cookies.sqlite`, `formhistory.sqlite` | [Navigateurs web](../artifacts/browser.md) |
| `parse-sqlite capability-access` | `CapabilityAccessManager.db`, `CapabilityConsentStorage.db` (avec leurs fichiers `-wal`) | [Capability Access Manager](../artifacts/capability-access.md) |
| `parse-sqlite event-transcript` | `EventTranscript.db` (avec son fichier `-wal`) | [Données de diagnostic](../artifacts/event-transcript.md) |
| `parse-sqlite windows-search` | `Windows.db`, `Windows-gather.db` (Windows 11 22H2 et versions ultérieures) | [Index de Windows Search](../artifacts/windows-search.md) |

## Types de sources et changements de format { #source-types-and-format-changes }

Les groupes décrivent les formats que Juntei prend actuellement en charge. `parse-registry amcache` lit
`Amcache.hve` ; cela n'implique pas la prise en charge des bases de données d'inventaire Amcache SQLite. Les crates des parseurs
d'artefacts restent séparées afin que la prise en charge d'un autre format de stockage puisse être ajoutée indépendamment.

Les anciens noms de parseurs à plat ont été remplacés par les chemins source-et-artefact ci-dessus. Conservez les
options existantes des parseurs après le nom de l'artefact. `auto-parse` et les sous-commandes de Registre existantes
conservent leurs noms.

## [Persistence Hunter](persistence-hunter.md) { #persistence-hunter }

`juntei persistence-hunter` effectue sa chasse à travers plusieurs formats de source ; c'est donc une commande d'analyse
de premier niveau. Elle complète l'inventaire complet de la configuration produit par `parse-registry persistence` avec
131 vérifications, une classification autorisé/bloqué, les métadonnées des charges utiles, la couverture et la corrélation des horodatages.

## [Analyse des stratégies de groupe](gpo-analysis.md) { #group-policy-analysis }

`juntei gpo-analysis -f <NTDS.DIT> -o <DIR>` reconstruit la stratégie de groupe hors ligne à partir de la base de données d'un contrôleur de domaine, avec SYSVOL et les ordinateurs collectés lorsqu'ils sont disponibles : les GPO et leurs modifications, leurs liens, leurs autorisations et leurs filtres WMI, les comptes auxquels chaque GPO s'applique, les paramètres de son dossier SYSVOL et ce que chaque ordinateur indique avoir appliqué.

## [DPAPI](../artifacts/dpapi.md) { #dpapi }

`juntei parse-dpapi -d <DIR>` lit ensemble, en une seule commande, les clés maîtresses DPAPI, CREDHIST, les fichiers du Gestionnaire d'identification, les coffres, les profils Wi-Fi et les clés des fichiers `Local State` des navigateurs Chromium, car chaque élément protégé a besoin de sa clé maîtresse. Sans élément de clé, il indique ce qui est stocké en clair et ce qu'ouvre le `DPAPI_SYSTEM` collecté ; `--password`, `--ntlm-hash`, `--pvk`, `--master-key` et `--dpapi-system` ouvrent le reste. Les secrets ne sont écrits qu'avec `--reveal`.

## [Carving des journaux d'événements](carve-evtx.md) { #event-log-carving }

`juntei carve-evtx -f <FILE> -o <RESULTS>` récupère les chunks de journaux d'événements qui subsistent après l'effacement ou la suppression d'un journal, depuis une image disque, l'espace libre, un fichier d'échange ou une image mémoire, et écrit un journal `.evtx` par canal pour Hayabusa. Sur les images disque NTFS, la commande exclut les chunks des journaux actifs et reconstruit les journaux supprimés à partir de la `$MFT`.

## [Analyse YARA](yara-scan.md) { #yara-scan }

`juntei yara-scan -d <EVIDENCE> -o <RESULTS>` analyse les fichiers collectés, y compris les charges utiles de quarantaine restaurées et les données résidentes de la `$MFT`, avec des règles YARA. Par défaut, la commande télécharge le paquet YARA Forge Core ; `--ruleset extended` ou `--ruleset full` sélectionnent un paquet plus large, et `--rules <FILE_OR_DIRECTORY>` analyse hors ligne avec des règles locales. L'analyse est facultative et distincte d'`auto-parse`.

## Utilisation de premier niveau { #top-level-usage }

```text
Usage: juntei <COMMAND>

Commands:
  auto-parse          Discover and parse Windows evidence
  carve-evtx          Carve event-log chunks from disk images and memory
  ese-recover         Write a recovered copy of a dirty ESE database (its transaction logs replayed)
  gpo-analysis        Reconstruct Group Policy from ntds.dit, SYSVOL and collected computers
  help                Print this message or the help of the given subcommand(s)
  mount               Mount a VHDX or E01 disk image read-only (FUSE)
  parse-dpapi         Parse and decrypt DPAPI master keys, credentials, vaults, Wi-Fi profiles and browser keys
  parse-ese           Parse ESE databases
  parse-file          Parse file artifacts
  parse-ntfs          Parse NTFS artifacts
  parse-registry      Parse registry hives
  parse-sqlite        Parse SQLite databases
  persistence-hunter  Hunt offline Windows persistence
  super-timeline      Build a forensic timeline (optionally sorted)
  yara-scan           Scan collected files with local or YARA Forge rules

Options:
  -h, --help     Print help
  -V, --version  Print version
```

Les pages des sources reproduisent l'utilisation des commandes et donnent de courts exemples. Les guides des artefacts expliquent
les preuves, les champs de sortie, les limites et la stratégie d'investigation.
