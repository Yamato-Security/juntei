# Cache des miniatures { #thumbnail-cache }

## Ce que le cache des miniatures enregistre { #what-the-thumbnail-cache-records }

L'Explorateur enregistre les miniatures qu'il affiche des images, vidéos, documents, dossiers et autres fichiers dans un
cache situé dans le profil de chaque utilisateur, afin de ne pas avoir à les recréer. Les boîtes de dialogue Ouvrir et
Enregistrer sous, ainsi que les autres programmes qui demandent des miniatures au shell, utilisent le même cache.
Chaque miniature est conservée sous la forme de l'image créée par Windows (BMP, JPEG ou PNG), sous un ID de cache de
64 bits. Windows Search stocke le même ID pour chaque fichier qu'il indexe (`System.ThumbnailCacheId`), ce qui relie
une miniature au chemin de son fichier.

Une miniature reste dans le cache après la suppression ou le déplacement de son fichier, ou le retrait du lecteur qui
le contenait, jusqu'à ce que le cache soit vidé (par exemple avec l'option *Miniatures* du Nettoyage de disque) ou que
Windows le reconstruise. Elle montre à quoi ressemblait le fichier au moment où la miniature a été créée.

| Windows | Version du format | Fichiers de cache |
|---|---|---|
| Windows Vista | 20 | `thumbcache_32.db`, `_96`, `_256`, `_1024`, `_sr` |
| Windows 7 | 21 | Les mêmes que sous Windows Vista |
| Windows 8 | 30 | `thumbcache_16.db`, `_32`, `_48`, `_96`, `_256`, `_1024`, `_sr`, `_wide`, `_exif` |
| Windows 8.1 | 31 | Ceux de Windows 8, plus `_1600` et `_wide_alternate` |
| Windows 10 et 11 | 32 | `thumbcache_16.db`, `_32`, `_48`, `_96`, `_256`, `_768`, `_1280`, `_1920`, `_2560`, `_sr`, `_wide`, `_exif`, `_wide_alternate`, `_custom_stream` |

Le nombre est la taille maximale des miniatures de ce fichier : leur plus grand côté mesure au plus ce nombre de
pixels. Microsoft ne documente pas ce que contiennent `sr`, `wide`, `exif`, `wide_alternate` et `custom_stream`.
Chaque version possède aussi `thumbcache_idx.db`, un index qui donne, pour chaque ID de cache, la position de
l'entrée dans chaque fichier de cache. L'index de Windows Vista conserve en outre la date de dernière modification du
fichier à partir duquel chaque miniature a été créée. Les fichiers `iconcache_*.db` du même dossier contiennent des
icônes, pas des miniatures, et Juntei ne les lit pas.

<span class="evidence-strength">Meilleure conclusion :</span> un programme exécuté sous le compte de l'utilisateur,
généralement l'Explorateur, a demandé une miniature d'un fichier ou d'un dossier qui avait ce contenu à ce moment-là.
Le cache n'enregistre ni quand cela s'est produit ni, pour la plupart des entrées, où se trouvait le fichier : l'index
de Windows Search peut donner le chemin.

## Emplacements et collecte { #locations-and-collection }

```text
%LOCALAPPDATA%\Microsoft\Windows\Explorer\thumbcache_*.db       the cache files
%LOCALAPPDATA%\Microsoft\Windows\Explorer\thumbcache_idx.db     the index
```

Collectez le dossier `Explorer` complet de chaque profil, y compris depuis les clichés instantanés de volume : une
copie plus ancienne peut contenir des miniatures que les fichiers actuels n'ont plus. Collectez avec lui l'index de
Windows Search (`Windows.edb`, ou `Windows.db` sous Windows 11 22H2 et versions ultérieures) afin de relier les
miniatures à des chemins. L'Explorateur écrit dans ces fichiers tant que l'utilisateur est connecté.

## Précautions d'analyse { #analyst-cautions }

- Les caches n'ont pas de dates. Seul l'index de Windows Vista en contient une, la date de dernière modification du
  fichier source (`FileModified`), qui n'est ni le moment où la miniature a été créée ni celui où elle a été affichée.
  Les enregistrements `$MFT` et du journal USN des fichiers de cache indiquent quand ceux-ci ont changé.
