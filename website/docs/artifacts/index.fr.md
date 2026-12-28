# Guide des artefacts { #artifact-guide }

[**295 artefacts répartis en 72 familles**](../overview/supported-evidence.md#individual-artifacts)

Windows conserve des traces qui se recoupent dans le système de fichiers, le Registre, les bases de données de compatibilité,
l'historique de l'interface utilisateur, la comptabilisation des ressources et les produits de sécurité. Juntei analyse ces sources,
mais l'enquêteur doit toujours interpréter ce que signifie chacune d'elles.

## Choisir un artefact selon la question { #choose-an-artifact-by-question }

| Question d'investigation | Commencer par | Corroborer avec |
|---|---|---|
| Quelle stratégie a pu distribuer un script de démarrage à cet ordinateur ? | [État des stratégies dans le registre](group-policy.md#registry) | [Fichiers de stratégie de groupe](group-policy.md#files), [Prefetch](prefetch.md) |
| Quelles lignes de commande PowerShell ont été sauvegardées ? | [Historique PowerShell](powershell-history.md) | Journaux d’événements PowerShell, télémétrie des processus, Prefetch |
| Qu'a exécuté une session PowerShell, et qu'a-t-elle affiché ? | [Transcriptions PowerShell](powershell-transcripts.md) | [Historique PowerShell](powershell-history.md), journaux d’événements PowerShell, télémétrie des processus |
| Qu'a-t-on saisi dans Git Bash, dans une distribution WSL ou aux invites de Python et de Node.js ? | [Historique des shells Unix et des REPL](shell-history.md) | [Historique PowerShell](powershell-history.md), événements de création de processus, [Prefetch](prefetch.md), `$MFT` et journal USN |
| Cet exécutable a-t-il été exécuté ? | [Prefetch](prefetch.md) | [ShimCache](shimcache.md), [SRUM](srum.md), journaux d'événements |
| Quand un utilisateur a-t-il lancé un programme pour la dernière fois sous Windows 11, et ce programme a-t-il planté ? | [Journaux de l'Assistant Compatibilité des programmes](pca.md) | [Amcache](amcache.md), [Prefetch](prefetch.md), [BAM](bam.md) |
| Quels programmes .NET Framework se sont exécutés sous chaque compte, et quelles bibliothèques ont-ils chargées ? | [Journaux d'utilisation du CLR .NET](clr-usage-logs.md) | [Prefetch](prefetch.md), [Amcache](amcache.md), événements de création de processus, `$MFT` et journal USN |
| Ce fichier a-t-il jamais été présent ? | [Amcache](amcache.md), [$MFT](mft.md) | [Journal USN](usn-journal.md), [$I30](i30.md), [Index de Windows Search](windows-search.md), ShimCache |
| Quels fichiers, e-mails et pages se trouvaient sur cet ordinateur, et que disait un document ? | [Index de Windows Search](windows-search.md) | [$MFT](mft.md), [Journal USN](usn-journal.md), [Outlook](outlook.md), [Navigateurs web](browser.md) |
| À quoi ressemblaient les images, vidéos et documents qu'un utilisateur a parcourus, même après leur suppression ? | [Cache des miniatures](thumbcache.md) | [Index de Windows Search](windows-search.md), [Corbeille](recycle-bin.md), [$MFT](mft.md), [Journal USN](usn-journal.md) |
| Quand un fichier a-t-il été créé, renommé ou supprimé ? | [Journal USN](usn-journal.md) | [$MFT](mft.md), [$I30](i30.md), quarantaine Defender |
| Qu'est-ce qu'un utilisateur a mis à la Corbeille, et quand ? | [Corbeille](recycle-bin.md) | [Journal USN](usn-journal.md), [$MFT](mft.md), [LNK](lnk.md), [Jump Lists](jump-lists.md) |
| Quel nom ou quel horodatage existait avant une modification des métadonnées ? | [$LogFile](logfile.md) | [$MFT](mft.md), [Journal USN](usn-journal.md), [$I30](i30.md) |
| Qui est propriétaire d'un fichier, et qui peut le modifier ? | [$Secure:$SDS](secure-sds.md) avec [$MFT](mft.md) | [SAM](sam.md), journaux d'événements Security |
| Sur quel volume se trouvait la cible d'un raccourci ou d'un fichier Prefetch ? | [$Boot](boot.md) | [LNK](lnk.md), [Prefetch](prefetch.md), [Périphériques USB](usb.md) |
| Qu'a-t-on saisi dans le Bloc-notes sans jamais l'enregistrer, et quels fichiers y étaient ouverts ? | [Onglets du Bloc-notes](notepad-tabs.md) | [Jump Lists](jump-lists.md), [LNK](lnk.md), [RecentDocs](recentdocs.md), `$MFT` et journal USN |
| Qu'a ouvert un utilisateur ? | [Jump Lists](jump-lists.md), [LNK](lnk.md), [RecentDocs](recentdocs.md) | [Chronologie Windows](activities-cache.md), SRUM, Prefetch |
| Quels programmes et fichiers un utilisateur a-t-il ouverts, et combien de temps les programmes ont-ils été utilisés ? | [Chronologie Windows](activities-cache.md) | [Prefetch](prefetch.md), [UserAssist](userassist.md), [Jump Lists](jump-lists.md), [LNK](lnk.md) |
| Quels programmes ont utilisé la caméra, le microphone ou la localisation, et quand ? | [Capability Access Manager](capability-access.md) | [Prefetch](prefetch.md), [Amcache](amcache.md), [BAM](bam.md), événements de création de processus |
| Qu'ont enregistré les données de diagnostic de Windows sur les applications, les appareils et les pages utilisés ? | [Données de diagnostic](event-transcript.md) | [Navigateurs web](browser.md), [Chronologie Windows](activities-cache.md), [SRUM](srum.md), journaux d'événements |
| Un programme a-t-il transféré une grande quantité de données ? | [SRUM](srum.md) | Télémétrie du pare-feu, du proxy, DNS, des paquets ou de l'EDR |
| Quels sites web un utilisateur a-t-il visités, et qu'a-t-il téléchargé ? | [Navigateurs web](browser.md), [Internet Explorer et l'ancien Edge](webcache.md) | Journaux du proxy et DNS, `$MFT` et journal USN, Defender, SRUM |
| Quelles connexions le pare-feu a-t-il autorisées ou bloquées, depuis quelles adresses et vers quels ports ? | [Journaux du Pare-feu Windows](firewall.md) | Événements Security 5156 et 5157, [SRUM](srum.md), [Réseaux](networks.md), journaux du proxy et DNS, journaux des ordinateurs distants |
| Qu'est-ce que `certutil` ou Windows a téléchargé par URL, et le fichier est-il encore dans le cache ? | [CryptnetUrlCache](cryptnet-url-cache.md) | [Prefetch](prefetch.md), événements de création de processus, journaux du proxy et DNS, `$MFT` et journal USN |
| Qu'est-ce qu'un programme a mis en file d'attente pour téléchargement ou envoi avec BITS, et qu'est-ce qui s'exécute à la fin de la tâche ? | [Tâches BITS](bits.md) | Journal d'événements BITS-Client, événements de création de processus, [Prefetch](prefetch.md), `$MFT` et journal USN, journaux du proxy |
| Avec qui un utilisateur a-t-il échangé des e-mails, et qu'est-ce qui y était joint ? | [Outlook](outlook.md) | Journaux des serveurs et passerelles de messagerie, `$MFT` et journal USN, Defender, LNK et Jump Lists |
| Quelles applications ont affiché des notifications, et que disaient les messages, les alertes et les rappels ? | [Notifications Windows](notifications.md) | Les données propres aux applications, [SRUM](srum.md), [Outlook](outlook.md), [Navigateurs web](browser.md) |
| Quelles requêtes web ont atteint IIS ou ont été rejetées par HTTP.sys ? | [Journaux W3C d’IIS et HTTPERR](../commands/execution.md#parse-file-iis) | Journaux des applications web et événements de création de processus |
| Quelles requêtes ont atteint un serveur Apache, Nginx ou Tomcat, et certaines ressemblaient-elles à une attaque ? | [Journaux d'accès web](web-access-logs.md) | Journaux des applications web, fichiers de la racine web (`$MFT` et journal USN), événements de création de processus |
| Quels clients et quels comptes ont utilisé ce serveur, et quels jours ? | [Journalisation des accès utilisateur (UAL)](ual.md) | Journaux d'événements Security, journaux SMB et RDP, journaux du pare-feu |
| Qui s'est connecté avec AnyDesk, TeamViewer, Splashtop, RustDesk, Atera ou ScreenConnect, depuis où, et qu'a-t-il transféré ou exécuté ? | [Journaux des outils d'accès à distance](remote-access-logs.md) | Événements de création de service et d'ouverture de session, [Prefetch](prefetch.md), [Amcache](amcache.md), journaux du pare-feu et du proxy |
| Qu'a vu un utilisateur sur les ordinateurs auxquels il a accédé par le Bureau à distance ? | [Cache bitmap RDP](rdp-cache.md) | [Accès à distance (côté utilisateur)](remote-access.md), [Jump Lists](jump-lists.md), les événements d'ouverture de session des ordinateurs distants et [UAL](ual.md) |
| Quels comptes du domaine ont été créés, supprimés ou ajoutés à des groupes privilégiés, et lesquels peuvent déléguer ? | [Comptes Active Directory](ntds.md) | Journaux d'événements Security des contrôleurs de domaine (4720, 4726, 4728, 4732, 4756), [Stratégies de groupe dans Active Directory](group-policy-ad.md) |
| Un GPO a-t-il déployé des tâches, des scripts ou des administrateurs sur de nombreux ordinateurs, et sur lesquels ? | [Stratégies de groupe dans Active Directory](group-policy-ad.md) | Les journaux d'événements de stratégie de groupe des ordinateurs, [Cache du Planificateur de tâches](taskcache.md), [Services](services.md), [SAM](sam.md) |
| Une persistance a-t-elle été configurée ? | [Services](services.md), [TaskCache](taskcache.md), [Registre](registry.md) | Journaux d'événements, Prefetch, `$MFT` |
| Quelles tâches planifiées sont inscrites, qu'exécutent-elles, sous quel compte et quand démarrent-elles ? Quand une tâche `.job` s'est-elle exécutée pour la dernière fois ? | [Fichiers des tâches planifiées](scheduled-tasks.md) | [TaskCache](taskcache.md), journaux d'événements du Planificateur de tâches et Security, [Prefetch](prefetch.md) |
| Quel événement déclencherait une commande ou un script enregistré, et quelle action est prévue ? | [Référentiel WMI](wmi-repository.md) | WMI-Activity, Sysmon 19–21, Security 4688 |
| Qu'a détecté Defender, et qu'en a-t-il fait ? | [Historique des détections Defender](defender-history.md) | [Quarantaine Defender](defender-quarantine.md), journaux d'événements |
| Quels programmes Defender a-t-il analysés, et quels fichiers et lignes de commande a-t-il signalés ? | [Journaux de protection Defender](defender-logs.md) | [Historique des détections Defender](defender-history.md), [Prefetch](prefetch.md), journaux d'événements |
| Qu'a supprimé Defender ? | [Quarantaine Defender](defender-quarantine.md) | Journaux d'événements, `$MFT`, journal USN |
| Des comptes locaux ont-ils été ajoutés ou modifiés ? | [SAM](sam.md) | Journaux d'événements Security et historique des transactions du Registre |
| Quels identifiants un utilisateur a-t-il enregistrés, pour quels serveurs et quels sites, et quels réseaux Wi-Fi l'ordinateur connaissait-il ? | [Identifiants et clés DPAPI](dpapi.md) | Événements d'ouverture de session (4624, et 4648 pour les identifiants explicites), [Accès à distance (côté utilisateur)](remote-access.md), [Réseaux](networks.md), [Secrets LSA](lsa-secrets.md) |
| Qui a obtenu un certificat de l'AC, et pour quelle identité ? Ce certificat permet-il d'ouvrir une session sous l'identité de quelqu'un d'autre ? | [Base de données de l'autorité de certification AD CS](certlog.md) | Journaux Security des contrôleurs de domaine (événement 4768 avec champs de certificat), événements d'audit de l'AC, [UAL](ual.md) |

## Lire les avertissements avant les champs { #read-warnings-before-fields }

Chaque page d'artefact suit la même séquence :

1. **Ce qu'il est** et à quelles questions il peut répondre.
2. **Où le trouver** et comment la collecte l'affecte.
3. **Ce qu'il prouve — et ce qu'il ne prouve pas.**
4. **Comment l'analyser** avec Juntei.
5. **Comment lire chaque champ de sortie.**
6. **Comment le corréler** avec des preuves indépendantes.
7. **Plus de détails** pour la recherche de bas niveau.

!!! danger "Ne considérez pas les enregistrements inhabituels comme une preuve de malveillance"
    Juntei analyse les preuves que doit interpréter un analyste. Les contrôles de Persistence Hunter restent disponibles, mais une entrée de démarrage configurée peut aussi relever d’une administration légitime. Corrélez les observations avec le contexte et des preuves indépendantes avant de conclure à la malveillance.
