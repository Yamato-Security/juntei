# Analyse des stratégies de groupe { #group-policy-analysis }

Les attaquants qui contrôlent un domaine se servent souvent de la stratégie de groupe pour atteindre tous les
ordinateurs à la fois : une tâche planifiée immédiate, un script de démarrage ou un nouvel administrateur local placé
dans un GPO s'exécute, à la prochaine actualisation de la stratégie, sur chaque ordinateur auquel le GPO s'applique.
`juntei gpo-analysis` reconstruit la stratégie de groupe hors ligne à partir du `ntds.dit` d'un contrôleur de domaine,
avec SYSVOL et les ordinateurs collectés lorsque vous en disposez, afin de répondre aux questions suivantes :

- quels GPO existent, lesquels ont changé, quand chaque paramètre a changé et sur quel contrôleur de domaine ;
- ce qu'ils font (tâches planifiées, scripts, groupes locaux, services, valeurs du Registre, droits utilisateur) ;
- où ils sont liés, et qui peut les modifier ;
- à qui ils s'appliquent, et ce que chaque ordinateur collecté indique avoir appliqué ;
- ce qui existe dans une source mais pas dans une autre (un GPO présent uniquement dans SYSVOL, un lien vers un GPO
  manquant, un GPO présent uniquement dans les journaux de transactions d'une base de données « dirty »).

Le [guide des stratégies de groupe](../artifacts/group-policy-ad.md) explique les preuves, chaque table et le degré de
confiance que mérite chaque valeur.

## Utilisation { #usage }

```text
Version: 1.3.1 (IIS Armageddon Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei gpo-analysis -f <NTDS.DIT> -o <DIR> [OPTIONS]

Input:
  -d, --directory <DIR>  Evidence directory: its ntds.dit databases, SYSVOL and collected computers are used
  -f, --file <FILE>      File path to one ntds.dit (the transaction logs beside it are searched as well)
      --sysvol <DIR>     SYSVOL: a Policies folder, the SYSVOL folder or a collection holding it
      --hosts <DIR>      Collected computers whose registry and Group Policy cache confirm what applied
      --no-log-replay    Read ntds.dit without replaying logs. Still search the logs for GPO GUIDs

Output:
  -o, --output <DIR>        Directory to save the tables in
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl
  -C, --clobber             Overwrite files when saving
      --affected-limit <N>  Save at most this many Affected rows per GPO (the counts in GPOs stay complete)
      --no-affected         Leave out the Affected table (the counts in GPOs stay complete)

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

## Exemples { #examples }

```bash
# A domain controller's database alone
juntei gpo-analysis -f DC01/C/Windows/NTDS/ntds.dit -o gpo

# With SYSVOL and the collected computers
juntei gpo-analysis -f DC01/C/Windows/NTDS/ntds.dit --sysvol DC01/C/Windows/SYSVOL --hosts collection/ -o gpo

# A collection: the databases, SYSVOL and the computers are found in it
juntei gpo-analysis -d collection/ -o gpo -t jsonl

# A large domain: keep every count, save at most 1,000 Affected rows per GPO
juntei gpo-analysis -f ntds.dit -o gpo --affected-limit 1000
```

## Entrées { #inputs }

- `-f` lit un seul fichier `ntds.dit` et recherche ses journaux de transactions et son point de contrôle.
- `-d` lit chaque `ntds.dit` du répertoire (un sous-dossier de la sortie par base de données lorsqu'il y en a
  plusieurs), les dossiers de GPO de SYSVOL (`Policies\{GUID}`, y compris sous `SYSVOL_DFSR`) et chaque ordinateur
  collecté, trouvés de la même manière que `auto-parse` les trouve.
- `--sysvol` désigne SYSVOL lorsqu'il se trouve ailleurs : un dossier `Policies`, le dossier `SYSVOL` ou une
  collecte qui le contient. Les copies présentes dans les dossiers privés de la réplication DFS (`DfsrPrivate`) sont
  lues et étiquetées comme telles.
- `--hosts` désigne une collecte d'ordinateurs. Juntei lit la ruche `SOFTWARE` de chaque ordinateur, le
  `NTUSER.DAT` de ses utilisateurs, son cache de stratégie de groupe et sa stratégie locale (`System32\GroupPolicy`),
  en rejouant les journaux de transactions des ruches.

`auto-parse` suit le chemin SYSVOL inscrit dans `Netlogon\Parameters\SysVol` même si `ntds.dit` et SYSVOL se trouvent sur des lecteurs différents. Sélectionnez le dossier qui contient les volumes du contrôleur de domaine. `gpo-analysis -d` répertorie les autres copies dans `Files` et `Settings` et explique les exclusions dans `Problems`. Pour comparer une paire précise, combinez `-f` et `--sysvol`.

Les fichiers de stratégie et l'état de la stratégie de groupe des ordinateurs sont lus avec les parseurs de
`parse-file group-policy` et `parse-registry group-policy` ; consultez le
[guide des fichiers de stratégie de groupe et de l'état des stratégies dans le registre](../artifacts/group-policy.md).

Rien n'est déchiffré : les hachages de mots de passe et la clé de chiffrement de la base de données ne sont jamais
lus, et un `cpassword` des préférences de stratégie de groupe (Group Policy Preferences, GPP) est signalé comme
présent, sans sa valeur. Les entrées sont uniquement lues, et le répertoire de sortie doit se trouver en dehors
d'elles.

## Tables de sortie { #output-tables }

Chaque exécution écrit les mêmes 13 tables, `GPO-<Table>.csv` (ou `.json` ou `.jsonl`), même lorsque l'une d'elles
est vide (seule la table Affected peut être omise sur demande) :

| Table | Une ligne par |
|---|---|
| `GPOs` | GPO : statut, versions, extensions, filtre WMI, propriétaire, heures de la dernière modification de chaque attribut important, liens, nombre de comptes auxquels il s'applique, comparaisons avec SYSVOL et avec les hôtes, étiquettes |
| `Links` | Entrée `gPLink` d'un domaine, d'une OU ou d'un site : ordre des liens, activé, appliqué (enforced), blocage de l'héritage, application ou non par le client et dernière modification des liens du conteneur |
| `Permissions` | Entrée de la DACL d'un GPO, et son propriétaire : Appliquer la stratégie de groupe (Apply Group Policy), Lecture, les droits qui permettent de modifier le GPO et les éditeurs qui ne sont pas ceux par défaut |
| `WMIFilters` | Filtre WMI : nom, auteur, requêtes, heures, GPO qui l'utilisent |
| `Affected` | Moitié de GPO et utilisateur ou ordinateur auquel elle s'applique (ou qu'une entrée de refus exclut), avec le lien, la chaîne de groupes qui l'accorde, l'estimation du filtre WMI et la confirmation par l'hôte |
| `Changes` | Attribut d'un GPO, d'un conteneur qui le lie (`gPLink`, `gPOptions`) ou d'un filtre WMI, tiré des métadonnées de réplication : date de sa dernière modification, sa version et le contrôleur de domaine d'origine |
| `Settings` | Enregistrement de `parse-file group-policy` pour un dossier de GPO de SYSVOL, du cache de stratégie de groupe d'un ordinateur ou de la stratégie locale, avec le nom du GPO et des étiquettes |
| `Files` | Fichier de ces dossiers, avec sa taille, ses heures telles que trouvées et son SHA-256 |
| `AppliedOnHosts` | GPO qu'un ordinateur collecté indique comme appliqué ou refusé, pour l'ordinateur ou pour un utilisateur |
| `Orphans` | GUID de GPO trouvé dans une source mais absent d'une autre |
| `TransactionLogs` | Fichier du jeu de journaux de transactions situé à côté de la base de données |
| `TransactionLogHits` | GUID de GPO trouvé dans un journal de transactions |
| `Problems` | Problème rencontré : état de la base de données, journaux manquants, enregistrements endommagés, fichiers illisibles |

## Méthode d'investigation { #investigation-workflow }

1. Lisez d'abord `GPO-Problems`. Une base de données dans l'état « dirty shutdown » peut ne pas contenir ses
   modifications les plus récentes : consultez [Une base de données « dirty »](#a-dirty-database).
2. Dans `GPOs`, triez sur `Created`, `Changed` et les colonnes `*Changed` pour trouver les GPO nouveaux et
   récemment modifiés. Lisez `Tags` : `VersionMismatch`, `UnexpectedEditor`, `UnregisteredExtension`,
   `VersionZeroWithSettings`, `InTransactionLog` et `NoSysvolFolder` méritent un examen.
3. Dans `Changes`, suivez les attributs importants (`gPLink` d'un conteneur, `versionNumber`,
   `nTSecurityDescriptor`, `gPCMachineExtensionNames`) avec le contrôleur de domaine sur lequel chaque
   modification a été faite.
4. Dans `Permissions`, cherchez les lignes `UnexpectedEditor` : des comptes qui peuvent modifier un GPO sans faire
   partie des éditeurs par défaut.
5. Dans `Settings`, filtrez sur les étiquettes `ImmediateTask`, `ScheduledTask`, `Script`,
   `LocalAdminChange`, `cpassword`, `UserRight`, `Autostart` et `DefenderPolicy`, et comparez
   `Changed` avec les heures de `Changes`.
6. Dans `Orphans` et `TransactionLogHits`, cherchez les GPO que seuls SYSVOL, un ordinateur ou les journaux de
   transactions connaissent.
7. Dans `Affected`, voyez à qui un GPO s'applique, puis confirmez-le avec `HostEvidence` et
   `AppliedOnHosts`, ainsi qu'avec les journaux d'événements de stratégie de groupe des ordinateurs (analysés avec
   [Hayabusa](https://github.com/Yamato-Security/hayabusa)).
8. Construisez une [chronologie globale](super-timeline.md) pour situer la création des GPO, les modifications de
   liens et les modifications d'éléments de préférences parmi les autres preuves.

## Limites d'interprétation { #interpretation-limits }

- L'appartenance aux groupes, l'état des comptes et les liens correspondent à la copie de la base de données, et non
  au moment où un GPO a été appliqué.
- Les métadonnées de réplication ne donnent que la dernière modification de chaque attribut, avec sa version (le
  nombre de fois où il a changé).
- Les sites des ordinateurs ne sont pas enregistrés dans la partition de domaine : les liens de site sont listés
  mais pas résolus, de sorte qu'un GPO lié à un site n'a aucune ligne `Affected`.
- Le traitement par bouclage n'est pas résolu. Un paramètre de bouclage reçoit l'étiquette `Loopback` dans
  `Settings`.
- Les filtres WMI ne sont estimés à partir de l'objet ordinateur que pour des requêtes simples sur
  `Win32_OperatingSystem` et `Win32_ComputerSystem` ; le résultat le précise, et les utilisateurs obtiennent
  `Unknown`. Une estimation `Fail` conserve sa ligne.
- Le filtrage de sécurité modélise le compte, ses groupes (imbriqués, le groupe principal), Everyone,
  Authenticated Users et, pour les contrôleurs de domaine, ENTERPRISE DOMAIN CONTROLLERS et les groupes BUILTIN du
  domaine. Les SID propres à la session de connexion (INTERACTIVE, NETWORK, This Organization) ne sont pas modélisés.
- Les clients ne traitent normalement que les extensions côté client que nomment les listes d'extensions du GPO dans
  AD ; un GPO dont le dossier SYSVOL contient des paramètres pour une extension non listée ne s'est peut-être jamais
  exécuté. Les preuves des hôtes et les journaux d'événements de stratégie de groupe permettent de trancher.
- Un contrôleur de domaine qui est aussi catalogue global contient en outre des copies en lecture seule des autres
  domaines de la forêt, avec seulement les attributs du jeu d'attributs partiel. Leurs GPO, conteneurs et liens sont
  listés avec `PartialReplica` défini, mais ils ne sont comparés ni avec SYSVOL ni avec les ordinateurs, et leurs
  utilisateurs et ordinateurs ne sont pas résolus. Analysez chaque domaine avec la base de données de l'un de ses
  propres contrôleurs de domaine.
- Chaque domaine a ses propres Default Domain Policy et Default Domain Controllers Policy, avec les mêmes GUID dans
  tous les domaines ; les dossiers de GPO et les entrées des ordinateurs sont donc associés par domaine et par GUID.
  `SYSVOL\domain\Policies` est rattaché au domaine du contrôleur de domaine lui-même ;
  `SYSVOL\<domain>\Policies` et le `sysvol\<domain>\Policies` du cache nomment le domaine. L'entrée d'un ordinateur
  tire son domaine du `DSPath` du GPO, de son chemin SYSVOL ou de son lien, sinon du DN de l'ordinateur lui-même.
  Les entrées des domaines que la base de données ne contient pas entièrement sont listées dans `AppliedOnHosts`
  comme `Other domain (not analyzed)` ; elles ne sont pas comptées et ne sont pas considérées comme orphelines.

## Une base de données « dirty » { #a-dirty-database }

Les dernières modifications de stratégie de groupe peuvent ne figurer que dans les journaux. Juntei examine d’abord les dossiers indiqués par le Registre du contrôleur de domaine (`NTDS\Parameters`), puis celui de `ntds.dit` (généralement `Windows\NTDS`). Si aucune configuration du Registre ne correspond à la base, il peut aussi utiliser `Windows\Logs`. Il les rejoue en mémoire sans modifier les preuves. Si la relecture est risquée ou si vous utilisez `--no-log-replay`, Juntei lit les pages d’origine. Il recherche toujours les GUID des GPO dans les journaux. Un GUID seul ne prouve pas la validation d’une transaction.

Pour obtenir une copie cohérente, récupérez une copie du dossier entier sur un ordinateur Windows. N'exécutez jamais
ces commandes sur les preuves originales :

```bat
:: a copy of the NTDS folder: ntds.dit, every edb*.log and edb.chk
esentutl /mh C:\Case\NTDS\ntds.dit
esentutl /r edb /l C:\Case\NTDS /s C:\Case\NTDS /d C:\Case\NTDS
esentutl /mh C:\Case\NTDS\ntds.dit
```

Le second vidage de l'en-tête doit indiquer `State: Clean Shutdown`. Exécutez ensuite `gpo-analysis` sur la copie
récupérée. Si les journaux n'ont pas été collectés, les modifications qu'ils étaient seuls à contenir sont perdues
pour cette méthode.

## Dans auto-parse et super-timeline { #in-auto-parse-and-super-timeline }

[`auto-parse`](auto-parse.md) exécute `gpo-analysis` sur chaque ordinateur collecté qui contient un
`ntds.dit`, avec `--hosts` défini sur l'ensemble des preuves, de sorte que chaque ordinateur collecté confirme ce qui
a été appliqué. Les tables se trouvent dans `LateralMovement` sous la forme `GPO-<Table>.csv` (JSON dans
`LateralMovement/GPO/`), avec `GPO-logs.txt`. [`super-timeline`](super-timeline.md) étiquette la création et la
modification des GPO et des filtres WMI ainsi que la dernière modification de chaque attribut. Les modifications de
préférences et le traitement de la stratégie de groupe de chaque ordinateur proviennent des fichiers de stratégie de
groupe et de l'état des stratégies dans le registre, que `auto-parse` analyse également pour chaque ordinateur.
