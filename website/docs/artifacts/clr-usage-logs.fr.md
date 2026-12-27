# Journaux d'utilisation du CLR .NET { #net-clr-usage-logs }

## Ce que le journal enregistre { #what-the-log-records }

Le runtime du .NET Framework 4 (le CLR) tient un petit journal texte pour chaque programme qu'il exécute, afin
qu'Auto NGen, la [tâche des images natives](https://learn.microsoft.com/en-us/dotnet/framework/tools/ngen-exe-native-image-generator#native-image-task),
puisse compiler des images natives des bibliothèques qu'utilisent les programmes. Le journal porte le nom du fichier
image du programme et se trouve dans le profil du compte qui l'a exécuté :

```text
C:\Users\analyst\AppData\Local\Microsoft\CLR_v4.0\UsageLogs\QuillSorter.exe.log
```

Ses lignes listent les contextes de liaison et les assemblys du Global Assembly Cache (GAC) que le programme a
chargés :

```text
1,"fusion","GAC",0
1,"WinRT","NotApp",1
3,"System, Version=4.0.0.0, Culture=neutral, PublicKeyToken=b77a5c561934e089","C:\WINDOWS\assembly\NativeImages_v4.0.30319_64\System\d973369fb896a5260fd1c55d1660e08d\System.ni.dll",0
2,"Microsoft.Activities.Build, Version=4.0.0.0, Culture=neutral, PublicKeyToken=31bf3856ad364e35",0
2,"C:\WINDOWS\system32\WinMetadata\Windows.Data.winmd",1
```

- **`1`** déclare un contexte de liaison et le numéro par lequel les autres lignes y font référence. Le journal d'un
  programme de bureau commence par `fusion`/`GAC` (0) et `WinRT`/`NotApp` (1).
- **`3`** est un assembly que le runtime a chargé depuis son image native, avec le chemin de l'image.
- **`2`** est un assembly chargé sans image native. Dans le contexte `WinRT`, c'est le chemin d'un fichier de
  métadonnées Windows Runtime.

Le journal porte le nom du processus, pas celui du code .NET : un programme natif qui héberge le runtime, comme
`powershell.exe`, obtient un journal à son propre nom. Le journal ne liste ni le programme lui-même, ni `mscorlib`,
ni les DLL privées chargées depuis le dossier du programme ou avec `Assembly.LoadFrom`, ni les assemblys chargés à
partir d'octets, ni les assemblys de ressources propres à une culture.

<span class="evidence-strength">Meilleure conclusion :</span> un programme .NET Framework portant ce nom de fichier
image s'est exécuté sous le compte de ce profil, et son runtime s'est arrêté normalement au moins une fois. Les lignes
listent les assemblys du GAC de l'exécution qui a écrit le fichier en dernier. Le journal ne contient ni chemin, ni
ligne de commande, ni hachage, ni heure.

## Quand le runtime écrit et supprime un journal { #when-the-runtime-writes-and-deletes-a-log }

Ces règles proviennent de tests sous Windows 11 (version 26H2, ARM64) avec le `clr.dll` 4.8.10011.0 du runtime, dans
ses builds x64, x86 et ARM64, ainsi que du code de cette build.

- **Seulement lorsque le runtime s'arrête normalement.** Le journal est écrit une seule fois, lorsque `Main` se
  termine ou que le programme appelle `Environment.Exit`. Un programme qui se termine par une exception non gérée ou
  par `Environment.FailFast`, ou que l'on tue, n'écrit aucun journal, et le journal d'un programme en cours
  d'exécution n'apparaît qu'à sa fermeture.
- **Au plus une fois toutes les 24 heures.** Au démarrage, puis de nouveau avant d'écrire, le runtime lit l'heure de
  dernière écriture du journal existant. Si le journal a été écrit moins de 24 heures auparavant, l'exécution le
  laisse inchangé.
- **Le fichier entier est remplacé.** Une exécution ultérieure écrit un nouveau journal par-dessus l'ancien. Le
  fichier conserve son heure de création, et les lignes sont uniquement celles de la dernière exécution.
