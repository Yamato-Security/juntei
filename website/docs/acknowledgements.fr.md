# Remerciements { #acknowledgements }

Juntei existe parce que les communautés DFIR et open source ont publié des parseurs, des travaux de recherche sur les formats,
des sorties de référence, des spécifications et des preuves de test. Les projets ci-dessous ont guidé l'implémentation,
la validation, le nommage des champs ou la sortie attendue par les analystes. Figurer dans cette liste ne signifie pas que leur code est
intégré à Juntei ; consultez chaque projet pour connaître sa licence.

## Fondations des parseurs maintenues par Yamato Security { #parser-foundations-maintained-by-yamato-security }

| Domaine de Juntei | Parseur maintenu | Projet amont/fondation |
|---|---|---|
| Amcache | [ys-amcache-parser](https://github.com/Yamato-Security/ys-amcache-parser) | [Security Ronin amcache-forensic](https://github.com/SecurityRonin/amcache-forensic) |
| `$MFT` | [ys-ntfs-parser](https://github.com/Yamato-Security/ys-ntfs-parser) (crate `mft`) | [Omer Ben-Amram mft](https://github.com/omerbenamram/mft) |
| Prefetch | [ys-prefetch-parser](https://github.com/Yamato-Security/ys-prefetch-parser) | [ForensicRS frnsc-prefetch](https://github.com/ForensicRS/frnsc-prefetch) |
| Journal USN | [ys-ntfs-parser](https://github.com/Yamato-Security/ys-ntfs-parser) (crate `usn`) | [Sootmark usn](https://github.com/Sootmark/usn) |
| `$LogFile` NTFS | [ys-ntfs-parser](https://github.com/Yamato-Security/ys-ntfs-parser) (crate `logfile`) | [Sootmark ntfslog](https://github.com/Sootmark/ntfslog) |
| Index de répertoires (`$I30`) | [ys-ntfs-parser](https://github.com/Yamato-Security/ys-ntfs-parser) (crate `mft`, module `i30`) | Recherches sur l'index slack citées ci-dessous |
| `$Boot`, `$Secure:$SDS` NTFS | [ys-ntfs-parser](https://github.com/Yamato-Security/ys-ntfs-parser) (crates `boot` et `secure`) | MS-DTYP de Microsoft et les recherches NTFS citées ci-dessous |
| SRUM, UAL / ESE | [ys-srum-parser](https://github.com/Yamato-Security/ys-srum-parser) | [Sootmark srum](https://github.com/Sootmark/srum) et [ese](https://github.com/Sootmark/ese) |
| Navigateurs web / SQLite | [ys-browser-parser](https://github.com/Yamato-Security/ys-browser-parser) | [Sootmark browser](https://github.com/Sootmark/browser), [sqlite](https://github.com/Sootmark/sqlite) et [plist](https://github.com/Sootmark/plist) |
| LNK | [ys-lnk-parser](https://github.com/Yamato-Security/ys-lnk-parser) | [Sootmark shell](https://github.com/Sootmark/shell) |
| Jump Lists | [ys-jump-lists-parser](https://github.com/Yamato-Security/ys-jump-lists-parser) | Travaux de Sootmark shell sur les fichiers composés et les Jump Lists |
| ShimCache | [ys-shimcache-parser](https://github.com/Yamato-Security/ys-shimcache-parser) | [Security Ronin shimcache-forensic](https://github.com/SecurityRonin/shimcache-forensic) |
| Defender | [ys-defender-history-parser](https://github.com/Yamato-Security/ys-defender-history-parser) | [Sootmark defender](https://github.com/Sootmark/defender) |
| Outlook | [ys-outlook-parser](https://github.com/Yamato-Security/ys-outlook-parser) | [Microsoft outlook-pst-rs](https://github.com/microsoft/outlook-pst-rs) |
| Images disque VHDX (`mount`, `auto-parse --vhdx`) | [ys-vhdx-parser](https://github.com/Yamato-Security/ys-vhdx-parser) (Security Ronin `vhdx-core`) et [ntfs-core](https://github.com/SecurityRonin/ntfs-forensic), exposés via [fuser](https://github.com/cberner/fuser) | MS-VHDX de Microsoft |
| E01 / Ex01 (`mount`, `auto-parse --e01`) | [ys-e01-parser](https://github.com/Yamato-Security/ys-e01-parser) | [ewf-image](https://github.com/ebrig/ewf-image) (Apache-2.0); [libewf](https://github.com/libyal/libewf) (EWF1/EWF2) |
| Registre | [ys-registry-parser](https://github.com/Yamato-Security/ys-registry-parser) | Recherches sur le format du Registre et la récupération citées ci-dessous |

## Outils de référence et validation indépendante { #reference-tools-and-independent-validation }

- [Référentiel WMI](artifacts/wmi-repository.md) — Les descriptions du format et des résultats indépendants ont servi à élaborer et à tester le décodeur hors ligne. [Joachim Metz, dtformats](https://github.com/libyal/dtformats/blob/main/documentation/WMI%20repository%20file%20format.asciidoc) · [Mandiant FLARE, python-cim](https://github.com/mandiant/flare-wmi/tree/master/python-cim) · [Sootmark WMI](https://github.com/Sootmark/wmi/tree/68c85870619a2a081d96857ab4da584858ddf360/tests/oracle)
- [**PyrsistenceSniper**](https://github.com/hexastrike/PyrsistenceSniper), par Hexastrike,
  a fourni le catalogue de vérifications de persistance, la liste d'autorisation par défaut, l'instantané LOLBAS et le comportement
  de référence de la commande Rust native `persistence-hunter`. Sa licence MIT et sa mention de copyright
  sont conservées dans `THIRD_PARTY_NOTICES/PyrsistenceSniper-LICENSE.txt`. Le projet original
  [PersistenceSniper](https://github.com/last-byte/PersistenceSniper) a inspiré le projet Python ;
  consultez les [remerciements relatifs à la persistance](persistence-hunter/acknowledgements.md) pour la filiation complète.

- [**Boreal**](https://github.com/vthib/boreal), de Vincent Thiberville, est le moteur Rust compatible YARA compilé dans la commande `yara-scan` (MIT ou Apache-2.0 ; sa notice figure dans `THIRD_PARTY_NOTICES/crates.txt`).
- [**YARA Forge**](https://github.com/YARAHQ/yara-forge), maintenu par Florian Roth au sein de YARAHQ, rassemble les paquets de règles Core, Extended et Full que `yara-scan` télécharge sur demande. Les règles restent l'œuvre de leurs auteurs respectifs, sous leurs propres licences ; Juntei enregistre la source téléchargée avec chaque jeu de résultats.
- [**Sigma**](https://github.com/SigmaHQ/sigma), créé par Florian Roth et Thomas Patzke et maintenu par la communauté SigmaHQ, est le format de règles de `parse-file iis --sigma` et `auto-parse --sigma`. Les [règles IIS](https://github.com/Yamato-Security/iis-sigma-rules) intégrées, partagées avec Kumade, comprennent des règles SigmaHQ pour serveurs web et des travaux adaptés de BLuef0x27, OffSeq, Lars Ostmann et Axon Consulting Services. Les [sources des règles IIS](https://github.com/Yamato-Security/juntei/blob/main/THIRD_PARTY_NOTICES/iis/README.md) citent chacune d'elles. Le [fork](https://github.com/Yamato-Security/sigma-rust) de [**sigma-rust**](https://github.com/jopohl/sigma-rust) de Johannes Pohl maintenu par Yamato Security les évalue, y compris les règles de corrélation.
- [**evtx**](https://github.com/omerbenamram/evtx), d'Omer Ben-Amram, lit les journaux d'événements dont proviennent les dates de modification de `persistence-hunter`, ainsi que les enregistrements des blocs que `carve-evtx` récupère.

- La **spécification regf** et **yarp** de Maxim Suhanov ont guidé les structures du Registre, le rejeu
  des journaux de transactions et la récupération des enregistrements supprimés ; son **dfir_ntfs** a servi de référence pour les enregistrements INDX et
  le carving de l'index slack.
- **INDXRipper** de Harel Segev constitue une référence supplémentaire pour le carving des noms de fichiers dans l'index slack.
- **dfir_ntfs**, **LogFileParser** de Joakim Schicht et **ntfs-linker** de Stroz Friedberg ont guidé
  la validation et l'interprétation de `$LogFile` ; **go-ntfs** de Velocidex a fourni des preuves de test NTFS publiques.
- Les projets libyal de Joachim Metz **libregf**, **libfsntfs**, **libscca**, **libfwsi**, **libesedb** et
  **libpff** offrent des recherches détaillées sur les formats ainsi que des références d'analyse indépendantes.
- **dissect.esedb**, **dissect.ntfs** et **dissect.target** de Fox-IT ont fourni des interprétations indépendantes de SRUM,
  de l'UAL, de `$Secure:$SDS`, de SAM et de Defender utilisées lors de la validation.
- Le **SIDR** de Stroz Friedberg et l'`esedbexport` de libyal ont servi de lectures indépendantes de l'index de
  Windows Search, avec les notes **esedb-kb** de libyal sur ses tables et le code source de l'**Extensible Storage
  Engine** publié par Microsoft pour le format des enregistrements. Le module **sqlite3** de Python et le plugin
  `search` de **dissect.target** de Fox-IT ont servi de lectures indépendantes de sa forme SQLite.
- `fsstat` de **The Sleuth Kit** a servi de référence pour les secteurs de démarrage NTFS des volumes créés avec
  `mkntfs`.
- Certains outils d'Eric Zimmerman ont établi les noms de champs et les attentes des examinateurs utilisés pour les comparaisons.
- **regipy**, **python-registry**, **Notatin** et **artemis** ont fourni des implémentations du Registre,
  des tests ou des exemples d'interprétation.
- **LnkParse3**, **lnk_parser** et **jumplist_parser** d'AbdulRhmanAlfaifi, ainsi que JLECmd, ont fourni
  des comportements LNK/Jump List indépendants et des cas de test publics.
- **prefetch-forensic** de Security Ronin et le projet **forensicnomicon** ont guidé les observations
  à forte valeur de Juntei sur Prefetch/Amcache/ShimCache.
- **defender-dump** et dissect.target fournissent des implémentations distinctes pour comprendre les structures
  de quarantaine de Defender et un comportement d'extraction sûr.
- **wddh-parser** d'Orange Cyberdefense a décrit le format de l'historique des détections de Defender, et ses échantillons
  sont fournis avec les valeurs que WMI a renvoyées pour eux. Le parseur `windefender_history` de Plaso et l'artefact
  `Windows.Applications.DefenderHistory` de Velociraptor ont servi de références indépendantes.
- Le **mplog_parser** d'Intrinsec a servi de référence pour les journaux de protection de Defender, avec les
  descriptions de leurs entrées par **CrowdStrike** et **artefacts.help** ; le DFIR Artifact Museum a fourni des
  journaux publics.
- **Plaso**, **Chainsaw** et **Velociraptor** ont fourni des comparaisons de parseurs, des preuves de test ou
  des comportements de référence orientés collecte pour plusieurs artefacts.
- **Hindsight** d'Obsidian Forensics et les définitions **SQLiteHunter** de Velocidex ont servi de références pour
  l'historique, les téléchargements, les cookies et l'historique des formulaires des navigateurs.
- Le parseur `windows_timeline` de **Plaso**, la définition **SQLiteHunter** de Velocidex pour ActivitiesCache et
  le plugin activitiescache de **dissect.target** ont servi de références pour la base de données de la
  Chronologie Windows, avec Plaso et dissect.database comme lectures indépendantes ; le DFIR Artifact Museum a
  fourni ses bases de données de test publiques.
- Le plugin `cam` de **dissect.target** et sa base de données de test ont servi de références pour les bases de
  données du Capability Access Manager.
- Le parseur EventTranscript de **Plaso** et sa base de données de test ont servi de références pour les données de
  diagnostic (`EventTranscript.db`) ; la base de données de test de Plaso figure dans les tests de Juntei.
- Le parseur `windows_push_notification` de **Plaso** et la définition du service de notification de
  **SQLiteHunter** de Velocidex, avec l'artefact `Windows.Forensics.NotificationsDatabase` de Zane Gittins pour
  **Velociraptor**, ont servi de références pour la base de données des notifications Windows, avec la
  documentation de Microsoft sur les schémas des toasts, des vignettes et des badges ; la base de données de test de
  Plaso figure dans les tests de Juntei.
- **dissect.database** de Fox-IT a servi de lecture indépendante des comptes Active Directory de `ntds.dit`, avec
  le lecteur ESE d'**impacket** de Fortra comme seconde lecture de `link_table`. Les tests de dissect.database ont
  fourni les bases de données du contrôleur de domaine du laboratoire GOAD et d'AD LDS.
- **impacket** de Fortra (son module `dpapi` et `secretsdump`) a servi de lecture indépendante des clés maîtresses
  DPAPI, de CREDHIST, des identifiants, des coffres, des clés Wi-Fi et de `DPAPI_SYSTEM`, avec, pour les formats, la
  documentation de Microsoft sur DPAPI et sur les structures du Gestionnaire d'identification. Les recherches
  publiées sur le chiffrement lié à l'application de Chromium ont servi de référence pour ses indicateurs de clé.
- L'outil `certlog` de **dissect.database** de Fox-IT et la base de données d'AC publique de William Billaud qui
  figure dans ses tests, [MS-CSRA](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-csra/) de
  Microsoft, ainsi que les lecteurs de la base de données de l'AC de **Velociraptor** et d'**artemis** ont servi de
  références pour les bases de données des autorités de certification AD CS ; dissect.database avec le package Python
  **cryptography** a constitué la lecture indépendante. Les travaux *Certified Pre-Owned* de SpecterOps ont décrit
  l'abus de modèles de certificats que recherchent les notes d'identité.
- Les recherches de **bohops** sur la falsification des journaux d'utilisation du CLR .NET ont servi de référence pour
  savoir quand le runtime écrit les journaux d'utilisation et pour le paramètre `NGenAssemblyUsageLog`.
- Le **CryptnetURLCacheParser** d'AbdulRhman Alfaifi et la documentation de Microsoft sur les structures du cache
  d'URL de `wincrypt.h` ont servi de références pour CryptnetUrlCache.
- L'article d'Andrew Rathbun sur AboutDFIR et son **PCAParser**, les recherches de **Sygnia** et les parseurs PCA
  de **Plaso** ont servi de références pour les journaux de l'Assistant Compatibilité des programmes ; le DFIR
  Artifact Museum a fourni des fichiers publics.
- Le parseur de transcriptions PowerShell de **Plaso** et ses transcriptions de test en anglais et en allemand ont
  servi de références pour les transcriptions PowerShell, avec le code source de PowerShell qui les écrit.
- Les parseurs d'historique bash, zsh et fish de **Plaso** et leurs fichiers de test ont servi de références pour les
  historiques de shell, avec le code source de bash, zsh, fish, ksh93, CPython, libedit et Node.js, qui les écrivent et
  les lisent.
- Le parseur du Pare-feu Windows de **Plaso** et son journal de test ont servi de références pour les journaux du
  Pare-feu Windows, avec la documentation de Microsoft sur les champs du journal ; le journal de test de Plaso figure
  dans les tests de Juntei.
- La **Notepad-State-Library** (MIT) d'ogmini et ses articles de blog ont servi de référence pour les fichiers
  d'onglet et de fenêtre du Bloc-notes de Windows 11, avec l'article *Exploring Windows Artifacts: Notepad Files*
  d'AbdulRhman Alfaifi, son **notepad_parser** (MIT ou Apache-2.0) et l'artefact `Windows.Forensics.NotepadParser`
  de **Velociraptor**. Des fichiers de test publics de Notepad-State-Library et de notepad_parser figurent dans les
  tests de Juntei, et notepad_parser a servi de lecture indépendante.
- Le schéma du Planificateur de tâches de Microsoft a servi de référence pour les fichiers des tâches planifiées ;
  le DFIR Artifact Museum a fourni des fichiers de tâches publics de Windows 10 et de Windows Server 2022. Le format
  de fichier .JOB de
  [MS-TSCH](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-tsch/96446df7-7683-40e0-a713-b01933b93b18)
  de Microsoft a servi de référence pour les fichiers `.job` du Planificateur de tâches 1.0, avec le parseur `winjob`
  de **Plaso** comme seconde référence ; le fichier de test `wintask.job` de Plaso figure dans les tests de Juntei.
- La documentation et le code source d'**Apache httpd**, de **Nginx** et d'**Apache Tomcat** ont servi de référence
  pour les journaux d'accès des serveurs web, avec le parseur de journaux d'accès Apache de **Plaso** comme lecture
  indépendante ; le fichier de test `apache_access.log` de Plaso et un journal Nginx du DFIR Artifact Museum figurent
  dans les tests de Juntei.
- **rifiuti2** d'Abel Cheung a servi de référence pour les fichiers `$I` de la Corbeille, avec la
  documentation **dtformats** de libyal sur ce format.
- **DLEAPP** d'Alexis Brignoni a fourni des journaux de laboratoire AnyDesk avec leurs résultats attendus, ainsi que des
  mesures des encodages et des horloges. Les parseurs TeamViewer et les fichiers de test de **Plaso**, l'article
  *Legitimate RATs* de Synacktiv, avec les extraits de ses journaux de laboratoire dans le DFIR Artifact Museum, et les
  plugins d'accès à distance de **dissect.target** de Fox-IT ont servi de références pour les journaux d'AnyDesk, de
  TeamViewer, de Splashtop et de RustDesk. L'analyse de JPCERT/CC et de Trend Micro présentée à la JSAC 2023 sur les
  outils légitimes détournés lors d'attaques par rançongiciel a montré le journal de commandes d'Atera sur un
  ordinateur japonais.
- **BitsParser** de Mandiant (Apache-2.0) et **bits_parser** de l'ANSSI (MIT) ont servi de références pour les
  enregistrements de tâches et de fichiers des files d'attente BITS. BitsParser a également servi de lecture
  indépendante de `qmgr.db`, et **dissect.esedb** de Fox-IT a lu les lignes pour un second décodage, écrit pour la
  comparaison.
- **bmc-tools** de l'ANSSI et son bulletin du CERT-FR sur le format, **RdpCacheStitcher** du BSI, l'artefact RDPCache
  de **Velociraptor** et le plugin de cache RDP de **dissect.target** ont servi de références pour les caches bitmap
  RDP, avec le cache bitmap persistant et le décodeur RLE entrelacé de **FreeRDP**.
- La documentation **libwtcdb** de Joachim Metz sur le format du cache des miniatures de l'Explorateur Windows,
  **Thumbcache Viewer** d'Eric Kutcher et **dissect.thumbcache** de Fox-IT ont servi de références pour les caches de
  miniatures, et dissect.thumbcache a fourni une lecture indépendante. Les recherches de Yogesh Khatri, publiées dans
  son artefact ThumbCache pour **Velociraptor**, ont décrit les identifiants des fichiers situés hors des disques de
  l'ordinateur lui-même. Le DFIR Artifact Museum a fourni des caches publics de Windows 10 et 11, et les spécimens
  Greendale de dfirlabs ont fourni des caches de Windows 7 avec leur index Windows Search.

## Spécifications et recherches { #specifications-and-research }

Nous remercions Microsoft d'avoir publié les Open Specifications relatives aux Shell Links, aux Compound Binary Files,
aux protocoles NTFS/SAM, aux structures du Registre, des services et des tâches, au Remote Desktop Protocol, ainsi que la documentation des API. Nous remercions également les
auteurs des recherches forensiques sur AppCompatCache, Amcache, SRUM, Prefetch, le Registre et NTFS, qui ont rendu
ces artefacts compréhensibles pour les praticiens.

L'analyse des stratégies de groupe suit les spécifications
[MS-ADTS](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-adts/),
[MS-DRSR](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-drsr/),
[MS-GPOL](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-gpol/),
[MS-GPPREF](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-gppref/) et
[MS-GPREG](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-gpreg/) de Microsoft.

## Preuves de test { #test-evidence }

Les preuves publiques du
[DFIR Artifact Museum](https://github.com/AndrewRathbun/DFIRArtifactMuseum) d'Andrew Rathbun, de NIST CFReDS, de Plaso,
de rifiuti2, de Regipy, d'Artemis, du wddh-parser d'Orange Cyberdefense, des dépôts de test de parseurs et d'autres collections publiées sous une licence appropriée permettent d'effectuer des tests
de non-régression sur de véritables données Windows. Juntei conserve les notes d'attribution et de licence à côté des fichiers
de test inclus. La base de données du contrôleur de domaine provient de
[The Case of the Stolen Szechuan Sauce](https://dfirmadness.com/the-stolen-szechuan-sauce/) de James
Smith, que le DFIR Artifact Museum redistribue avec son autorisation.

## Contributeurs { #contributors }

Merci à chaque contributeur, relecteur, rapporteur d'incidents et utilisateur de Juntei et des parseurs de Yamato Security
qui a fourni des cas limites. Les contributeurs actuels sont répertoriés par GitHub sur la
[page des contributeurs de Juntei](https://github.com/Yamato-Security/juntei/graphs/contributors).

## Licence { #license }

Juntei est publié sous la
[Reciprocal Public License 1.5](https://github.com/Yamato-Security/juntei/blob/main/LICENSE)
(RPL-1.5) et son copyright appartient à Shirofune Security Co., Ltd. Son code source était publié sous
l'AGPLv3 avant la version 1.0.0. Les licences des crates et des autres codes et données tiers avec lesquels
il est construit figurent dans
[`THIRD_PARTY_NOTICES`](https://github.com/Yamato-Security/juntei/tree/main/THIRD_PARTY_NOTICES).