- Un ID de cache identifie un fichier, pas une image : Windows attribue le même ID à toutes les miniatures d'un
  fichier, une par taille. Ce n'est pas une empreinte de l'image. Windows Search le stocke pour le fichier indexé ; la
  miniature d'un fichier qui n'a jamais été indexé ne peut donc pas être reliée à un chemin de cette façon.
- `Identifier` est généralement l'ID de cache en hexadécimal minuscule, sans zéros de tête. Pour certains éléments,
  Windows écrit autre chose : un lecteur (`C:\`), l'identifiant de classe d'un dossier du shell
  (`::{645FF040-5081-101B-9F08-00AA002F954E}` est la Corbeille), ou bien le nom du volume, son numéro de série et le
  numéro de référence de fichier NTFS du fichier en hexadécimal, séparés par `?`
  (`?180b1e67?1000000006353` désigne l'entrée MFT 0x6353, de numéro de séquence 1, sur un volume sans nom dont le
  numéro de série est 180B-1E67). Yogesh Khatri a constaté que Windows 8 et les versions ultérieures peuvent aussi
  écrire un nom de fichier ou un chemin UNC pour les fichiers situés sur des lecteurs amovibles ou des partages réseau,
  ainsi que pour certains fichiers supprimés. Ces identifiants sont des pistes, même lorsque Windows Search ne
  contient rien.
- `HeaderChecksum` et `DataChecksum` sont les sommes de contrôle CRC-64 écrites par Windows. `invalid` signifie que
  l'entrée a été endommagée ou modifiée après son écriture par Windows. Pour des données de plus de 1 024 octets, la
  somme de contrôle de Windows ne couvre que les 1 024 premiers octets et, au-delà, 4 octets sur 400 ; `valid` ne
  prouve donc pas que chaque octet est intact. `SHA256` couvre l'image entière.
- `Width` et `Height` proviennent de l'image elle-même ; à partir de Windows 8, `StoredWidth` et `StoredHeight` sont
  les valeurs qu'indique l'en-tête de l'entrée. Elles sont identiques dans tous les caches écrits par Windows qui ont
  été testés.
- `InIndex` vaut `false` lorsque l'index ne pointe pas vers l'entrée : par exemple une ancienne copie d'une miniature
  restée dans le fichier, ou un index copié à un autre moment que le fichier de cache. Une ligne sans `Cache` est une
  entrée d'index dont les entrées de cache n'ont pas été lues : les fichiers de cache n'ont pas été collectés, ou ne
  contiennent plus la miniature.
- Les entrées récupérées par carving (`Carved` vaut `true`) ont été trouvées dans l'espace libre d'un fichier de cache
  ou après une zone endommagée : ce sont des miniatures que Windows n'utilise plus. Aucun des caches écrits par
  Windows qui ont été testés n'en contenait.
- Windows 8.1 et les versions ultérieures écrivent des valeurs `IndexFlags` qui contiennent souvent la taille de
  l'image source (`0x0000000000384258` pour une image de 900 × 600), mais pas de manière fiable. Juntei les affiche
  telles qu'elles sont écrites.

## Analyser avec Juntei { #parse-with-juntei }

```text
Usage: juntei parse-file thumbcache <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find thumbcache_*.db files
  -f, --file <FILE>      Parse one cache file (with the thumbcache_idx.db beside it) or an index

Output:
  -o, --output <FILE>       Save one record per entry
  -t, --output-type <TYPE>  csv, json, or jsonl
  -x, --extract <DIR>       Save each cached image, a folder per cache file
  -C, --clobber             Overwrite existing output and images
```

```bash
juntei parse-file thumbcache -d evidence/ -o thumbcache.csv --extract thumbnails/
juntei parse-file thumbcache -f Explorer/thumbcache_256.db -t jsonl
juntei parse-file thumbcache -d evidence/ -t jsonl | jq 'select((.Identifier // "") | test("[?:]"))'
```

CSV est le format de fichier par défaut. Avec `-t csv`, `-t json` ou `-t jsonl` sans `-o`, les enregistrements sont
écrits sur stdout. Sans aucune de ces options, seul un résumé s'affiche : les fichiers de cache et les index lus, les
entrées avec des données d'image et celles récupérées par carving, les entrées d'index sans entrée de cache, les
entrées dont une somme de contrôle ne concorde pas et les entrées par utilisateur. La sortie n'est jamais écrite
par-dessus l'un des fichiers d'entrée, même avec `-C`.

Avec `-d`, Juntei lit les fichiers nommés `thumbcache_*.db`, dossier par dossier, et associe les fichiers de cache de
chaque dossier à son `thumbcache_idx.db`. Un fichier qui porte le nom d'un cache de miniatures sans en être un est
compté dans le résumé et ignoré. Avec `-f`, Juntei lit le fichier quel que soit son nom, et un fichier de cache est lu
avec le `thumbcache_idx.db` situé à côté, s'il y en a un.

Les dommages n'interrompent pas l'exécution. Juntei suit les entrées à partir de la première ; là où une entrée ne
peut pas être suivie, il cherche dans le reste du fichier des entrées dont la somme de contrôle d'en-tête concorde,
et il fouille l'espace libre de la même façon. Une entrée tronquée, qui annonce plus d'octets que le fichier n'en
contient, ou dont l'identifiant ou l'image dépasse la fin de l'entrée, conserve ce qui a pu être lu, et `Problems` indique ce qui
n'allait pas. Les fichiers de cache de plus de 4 Gio, les index de plus de 64 Mio et les caches des préversions de
Windows 8 (versions 26 et 28) ne sont pas lus.

### Images { #images }

`--extract` crée un dossier pour chaque fichier de cache qui contient des données d'image,
`<DIR>/<user>/<cache file>/`, ou `<DIR>/<cache file>/` lorsque le chemin ne nomme aucun utilisateur. Lorsque deux
fichiers de cache devraient partager le même dossier, par exemple un fichier de cache et sa copie issue d'un cliché
instantané de volume, le second dossier est numéroté (`thumbcache_256.db_2`). Chaque image est enregistrée telle que
Windows l'a stockée, sous un nom formé de son fichier de cache et de son `EntryIndex` : `thumbcache_256.db_0007.jpg`,
avec `.bmp`, `.jpg` ou `.png` selon son type, ou `.bin` lorsque les données ne sont pas une image que Juntei
reconnaît. Les entrées sans données n'enregistrent rien. Une image qui existe déjà n'est pas remplacée sans `-C`, et
le champ `Problems` de son entrée le signale. Les fichiers de cache eux-mêmes ne sont jamais remplacés, même avec
`-C`.

## Champs de sortie { #output-fields }

| Champ | Signification |
|---|---|
| `SourceFile` | Le fichier de cache, ou `thumbcache_idx.db` pour une entrée d'index sans entrée de cache, relatif au répertoire d'entrée (son nom avec `-f`). |
| `User` | L'utilisateur dans le dossier de profil duquel se trouve le fichier, d'après son chemin. |
| `Cache` | Le cache dans lequel se trouve l'entrée, d'après l'en-tête de son fichier : `16` à `2560`, `sr`, `wide`, `exif`, `wide_alternate` ou `custom_stream` (`type 14` pour un type que la version ne nomme pas). Vide pour une entrée d'index. |
| `EntryIndex` | Le numéro de l'entrée dans le fichier, à partir de 0 dans l'ordre du fichier, comme dans le nom de son image. |
| `CacheID` | L'ID de cache, en 16 chiffres hexadécimaux. Voir [Relier une miniature à son fichier](#link-a-thumbnail-to-its-file). |
| `Identifier` | La chaîne d'identifiant de l'entrée. Voir les précautions ci-dessus. |
| `ImageType` | `BMP`, `JPEG` ou `PNG`, d'après la signature des données, ou `unknown`. Vide lorsque l'entrée n'a pas de données. |
| `Width`, `Height` | La taille de l'image en pixels, d'après son en-tête. |
| `DataSize` | La taille des données d'image en octets, telle que l'indique l'en-tête de l'entrée. 0 pour une entrée sans miniature. |
| `SHA256` | Le SHA-256 des données d'image. |
| `ImageFile` | Avec `--extract` : l'image enregistrée. |
| `FileModified` | Windows Vista : la date de dernière modification du fichier à partir duquel la miniature a été créée, d'après l'index (UTC). |
| `InIndex` | `true` lorsque l'index pointe vers cette entrée, `false` dans le cas contraire, et vide lorsqu'aucun index de la même version n'a été lu à côté du fichier de cache. |
| `IndexCaches` | Les caches que l'index nomme pour l'ID de cache, joints par `; `. |
| `IndexFlags` | Les indicateurs de l'entrée d'index de l'ID de cache, en hexadécimal, tels qu'ils sont écrits. |
| `HeaderChecksum`, `DataChecksum` | `valid` ou `invalid` : si les sommes de contrôle CRC-64 de l'entrée concordent. `DataChecksum` est vide lorsque les données n'ont pas pu être lues. |
| `Extension` | Windows Vista : l'extension de fichier que conserve l'entrée. |
| `StoredWidth`, `StoredHeight` | Windows 8 et versions ultérieures : la taille de la miniature dans l'en-tête de l'entrée. |
| `FormatVersion`, `WrittenBy` | La version du format et les versions de Windows qui l'écrivent : `Windows Vista`, `Windows 7`, `Windows 8`, `Windows 8.1` ou `Windows 10 or 11`. |
| `Offset` | Position à laquelle l'entrée commence dans le fichier de cache, ou à laquelle l'entrée d'index commence dans l'index. |
| `Carved` | `true` pour une entrée trouvée dans l'espace libre ou après une zone endommagée. |
| `Problems` | Dommages : entrée tronquée, identifiant ou image qui dépasse son entrée, tailles que l'entrée ne peut pas avoir, image qui n'a pas pu être enregistrée, entrée d'index qui pointe vers une position où le fichier de cache n'a aucune entrée portant son ID de cache. Ne les masquez pas. |

Les sorties JSON et JSONL comportent les mêmes champs, avec les nombres et les booléens typés, `null` pour les valeurs
qu'une entrée ne possède pas, et `IndexCaches` et `Problems` sous forme de listes. Les dommages qui ne concernent
aucune entrée en particulier, comme des données situées après la dernière entrée ou un index dont l'en-tête annonce
plus d'entrées qu'il n'en contient, sont signalés dans les messages de l'exécution.

## Relier une miniature à son fichier { #link-a-thumbnail-to-its-file }

L'index de Windows Search conserve `System_ThumbnailCacheId` parmi les propriétés de chaque élément : dans
`OtherProperties` de la sortie CSV, et dans `Properties` en JSON et JSONL. `parse-ese windows-search` (`Windows.edb`)
comme `parse-sqlite windows-search` (`Windows.db` de Windows 11 22H2 et versions ultérieures) l'affichent sous forme
de nombre décimal ; écrit en hexadécimal sur 16 chiffres, il correspond au `CacheID`. Ce script affiche le chemin de
chaque élément indexé qui possède une miniature, avec le cache qui la contient :

```bash
juntei parse-file thumbcache -d evidence/ -t jsonl > thumbcache.jsonl
juntei parse-ese windows-search -d evidence/ -t jsonl > search.jsonl
python3 link-thumbnails.py thumbcache.jsonl search.jsonl
```

```python
import json, sys

thumbs = {}
for line in open(sys.argv[1], encoding="utf-8"):
    row = json.loads(line)
    thumbs.setdefault(row["CacheID"], []).append(row)

for line in open(sys.argv[2], encoding="utf-8"):
    item = json.loads(line)
    for prop in item.get("Properties") or []:
        if prop["Name"] == "System_ThumbnailCacheId" and isinstance(prop["Value"], int):
            cache_id = f"{prop['Value']:016X}"
            for row in thumbs.get(cache_id, []):
                print(item["ItemPath"], cache_id, row["Cache"], row["SourceFile"], sep="\t")
```

Une miniature dont l'ID de cache ne figure pas dans l'index peut encore être rapprochée de son fichier grâce à une
copie plus ancienne de l'index issue d'un cliché instantané de volume, grâce à son `Identifier`, ou à l'œil.

## Comportement dans la chronologie { #timeline-behavior }

`auto-parse` enregistre les entrées dans `FileExistence/Thumbcache.csv` (ou `.json`/`.jsonl`) et les ajoute à la
chronologie combinée `-j`. Il n'enregistre pas les images : pour les obtenir, exécutez
`parse-file thumbcache --extract` sur les dossiers collectés. Depuis des images disque, les fichiers de cache et les
index sont copiés. Avec `-Z`, les dates `FileModified` de Windows Vista sont affichées avec son décalage.

`super-timeline` crée un événement pour chaque date `FileModified` de Windows Vista,
`Thumbnail source file last modified (Windows Vista thumbnail index)`, avec l'ID de cache, le cache et les détails
de l'image. Chaque cache qui contient la miniature produit une ligne, et donc un événement à la même date. Les caches
de Windows 7 et des versions ultérieures n'ont pas de dates ; `super-timeline` n'en produit donc aucun événement.

## Stratégie d'investigation { #investigation-strategy }

1. Enregistrez les images avec `--extract` et parcourez-les : photos, documents, aperçus de dossiers et images de
   vidéos peuvent montrer un contenu supprimé depuis.
2. Reliez les ID de cache à des chemins avec l'index de Windows Search, comme ci-dessus. Examinez l'`Identifier` des
   entrées qui ne sont reliées à rien : lecteurs, volumes, supports amovibles et chemins réseau désignent des fichiers
   situés hors des disques de l'ordinateur lui-même.
3. Comparez les valeurs `SHA256` entre utilisateurs, entre ordinateurs et avec des images trouvées ailleurs : une
   miniature identique dans deux profils laisse penser que les deux utilisateurs ont vu la même image.
4. Utilisez les dates `$MFT` et les enregistrements du journal USN des fichiers de cache, ainsi que leurs copies dans
   les clichés instantanés de volume, pour cerner le moment où les miniatures ont été écrites.

## Versions testées { #tested-versions }

Les tests utilisent les caches Windows 11 publics du DFIR Artifact Museum et la base de données Windows Search du
même ordinateur (7 liens par ID de cache), des caches qu'a écrits Windows 11 version 26H2 (build 26300) sur une VM de
laboratoire pour des images conçues pour les tests, dont Windows a indiqué les ID de cache par son API de miniatures
et par la propriété de Windows Search, ainsi que des caches synthétiques de toutes les versions du format, avec des
fichiers endommagés. Les caches de test de dissect.thumbcache de Fox-IT pour Windows Vista, 7, 8.1, 10 et 11, les
caches Windows 7 des spécimens Greendale et les caches Windows 10 du musée ont aussi été lus et comparés, mais ne
font pas partie des tests. Aucun cache écrit par Windows 8 (version 30) n'était disponible : cette version suit la
structure publiée. Voir [Validation des parseurs](../resources/validation.md#thumbnail-caches).

## Plus de détails { #further-details }

- [Index de Windows Search](windows-search.md) : les chemins des fichiers auxquels appartiennent les miniatures
- [Corbeille](recycle-bin.md), [$MFT](mft.md) et [Journal USN](usn-journal.md) : si ces fichiers sont toujours
  présents
- [libwtcdb : format de base de données du cache des miniatures de l'Explorateur Windows](https://github.com/libyal/libwtcdb/blob/main/documentation/Windows%20Explorer%20Thumbnail%20Cache%20database%20format.asciidoc)
- [Thumbcache Viewer](https://github.com/thumbcacheviewer/thumbcacheviewer)
- [dissect.thumbcache](https://github.com/fox-it/dissect.thumbcache)
- [Échange d'artefacts de Velociraptor : Windows.Forensics.ThumbCache](https://github.com/Velocidex/velociraptor-docs/blob/master/content/exchange/artifacts/ThumbCache.yaml)