- **Rien au-delà de 32 Kio.** Les lignes sont conservées dans une mémoire tampon de 32 Kio. Une exécution dont les
  lignes n'y tiennent pas n'écrit aucun journal. Lors des tests, un programme qui a chargé 440 assemblys du GAC a écrit
  un journal de 28 985 octets, et un programme qui en a chargé 500 n'en a écrit aucun.
- **Seulement avec une valeur de registre sur cette build.** La build testée n'écrit de journaux que si la valeur
  DWORD `AllowPotentiallyInsecureAutoNgenBehaviors` vaut 1 dans `HKLM\SOFTWARE\Microsoft\.NETFramework`
  (`HKLM\SOFTWARE\WOW6432Node\Microsoft\.NETFramework` pour les programmes 32 bits). Sans elle, aucun journal n'a été
  écrit. Des recherches publiques de 2021 décrivent des journaux sur des ordinateurs aux paramètres par défaut : les
  builds antérieures les écrivaient donc sans cette valeur. Les journaux écrits avant une mise à jour restent jusqu'à
  leur suppression. Le moment à partir duquel le runtime a exigé cette valeur n'a pas été testé.
- **Autres paramètres.** Le paramètre du runtime `NGenAssemblyUsageLog` (une valeur de chaîne dans
  `HKLM\SOFTWARE\Microsoft\.NETFramework` ou `HKCU\SOFTWARE\Microsoft\.NETFramework`, ou la variable d'environnement
  `COMPlus_NGenAssemblyUsageLog`) remplace le dossier du profil : avec `C:\Temp\ulog`, le journal a été écrit dans
  `C:\Temp\ulog\Microsoft\CLR_v4.0\UsageLogs`. Selon des recherches publiques, un dossier qui n'existe pas empêche
  toute écriture de journal. D'après le code du runtime, la valeur de stratégie `OptimizeUsedBinaries` à 0 dans
  `HKLM\SOFTWARE\Microsoft\.NETFramework\NGen\Policy\v4.0` et le paramètre du runtime `UseLegacyJit` à 1 désactivent
  aussi la journalisation (non testé).
- **Suppression après 30 jours.** D'après le code de `NGenTask.exe`, que lancent les tâches planifiées
  `.NET Framework NGEN v4.0.30319`, la tâche lit les journaux puis supprime ceux dont l'heure de dernière écriture
  remonte à plus de 30 jours, ou à plus que le nombre de jours de la valeur de stratégie `MinDaysInDisuse` sous
  `HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\SpaceManagement`. Elle traite soit le profil du compte sous
  lequel elle s'exécute, soit tous les profils de l'ordinateur. Ce point n'a pas été testé. Un journal plus ancien
  subsiste lorsque la tâche n'a pas traité son profil.

## Emplacement et collecte { #location-and-collection }

```text
C:\Users\<user>\AppData\Local\Microsoft\CLR_v4.0\UsageLogs\<program>.log
C:\Users\<user>\AppData\Local\Microsoft\CLR_v4.0_32\UsageLogs\<program>.log
C:\Users\<user>\AppData\Local\Microsoft\CLR_v4.0_ARM64\UsageLogs\<program>.log
C:\Users\<user>\AppData\Local\Packages\<package>\AC\Microsoft\CLR_v4.0\UsageLogs\<program>.log
C:\Windows\System32\config\systemprofile\AppData\Local\Microsoft\CLR_v4.0\UsageLogs\<program>.log
C:\Windows\SysWOW64\config\systemprofile\AppData\Local\Microsoft\CLR_v4.0_32\UsageLogs\<program>.log
C:\Windows\ServiceProfiles\LocalService\AppData\Local\Microsoft\CLR_v4.0\UsageLogs\<program>.log
C:\Windows\ServiceProfiles\NetworkService\AppData\Local\Microsoft\CLR_v4.0_32\UsageLogs\<program>.log
```

