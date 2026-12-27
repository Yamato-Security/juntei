# Onglets du Bloc-notes { #notepad-tabs }

## Ce que les fichiers enregistrent { #what-the-files-record }

Le Bloc-notes de Windows 11, l'application du Microsoft Store, rouvre les onglets qu'il avait lors de sa dernière
fermeture, texte non enregistré compris. Il conserve cette session dans deux dossiers de son dossier de package :

- **`TabState`** : un fichier `<GUID>.bin` par onglet. Un onglet ouvert depuis un fichier contient le chemin du
  fichier, sa taille et sa date de dernière écriture telles que le Bloc-notes les a lues ou enregistrées, son encodage
  et ses fins de ligne. Chaque onglet contient la sélection, les paramètres (retour automatique à la ligne, lecture de
  droite à gauche, caractères de contrôle Unicode et, dans les versions qui prennent en charge Markdown, la mise en
  forme) et le texte. Tant que le Bloc-notes s'exécute, chaque modification est ajoutée après le texte sous forme de
  bloc de modification : sa position de départ, le nombre de caractères supprimés et les caractères saisis ou collés.
  À la fermeture, le Bloc-notes écrit le texte modifié par-dessus l'ancien et abandonne les blocs. À côté d'un fichier
  d'onglet, le Bloc-notes peut conserver deux petits fichiers d'état (`<GUID>.0.bin` et `<GUID>.1.bin`) qui contiennent
  une sélection et des paramètres plus récents pour cet onglet.
- **`WindowState`** : deux copies par fenêtre, `<GUID>.0.bin` et `<GUID>.1.bin`. Chacune liste les onglets de la
  fenêtre dans l'ordre, par leurs identifiants, ainsi que l'onglet actif, la position et la taille de la fenêtre. Le
  Bloc-notes écrit les copies à tour de rôle : la plus ancienne a donc une modification de retard et peut encore lister
  un onglet qui vient d'être fermé.

Le Bloc-notes ne conserve le texte non enregistré nulle part ailleurs : une note saisie dans un onglet sans titre, ou
des modifications d'un fichier qui n'ont jamais été enregistrées, ne se trouvent que dans ces fichiers. Chaque partie
des fichiers se termine par une somme de contrôle CRC32.

<span class="evidence-strength">Meilleure conclusion :</span> lorsque le Bloc-notes a écrit sa session pour la
dernière fois, le Bloc-notes de cet utilisateur avait ces onglets ouverts avec ce texte, et ces fichiers y étaient
ouverts. Les fichiers n'indiquent ni quand un onglet a été ouvert, ni quand le texte a été saisi.

## Emplacement et collecte { #location-and-collection }

```text
C:\Users\<user>\AppData\Local\Packages\Microsoft.WindowsNotepad_8wekyb3d8bbwe\LocalState\TabState\
C:\Users\<user>\AppData\Local\Packages\Microsoft.WindowsNotepad_8wekyb3d8bbwe\LocalState\WindowState\
```

Collectez les deux dossiers de chaque profil. L'entrée par répertoire et `auto-parse` lisent tous les fichiers nommés
d'après un GUID (`<GUID>.bin`, `<GUID>.0.bin` et `<GUID>.1.bin`) dans un dossier nommé `TabState` ou `WindowState`, et
lisent ensemble les deux dossiers situés sous un même dossier `LocalState`. L'utilisateur est le dossier de profil dans
lequel se trouve le dossier de package.

Quand un onglet est fermé, le Bloc-notes supprime ses fichiers, après avoir demandé s'il faut enregistrer le texte non
enregistré. Le fichier d'un onglet fermé peut subsister comme fichier supprimé dans le `$MFT`, le journal USN ou
l'espace non alloué, et la copie WindowState la plus ancienne peut encore le citer. Les paramètres du Bloc-notes se
trouvent dans le fichier `Settings\settings.dat` du package, que cette commande ne lit pas. Le Bloc-notes classique de
Windows 10 et des versions antérieures ne conserve aucune session, et d'autres éditeurs comme Notepad++ conservent la
leur ailleurs.

## Précautions d'analyse { #analyst-cautions }

- **Seule la dernière session.** Le texte enregistré, abandonné ou fermé a disparu de ces fichiers, tout comme les
  modifications que le Bloc-notes a intégrées au texte lors de sa dernière fermeture. Lors des tests, les blocs de
  modification ne figuraient dans les fichiers que pendant l'exécution du Bloc-notes : des fichiers collectés sur un
  ordinateur en fonctionnement peuvent donc en contenir. Juntei les rejoue, si bien que `Text` correspond à ce que
  l'onglet affichait.
