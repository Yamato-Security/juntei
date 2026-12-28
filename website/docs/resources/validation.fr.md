# Validation des parseurs { #parser-validation }

Les crates de parseurs maintenues par Juntei sont testées sur des preuves publiques et comparées à des implémentations
indépendantes. Ces comparaisons aident à détecter les régressions et les différences d'interprétation ; elles
ne rendent aucun parseur infaillible. Conservez les preuves sources, examinez les champs de problèmes ou de
dommages de chaque enregistrement, et validez les constats importants avec un autre artefact ou une autre implémentation.

Les informations ci-dessous reprennent les informations de validation qui figuraient auparavant dans le README principal
de Juntei. Consultez les dépôts des parseurs liés pour les jeux de test actuels et les détails d'implémentation.

## Amcache { #amcache }

Juntei utilise [ys-amcache-parser](https://github.com/Yamato-Security/ys-amcache-parser), un
fork sous licence Apache-2.0 de
[amcache-forensic](https://github.com/SecurityRonin/amcache-forensic) de Security Ronin. Sa
[documentation de sortie](https://github.com/Yamato-Security/ys-amcache-parser/blob/main/docs/output.md)
définit chaque champ d'exécutable, de périphérique, de constat et de résumé.

## Tâches BITS { #bits-jobs }

`parse-ese bits` lit `qmgr.db` avec le lecteur ESE de
[ys-srum-parser](https://github.com/Yamato-Security/ys-srum-parser) et décode lui-même les enregistrements de tâches
et de fichiers, que Microsoft ne documente pas. Faute de file d'attente publique, les tests utilisent une vraie file
d'attente de Windows 11 (build 26300) contenant 16 tâches créées à cet effet sur un ordinateur de laboratoire, puis
nettoyée. Pour ces tâches, 568 valeurs étaient identiques à ce que Windows a indiqué juste après le chargement de la
file copiée par BITS (`Get-BitsTransfer -AllUsers` et `bitsadmin /info /verbose`) : noms, descriptions, types,
états, priorités, propriétaires avec leur niveau d'intégrité, lignes de commande et indicateurs de notification, les
trois heures des tâches, proxys, indicateurs d'ACL, erreurs, paramètres de nouvelle tentative, stratégies de
transfert, méthodes HTTP, fichiers de réponse, ainsi que l'URL, le chemin local, la taille et les octets transférés
de chaque fichier. Un décodage indépendant en Python, qui lit les lignes avec `dissect.esedb` de Fox-IT, a donné les
mêmes 58 enregistrements avec l'ensemble des 2 552 valeurs, enregistrements récupérés par carving compris. Le
[BitsParser](https://github.com/fireeye/BitsParser) de Mandiant a lu les mêmes noms, descriptions, états, priorités,
propriétaires, commandes de notification, heures de création, chemins, URL et tailles, dans la limite de ce que
couvre sa disposition ; il ne lit ni les tâches ni les fichiers d'envoi, ni les heures d'une tâche en erreur, et son
`ModifiedTime` est une autre heure stockée dans la tâche, et non l'heure de modification qu'indique Windows.

Une file d'attente « dirty » créée avec l'ESE de Windows lui-même (modifications validées, une suppression et une
transaction ouverte) est lue avec son journal rejoué, comme la récupère la commande Windows `esentutl /r` : les mêmes
15 tâches et 18 fichiers. Une vraie copie « dirty », non publiée faute d'avoir pu nettoyer son journal, a donné les
mêmes lignes que sa récupération par Windows. Le [bits_parser](https://github.com/ANSSI-FR/bits_parser) de l'ANSSI
lit les files d'attente `qmgr0.dat` et `qmgr1.dat` de Windows Vista à 8.1, que Juntei ne lit pas encore : aucun
échantillon public n'était disponible pour valider un lecteur selon les mêmes exigences.

## Base de données de l'autorité de certification AD CS { #ad-cs-certification-authority-database }

`parse-ese certlog` lit la base de données de l'AC avec le lecteur ESE de
[ys-srum-parser](https://github.com/Yamato-Security/ys-srum-parser) et décode les certificats avec son propre lecteur
de leur encodage DER. Il a été comparé à une lecture indépendante : le lecteur ESE de `dissect.database` pour les
lignes, le package Python `cryptography` et `pyasn1` pour les certificats et les extensions Microsoft, et les règles
documentées pour les noms, les codes et les notes d'identité. Sur la base de données publique d'une AC
Windows Server 2019 issue des tests de dissect.database, les 528 champs de ses 11 demandes correspondaient tous. Une
base de données synthétique, écrite avec le moteur ESE de Windows 11 lui-même selon la même disposition, a été laissée
« dirty » avec ses journaux de transactions : le rejeu en mémoire de Juntei a donné les mêmes 16 enregistrements que sa
copie récupérée par `esentutl /r`, et les 768 champs correspondaient tous à la lecture indépendante de cette copie
(dissect.database a été complété par le décodeur de `dissect.util` pour lire la compression LZ4 de l'ESE de
Windows 11). Les numéros de série, les empreintes et la validité que stocke l'AC correspondaient aux certificats dans
les deux bases de données.

## CryptnetUrlCache { #cryptneturlcache }

`parse-file cryptnet-url-cache` lit lui-même les fichiers, selon les structures que Microsoft documente dans
`wincrypt.h`. Aucune collection publique ne contient ces fichiers : les tests utilisent donc des caches
synthétiques. Le [CryptnetURLCacheParser](https://github.com/AbdulRhmanAlfaifi/CryptnetURLCacheParser)
d'AbdulRhman Alfaifi lit, dans chaque entrée qu'il parvient à lire, les mêmes valeurs d'URL, d'heure de
dernière synchronisation, d'heure Last-Modified, de taille du contenu, d'ETag et de MD5 du contenu. La disposition a aussi été vérifiée
sur de vrais caches qui ne sont pas publics.

## DPAPI { #dpapi }

`parse-dpapi` lit les fichiers et effectue lui-même la cryptographie, avec les crates de RustCrypto pour les
hachages et les chiffrements, et `num-bigint` pour l'étape RSA des clés de sauvegarde du domaine (le crate `rsa` a
été écarté en raison de son avis de sécurité, toujours ouvert, sur une attaque temporelle : RUSTSEC-2023-0071).
Chaque secret a été comparé avec impacket 0.13.1 de Fortra : son module `dpapi` pour les clés maîtresses, CREDHIST,
les identifiants, les coffres et les clés Wi-Fi, et `secretsdump` pour `DPAPI_SYSTEM` à partir des ruches `SYSTEM`
et `SECURITY`, les étapes des clés de navigateur liées à l'application (AES-GCM et ChaCha20-Poly1305) étant
effectuées séparément avec pycryptodome. La comparaison s'est contentée d'exécuter impacket ; aucune partie de son
code ne se trouve dans Juntei.

| Fichiers de test | Éléments de clé | Secrets comparés | Différences |
|---|---|---:|---:|
| Collecte synthétique (`synthetic/C`) | Mot de passe local, deux hachages NT, `DPAPI_SYSTEM` issu des ruches | 29, plus les deux valeurs de `DPAPI_SYSTEM` | 0 |
| Comptes de domaine synthétiques (`synthetic/C/Users`) | Clé de sauvegarde du domaine (`.pvk`) | 3 | 0 |
| Compte Windows 11 26H2 après un changement de mot de passe (`lab/after`) | Le nouveau mot de passe, avec la chaîne CREDHIST | 15 | 0 |
| Le même compte avant le changement (`lab/before`) | L'ancien mot de passe | 1 | 0 |

Les secrets synthétiques comprennent tous ceux de la collecte, à l'exception d'une clé Wi-Fi stockée en clair.
Parmi eux figurent une clé maîtresse de style Windows Vista en HMAC-SHA-1 et 3DES, des clés qui ne s'ouvrent que
par CREDHIST, les deux formes du hachage NT des comptes de domaine, ainsi que les clés machine et les clés
utilisateur de SYSTEM sous le `DPAPI_SYSTEM` actuel et sous l'ancien. Sur l'ordinateur du laboratoire, une
exécution avec ses propres ruches `SYSTEM` et `SECURITY` et ses clés machine a également ouvert un identifiant de
tâche planifiée que Windows avait stocké pour le compte, une clé Wi-Fi protégée par la clé machine et des clés de
navigateur liées à l'application dont Windows a écrit les deux couches DPAPI, en tant que SYSTEM et en tant que
compte, autour de contenus créés pour le test (indicateurs 1, 2 et 3 et une clé simple) : impacket a donné les
mêmes 24 secrets. Ces fichiers contiennent les clés de l'ordinateur et ne sont pas publiés. Les tests de Juntei
vérifient aussi qu'aucun secret n'atteint la sortie CSV, JSON ou JSONL, le résumé, le journal ni la chronologie
globale sans `--reveal`, et que les fichiers endommagés ou tronqués sont signalés sans interrompre l'exécution.
Les détails et les sommes de contrôle se trouvent dans `test_files/dpapi/README.md`.

## Table de fichiers principale { #master-file-table }

La crate mft de [ys-ntfs-parser](https://github.com/Yamato-Security/ys-ntfs-parser) est un fork maintenu de la crate
[mft](https://github.com/omerbenamram/mft) d'Omer Ben-Amram. Sur huit fichiers `$MFT` (l'échantillon
de la crate, le NIST hacking case et six fichiers du DFIR Artifact Museum), 1 048 733 lignes CSV et leurs colonnes
correspondaient dans l'ordre à celles d'un parseur de référence. Les comparaisons ont porté sur la sortie par défaut, `--all-times`,
`--short-names` et `--cutoff` ; la présentation des horodatages constituait la différence intentionnelle.

## Journal des transactions NTFS ($LogFile) { #ntfs-transaction-log-logfile }

La crate logfile de [ys-ntfs-parser](https://github.com/Yamato-Security/ys-ntfs-parser) est maintenue à partir de
[Sootmark ntfslog](https://github.com/Sootmark/ntfslog). Sa validation couvre six journaux complets du DFIR
Artifact Museum, des jeux de test publics en versions 1.1 et 2.0, les métadonnées redo/undo décodées, et des
écritures de journal comparées à des données NTFS analysées de manière indépendante. Consultez le dépôt du parseur pour le détail
de la couverture et des différences connues.

Juntei ajoute des tests CLI qui comparent chaque champ CSV avec le JSON et le JSONL sur le volume de test public go-ntfs
(2 129 enregistrements), vérifient la séparation des données redo/undo et la longueur des charges utiles brutes, testent des journaux endommagés,
refusent l'écrasement des preuves et empêchent les chemins MFT actuels de suivre des numéros d'enregistrement réutilisés.
Des cas de non-régression distinguent les enregistrements MFT affectés de l'attribut ouvert par lequel ils sont écrits,
vérifient les métadonnées des entrées de répertoire/attributs de données à plat, et empêchent l'appariement de MFT entre volumes.
Les tests `auto-parse` multi-volumes couvrent des fichiers CSV distincts et un fichier JSONL unique avec provenance.

La commande a également été vérifiée sur six journaux Windows collectés de manière privée : les 708 465 enregistrements CSV exportés
correspondaient champ par champ au JSONL, et les exports `auto-parse` par hôte conservaient les mêmes nombres
d'enregistrements. Les preuves sources ne sont pas distribuées avec le dépôt. Ces vérifications contrôlent la cohérence de la sortie,
et non le fait que chaque transaction journalisée représente une action utilisateur achevée.

## Transcriptions PowerShell { #powershell-transcripts }

`parse-file powershell-transcript` lit lui-même les fichiers. Les transcriptions Windows PowerShell 5.1 de plaso, en
anglais et en allemand, donnent les valeurs d'en-tête, les commandes et la sortie qu'attendent les tests de plaso. Les
transcriptions écrites par PowerShell 7.6.6 (session interactive avec en-têtes d'invocation, exécution avec `-Command`,
en-tête minimal suivi d'une session ajoutée, session dont le processus a été tué et transcription par stratégie) sont
lues session par session.

## Historiques des shells Unix et des REPL { #unix-shell-and-repl-histories }

`parse-file shell-history` lit lui-même les fichiers, en suivant le code de chaque programme qui les écrit et les lit :
bash 5.3, zsh, fish, ksh93, CPython 3.14, libedit et Node.js 22 et 24. Les exemples bash, zsh et fish de plaso donnent
les entrées et les heures qu'attendent les tests de plaso. bash, zsh, fish, ksh93, Python, libedit et Node.js ont écrit
des historiques pour les tests, et chaque programme a relu son fichier avec les mêmes commandes et les mêmes heures que
Juntei : `history -r` (bash, avec `HISTTIMEFORMAT`), `fc -R` (zsh), `history` (fish), `hist -l` (ksh93),
`read_history_file` (le nouveau REPL de Python), `read_history()` (libedit) et `setupHistory()` (Node.js 24). Une
lecture indépendante de chaque fichier de test, écrite en Python, donne les mêmes enregistrements, en CSV comme en JSON.

## Prefetch { #prefetch }

[ys-prefetch-parser](https://github.com/Yamato-Security/ys-prefetch-parser) est un fork maintenu de
[frnsc-prefetch](https://github.com/ForensicRS/frnsc-prefetch) de ForensicRS. Sa sortie décodée a été
comparée à [libscca](https://github.com/libyal/libscca), l'implémentation Prefetch indépendante
de libyal.

## Journaux de l'Assistant Compatibilité des programmes { #program-compatibility-assistant-logs }

`parse-file pca` lit lui-même les fichiers. Sur les fichiers Windows 11 22H2 de DFIRArtifactMuseum, les 231 lignes du
[PCAParser](https://github.com/AndrewRathbun/PCAParser) d'Andrew Rathbun sont identiques champ par champ, et les
fichiers de test de plaso donnent les valeurs qu'attendent les parseurs PCA de plaso.

## Journaux d'utilisation du CLR .NET { #net-clr-usage-logs }

`parse-file clr-usage-logs` lit lui-même les journaux. Une lecture indépendante écrite en Python pour la comparaison,
qui ne partage aucun code avec Juntei (le module `csv` de Python pour les valeurs et des expressions régulières pour
les trois formats de ligne du runtime), trouve la même valeur dans chaque colonne des 31 journaux du jeu de test,
aussi bien dans la sortie CSV que dans les sorties JSON et JSONL, et signale des problèmes exactement pour les
journaux pour lesquels Juntei en signale. Ces journaux sont 19 journaux écrits par `clr.dll` 4.8.10011.0 sur une VM
de laboratoire Windows 11 version 26H2 (ARM64) pour des programmes de test et pour Windows PowerShell, exécutés en
tant qu'utilisateur, SYSTEM, LocalService et NetworkService dans les runtimes x64, x86 et ARM64, et 12 journaux
synthétiques : un journal vide, un journal rempli de NUL, un journal coupé, un journal avec remplissage, de l'UTF-16
et de l'UTF-8 avec marque d'ordre des octets, des fins de ligne LF, des octets qui ne sont pas de l'UTF-8, une ligne
de 60 000 caractères, des lignes mal formées, des architectures mélangées et le dossier d'une application
empaquetée. Les exécutions sur la VM ont aussi établi quand le runtime écrit un journal : seulement lors d'un arrêt
normal, au plus une fois toutes les 24 heures, en remplaçant le fichier, jamais au-delà de 32 Kio et, sur cette
build, seulement si `AllowPotentiallyInsecureAutoNgenBehaviors` est défini.

## Journal USN { #usn-journal }

La crate usn de [ys-ntfs-parser](https://github.com/Yamato-Security/ys-ntfs-parser) est un fork
maintenu de [Sootmark usn](https://github.com/Sootmark/usn). Sur six journaux réels, les chemins parents
de Juntei, tenant compte du temps, correspondaient à ceux d'un parseur indépendant partout où ce parseur résolvait un chemin. Juntei
a également résolu 4 321 enregistrements que la comparaison laissait non résolus. Son outil de carving n'a produit aucun faux
enregistrement lors des tests sur 880 Mo de données `$MFT`.

## Index de répertoires ($I30) { #directory-indexes-i30 }

Le module `i30` de la crate mft de [ys-ntfs-parser](https://github.com/Yamato-Security/ys-ntfs-parser) lit les enregistrements INDX
et leur slack. Sur deux flux `$I30` d'un volume créé avec ntfs-3g (`test_files/i30/` de
Juntei) et sur trois échantillons `$I30` publics écrits par Windows, ses entrées utilisées et celles présentes dans le
slack correspondaient à celles de [dfir_ntfs](https://github.com/msuhanov/dfir_ntfs) de Maxim Suhanov, avec les
mêmes noms et horodatages. Lorsque dfir_ntfs signale une référence parente dépassant 32 bits (des octets ayant écrasé
le parent), Juntei laisse le parent vide.

## Secteur de démarrage ($Boot) { #boot-sector-boot }

La crate boot de [ys-ntfs-parser](https://github.com/Yamato-Security/ys-ntfs-parser) est développée en propre par Yamato
Security. Sur les cinq fichiers `$Boot` publics du DFIR Artifact Museum (Windows 10, 11 et
Server 2012 R2), chaque champ correspondait à celui d'un parseur de référence. Sur des volumes créés avec `mkntfs` avec des secteurs de 512,
1 024 et 4 096 octets et des clusters de 4 Kio à 64 Kio, les tailles, les clusters `$MFT` et `$MFTMirr`
et les numéros de série correspondaient à ceux de `fsstat` de The Sleuth Kit. Le `$Boot` Windows 11 du Museum
porte le numéro de série de volume qu'enregistre le fichier LNK du même hôte, et les cinq fichiers ont le
même code de démarrage.

## Descripteurs de sécurité ($Secure:$SDS) { #security-descriptors-securesds }

La crate secure de [ys-ntfs-parser](https://github.com/Yamato-Security/ys-ntfs-parser) est développée en propre par Yamato
Security. Sur les cinq flux `$SDS` du Museum (7 808 descripteurs, 60 781 ACE), les
identifiants de sécurité, hachages, décalages, propriétaires, groupes, indicateurs de contrôle et nombres d'ACE correspondaient à ceux d'un parseur
de référence, et le type, les indicateurs, le masque, le SID et les types d'objets de chaque ACE correspondaient à `dissect.ntfs`. Chaque
hachage enregistré est bien celui de son descripteur, chaque copie miroir correspond à son entrée, et chaque descripteur dispose d'un
SDDL, y compris les conditions de ses 3 384 ACE de rappel (callback).

## SRUM { #srum }

[ys-srum-parser](https://github.com/Yamato-Security/ys-srum-parser) est basé sur les crates
[ese](https://github.com/Sootmark/ese) et [srum](https://github.com/Sootmark/srum) de Sootmark. Sur
11 bases de données réelles, chaque colonne des 45 255 entrées émises correspondait à un décodage indépendant des
valeurs exposées par `dissect.esedb`.

## Journalisation des accès utilisateur { #user-access-logging }

`parse-ese ual` lit les bases de données UAL avec le même lecteur ESE. Sur 16 bases de données réelles (308 lignes,
dont 145 lignes de clients), chaque valeur correspondait à un décodage indépendant des valeurs exposées par
`dissect.esedb`. Dans chaque ligne de client, le premier jour comportant un décompte était le jour UTC de
`InsertDate`, le dernier le jour UTC de `LastAccess`, et la somme des décomptes était égale à `TotalAccesses`.

## Comptes Active Directory { #active-directory-accounts }

`parse-ese ntds` lit `ntds.dit` avec le même lecteur ESE et le même rejeu des journaux de transactions que
`gpo-analysis`. Chaque colonne exportée de chaque principal de sécurité (toutes sauf `SourceFile` et `Problems`) a
été comparée à une lecture indépendante : dissect.database 1.1 de Fox-IT pour les objets et leurs attributs, et le
lecteur ESE de dissect pour les lignes de `link_table`, que le lecteur ESE d'impacket (0.13.1) a lues à
l'identique, ligne par ligne. Le script de comparaison a décodé lui-même, d'après les spécifications de Microsoft,
les métadonnées des appartenances aux groupes, les métadonnées de réplication des suppressions, les heures
LargeInteger et les indicateurs de compte et de groupe.

| Base de données | Principaux | Valeurs comparées | Différences |
|---|---:|---:|---:|
| Contrôleur de domaine du DFIR Artifact Museum, tel quel (`--no-log-replay`) | 97 | 4 365 | 0 |
| Le même, journaux rejoués (dissect lit la copie écrite par `ese-recover`) | 97 | 4 365 | 0 |
| Contrôleur de domaine GOAD (tests de dissect.database) | 183 | 8 235 | 0 |
| Échantillon `fve` de dissect.database | 93 | 4 185 | 0 |
| Échantillon `large` de dissect.database | 41 346 | 1 860 570 | 0 |

Les deux lecteurs ESE ont concordé sur chaque ligne de `link_table` (84, 137, 90 et 29 063 lignes). La base de
données GOAD contient une appartenance à un groupe retirée : les métadonnées de sa valeur datent le retrait de la
même seconde que son `link_deltime`. Aucun des échantillons ne contient de délégation contrainte ou basée sur les
ressources, de compte de service administré de groupe, de compte avec une date d'expiration ni d'appartenance
désactivée ; des tests unitaires couvrent donc ces cas avec des valeurs synthétiques. Les tests vérifient aussi
qu'aucune valeur d'un attribut secret (hachages de mots de passe, informations d'identification supplémentaires,
valeurs des secrets d'approbation et LSA, clé PEK) n'atteint un format de sortie. Une base de données AD LDS est
signalée et non lue, et les copies tronquées ou endommagées conservent ce qui est lisible. Les détails et les
sommes de contrôle se trouvent dans `test_files/ntds/README.md`.

## Navigateurs web { #web-browsers }

[ys-browser-parser](https://github.com/Yamato-Security/ys-browser-parser) est un fork maintenu des crates
browser, sqlite et plist de Sootmark, choisi après l'avoir comparé à une autre bibliothèque Rust ainsi qu'à Plaso,
Velociraptor (SQLiteHunter) et Hindsight sur les mêmes bases de données. `parse-sqlite browser` a été comparé à la
bibliothèque `sqlite3` lisant une copie de chaque base de données avec son fichier `-wal`, sur 38 bases de données
publiques : les fichiers de test de Plaso (Chrome 8 à 68, Firefox 2 à 118), des profils créés par Chromium 150 et
Firefox 140, et les bases de données de test de l'historique des formulaires de ys-browser-parser. Les 293 visites,
21 téléchargements, 692 cookies et 41 entrées de formulaires correspondaient tous. Des entrées supprimées n'ont été
récupérées que là où des entrées avaient été supprimées : les deux pages et les deux visites supprimées de
l'historique de Firefox 140, avec leurs heures, URL et titres, et les entrées de formulaires supprimées des bases de
données de test.

## Chronologie Windows { #windows-timeline }

`parse-sqlite activities-cache` lit `ActivitiesCache.db` avec le lecteur SQLite de
[ys-browser-parser](https://github.com/Yamato-Security/ys-browser-parser), en appliquant le fichier `-wal`. Il a
été comparé sur les trois bases de données publiques du DFIR Artifact Museum (deux de Windows 10 et une de
Windows 11, dont toutes les tables se trouvent dans le fichier `-wal`) et sur des bases synthétiques :

- avec la bibliothèque `sqlite3` de Python lisant une copie de chaque base de données avec son fichier `-wal`, les
  champs étant décodés séparément : les 2 637 valeurs des 84 activités correspondaient toutes, ainsi que les
  285 valeurs des enregistrements synthétiques ;
- avec le propre lecteur SQLite et WAL de `dissect.database` : les 1 255 valeurs comparées correspondaient
  toutes ;
- avec le parseur `windows_timeline` de Plaso : ses 33 événements d'application en cours d'utilisation ont les
  mêmes heures de début, applications et durées, et ses 44 autres événements les mêmes heures de début, noms
  d'affichage et descriptions (lus depuis des copies sans les activités de paramètres, dont les charges utiles
  base64 font échouer la requête de Plaso).

Chaque état validé des fichiers `-wal` des bases du musée (57 et 146 commits) a également été lu avec `sqlite3` :
aucune activité n'y a été supprimée, et Juntei n'en récupère aucune. Les anciennes versions de lignes que les
journaux conservent sont des états antérieurs d'activités toujours présentes dans la table. Dans la base de
données synthétique, l'activité supprimée et l'opération envoyée sont les deux lignes que Juntei récupère.

## Capability Access Manager { #capability-access-manager }

`parse-sqlite capability-access` lit `CapabilityAccessManager.db` et
`CapabilityConsentStorage.db` avec le lecteur SQLite de
[ys-browser-parser](https://github.com/Yamato-Security/ys-browser-parser), en appliquant les fichiers `-wal`.
Aucune base de données publique sous une licence permettant de l'ajouter au dépôt n'a été trouvée ; la
signification des lignes a donc été vérifiée sur une VM de laboratoire Windows 11 (build 26300) : PowerShell et un
programme de test ont utilisé la localisation, en tant qu'utilisateur et en tant que SYSTEM, pendant que des scripts
journalisaient les heures. Chaque utilisation a produit une ligne au moment où elle s'est arrêtée, avec des heures
de début et de fin à moins de 0,05 seconde de celles journalisées ; les chaînes `FileID` sont `0000` suivi du SHA-1
des fichiers des programmes (vérifié avec `sha1sum`) ; les 14 paramètres correspondent à la `Value` des clés
`ConsentStore` du Registre (1 `Allow`, 2 `Deny`, 3 `Prompt`).

- Avec la bibliothèque `sqlite3` de Python lisant une copie de chaque base de données avec son fichier `-wal`, les
  valeurs des tables de correspondance, les heures, les SHA-1 et les noms des paramètres étant décodés
  séparément : les 434 valeurs des 44 enregistrements actuels des bases de données de test correspondaient toutes,
  de même que chaque valeur de quatre copies des propres bases de données de la VM prises pendant le test (jusqu'à
  89 enregistrements chacune).
- Chaque état validé de chaque fichier `-wal` a été lu avec `sqlite3` : les lignes supprimées que Juntei récupère
  dans les trames `-wal` figurent dans un état antérieur et pas dans le dernier, et la ligne non validée ne figure
  dans aucun.
- Le test du plugin `cam` de dissect.target et sa base de données de test (utilisés localement, non ajoutés au
  dépôt) : la même utilisation du microphone par Edge, la même utilisation par l'Enregistreur vocal et la même
  ligne d'identité, ainsi que les 38 valeurs de ses trois lignes actuelles.

## Données de diagnostic { #diagnostic-data }

`parse-sqlite event-transcript` lit `EventTranscript.db` avec le même lecteur SQLite. Il a été comparé sur la base de
données publique de Plaso (Windows 10, 2 526 événements), sur la base de données d'une VM de laboratoire
Windows 11 (22 événements, avec son fichier `-wal`) et sur des bases synthétiques :

- avec le test de Plaso : 2 526 événements, ainsi que le nom, le hachage, l'heure, les mots-clés, les binaires
  journalisants, le producteur, le groupe de fournisseurs, la taille de la charge utile, l'iKey et la version du
  premier événement ;
- avec la bibliothèque `sqlite3` de Python lisant une copie de chaque base de données avec son fichier `-wal`, les
  heures, les valeurs des tables de correspondance, les balises et les charges utiles étant décodées
  séparément : les 50 860 valeurs des 2 543 événements actuels des bases de données de test correspondaient toutes,
  ainsi que les 440 valeurs des 22 événements de la VM ;
- chaque état validé du fichier `-wal` de la base synthétique a été lu avec `sqlite3` : l'événement supprimé que
  Juntei récupère dans une trame `-wal` figure dans un état antérieur et pas dans le dernier, et l'événement non
  validé ne figure dans aucun.

Dans la base de données de Plaso, le `timestamp` de chaque événement est le `time` de sa charge utile. Sur la VM de
laboratoire, les heures des événements avaient 4 jours et 10 heures de retard sur l'horloge système, du même écart
pour tous les événements ; le `AggregationStartTime` de la charge utile d'un événement `AppInteractivitySummary`
indiquait l'horloge système.

## Notifications Windows { #windows-notifications }

`parse-sqlite notifications` lit `wpndatabase.db` avec le lecteur SQLite de
[ys-browser-parser](https://github.com/Yamato-Security/ys-browser-parser), en appliquant le fichier `-wal`. Il a
été comparé sur la base de données publique de Windows 10 de Plaso et sur des bases créées pour les tests : deux
qui rejouent ce que Windows 11 build 26300 a stocké sur une VM de laboratoire pour des toasts fictifs déclenchés
depuis PowerShell sous trois identifiants d'application (l'une avec toutes les modifications encore dans le fichier
`-wal`, l'autre après condensation, suppressions et un point de contrôle), et des bases synthétiques contenant tous
les types de notifications, des valeurs inhabituelles et des charges utiles endommagées.

- Un script Python qui ne partage aucun code avec Juntei a lu une copie de chaque base de données avec la
  bibliothèque `sqlite3` de Python, a converti lui-même les dates et a lu les charges utiles avec ElementTree : les
  1 566 valeurs des 122 enregistrements actuels correspondaient toutes sauf une, une entité définie par la
  déclaration de type de document d'une charge utile synthétique, qu'ElementTree développe et que Juntei conserve
  telle qu'elle est écrite. Sur quatre copies de la propre base de données de la VM de laboratoire, avec de vraies
  notifications d'autres applications (non publiées), de 263 à 274 enregistrements et jusqu'à 2 724 valeurs
  correspondaient pour chaque copie.
- Chaque état validé de chaque fichier `-wal` a été lu avec `sqlite3` : chaque notification supprimée que Juntei
  récupère sans problème est une ligne d'un état antérieur, avec les mêmes identifiant, type, ordre, tag, heure
  d'arrivée et charge utile (2 sur 2 et 33 sur 34 dans les deux rejeux, 77 sur 79 dans une copie provenant de la
  VM). Les autres sont des structures qui ont la forme d'une ligne mais ne contiennent aucune date valide, et le
  signalent dans `Problems`.
- Les valeurs de test de Plaso pour sa base de données (le premier gestionnaire et le premier toast, avec leurs
  dates) sont identiques.
- Sur la VM de laboratoire, l'heure d'arrivée de chaque toast se situait entre les heures que le script avait
  journalisées avant et après son déclenchement, l'expiration était celle que le script avait définie (sinon trois
  jours plus tard), l'heure de démarrage correspondait à celle signalée par WMI et la date de création d'un
  gestionnaire correspondait au premier toast de l'application.

## Internet Explorer et l'ancien Edge (WebCache) { #internet-explorer-and-legacy-edge-webcache }

`parse-ese webcache` lit `WebCacheV01.dat` avec
[ys-browser-parser](https://github.com/Yamato-Security/ys-browser-parser). Il a été comparé au lecteur ESE de
`dissect.database` sur les deux bases de données WebCache publiques de Plaso : l'une d'Internet Explorer 11, et une
base « dirty » de Windows 10 contenant l'historique, les téléchargements et les cookies de l'ancien Edge. Les
4 156 lignes correspondaient toutes, valeur par valeur : 44 conteneurs, 182 entrées d'historique, 6 téléchargements,
170 cookies et 3 754 autres entrées. La comparaison a décodé elle-même les enregistrements de téléchargement. Les
enregistrements que les bases de données marquent comme supprimés ont été exclus des deux côtés.

## Index de Windows Search { #windows-search-index }

`parse-ese windows-search` lit `Windows.edb` avec le lecteur ESE de
[ys-srum-parser](https://github.com/Yamato-Security/ys-srum-parser). Il a été comparé à l'`esedbexport` de libyal
et au SIDR de Stroz Friedberg sur trois index publics, tous laissés dans un état « dirty » : l'index Windows 7 de
Plaso (`SystemIndex_0A`) et les index Windows 10 et Windows 11 du DFIR Artifact Museum
(`SystemIndex_PropertyStore`, révisions 110 et 200 du format ESE). Chaque chemin, propriétaire, type, nom
d'ordinateur, taille et date correspondait : 6 691 valeurs du magasin de propriétés de Windows 11 par rapport à
`esedbexport`, 6 332 de celui de Windows 10 par rapport à SIDR, et les chaînes de Windows 7 dans leurs trois
encodages par rapport à `esedbexport`. Une partie de l'index Windows 10 ne se trouve que dans des pages feuilles
que ses pages de branche n'atteignent pas ; les deux outils les lisent, et Juntei aussi. Une colonne du collecteur
diffère à dessein : ESE marque `Priority` NULL une fois un élément analysé, ce que les deux outils affichent à
partir des octets restés dans l'enregistrement.

`parse-sqlite windows-search` lit l'index SQLite de Windows 11 22H2 et des versions ultérieures avec le lecteur
SQLite de [ys-browser-parser](https://github.com/Yamato-Security/ys-browser-parser). Sur la paire 22H2 du DFIR
Artifact Museum, il a été comparé au module `sqlite3` de Python, qui a besoin que la collation linguistique du
collecteur soit enregistrée pour ouvrir `Windows-gather.db`, et à un décodage indépendant de chaque valeur selon le
type de variant que nomme sa ligne de métadonnées. Les 572 éléments correspondaient tous, avec l'ensemble des
20 646 valeurs de propriétés et les 572 lignes du collecteur : 13 536 valeurs CSV et 25 954 valeurs JSON. Le plugin
`search` de dissect.target de Fox-IT, qui lit `Windows.db` seul, concordait sur 3 736 chemins, tailles, types,
résumés et dates (à 2 microsecondes près, ce que perd sa conversion en virgule flottante). Son propre lecteur SQLite
ignore les 227 valeurs stockées dans les cellules intérieures du B-tree, que SQLite et Juntei lisent. Une paire
synthétique dont les lignes les plus récentes ne se trouvent que dans ses journaux d'écriture anticipée
(write-ahead logs) a été lue comme SQLite la lit, sans modification d'aucun fichier.

## Outlook { #outlook }

`parse-file outlook` lit les fichiers PST, OST, `.msg` et `.oft` avec
[ys-outlook-parser](https://github.com/Yamato-Security/ys-outlook-parser), dont le lecteur PST et OST est un fork
d'[outlook-pst-rs](https://github.com/microsoft/outlook-pst-rs) de Microsoft et dont le lecteur `.msg` a été écrit à
partir des spécifications ouvertes de Microsoft.

- **PST et OST** : 66 fichiers PST et OST publics (Apache Tika, artemis, les exemples d'Aspose.Email, le DFIR
  Artifact Museum, Enron, les exemples de GroupDocs, java-libpst, les données de test de libyal, outlook-pst-rs et
  pst-extractor) ont été comparés à libpff, propriété par propriété : chaque propriété de chaque banque de messages,
  dossier, message, destinataire et pièce jointe, et les données de chaque pièce jointe. 324 175 valeurs étaient
  identiques, et aucune ne différait sans explication. Les autres sont ce que seul ys-outlook-parser lit (15 846
  valeurs de messages, de destinataires et de pièces jointes sur lesquels libpff échoue, et d'une banque de messages
  qu'il ne peut pas ouvrir ; 8 223 d'éléments masqués), des cellules de destinataires que libpff donne vides ou à zéro alors que leurs lignes les disent
  absentes (49 077), des identifiants d'entrée et des types de dossiers calculés comme le fait MAPI (2 004), et des
  objets et messages incorporés que libpff donne sous forme de données brutes (480). Deux des fichiers ne sont lus par
  aucun des deux lecteurs.
- **`.msg` et `.oft`** : 214 fichiers publics, contenant 2 404 messages, destinataires et pièces jointes et 41 002
  propriétés, ont été comparés à extract-msg : 110 114 valeurs étaient identiques, et chacune des 791 qui diffèrent
  est expliquée : 601 sont des erreurs d'extract-msg sur les heures, 35 proviennent de fichiers ANSI qu'il décode avec
  la mauvaise page de codes, et les autres sont ce qu'il omet ou ajoute.
- **Entrées endommagées** : plus de 260 000 fichiers `.msg` mutés et 160 000 PST mutés, ainsi que des fichiers
  spécialement conçus, ont été lus sans plantage, sans blocage et sans consommation de mémoire illimitée.

## Raccourcis LNK { #lnk-shortcuts }

[ys-lnk-parser](https://github.com/Yamato-Security/ys-lnk-parser) est un fork maintenu de la crate
[shell](https://github.com/Sootmark/shell) de Sootmark. Il a été comparé sur 1 118 raccourcis
publics. Sur les 30 colonnes CSV partagées avec le parseur de référence, 16 valeurs individuelles différaient :
13 chemins cibles impliquant des éléments endommagés, tronqués, fictifs, MTP ou du Panneau de configuration ; deux
listes de blocs de données supplémentaires impliquant des blocs inconnus ou tronqués ; et une référence MFT que le
parseur de référence lisait à partir d'octets différents. Juntei signale les structures endommagées au lieu de les
normaliser silencieusement.

## Jump Lists { #jump-lists }

[ys-jump-lists-parser](https://github.com/Yamato-Security/ys-jump-lists-parser) utilise les travaux de Sootmark sur les
fichiers composés et les Jump Lists, les liens intégrés étant décodés par `ys-lnk-parser`. Sur 77 Jump Lists
publiques, les 13 057 cellules de comparaison partagées, y compris les horodatages à 100 ns près, correspondaient au
parseur de référence. Six fichiers refusés par la référence (listes personnalisées vides, pied de page manquant, ou fichier
qui n'était pas une Jump List) ont été soit décodés, soit explicitement signalés par Juntei.

## Onglets du Bloc-notes { #notepad-tabs }

`parse-file notepad-tabs` lit les fichiers lui-même. Un lecteur Python indépendant, écrit pour la comparaison à partir
des descriptions du format par ogmini et AbdulRhman Alfaifi, et qui ne partage aucun code avec Juntei, donne la même
valeur pour les 1 449 champs des 63 enregistrements des fichiers de test du laboratoire, d'ogmini et synthétiques,
ainsi que pour quatre instantanés supplémentaires de la session de laboratoire. Les seules différences portent sur les
fichiers synthétiques endommagés, où Juntei conserve ce qui peut être lu et où le lecteur plus strict ne le fait pas :
un texte tronqué, la partie lisible d'un bloc de modification tronqué, les enregistrements de fichiers d'état sans
fichier d'onglet et d'une copie de fenêtre tronquée, et l'onglet placé par la seule copie de fenêtre dont la liste
d'onglets est complète (qui échoue à son contrôle CRC32). Une date de fichier postérieure à l'an 9999 est vide dans
Juntei, avec un problème signalé.

[notepad_parser](https://github.com/AbdulRhmanAlfaifi/notepad_parser) 0.2.0 d'Alfaifi, compilé à partir des sources,
lit 125 fichiers d'onglet : les fichiers du laboratoire à huit moments de la session, les fichiers d'ogmini, les
fichiers synthétiques et les propres échantillons de notepad_parser, dont les plus volumineux ne figurent pas dans les
tests de Juntei. Les 1 541 valeurs comparées concordent toutes avec celles de Juntei : le type d'onglet, le chemin, la
taille, la date du fichier (à la seconde près, telle que notepad_parser l'affiche), le SHA-256, l'encodage, les fins
de ligne, le texte avec les blocs de modification appliqués, le nombre de blocs et, pour les onglets sans fichier
d'état, la sélection et les paramètres.

Les fichiers du laboratoire proviennent du Bloc-notes 11.2609 sous Windows 11, piloté par des frappes clavier dans une
VM. La date stockée de chaque onglet de fichier est égale, à 100 nanosecondes près, à la date de dernière écriture du
fichier, telle qu'elle avait été fixée avant que le Bloc-notes ne l'ouvre ou telle que l'enregistrement par le
Bloc-notes l'a laissée, et le texte rejoué de chaque onglet correspond à ce qui a été saisi.

## Corbeille { #recycle-bin }

`parse-file recycle-bin` est le parseur propre à Juntei. Sur les échantillons publics de
[rifiuti2](https://github.com/abelcheung/rifiuti2), chaque enregistrement lu par rifiuti2 avait la même date de
suppression (à la seconde près, telle que rifiuti2 l'affiche), la même taille et le même chemin : 25 enregistrements
dans trois dossiers de fichiers `$I` de Windows Vista et Windows 10. Juntei lit aussi ce que rifiuti2 rejette : un
dossier mêlant les deux versions de `$I`, un en-tête `$I` sans chemin, et des enregistrements tronqués, chacun avec ses
dommages signalés. Les fichiers `$I` des données de test de Plaso donnent les dates, tailles et chemins qu'attendent
les tests de Plaso.

## Cache bitmap RDP { #rdp-bitmap-cache }

`parse-file rdp-cache` est le parseur propre à Juntei. Sur kofu, l'un des six hôtes de la collecte du CODE BLUE 2026 CTF,
chacune des 1 911 tuiles de ses trois fichiers `Cache????.bin` est, pixel pour pixel, l'image que produit
[bmc-tools](https://github.com/ANSSI-FR/bmc-tools). Il en va de même des 1 980 tuiles du fichier public
`Cache0000.bin` du défi « Phantom Connection » d'ApoorvCTF 2025, dont 105 font 64 × 48 pixels. bmc-tools lit chaque
tuile comme si elle faisait 64 pixels de large ; les tuiles plus étroites du bord droit d'un écran ressortent donc
déformées. Juntei, lui, lit chaque tuile à sa propre largeur.

Aucun cache `.bmc` public contenant des tuiles n'a été trouvé : les échantillons ci-dessus, comme ceux des autres clients
Windows 10 et versions ultérieures, ne contiennent qu'un fichier `bcache24.bmc` vide. La lecture des fichiers `.bmc` a
donc été testée avec des fichiers construits selon le format : tuiles non compressées des quatre profondeurs de couleur,
petites tuiles suivies de la fin d'une tuile antérieure, emplacements endommagés, et 3 000 tuiles 16 bits aléatoires
compressées en RLE qui utilisent tous les ordres de MS-RDPBCGR 3.1.9, sans qu'aucun ordre ne dépasse la fin de la
première ligne d'une tuile. Juntei et bmc-tools décodent les 3 000 tuiles en pixels identiques. Lorsqu'un ordre
commence sur la première ligne et la dépasse, les deux divergent : Juntei suit la spécification et le décodeur de
FreeRDP, qui conservent les règles de la première ligne pour tout l'ordre, tandis que bmc-tools change de règles au
milieu de celui-ci.

## Caches de miniatures { #thumbnail-caches }

`parse-file thumbcache` est le parseur propre à Juntei. Une lecture indépendante, écrite en Python pour la
comparaison et qui ne partage aucun code avec Juntei, trouve la même valeur dans chaque champ de 830 entrées et
entrées d'index (18 234 champs) de caches de toutes les versions du format : les caches Windows 10 et Windows 11 du
DFIR Artifact Museum, les caches de test de [dissect.thumbcache](https://github.com/fox-it/dissect.thumbcache) pour
Windows Vista, 7, 8.1, 10 et 11, les caches Windows 7 des
[spécimens Greendale](https://github.com/dfirlabs/greendale-specimens) de dfirlabs, les caches qu'a écrits
Windows 11 version 26H2 sur une VM de laboratoire avant et après avoir créé les miniatures d'images conçues pour les
tests, et des caches synthétiques de Windows Vista à 11. Toutes les sommes de contrôle d'en-tête et de données des
caches écrits par Windows concordent, et aucune entrée n'en a été récupérée par carving. Les tests de Juntei
comprennent les caches Windows 11 du musée, les entrées des trois images de test de la VM de laboratoire et les caches
synthétiques, avec des fichiers endommagés.

dissect.thumbcache, exécuté comme programme distinct, lit les mêmes 820 entrées, avec les mêmes ID de cache,
identifiants, extensions et SHA-256 d'image ; il ne lit pas les caches de Windows 8 (version 30 du format). Il lit
aussi les mêmes entrées d'index, sauf dans les index de Windows 8.1, où il lit chaque emplacement avec 4 octets de
retard : ses ID de cache y contiennent des octets d'indicateurs, et aucun des 51 ID de cache qu'il lit dans son
propre index de test Windows 8.1 n'est celui d'une entrée des caches situés à côté. Juntei lit les emplacements à partir de l'octet 120,
là où le nombre d'emplacements et la taille du fichier les placent, et là où leurs positions désignent des entrées
portant les mêmes ID de cache. Aucun cache écrit par Windows 8 n'était disponible ; les caches synthétiques suivent
la description de libwtcdb.

Les ID de cache sont ceux que conserve Windows Search. Sur la VM de laboratoire, les ID de miniature que Windows a
renvoyés par son API de miniatures (`IThumbnailCache`) et le `System.ThumbnailCacheId` des fichiers étaient les
valeurs `CacheID` de leurs entrées, et 13 éléments du `Windows.db` de la VM sont reliés à ses caches. Les index
Windows 11 et Windows 10 du musée relient respectivement 7 et 8 éléments (ce dernier aussi bien dans sa copie propre
que dans sa copie « dirty »), et l'index Windows 7 de Greendale en relie 5, comme l'explique
[Relier une miniature à son fichier](../artifacts/thumbcache.md#link-a-thumbnail-to-its-file).

## ShimCache { #shimcache }

[ys-shimcache-parser](https://github.com/Yamato-Security/ys-shimcache-parser) est un fork maintenu
de [shimcache-forensic](https://github.com/SecurityRonin/shimcache-forensic) de
Security Ronin, avec la prise en charge des ruches du Registre et des
journaux de transactions. Sur 20 ruches `SYSTEM` publiques (24 jeux de contrôle et 7 290 entrées) ainsi que 17
valeurs AppCompatCache autonomes, chaque entrée correspondait au chemin, à l'horodatage, à l'indicateur d'exécution, aux indicateurs et à la
position émis par le parseur de référence.

## Quarantaine Microsoft Defender { #microsoft-defender-quarantine }

[ys-defender-history-parser](https://github.com/Yamato-Security/ys-defender-history-parser) est un
fork maintenu de la crate
[defender](https://github.com/Sootmark/defender) de Sootmark. Un dossier de quarantaine écrit au format de Defender
par l'outillage de test du parseur est décodé de manière cohérente par le lecteur de quarantaine indépendant de
`dissect.target`.

## Journaux de protection Microsoft Defender { #microsoft-defender-protection-logs }

`parse-file defender-logs` lit les journaux avec `read_mplog` du même parseur. Sur les trois journaux de
protection publics de DFIRArtifactMuseum, le parseur lit chaque ligne que lit le
[mplog_parser](https://github.com/Intrinsec/mplog_parser) d'Intrinsec, ainsi que les entrées qui lui échappent.
Les tests de Juntei comptent les entrées de chaque type dans le texte même des journaux et vérifient que chaque
valeur lue par le parseur figure dans une colonne ou dans `Details`.

## Journaux des outils d'accès à distance { #remote-access-tool-logs }

`parse-file remote-access` lit lui-même les journaux texte des outils. AnyDesk 9.8.3 sous Windows 11 et AnyDesk 8.1.0
sous Ubuntu, issus des données de laboratoire de DLEAPP, ont donné chaque ligne de connexion, chaque ligne de transfert et
chaque événement de trace attendus par DLEAPP, aux mêmes lignes et aux mêmes heures ; seules deux lignes de commande
diffèrent, par l'espace final que Juntei supprime. Les listes de connexions de TeamViewer 15.50.5, issues des fichiers de
test de plaso, ont donné les valeurs de plaso, et son journal les 1 013 entrées de plaso ; convertie avec le décalage de
ses lignes `Start:`, la session du journal correspond au début et à la fin de la connexion entrante. Les tests comparent
aussi la liste de connexions d'AnyDesk à ses traces pour les mêmes demandes. Aucun fichier réel d'Atera ou de
ScreenConnect pouvant être publié n'a été trouvé : leurs tests utilisent des fichiers écrits à partir des lignes
publiées par Synacktiv, JPCERT/CC et Trend Micro (Atera) et du format de paramètres de .NET (ScreenConnect).

## Fichiers des tâches planifiées { #scheduled-task-files }

`parse-file scheduled-tasks` lit lui-même le XML, en suivant le schéma du Planificateur de tâches de Microsoft. Une
lecture indépendante, écrite avec ElementTree de Python pour la comparaison, trouve les mêmes valeurs d'inscription,
de paramètres, de déclencheurs (avec la référence horaire de chaque limite), de principal et d'action dans les 204
fichiers de tâches des machines Windows 10 et Windows Server 2022 du DFIR Artifact Museum, soit 5 976 champs au
total, et la sortie CSV contient les mêmes valeurs que la sortie JSONL. Les fichiers de test synthétiques couvrent
tous les types de déclencheurs et d'actions, tous les paramètres, l'UTF-16 dans les deux ordres d'octets, l'UTF-8, le
remplissage, les éléments inconnus et les fichiers endommagés ; ElementTree refuse les fichiers endommagés, si bien
que les tests vérifient ce que Juntei en conserve.

Les fichiers `.job` du Planificateur de tâches 1.0 sont lus selon la section 2.4 de
[MS-TSCH](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-tsch/96446df7-7683-40e0-a713-b01933b93b18)
de Microsoft, avec le parseur `winjob` de plaso comme seconde référence. Une lecture indépendante, écrite pour la
comparaison avec le module `struct` de Python à partir de la seule spécification, lit tous les champs de la section de
longueur fixe, la dernière heure d'exécution, les chaînes, les données utilisateur et réservées, toutes les valeurs des
déclencheurs (avec les jours, semaines et mois de chaque type de déclencheur) et la signature de la tâche. Elle reprend
les noms `SCHED_*` de la liste des constantes d'erreur et de succès du Planificateur de tâches de Microsoft, qui
contient les mêmes 43 noms que la table de Juntei. Sur le fichier de test Windows 7 de plaso, `wintask.job`, et les 17
fichiers synthétiques au contenu `.job`, elle trouve les mêmes valeurs dans les 3 181 champs, et la sortie CSV contient
les mêmes valeurs que la sortie JSONL (792 cellules). `wintask.job` donne aussi les valeurs qu'attendent les tests de
plaso : la dernière exécution le 2013-08-24 12:42:00.112, un déclencheur quotidien à partir du 2013-07-12 15:42 sans
date de fin, le programme, les paramètres et l'auteur `Brian`. Les fichiers synthétiques couvrent les versions de
produit de Windows Vista, 7, 8, 8.1 et 10, tous les champs et types de déclencheurs, les codes d'état, la
signature de la tâche, des versions et des valeurs inconnues, des décalages hors du fichier, des chaînes plus longues
que le fichier, des nombres de déclencheurs qui dépassent la taille du fichier, 300 déclencheurs et des fichiers
tronqués. Sur 3 000 copies de ces fichiers dont des octets aléatoires ont été modifiés, insérés ou coupés, les deux
lectures concordent sur les 280 413 champs des 2 952 copies qui contiennent encore une tâche, et Juntei lit chaque copie
sans s'arrêter. Juntei lit le champ que la spécification appelle la taille du tableau des déclencheurs comme un nombre
de déclencheurs, comme Windows l'écrit et comme plaso le lit. Aucun autre fichier `.job` public sous une licence
compatible n'a été trouvé (le DFIR Artifact Museum ne contient que du XML de tâches).

## Journaux du Pare-feu Windows { #windows-firewall-logs }

`parse-file firewall` lit lui-même les journaux, d'après l'en-tête `#Fields` de chaque journal. Une lecture
indépendante écrite en Python pour la comparaison, qui ne partage aucun code avec Juntei, trouve la même valeur dans
chaque champ des 530 enregistrements des 16 journaux de test (11 660 champs), aussi bien dans la sortie CSV que dans
les sorties JSON et JSONL, et le même nombre de problèmes pour chaque enregistrement. Ces journaux sont trois journaux
écrits par Windows 11 version 26H2 sur une VM de laboratoire (le journal courant, avec une ligne `INFO-EVENTS-LOST`, et deux
fichiers `pfirewall.log.old` issus de rotations différentes, dont l'un avec un remplissage de NUL, toutes les adresses
étant remplacées), le
journal de test public de plaso dans la disposition à 17 champs, et des journaux synthétiques avec la disposition de
Windows Vista à Windows 10, d'autres ordres de champs et formats d'heure, des en-têtes répétés ou absents et des lignes
endommagées. Le journal de plaso donne les 15 entrées qu'attendent les tests de plaso, et les dix valeurs qu'ils
vérifient pour l'une d'elles : l'heure, les deux adresses et les deux ports, la taille, les indicateurs TCP et les
numéros de séquence, d'acquittement et de fenêtre. Les tests de Juntei comparent aussi chaque enregistrement des
journaux Windows 11 avec les champs de sa ligne.

## Journaux d'accès des serveurs web { #web-server-access-logs }

`parse-file web-access-logs` lit lui-même les journaux, en suivant les formats documentés du module mod_log_config
d'Apache httpd, du module de journalisation de Nginx et de l'AccessLogValve de Tomcat. Les journaux de test sont le
journal de test Apache de plaso, un journal Nginx du DFIR Artifact Museum, des journaux écrits pour les tests par Apache
httpd 2.4.71, Nginx 1.30.6 et Apache Tomcat 10.1.63 (dix journaux aux formats common et combined, `vhost_common`
d'Apache, `vhost_combined` de Debian, `main` de Nginx et formats avec des champs supplémentaires) avec les mêmes 29
requêtes, dont des attaques et les séquences d'échappement qu'écrit chaque serveur, et des fichiers synthétiques avec
des variantes rares, des lignes endommagées, des copies issues de la rotation et compressées avec gzip, et des fichiers
qui ne sont pas des journaux d'accès.

Une lecture indépendante, écrite en Python pour la comparaison, analyse chaque ligne avec des expressions régulières
construites à partir des formats documentés et décode les séquences d'échappement selon les règles de chaque serveur,
tirées de son code source. Sur les 23 journaux d'accès, soit 391 lignes, elle trouve les mêmes 11 lignes qui ne sont
pas des lignes de journal d'accès et les mêmes 18 valeurs dans chacune des 380 autres lignes (6 840 valeurs), et la
sortie CSV contient les mêmes valeurs que la sortie JSONL (9 384 cellules). Le journal de test Apache de plaso donne
les 14 entrées et les valeurs qu'attendent les tests de plaso ; Juntei conserve aussi la ligne 8, que plaso ignore avec
un avertissement, et décode le `\"` que plaso laisse tel quel.

Pour l'analyse Sigma, les requêtes de chaque fichier ont été écrites dans un journal IIS W3C avec les mêmes champs et
analysées avec `parse-file iis --sigma`. Les 20 règles de détection fournies qui s'appliquent aux deux ont donné les
mêmes 148 alertes sur les mêmes 362 requêtes. Sur 3 000 copies des fichiers de test dont des octets aléatoires ont
été modifiés, insérés ou coupés, Juntei a lu chaque fichier sans s'arrêter.

## Artefacts issus du Registre { #registry-derived-artifacts }

[ys-registry-parser](https://github.com/Yamato-Security/ys-registry-parser) est comparé à
[yarp](https://github.com/msuhanov/yarp) pour les clés et valeurs allouées, le rejeu des transactions des ruches « dirty »,
la récupération des cellules libres, le cell slack, les données au-delà des hive bins, ainsi que les enregistrements supprimés ou remplacés par le rejeu.
Les comparaisons propres aux artefacts comprennent :

- les services, les valeurs et les actions en cas d'échec provenant de ruches `SYSTEM` de Windows 7 et de Windows 11 « dirty » ;
- RecentDocs décodé avec yarp et libfwsi sur neuf ruches `NTUSER.DAT` publiques ;
- les tâches planifiées décodées de manière indépendante avec yarp sur sept ruches `SOFTWARE` publiques couvrant
  Windows 7–11, Server 2012 R2 et Server 2022 ; et
- les structures de comptes SAM comparées avec `dissect.target` sur sept ruches `SAM` publiques.

Consultez [Remerciements](../acknowledgements.md) pour la liste complète des outils de référence, des recherches sur les formats,
des spécifications et des sources de preuves publiques.

## Référentiel WMI { #wmi-repository }

Tests réalisés sur des données de Windows 7, Windows 10 22H2, Windows 11 et Windows Server 2016 et 2019.

Les 5 936 instances indexées des trois référentiels publics Windows 7 concordent avec la référence python-cim corrigée. La comparaison porte sur les espaces de noms, les classes, 24 356 valeurs de propriétés et les deux heures d’en-tête à la microseconde. Les objets intégrés sont comparés par décalage.

[Mandiant FLARE, Windows 7](https://github.com/mandiant/flare-wmi/tree/b0a5a094ff9ca7d7a1c4fc711dc00c74dec4b6b1/python-cim/tests/repos/win7) · [Sootmark WMI, python-cim](https://github.com/Sootmark/wmi/tree/68c85870619a2a081d96857ab4da584858ddf360/tests/oracle)

```bash
cargo test --locked --test wmi_repository_cli
```