Le runtime écrit sous le dossier `LOCALAPPDATA` du processus : le profil est donc celui du compte sous lequel le
programme s'est exécuté. Le dossier indique le runtime : `CLR_v4.0` pour x64, `CLR_v4.0_32` pour x86 et
`CLR_v4.0_ARM64` pour ARM64. Sous Windows ARM64, un programme AnyCPU ou x64 s'est exécuté en émulation dans le
runtime x64 et a écrit dans `CLR_v4.0`, tandis que Windows PowerShell en ARM64 natif a écrit dans
`CLR_v4.0_ARM64`. Un programme 32 bits exécuté en tant que SYSTEM écrit dans la copie `SysWOW64` du profil système,
car Windows redirige ses accès aux fichiers. Les applications empaquetées conservent leurs journaux sous le dossier
`AC` de leur package (non testé).

Collectez les dossiers `AppData\Local\Microsoft\CLR_*` de chaque profil, y compris le profil système et les profils
de service. L'entrée par répertoire et `auto-parse` lisent chaque fichier `.log` d'un dossier `UsageLogs` situé dans
un dossier `CLR_*`, quels que soient le profil ou le dossier où il se trouve. `ngen.log`, à côté de `UsageLogs`, est
le journal propre de la tâche NGen et n'est pas lu.

## Lire les heures { #reading-the-times }

Le journal ne contient aucune heure, et Juntei n'en prend aucune dans le système de fichiers. Lisez les heures du
fichier journal dans `$MFT` (`parse-ntfs mft`) et dans le journal USN (`parse-ntfs usn-journal`) :

- **Heure de création :** le premier arrêt normal journalisé pour ce nom de programme dans ce dossier. Si le journal a
  été supprimé puis écrit de nouveau, par exemple après sa suppression par la tâche NGen, c'est la première exécution
  qui a suivi.
- **Heure de dernière modification :** l'exécution qui a écrit les lignes actuelles, au moins 24 heures après
  l'écriture précédente.
- **Exécutions intermédiaires :** les exécutions dans les 24 heures suivant une écriture, celles qui se sont
  terminées anormalement et celles qui ont chargé trop d'assemblys ne laissent aucune trace dans le fichier. Des heures
  de création et de modification à moins d'une seconde d'écart signifient qu'une seule exécution journalisée a écrit
  le fichier.
- **L'heure est celle de la fin de l'exécution.** Le runtime écrit le journal à l'arrêt du programme : le programme a
  donc démarré plus tôt, quelques secondes ou plusieurs jours avant.
- **Les enregistrements du journal USN** du fichier montrent quand il a été créé et réécrit, tant que le journal les
  conserve, y compris des écritures que ses heures actuelles ne montrent plus.

L'heure d'accès n'est pas une heure d'exécution.

## Précautions d'analyse { #analyst-cautions }

- **Le nom n'est qu'un nom de fichier image.** Une copie renommée obtient un journal sous son nouveau nom, et des
  programmes de même nom situés dans des dossiers différents partagent un seul journal. Le journal ne donne ni chemin
  ni hachage.
- **Le profil désigne le compte, pas la personne.** Les services et les tâches planifiées qui s'exécutent en tant que
  SYSTEM, LocalService ou NetworkService écrivent dans les profils de ces comptes. Un programme lancé sous un autre
  utilisateur écrit dans le profil de cet utilisateur.
- **L'absence de journal ne prouve pas grand-chose.** Le programme n'utilise peut-être pas le .NET Framework, a pu
  être tué ou planter, s'exécuter dans les 24 heures suivant une exécution journalisée antérieure, charger trop
  d'assemblys ou s'exécuter sur une build qui n'écrit de journaux qu'avec
  `AllowPotentiallyInsecureAutoNgenBehaviors`. La tâche NGen, un utilisateur ou un outil de nettoyage a pu supprimer le
  journal, et les paramètres du runtime décrits plus haut peuvent désactiver la journalisation.
- **Les lignes proviennent de la dernière exécution journalisée.** Des exécutions antérieures ont pu charger d'autres
  assemblys.
- **Les programmes de Windows écrivent aussi des journaux.** Les journaux des programmes et hôtes .NET fournis avec
  Windows, comme `powershell.exe.log`, sont courants.