- **L'onglet d'un fichier enregistré sans modifications ne contient aucun texte.** Les versions récentes du Bloc-notes
  ne conservent ni texte, ni taille, ni date pour un tel onglet : le texte se trouve dans le fichier. Les versions de 2024
  conservaient le texte, ainsi qu'un SHA-256 du fichier. Pour un onglet avec des modifications non enregistrées, `Text`
  contient les modifications, et le fichier sur disque peut être différent.
- **`FileModified` est la date du fichier, pas celle de l'utilisateur.** Il s'agit de la date de dernière écriture du
  fichier au moment où le Bloc-notes l'a lu ou enregistré pour la dernière fois, à 100 nanosecondes près ; le Bloc-notes
  la conserve pour remarquer quand le fichier change sur le disque. Les versions récentes ne la conservent que tant que
  l'onglet a des modifications non enregistrées. Si la date de dernière écriture du fichier dans le `$MFT` est
  différente, le fichier a changé après que le Bloc-notes l'a lu.
- **Le texte supprimé est une reconstitution.** `DeletedText` liste dans l'ordre les caractères retirés par les blocs
  de modification : une série d'appuis sur Retour arrière ou Suppr forme une entrée, et un texte sélectionné puis
  remplacé par une saisie en forme une autre. La liste contient chaque faute de frappe et ne couvre que les
  modifications faites depuis la dernière fermeture du Bloc-notes. Les onglets Markdown n'ont pas de blocs de
  modification : le Bloc-notes réécrit tout leur texte.
- **Sauts de ligne et positions.** Le Bloc-notes conserve les sauts de ligne sous forme de CR dans l'onglet ; Juntei
  les affiche en LF. Les fins de ligne du fichier lui-même figurent dans `LineEndings`. Les sélections comptent des
  unités de code UTF-16, un saut de ligne comptant pour une. Lors des tests, `LineEndings` valait CRLF pour un
  fichier dont les sauts de ligne étaient uniquement des CR.
- **La fenêtre peut avoir une modification de retard.** La copie WindowState courante est la plus récente qui soit
  complète et qui passe son contrôle CRC32. Un onglet qu'aucune fenêtre ne liste n'a pas de position ; vérifiez que tous
  les fichiers WindowState ont été collectés.
- **Les dommages conservent ce qui peut être lu.** Un fichier d'onglet tronqué ou qui échoue à un contrôle CRC32
  conserve les valeurs lues avant les dommages, et `Problems` indique ce qui ne va pas. Un bloc de modification
  endommagé est appliqué tel qu'il a été lu. Vérifiez un tel texte à l'aide d'autres sources.
- **L'utilisateur vient du dossier.** Une copie située hors du dossier de package d'un profil n'a pas d'utilisateur.

## Analyser avec Juntei { #parse-with-juntei }

```text
Usage: juntei parse-file notepad-tabs <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find Notepad's TabState and WindowState folders
  -f, --file <FILE>      Parse one tab or WindowState file and the files of the same tab or window

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json or jsonl
  -C, --clobber             Overwrite an existing output
```

```bash
juntei parse-file notepad-tabs -d evidence/ -o notepad-tabs.csv
juntei parse-file notepad-tabs -d evidence/ -t jsonl | jq 'select(.TabStatus == "Unsaved" or .TabStatus == "Modified")'
juntei parse-file notepad-tabs -f LocalState/TabState/a5fe7595-b7c3-4a7a-9c86-a14c41a5812d.bin -t json
```

CSV est le format de fichier par défaut. Avec `-t csv`, `-t json` ou `-t jsonl` sans `-o`, les enregistrements sont
écrits sur stdout. Sans aucune de ces options, seul un résumé s'affiche : les dossiers du Bloc-notes par utilisateur,
les onglets par type et par état, les fichiers WindowState et chaque onglet contenant du texte non enregistré, avec le
début de son texte et son nombre de modifications non enregistrées. Ajoutez `-C` pour écraser une sortie existante. La
sortie n'est jamais écrite par-dessus l'un des fichiers d'entrée, même avec `-C`.

