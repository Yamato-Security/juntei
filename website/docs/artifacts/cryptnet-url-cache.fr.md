# CryptnetUrlCache { #cryptneturlcache }

## Ce que le cache enregistre { #what-the-cache-records }

CryptoAPI conserve sur disque un cache de ce qu'il télécharge par URL : listes de révocation de
certificats (CRL), réponses OCSP, certificats d'émetteur et listes de certificats de confiance de
Windows Update. Chaque compte a son propre cache. `certutil -urlcache` utilise ce même cache : un
fichier qu'un attaquant a téléchargé avec `certutil -urlcache -f <URL> <file>` y reste donc, sous l'URL
d'où il provient, en plus de l'emplacement où il a été enregistré.

Chaque entrée se compose de deux fichiers portant le même nom :

- **`MetaData\<name>`** : un en-tête de 116 octets, suivi de l'URL et de l'ETag du serveur en UTF-16LE.
  L'en-tête contient l'heure de la dernière synchronisation, la taille du contenu et trois structures
  que Microsoft documente dans `wincrypt.h` : `CRYPTNET_URL_CACHE_PRE_FETCH_INFO` (le type d'objet, un
  état de prérécupération (pre-fetch) et les heures this-update et next-update d'une CRL ou d'une
  réponse OCSP), `CRYPTNET_URL_CACHE_FLUSH_INFO` (le moment où l'entrée peut être supprimée) et
  `CRYPTNET_URL_CACHE_RESPONSE_INFO` (l'heure HTTP Last-Modified, le max-age et l'ETag).
- **`Content\<name>`** : les octets téléchargés, tels quels.

Le nom est le MD5 en majuscules de l'URL encodée en UTF-16LE. Le nom d'une réponse OCSP est précédé
d'une seconde empreinte : `<hash>_<MD5 of the URL>`.

<span class="evidence-strength">Meilleure conclusion :</span> un processus exécuté sous le compte du
cache a téléchargé l'URL, ou a vérifié que sa copie en cache était à jour, à l'heure de la dernière
synchronisation. Le fichier Content correspond à ce que le serveur a renvoyé. Le cache n'enregistre pas
quel programme a émis la requête.

## Emplacement et collecte { #location-and-collection }

```text
C:\Users\<user>\AppData\LocalLow\Microsoft\CryptnetUrlCache\{MetaData,Content}
C:\Users\<user>\AppData\Local\Packages\<package>\AC\Microsoft\CryptnetUrlCache\{MetaData,Content}
C:\Windows\System32\config\systemprofile\AppData\LocalLow\Microsoft\CryptnetUrlCache\{MetaData,Content}
C:\Windows\SysWOW64\config\systemprofile\AppData\LocalLow\Microsoft\CryptnetUrlCache\{MetaData,Content}
C:\Windows\ServiceProfiles\LocalService\AppData\LocalLow\Microsoft\CryptnetUrlCache\{MetaData,Content}
C:\Windows\ServiceProfiles\NetworkService\AppData\LocalLow\Microsoft\CryptnetUrlCache\{MetaData,Content}
```

Le chemin `Packages` correspond au cache d'un conteneur d'application, celui d'une application du Microsoft Store ou d'une application intégrée. Collectez les deux sous-dossiers de chaque cache. Les fichiers
MetaData seuls donnent les URL et les heures, mais pas le contenu téléchargé. L'entrée par répertoire et
`auto-parse` trouvent tous les dossiers `CryptnetUrlCache`, et un dossier copié sous un autre nom est
lu s'il contient des sous-dossiers `MetaData` ou `Content`. Kumade collecte par défaut le cache
`AppData\LocalLow` de chaque profil, y compris ceux de SYSTEM et des comptes de service.

## Précautions d'analyse { #analyst-cautions }

- **La plupart des entrées sont les propres vérifications de certificats de Windows.** Les CRL, les
  réponses OCSP, les certificats d'émetteur et les CAB de listes de confiance provenant de
  `ctldl.windowsupdate.com` apparaissent sur tous les ordinateurs. Examinez d'abord les téléchargements
  dont le contenu n'est pas un certificat. Le résumé les liste : tout sauf le contenu ASN.1 (DER), PEM
  ou vide, et les CAB des types d'objet de listes de confiance.
- **Seule la dernière synchronisation est conservée.** Télécharger de nouveau la même URL remplace
  l'entrée : l'heure de la dernière synchronisation correspond donc au téléchargement ou à la
  revalidation le plus récent, et non au premier. Une chaîne de requête différente fait une URL
  différente, et donc une entrée différente.
- **Le compte est celui du cache, il ne désigne pas l'action d'un utilisateur.** `certutil` exécuté par
  un utilisateur écrit dans le cache de cet utilisateur. Exécuté en tant que SYSTEM, par exemple depuis
  un service ou une tâche planifiée, il écrit dans `systemprofile`. Les services exécutés en tant que
  LocalService ou NetworkService écrivent dans le leur. Juntei place le compte dans `Profile` et le
  package d'un conteneur d'application dans `Package`.
- **Les entrées peuvent être supprimées.** `certutil -urlcache <URL> delete` supprime une entrée, et
  `certutil -urlcache * delete` les supprime toutes. Windows écrit le fichier Content de chaque entrée,
  même vide : un fichier MetaData sans son fichier Content signifie donc que le contenu a été supprimé
  par la suite (à la main, ou par un antivirus qui l'a mis en quarantaine). Juntei conserve ces entrées
  et le signale dans `Problems`. Un fichier Content sans son fichier MetaData est lui aussi signalé, avec
  ses empreintes.
- **Les heures du serveur décrivent le fichier du serveur.** `LastModified`, l'ETag, `ThisUpdate`,
  `NextUpdate` et `PublishTime` proviennent du serveur ou de l'objet téléchargé. Elles peuvent permettre
  de rapprocher une même charge utile hébergée ailleurs, mais ne traduisent aucune activité sur
  l'ordinateur.
- **Les heures sont en UTC.** Toutes les heures sont des FILETIME en UTC.
- **Un nom qui n'est pas le MD5 de son URL** signifie que les fichiers ont été renommés ou déposés par
  autre chose que CryptoAPI. `NameMatchesURL` vaut `false` et `Problems` le signale.

## Analyser avec Juntei { #parse-with-juntei }

```text
Usage: juntei parse-file cryptnet-url-cache <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find CryptnetUrlCache folders
  -f, --file <FILE>      Parse one MetaData file (and its Content file)

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json, or jsonl
  -C, --clobber             Overwrite an existing output
```

```bash
juntei parse-file cryptnet-url-cache -d evidence/ -o cryptnet-url-cache.csv
juntei parse-file cryptnet-url-cache -d evidence/ -t jsonl | jq 'select(.ContentKind == "PE")'
juntei parse-file cryptnet-url-cache -f CryptnetUrlCache/MetaData/42144B09D3FB4C625C8B9515846C4CD0
```

CSV est le format de fichier par défaut. Avec `-t csv`, `-t json` ou `-t jsonl` sans `-o`, les
enregistrements sont écrits sur stdout. Sans aucune de ces options, seul un résumé s'affiche : les caches
et les entrées comptés par compte, les types d'objet et de contenu, les téléchargements qui ne sont pas
des certificats et les entrées dont le fichier Content manque. Ajoutez `-C` pour écraser une sortie
existante. La sortie n'est jamais écrite par-dessus l'un des fichiers d'entrée, même avec `-C`.

Juntei écrit un enregistrement par entrée, cache par cache dans l'ordre des chemins, puis par nom de fichier. Avec `-f`, le fichier
Content est lu dans le dossier `Content` situé à côté du dossier MetaData. Les dommages n'interrompent
pas l'exécution : un fichier MetaData trop court pour contenir son en-tête, une URL ou un ETag qui
dépasse la fin du fichier, ou un en-tête dont la disposition diffère conserve tout ce qui a pu être lu,
et `Problems` indique ce qui n'allait pas.

## Champs de sortie { #output-fields }

| Champ | Interprétation |
|---|---|
| `LastSyncTime` | La dernière fois que Windows a téléchargé l'URL ou vérifié sa copie en cache (UTC, RFC 3339). Vide pour un fichier Content sans son fichier MetaData. |
| `URL` | L'URL telle qu'elle a été demandée, avec sa chaîne de requête. |
| `Host` | Le nom d'hôte ou l'adresse de l'URL. |
| `Profile` | Le compte du cache : le dossier sous `Users` ou `ServiceProfiles`, `SYSTEM` ou `SYSTEM (SysWOW64)`. Vide lorsque le chemin n'en indique aucun. |
| `Package` | Le package du conteneur d'application, pour un cache situé sous `Packages\<package>\AC`. |
| `ObjectType` | `None` (un simple téléchargement, comme avec `certutil -urlcache`), `Blob`, `CRL`, `OCSP`, `AutoRootCab`, `DisallowedCertCab` ou `PinRulesCab` (les listes de confiance de Windows Update), ou `Unknown (n)`. |
| `ContentKind` | Ce que révèlent les premiers octets du fichier Content : `PE`, `ELF`, `CAB`, `ZIP`, `7z`, `RAR`, `GZIP`, `OLE`, `PDF`, `PEM`, `ASN.1` (une seule structure DER de la taille du fichier), `Text`, `Data` ou `Empty`. Vide lorsqu'il n'y a pas de fichier Content. |
| `ContentSize` | La taille du contenu indiquée par le fichier MetaData, ou la taille du fichier Content lorsqu'il n'y a pas de fichier MetaData. |
| `MD5`, `SHA1`, `SHA256` | Les empreintes du fichier Content. |
| `ETag` | L'ETag du serveur tel qu'il a été envoyé, avec ses guillemets. |
| `LastModified` | L'en-tête `Last-Modified` du serveur (UTC). |
| `MaxAge` | Le `Cache-Control: max-age` du serveur, en secondes. |
| `ResponseType` | `HTTP`, ou `None` lorsqu'aucun détail de réponse HTTP n'a été conservé. |
| `ResponseFlags` | `Validated` lorsque la copie en cache a été vérifiée auprès du serveur, ainsi que tout autre indicateur, en hexadécimal. |
| `ThisUpdate`, `NextUpdate` | Les heures this-update et next-update d'une CRL, d'une réponse OCSP ou d'une liste de confiance (UTC). |
| `PublishTime` | L'heure de publication d'une liste de confiance (UTC). |
| `PreFetchStatus` | L'actualisation en arrière-plan, par Windows, d'une CRL, d'une réponse OCSP ou d'une liste de confiance : `Pending`, `OCSP offline` (erreur 4304), `Unchanged` (erreur 4350), `Invalid content` (erreur 13) ou `Error n`. Vide pour un simple téléchargement. |
| `ExpireTime` | Le moment à partir duquel Windows peut supprimer l'entrée (UTC). |
| `FlushExemptSeconds` | `Default` (la valeur de registre `CryptnetDefaultFlushExemptSeconds`, 28 jours sauf modification), `Disabled` (jamais supprimée) ou un nombre de secondes. |
| `ProxyID` | Une partie de l'empreinte MD5 que Windows calcule à partir des en-têtes `Via`, ETag et `Last-Modified` de la réponse, en hexadécimal. Vide lorsqu'elle vaut zéro. |
| `NameMatchesURL` | Indique si le nom du fichier (après un éventuel `<hash>_`) est le MD5 de l'URL. |
| `SourceFile` | Le fichier MetaData, relatif au répertoire d'entrée. |
| `ContentFile` | Le fichier Content, relatif au répertoire d'entrée. |
| `Problems` | Un fichier manquant ou endommagé, une taille ou un nom qui ne correspond pas, ou un texte UTF-16 invalide. Ne les masquez pas. |

JSON et JSONL conservent les mêmes champs : `ContentSize` et `MaxAge` sont des nombres, `NameMatchesURL`
un booléen, `Problems` une liste, et les valeurs vides valent `null`.

## Comportement dans la chronologie { #timeline-behavior }

`auto-parse` enregistre les données dans `NetworkActivity/CryptnetUrlCache.csv` (ou `.json`/`.jsonl`) et
les ajoute à la chronologie combinée `-j`. `super-timeline` crée un événement par entrée, à son
`LastSyncTime` : `CryptnetUrlCache download or revalidation`, avec l'URL comme chemin et le compte du
cache comme utilisateur. Les heures du serveur restent dans les détails.

## Stratégie d'investigation { #investigation-strategy }

1. Lisez, dans le résumé, la liste des téléchargements qui ne sont pas des certificats : exécutables,
   scripts, archives et documents récupérés par URL.
2. Recherchez les simples téléchargements (`ObjectType` `None`) depuis des adresses IP ou des hôtes
   inconnus, ainsi que les entrées des caches de SYSTEM et des comptes de service.
3. Recherchez les empreintes dans le renseignement sur les menaces et sur le disque : la copie
   enregistrée a pu être renommée ou supprimée alors que le cache la conserve encore.
4. Comparez les heures de dernière synchronisation avec les événements de création de processus
   (Security 4688 ou Sysmon 1) pour `certutil.exe` et avec Prefetch, et examinez les entrées dont le
   fichier Content manque.

## Versions testées { #tested-versions }

Aucune collection publique ne contient de fichiers CryptnetUrlCache. Les tests utilisent donc des caches
synthétiques écrits selon la disposition qu'emploie Windows : caches d'utilisateur, de conteneur
d'application, de SYSTEM et de NetworkService, téléchargements à la manière de `certutil`, CRL,
réponses OCSP, CAB de listes de confiance, une entrée sans son fichier Content, un fichier Content sans
son fichier MetaData et des fichiers MetaData endommagés. Le CryptnetURLCacheParser d'AbdulRhman
Alfaifi y lit les mêmes URL, heures, tailles, ETag et MD5. La disposition a aussi été vérifiée sur de
vrais caches qui ne sont pas publics.

## Plus de détails { #further-details }

- [Réseaux](networks.md) : profils réseau et interfaces
- [Prefetch](prefetch.md) : quand `certutil.exe` s'est exécuté
- [Microsoft : CRYPTNET_URL_CACHE_PRE_FETCH_INFO](https://learn.microsoft.com/en-us/windows/win32/api/wincrypt/ns-wincrypt-cryptnet_url_cache_pre_fetch_info)
- [Microsoft : CRYPTNET_URL_CACHE_FLUSH_INFO](https://learn.microsoft.com/en-us/windows/win32/api/wincrypt/ns-wincrypt-cryptnet_url_cache_flush_info)
- [Microsoft : CRYPTNET_URL_CACHE_RESPONSE_INFO](https://learn.microsoft.com/en-us/windows/win32/api/wincrypt/ns-wincrypt-cryptnet_url_cache_response_info)
- [Microsoft : certutil](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/certutil)
- [CryptnetURLCacheParser](https://github.com/AbdulRhmanAlfaifi/CryptnetURLCacheParser)