- **Les journaux peuvent être modifiés.** Chacun est un fichier texte situé dans le profil même du compte.

## Analyser avec Juntei { #parse-with-juntei }

```text
Usage: juntei parse-file clr-usage-logs <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find CLR usage logs
  -f, --file <FILE>      Parse one log

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json or jsonl
  -C, --clobber             Overwrite an existing output
```

```bash
juntei parse-file clr-usage-logs -d evidence/ -o clr-usage-logs.csv
juntei parse-file clr-usage-logs -d evidence/ -t jsonl | jq 'select(.User == "SYSTEM")'
juntei parse-file clr-usage-logs -f Users/analyst/AppData/Local/Microsoft/CLR_v4.0/UsageLogs/powershell.exe.log -t json
```

CSV est le format de fichier par défaut. Avec `-t csv`, `-t json` ou `-t jsonl` sans `-o`, les enregistrements sont
écrits sur stdout. Sans aucune de ces options, seul un résumé s'affiche : les journaux, les lignes d'assembly, les
dossiers de runtime, les utilisateurs et les programmes. Ajoutez `-C` pour écraser une sortie existante. La sortie
n'est jamais écrite par-dessus l'un des fichiers d'entrée, même avec `-C`.

Juntei écrit un enregistrement par journal, dans l'ordre des chemins. Un journal est un enregistrement de l'exécution
qui l'a écrit en dernier : le nom du fichier donne le programme, et les dossiers donnent l'utilisateur et le runtime.
Ses lignes deviennent des listes. Un enregistrement par ligne répéterait le programme et l'utilisateur sur chaque
ligne de sortie et ferait passer un programme qui charge de nombreux assemblys pour de nombreux événements.

Avec `-f`, n'importe quel fichier est lu comme un journal d'utilisation. L'utilisateur est déduit des dossiers situés
au-dessus du fichier dans son chemin absolu : un journal donné avec `-f` conserve donc son utilisateur. Les dommages
n'interrompent pas l'exécution : un fichier vide, un fichier rempli d'octets NUL, une dernière ligne coupée, un
remplissage de NUL, du texte UTF-16 ou une marque d'ordre des octets (que le runtime n'écrit pas), des fins de ligne
LF, des octets qui ne sont pas de l'UTF-8, des types de ligne inconnus, des lignes mal formées et des références à des
contextes non déclarés conservent ce qui a pu être lu, et `Problems` indique ce qui n'allait pas. Un fichier est lu
jusqu'à 1 Mio.

## Champs de sortie { #output-fields }