Avec `-f`, Juntei lit aussi les fichiers du même onglet (ou l'autre copie de la même fenêtre) dans le même dossier :
un fichier d'onglet entraîne ses fichiers d'état, et un fichier d'état son fichier d'onglet. Un fichier portant un autre
nom, comme une copie exportée, est reconnu à son contenu. Les fichiers de plus de 128 Mio ne sont pas lus. Les dommages
n'interrompent pas l'exécution : un fichier qui n'appartient pas au Bloc-notes, ou qui est vide, est signalé comme non
lu, et tout le reste conserve ce qui a pu être lu.

## Champs de sortie { #output-fields }

Chaque fichier d'onglet (ou fichier d'état sans fichier d'onglet) donne une ligne `Tab`, et chaque copie WindowState une
ligne `Window`. Les lignes Tab suivent l'ordre des onglets de leur fenêtre ; les lignes Window viennent ensuite, la
copie courante en premier.

| Champ | Interprétation |
|---|---|
| `RecordType` | `Tab` ou `Window`. |
| `User`, `UserSource` | Le profil dans lequel se trouvent les dossiers, et `ProfilePath`. Vide pour une copie hors d'un profil. |
| `TabID` | Le GUID de l'onglet, tiré du nom de son fichier. |
| `TabType` | `File` (ouvert depuis un fichier ou enregistré dans un fichier) ou `Untitled`. Vide pour un fichier d'état sans fichier d'onglet. |
| `TabStatus` | `Saved` (un onglet de fichier sans modifications non enregistrées), `Modified` (un onglet de fichier avec des modifications non enregistrées), `Unsaved` (un onglet sans titre contenant du texte) ou `Empty` (un onglet sans titre vide). Vide lorsque le fichier est tronqué avant l'indicateur de modifications non enregistrées du Bloc-notes. |
| `FilePath` | Le fichier d'un onglet `File`, tel que le Bloc-notes l'a écrit. |
| `FileModified` | La date de dernière écriture du fichier en UTC au moment où le Bloc-notes l'a lu ou enregistré. Voir les précautions ci-dessus. |
| `SavedFileSize` | La taille du fichier en octets au moment où le Bloc-notes l'a lu ou enregistré. Vide lorsque le Bloc-notes n'a conservé ni taille ni date. |
| `FileSHA256` | Le SHA-256 du fichier, dans les versions de 2024 ; les versions récentes n'en conservent aucun. |
| `Encoding` | `ANSI`, `UTF-16LE`, `UTF-16BE`, `UTF-8 with BOM` ou `UTF-8`. |
| `LineEndings` | `CRLF`, `CR` ou `LF`, tels que le Bloc-notes les a notés pour le fichier. |
| `Text` | Le texte de l'onglet, modifications non enregistrées rejouées et sauts de ligne en LF. Vide pour un onglet de fichier enregistré qui ne contient aucun texte. |
| `UnsavedChunks` | Le nombre de blocs de modification après le texte : les modifications faites depuis la dernière fermeture du Bloc-notes. |
| `DeletedText` | Le texte retiré par les blocs de modification, une entrée par série de suppressions, jusqu'à 65 536 caractères. |
| `SelectionStart`, `SelectionEnd` | La sélection ou la position du curseur, en unités de code UTF-16. |
| `WordWrap`, `RightToLeft`, `ShowUnicode` | Les paramètres de l'onglet pour le retour automatique à la ligne, la lecture de droite à gauche et les caractères de contrôle Unicode. |
| `Formatting` | `Unformatted`, `Markdown` ou `Markdown syntax`, dans les versions qui prennent en charge Markdown. |
| `Options` | Les octets d'options qui suivent les paramètres, en hexadécimal, tels qu'ils sont stockés. |
| `WindowID` | Le GUID de la fenêtre : sur une ligne Tab, la fenêtre dont la copie courante liste l'onglet. |
| `TabPosition`, `IsActiveTab` | La place de l'onglet dans cette fenêtre, à partir de 1, et s'il était l'onglet actif. |
| `TabCount`, `TabOrder` | Sur une ligne Window : le nombre d'onglets qu'elle liste, et leurs identifiants dans l'ordre. |
| `ActiveTabID`, `ActiveTabPosition` | L'onglet actif, et sa place à partir de 1. |
| `MissingTabFiles` | Les onglets que la fenêtre liste sans fichier d'onglet dans le dossier `TabState` lu avec elle, par exemple un onglet fermé après l'écriture de la copie la plus ancienne. |
| `WindowLeft`, `WindowTop`, `WindowRight`, `WindowBottom`, `WindowWidth`, `WindowHeight` | La position et la taille de la fenêtre en pixels, telles qu'elles sont stockées. Une fenêtre agrandie peut commencer à des valeurs négatives comme -8. |
| `Sequence` | Le numéro de séquence du fichier d'état ou de la copie WindowState : le plus élevé est le plus récent. |
| `IsCurrent` | Indique si cette copie WindowState est celle qui sert à placer les onglets. |
| `SlackBytes` | Les octets situés après la somme de contrôle d'une copie WindowState. Le Bloc-notes ne réduit pas les fichiers : ils peuvent donc contenir des parties d'anciennes listes d'onglets. Juntei les compte sans les décoder. |
| `SourceFile` | Le fichier d'onglet, le fichier d'état ou la copie WindowState, relatif au répertoire d'entrée. |
| `StateFile` | Le fichier d'état dont la sélection et les paramètres sont affichés. Vide lorsqu'ils proviennent du fichier d'onglet. |
| `Problems` | Contrôles CRC32 en échec, fichiers et blocs de modification tronqués, valeurs hors limites, fichiers d'état appartenant à une autre version du fichier d'onglet et onglets listés par une fenêtre qui n'ont pas de fichier. Ne les masquez pas. |

JSON et JSONL conservent les mêmes champs : les décomptes, positions et valeurs de fenêtre sont des nombres, les
paramètres valent `true` ou `false`, `DeletedText`, `TabOrder`, `MissingTabFiles` et `Problems` sont des listes, et
les valeurs vides valent `null`.

## Comportement dans la chronologie { #timeline-behavior }

`auto-parse` enregistre les données dans `FileAndFolderOpening/NotepadTabs.csv` (ou `.json`/`.jsonl`) et les ajoute à
la chronologie combinée `-j`. `super-timeline` crée un événement à partir du `FileModified` de chaque onglet, étiqueté
`Notepad tab stored file modification`, avec `FilePath` comme chemin et l'utilisateur. Les dates auxquelles les fichiers
d'onglet eux-mêmes ont été écrits proviennent du `$MFT` ([`parse-ntfs mft`](mft.md)), et non de cette commande.

## Stratégie d'investigation { #investigation-strategy }

1. Lisez le résumé : les onglets contenant du texte non enregistré et le début de chacun y sont listés par utilisateur.
2. Lisez le `Text` des onglets `Unsaved` et `Modified`, puis `DeletedText` pour ce qui a été retiré depuis la dernière
   fermeture du Bloc-notes.
3. Utilisez `FilePath` comme liste des fichiers que l'utilisateur avait ouverts dans le Bloc-notes, et comparez-la avec
   les [Jump Lists](jump-lists.md), les [Raccourcis LNK](lnk.md), [RecentDocs](recentdocs.md) et le `$MFT`. Comparez
   `FileModified` avec les dates propres du fichier.
4. Examinez la copie WindowState la plus ancienne et `MissingTabFiles` pour trouver un onglet fermé récemment, puis le
   `$MFT` et le journal USN pour les fichiers `TabState` supprimés et les dates auxquelles le Bloc-notes a écrit les
   fichiers.

## Versions testées { #tested-versions }

Les tests utilisent des fichiers écrits par le Bloc-notes 11.2609 sous Windows 11 (build 26300) dans une VM de
laboratoire : des onglets de fichier dans chaque encodage avec des fins de ligne CRLF et LF, enregistrés puis modifiés
sans enregistrement, un onglet sans titre avec des modifications par Retour arrière et Suppr et une ligne en japonais,
un onglet fermé sans enregistrement, un onglet Markdown et une seconde fenêtre, copiés pendant l'exécution du
Bloc-notes et après sa fermeture. Des fichiers de test publics couvrent le Bloc-notes 11.2504 (Notepad-State-Library
d'ogmini), des versions de 2024 avec du texte arabe de droite à gauche et le build 26200 avec Markdown (notepad_parser
d'AbdulRhman Alfaifi). Des fichiers synthétiques et endommagés couvrent le reste. Un lecteur Python indépendant et
notepad_parser donnent les mêmes valeurs. Voir [Validation](../resources/validation.md#notepad-tabs).

## Plus de détails { #further-details }

- [Notepad-State-Library d'ogmini](https://github.com/ogmini/Notepad-State-Library) et
  [ses articles de blog sur le Bloc-notes de Windows](https://ogmini.github.io/tags.html#Windows-Notepad)
- [AbdulRhman Alfaifi : Exploring Windows Artifacts: Notepad Files](https://u0041.co/posts/articals/exploring-windows-artifacts-notepad-files/)
  et [notepad_parser](https://github.com/AbdulRhmanAlfaifi/notepad_parser)
- [Jump Lists](jump-lists.md) et [Raccourcis LNK](lnk.md) : autres traces des fichiers ouverts par un utilisateur
- [$MFT](mft.md) : les dates propres des fichiers d'onglet et les fichiers d'onglet supprimés