| Champ | Interprétation |
|---|---|
| `ExecutableName` | Le nom du fichier journal sans `.log` : le nom de fichier image du programme, comme `powershell.exe`. |
| `User` | Le compte dont le profil contient le journal : le nom du dossier sous `Users` ou `ServiceProfiles`, ou `SYSTEM` pour le profil système (`SYSTEM (SysWOW64)` pour sa copie 32 bits). Vide lorsque le journal ne se trouve pas sous le dossier `AppData\Local` d'un profil. |
| `UserSource` | `ProfilePath` lorsque `User` a été lu dans les dossiers, vide sinon. |
| `Package` | Le dossier du package pour le journal d'une application empaquetée (`Packages\<package>\AC`). |
| `Architecture` | `x64`, `x86` ou `ARM64` : le runtime qui écrit dans le dossier. |
| `RuntimeFolder` | `CLR_v4.0`, `CLR_v4.0_32`, `CLR_v4.0_ARM64` ou un autre nom de dossier `CLR_`. |
| `AssemblyCount` | Le nombre de lignes d'assembly (`2` et `3`). |
| `NativeImageCount` | Le nombre d'assemblys chargés depuis des images natives (lignes `3`). |
| `AssemblyNames` | Les noms simples des assemblys (ou le nom d'un fichier de métadonnées), dans l'ordre du journal. |
| `Assemblies` | Les noms complets des assemblys (ou les chemins des fichiers de métadonnées), tels qu'ils sont écrits. |
| `NativeImages` | Les chemins des images natives des lignes `3`. |
| `Contexts` | Les contextes de liaison : `0: fusion, GAC; 1: WinRT, NotApp`. |
| `SourceFile` | Le journal, relatif au répertoire d'entrée. |
| `Problems` | Un fichier vide ou endommagé, un autre encodage, une ligne mal formée, un contexte non déclaré ou des images natives d'une autre architecture que celle du dossier. Ne les masquez pas. |

Le CSV joint les listes avec `; `. En JSON et JSONL, `AssemblyNames`, `NativeImages` et `Problems` sont des listes de
chaînes, `Assemblies` est une liste d'objets avec `Line`, `Assembly`, `Name`, `Version`, `Culture`,
`PublicKeyToken`, `NativeImage` et `Context` (le numéro du contexte), et `Contexts` est une liste d'objets avec
`Line`, `ID`, `Binder` et `Scope`. Les valeurs vides valent `null`.

## Comportement dans la chronologie { #timeline-behavior }

`auto-parse` enregistre les données dans `ProcessExecution/CLRUsageLogs.csv` (ou `.json`/`.jsonl`) et les ajoute à
la chronologie combinée `-j`. `super-timeline` n'en tire aucun événement, car les journaux ne contiennent aucune
heure ; les enregistrements restent dans les entrées analysées. Pour placer un journal sur une chronologie, utilisez
les enregistrements `$MFT` et du journal USN de son fichier.

## Stratégie d'investigation { #investigation-strategy }

1. Listez les programmes par utilisateur, et recherchez les noms qui ne sont pas des programmes .NET de Windows ou qui
   se sont exécutés sous un compte inattendu.
2. Lisez les noms d'assembly : ils montrent quelles bibliothèques .NET un programme a utilisées, comme
   `System.Management.Automation` (le moteur PowerShell), `System.DirectoryServices` ou `System.Net.Http`.
3. Trouvez les heures de création et de modification de chaque journal et ses enregistrements du journal USN avec
   `parse-ntfs mft` et `parse-ntfs usn-journal`.
4. Comparez les noms avec [Prefetch](prefetch.md), [Amcache](amcache.md), [BAM](bam.md) et les événements de création
   de processus (Security 4688 ou Sysmon 1) pour trouver le chemin du programme et d'autres heures d'exécution.

## Versions testées { #tested-versions }

Les tests utilisent des journaux que le runtime a écrits sur une VM de laboratoire Windows 11 version 26H2 (build
26300, ARM64) avec `clr.dll` 4.8.10011.0, pour de petits programmes de test aux noms inventés et pour Windows
PowerShell. Les programmes ont été lancés depuis une session WinRM, depuis la session de l'utilisateur connecté,
depuis un partage réseau et depuis `%TEMP%`, en tant que SYSTEM, LocalService et NetworkService, et dans les runtimes
x64, x86 et ARM64. Ils se sont terminés normalement et anormalement, ont été relancés moins de 24 heures et plus de
24 heures après, et ont chargé de 3 à plus de 500 assemblys du GAC. Des journaux synthétiques couvrent des fichiers
endommagés ou convertis et le dossier d'une application empaquetée. Un lecteur Python distinct donne la même valeur
dans chaque champ de chaque journal. Voir [Validation](../resources/validation.md#net-clr-usage-logs).

## Plus de détails { #further-details }

- [Prefetch](prefetch.md), [Amcache](amcache.md) et [BAM](bam.md) : d'autres traces d'exécution de programmes
- [Table de fichiers principale ($MFT)](mft.md) et [Journal USN](usn-journal.md) : les heures des fichiers journaux
- [Microsoft : Ngen.exe et la tâche des images natives](https://learn.microsoft.com/en-us/dotnet/framework/tools/ngen-exe-native-image-generator#native-image-task)
- [bohops : Investigating .NET CLR Usage Log Tampering Techniques For EDR Evasion](https://bohops.com/2021/03/16/investigating-net-clr-usage-log-tampering-techniques-for-edr-evasion/)
