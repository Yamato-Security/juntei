# Identifiants et clés DPAPI { #dpapi-credentials-and-keys }

## Ce que protège DPAPI { #what-dpapi-protects }

L'API de protection des données (DPAPI, Data Protection API) est le moyen par lequel Windows et de nombreux
programmes conservent des secrets sur disque : mots de passe enregistrés dans le Gestionnaire d'identification
(Credential Manager) et dans le coffre (vault), clés Wi-Fi, mots de passe des tâches planifiées et clé avec
laquelle un navigateur Chromium chiffre ses mots de passe et ses cookies enregistrés. Chaque secret est un « blob »
DPAPI chiffré avec une clé maîtresse, et chaque clé maîtresse est elle-même stockée chiffrée avec un élément que
seul son propriétaire possède : le mot de passe de l'utilisateur ou, pour les secrets propres à l'ordinateur, le
secret LSA `DPAPI_SYSTEM`.

`juntei parse-dpapi` lit ces fichiers ensemble, car un blob n'a guère de sens sans la clé maîtresse qu'il désigne :

- **Sans aucune clé**, il indique ce qui est stocké en clair : pour chaque clé maîtresse, sa version, ses
  algorithmes, son nombre d'itérations et ses sections, et s'il s'agit de la clé préférée (avec son expiration) ;
  pour chaque entrée CREDHIST, ses algorithmes ; pour chaque identifiant du coffre, son schéma, son nom convivial et
  sa dernière écriture ; pour chaque profil Wi-Fi, le nom du réseau et sa sécurité ; pour chaque navigateur, le type
  de clé ; et, pour chaque élément protégé, la clé maîtresse dont il a besoin et à qui elle appartient.
- **Avec un mot de passe, un hachage NT, une clé de sauvegarde du domaine, une clé maîtresse ou `DPAPI_SYSTEM`**,
  il ouvre les clés maîtresses, suit la chaîne CREDHIST jusqu'aux clés créées sous d'anciens mots de passe et lit
  les éléments protégés : pour chaque identifiant, sa cible, son nom d'utilisateur, son type, sa persistance et sa
  dernière écriture ; pour chaque identifiant du coffre, sa cible et son nom d'utilisateur.
- **Les secrets eux-mêmes** (mots de passe, clés Wi-Fi, clés de navigateur, clés maîtresses) ne sont écrits
  qu'avec `--reveal`. Sinon, la sortie n'indique que la longueur de chaque secret. Consultez
  [Secrets et `--reveal`](#reveal).

<span class="evidence-strength">Meilleure conclusion :</span> ce compte a enregistré un identifiant pour cette
cible avec ce nom d'utilisateur, écrit pour la dernière fois à cette heure ; ou l'ordinateur a stocké une clé pour
ce réseau Wi-Fi. Un identifiant enregistré montre que quelqu'un l'a enregistré dans ce profil, et non qu'il a été
utilisé, ni quand il l'a été.

## Fichiers et ce que chacun prouve { #files-and-what-each-proves }

| Enregistrement | Fichier | Ce qu'il prouve |
|---|---|---|
| `MasterKey` | `Protect\<SID>\<GUID>` | Le compte possédait des clés DPAPI, et quelle clé était préférée jusqu'à quand. Les algorithmes de la clé indiquent la génération de Windows qui l'a créée (SHA-512 et AES-256 depuis Windows 7 ; un HMAC SHA-1 et 3DES auparavant). Une section `DomainKey` indique un compte de domaine ; l'expiration de `Preferred` moins 90 jours correspond à peu près à la création de la clé actuelle. |
| `MasterKey` | `Preferred` | Quelle clé maîtresse est actuelle et quand Windows en créera une nouvelle. Son expiration est indiquée sur la ligne de cette clé. Avec `-f`, la clé qu'il désigne est lue dans le même dossier. |
| `CredHist` | `Protect\CREDHIST` | Le mot de passe du compte a été changé : une entrée par ancien mot de passe. Une fois ouverte, chaque entrée donne les hachages de cet ancien mot de passe, qui ouvrent les clés maîtresses encore chiffrées avec lui. |
| `Credential` | `Microsoft\Credentials\<32 hex digits>` | Une entrée du Gestionnaire d'identification : identifiants enregistrés pour le Bureau à distance, les partages réseau et d'autres identifiants Windows (`cmdkey`, « Remember my credentials ») et, dans le profil de SYSTEM, mots de passe des tâches planifiées configurées pour s'exécuter sous un autre compte. Sans clé, seules sa clé maîtresse et sa description sont lisibles. |
| `VaultPolicy` | `Vault\<GUID>\Policy.vpol` | Le coffre (`Web Credentials` ou `Windows Credentials`) et la clé maîtresse qui ouvre ses deux clés. |
| `VaultCredential` | `Vault\<GUID>\<GUID>.vcrd` | Une entrée du coffre : mots de passe web d'Internet Explorer et de l'ancien Edge, et mots de passe que des applications ont enregistrés avec le `PasswordVault` de Windows. Son schéma, son nom convivial et sa dernière écriture sont en clair ; la cible, le nom d'utilisateur et le secret nécessitent les clés du coffre. |
| `WifiProfile` | `Wlansvc\Profiles\Interfaces\<interface>\<profile>.xml` | L'ordinateur connaissait ce réseau sans fil : son nom, son authentification et son chiffrement. Sa clé est protégée par la clé machine de SYSTEM. |
| `BrowserKey` | `User Data\Local State` | Le navigateur Chromium (Chrome, Edge, Brave, Opera, Vivaldi et d'autres) avait un profil pour cet utilisateur, ainsi que la clé avec laquelle il chiffre les mots de passe et les cookies enregistrés (`encrypted_key` et, à partir de Chrome 127, `app_bound_encrypted_key`, liée à l'application). |

`parse-dpapi` ne lit que les clés des navigateurs. Il ne déchiffre ni `Login Data` ni `Cookies` ; la page
[Navigateurs web](browser.md) lit leurs champs non chiffrés.

## Emplacement et collecte { #location-and-collection }

```text
%APPDATA%\Microsoft\Protect\<SID>\<GUID>, Preferred       each user's master keys
%APPDATA%\Microsoft\Protect\CREDHIST                       each user's password history
%APPDATA%\Microsoft\Credentials\                           roaming credentials (Enterprise)
%LOCALAPPDATA%\Microsoft\Credentials\                      local credentials (Local machine)
%LOCALAPPDATA%\Microsoft\Vault\<GUID>\, %APPDATA%\Microsoft\Vault\<GUID>\
%LOCALAPPDATA%\<vendor>\<browser>\User Data\Local State   (Opera: %APPDATA%\Opera Software\Opera Stable\Local State)
C:\Windows\System32\Microsoft\Protect\S-1-5-18\            machine keys
C:\Windows\System32\Microsoft\Protect\S-1-5-18\User\       SYSTEM's user keys
C:\Windows\System32\config\systemprofile\AppData\...       SYSTEM's credentials and vaults
C:\Windows\ServiceProfiles\LocalService\..., NetworkService\...
C:\ProgramData\Microsoft\Vault\
C:\ProgramData\Microsoft\Wlansvc\Profiles\Interfaces\<interface GUID>\<profile GUID>.xml
C:\Windows\System32\config\SYSTEM, SECURITY                DPAPI_SYSTEM (with their logs)
```

Collectez tout le dossier `Protect` d'un utilisateur avec ses identifiants et ses coffres : un blob ne peut pas
être ouvert sans sa clé maîtresse, et une clé maîtresse créée sous un ancien mot de passe a besoin de `CREDHIST`.
Les dossiers `Protect` sont masqués et les clés machine ne sont lisibles que par SYSTEM. L'entrée par répertoire
trouve ces fichiers d'après l'endroit où Windows les conserve, à n'importe quelle profondeur ; les dossiers d'une
collecte ou d'une image montée peuvent donc être fournis tels quels. `DPAPI_SYSTEM` est lu dans une ruche `SYSTEM`
et une ruche `SECURITY` situées dans le même dossier, ou dans la seule ruche `SYSTEM` et la seule ruche `SECURITY`
trouvées, après que leurs journaux de transactions ont été rejoués. `-f` lit un seul fichier, quel que soit son nom, reconnu par son nom ou
par son contenu, et `--master-keys <DIR>` ajoute un dossier de clés maîtresses collectées ailleurs.

## Éléments de clé { #key-material }

Ce que chaque élément ouvre :

| Élément de clé | Ouvre |
|---|---|
| `--password [USER=]PASSWORD` | Les clés maîtresses de cet utilisateur. Les comptes locaux les protègent avec le SHA-1 du mot de passe ; les comptes de domaine avec le hachage NT et, depuis Windows 10 version 1607, avec une clé PBKDF2 dérivée de celui-ci. Juntei essaie les trois formes. |
| `--ntlm-hash [USER=]HASH` | Les clés maîtresses d'un compte de domaine, sous les deux formes du hachage NT. Cette option n'ouvre pas les clés d'un compte local, qui nécessitent le mot de passe lui-même. |
| `--pvk FILE` | Les clés maîtresses de tous les utilisateurs du domaine, quels que soient leurs mots de passe, grâce à la section `DomainKey` de la clé maîtresse. Le fichier est la clé de sauvegarde DPAPI du domaine sous forme de fichier `.pvk` non chiffré (une clé privée RSA), le format dans lequel les outils courants l'exportent. |
| `--dpapi-system HEX` | Les clés machine et utilisateur de SYSTEM et les clés de LOCAL SERVICE et NETWORK SERVICE : clés Wi-Fi, identifiants de SYSTEM (mots de passe des tâches planifiées) et couche SYSTEM des clés de navigateur liées à l'application. Cette valeur n'est essayée que sur les clés maîtresses du dossier `Protect` de SYSTEM (`Windows\System32\Microsoft\Protect\S-1-5-18` et son dossier `User`) et des profils LOCAL SERVICE et NETWORK SERVICE, en dehors de tout dossier `Users` de la collecte, ainsi que sur une clé maîtresse indiquée avec `-f` dont le SID est inconnu ou celui d'un service. Indiquez la clé machine puis la clé utilisateur (40 octets au total, en hexadécimal ; `0x`, `:` et les espaces sont ignorés, et le secret de 44 octets avec sa version fonctionne aussi). Sans cette option, la valeur est lue dans les ruches `SYSTEM` et `SECURITY` que `-d` trouve, valeur actuelle et ancienne valeur. |
| `--master-key GUID:HEX` | Les éléments protégés par cette clé maîtresse, fournie sous forme de clé de 64 octets ou de son SHA-1 de 20 octets, par exemple issue d'une image mémoire. Chaque élément est vérifié par rapport à la signature de la clé : une clé erronée donne donc `Wrong password or key`. La ligne de la clé maîtresse elle-même indique `GivenKey` et ne répète pas la clé. |
| `CREDHIST` (trouvé avec `-d`) | Une fois le fichier ouvert avec le mot de passe ou le hachage actuel, son entrée la plus récente donne les hachages du mot de passe précédent, qui ouvrent l'entrée suivante, et ainsi de suite. Les clés maîtresses encore chiffrées avec l'un de ces mots de passe s'ouvrent alors aussi (`KeySource` `CredHist`). |

Un mot de passe ou un hachage est associé à un utilisateur avec `USER=`, où `USER` est le nom d'un dossier de
profil, comme dans `--password analyst=...`, ou un SID, comme dans `--ntlm-hash S-1-5-21-...-1105=...`. Une valeur
sans `USER=` est essayée pour tous les utilisateurs. Les noms d'utilisateur Windows ne peuvent pas contenir `=` :
le premier `=` termine donc le nom de l'utilisateur ; fournissez un mot de passe contenant `=` sous la forme
`*=PASSWORD` pour l'essayer pour tous les utilisateurs. Chaque option peut être répétée. Une clé maîtresse située
hors d'un dossier `Protect\<SID>` n'est essayée qu'avec les valeurs fournies pour un SID, car le SID fait partie
de la clé.

Windows crée une nouvelle clé maîtresse tous les 90 jours et conserve les anciennes, si bien que les anciens blobs
s'ouvrent toujours. Lorsqu'un utilisateur change son mot de passe, Windows chiffre à nouveau les clés maîtresses
existantes avec le nouveau et ajoute l'ancien mot de passe à CREDHIST. Un fichier de clé maîtresse antérieur au
changement, par exemple dans un cliché instantané de volume ou une collecte antérieure, reste chiffré avec l'ancien
mot de passe, et CREDHIST l'ouvre. Lorsqu'un administrateur réinitialise un mot de passe,
l'ancien n'est pas ajouté à CREDHIST, car Windows ne le connaît pas : les clés chiffrées avec l'ancien mot de passe
ne s'ouvrent qu'avec cet ancien mot de passe lui-même ou avec la clé de sauvegarde du domaine.

## Secrets et `--reveal` { #reveal }

Pour `-o`, choisissez un dossier à accès restreint en dehors de l’arborescence des preuves. Juntei refuse les liens symboliques comme fichiers de destination. Avec `-C`, il ne remplace le rapport précédent qu’après avoir écrit le nouveau fichier avec succès. Sous Linux et macOS, seul le propriétaire y a accès par défaut. Sous Windows, vérifiez les autorisations du dossier. Si vous redirigez la sortie standard, le shell gère la création du fichier.

Sans `--reveal`, la sortie comporte les mêmes colonnes, mais `Secret` et `SecretFormat` sont vides et
`SecretLength` donne la longueur du secret en octets. Aucun hachage ni aucune autre valeur dérivée d'un secret
n'est écrit. Avec `--reveal`, Juntei affiche sur stderr un avertissement d'une ligne signalant que la sortie
contient des mots de passe et des clés déchiffrés, et `Secret` contient :

- le secret d'un identifiant ou d'un identifiant du coffre, sous forme de texte lorsqu'il s'agit d'un texte valide
  sans caractères de contrôle, sinon en hexadécimal (`Hex`). Les mots de passe de domaine (`CredentialType`
  `Domain password` et `Domain visible password`) et les identifiants du coffre sont lus en UTF-16LE (`SecretFormat`
  `UTF-16LE`). Les autres identifiants contiennent ce qu'a écrit le programme qui les a enregistrés : de l'UTF-16LE
  pour les outils propres à Windows, souvent de l'UTF-8 pour les autres, comme les assistants d'identification
  (credential helpers) de Git. Juntei les affiche en UTF-8 lorsqu'il s'agit d'un texte UTF-8 valide, sinon en
  UTF-16LE. Certains octets se lisent comme du texte dans les deux cas (le texte UTF-16LE `東山` est le texte UTF-8
  `qgq\`), et `Problems` indique alors que le secret se lit aussi comme du texte UTF-16LE ;
- une clé Wi-Fi telle qu'elle est écrite dans le profil (une phrase secrète sous forme de texte, une clé brute en
  hexadécimal) ;
- en hexadécimal : les clés maîtresses (64 octets), les deux clés de la stratégie du coffre l'une après l'autre,
  les clés de navigateur (32 octets) et, pour une entrée CREDHIST, le SHA-1 puis le hachage NT de l'ancien mot de
  passe (36 octets).

Les mots de passe, hachages et clés fournis sur la ligne de commande ne sont jamais écrits dans la sortie, le
journal, `Problems` ni les messages d'erreur. Une option dont la valeur est mal formée est désignée par son nom,
pas par sa valeur. Ces mots de passe, hachages et clés peuvent toutefois rester dans l'historique du shell et dans
les journaux de processus de l'ordinateur d'analyse. Conservez une sortie contenant des secrets révélés avec
autant de soin que les preuves dont elle provient. `auto-parse` ne révèle jamais rien et n'accepte aucun mot de
passe.

## Usage légal et éthique { #legal-and-ethical-use }

Déchiffrer un identifiant peut nécessiter une autorisation légale, comme un mandat judiciaire, le consentement du
propriétaire ou la politique de votre organisation, même lorsque vous détenez les preuves. N'utilisez que les mots
de passe, hachages et clés que vous êtes autorisé à utiliser, n'ouvrez que ce dont l'enquête a besoin et traitez
ce que vous révélez comme une preuve. N'utilisez pas un identifiant récupéré pour vous connecter à un système ou à
un service, sauf si cela est explicitement autorisé.

## Précautions d'analyse { #analyst-cautions }

- **Les heures proviennent uniquement du contenu des fichiers.** Les clés maîtresses et les entrées CREDHIST ne
  contiennent aucune heure, et la dernière écriture d'un fichier du Gestionnaire d'identification se trouve dans la
  partie chiffrée : elle n'apparaît donc que lorsque le fichier est ouvert. La dernière écriture d'un identifiant
  du coffre est en clair. Les heures du système de fichiers ne sont jamais utilisées.
- **Un identifiant n'est pas une ouverture de session.** Un identifiant enregistré prouve que le profil l'a
  enregistré. Vérifiez les événements d'ouverture de session et les journaux RDP et SMB des deux côtés avant
  d'affirmer qu'il a été utilisé.
- **`Wrong password or key` recouvre plusieurs causes :** un mauvais mot de passe, le mot de passe d'un autre
  compte, un hachage NT fourni pour un compte local, une clé créée sous un ancien mot de passe sans son CREDHIST ou
  une clé maîtresse provenant d'un autre ordinateur. `Master key missing` signifie que l'élément désigne une clé
  maîtresse introuvable : collectez le dossier `Protect` de son propriétaire ou fournissez-le avec `--master-keys`.
- **L'utilisateur** est déduit du dossier de profil et du dossier `Protect\<SID>` du même profil (`UserSource`). Un
  élément dont la clé maîtresse a été trouvée prend le propriétaire de cette clé (`Master key`) lorsque le profil n'en
  donne aucun ou en donne un autre : les clés Wi-Fi, qui s'ouvrent avec les clés de SYSTEM, ou les éléments d'un
  dossier de profil qui contient des clés pour deux SID. Une entrée CREDHIST indique le SID auquel elle appartient.
- **Clés de navigateur liées à l'application.** Chrome 127 et les versions ultérieures chiffrent la clé en trois
  couches : une étape du service d'élévation de Chrome, signalée par un indicateur, puis la clé DPAPI de
  l'utilisateur, puis la clé utilisateur de SYSTEM. Juntei les ouvre dans l'ordre inverse. Les indicateurs `1`
  (AES-256-GCM) et `2` (ChaCha20-Poly1305) sont ouverts ; l'indicateur `3` chiffre la clé avec une clé du stockage de
  clés CNG de Windows, que Juntei ne lit pas, et la clé est alors signalée comme `Not supported`, avec l'indicateur
  dans `Flags`. Une clé stockée sans l'étape de l'indicateur (32 octets) est lue telle quelle.
- **Les dommages** sont signalés sans être bloquants : un fichier tronqué ou endommagé conserve ce qui a pu être lu,
  et `Problems` indique ce qui n'allait pas. Une entrée CREDHIST endommagée arrête la chaîne à cette entrée, si bien
  que les mots de passe plus anciens restent inaccessibles. Les clés maîtresses et les entrées CREDHIST de plus de
  100 000 itérations PBKDF2 (Windows 10 et 11 en écrivent 8 000) ne sont pas essayées, et une exécution cesse
  d'essayer des clés après 100 000 000 d'itérations PBKDF2 (environ une minute), afin que des fichiers piégés ne
  puissent pas la bloquer : les deux cas sont signalés comme `Not tried`. Si une exécution atteint cette limite,
  indiquez chaque mot de passe ou hachage pour son seul utilisateur (`USER=`) ou analysez moins de fichiers.

## Analyser avec Juntei { #parse-with-juntei }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-dpapi <-d <DIR>|-f <FILE>> [OPTIONS]

Input:
  -d, --directory <DIR>    Directory to search recursively for master keys, CREDHIST, credentials, vaults, Wi-Fi profiles, Chromium Local State files and SYSTEM and SECURITY hives
  -f, --file <FILE>        File path to one master key, Preferred, CREDHIST, credential, vault (.vpol, .vcrd), Wi-Fi profile (.xml) or Local State file
      --master-keys <DIR>  Directory to search for master keys as well (repeatable)

Keys:
      --password <[USER=]PASSWORD>  A user's password: [USER=]PASSWORD, USER a profile folder name or SID; without USER= it is tried for every user, and *=PASSWORD tries a password containing = for every user (repeatable)
      --ntlm-hash <[USER=]HASH>     A user's NT hash: [USER=]HASH, 32 hexadecimal digits (repeatable)
      --pvk <FILE>                  Domain backup key: an unencrypted .pvk file, for domain users' master keys (repeatable)
      --master-key <GUID:HEX>       A decrypted master key: GUID:HEX, the 64-byte key or its 20-byte SHA-1 (repeatable)
      --dpapi-system <HEX>          DPAPI_SYSTEM: the machine key then the user key in hexadecimal (repeatable). Read from SYSTEM and SECURITY hives that -d finds

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
  -C, --clobber             Overwrite files when saving
      --reveal              Write decrypted passwords and keys to the Secret column (otherwise only their length)

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
# What is there, without keys (and what the collected hives' DPAPI_SYSTEM opens)
juntei parse-dpapi -d evidence/HOST1 -o dpapi.csv
# A user's password, with the secrets
juntei parse-dpapi -d evidence/HOST1 --password 'analyst=<password>' --reveal -o dpapi-revealed.csv
# Every domain user, with the domain backup key
juntei parse-dpapi -d evidence/ --pvk backupkey.pvk -t jsonl
# One credential file, with its owner's Protect folder collected elsewhere
juntei parse-dpapi -f Credentials/<FILE> --master-keys Protect/ --ntlm-hash '<SID>=<hash>'
```

Sans `-o` ni `-t`, seul un résumé s'affiche : les fichiers trouvés, les clés maîtresses, le nombre de valeurs
`DPAPI_SYSTEM` fournies par les ruches et les enregistrements de chaque type, avec le nombre de ceux qui ont été
déchiffrés. Avec `-t csv`, `-t json` ou `-t jsonl` et sans `-o`, les enregistrements sont écrits sur stdout.
Ajoutez `-C` pour écraser une sortie existante. Lorsqu'aucun fichier n'est trouvé, Juntei affiche
`No DPAPI files (...) were found in <DIR>`. Les fichiers de plus de 16 Mio (64 Mio pour `Local State`) sont
signalés et ne sont pas lus.

## Champs de sortie { #output-fields }

| Champ | Interprétation |
|---|---|
| `RecordType` | `MasterKey`, `CredHist`, `Credential`, `VaultPolicy`, `VaultCredential`, `WifiProfile` ou `BrowserKey`. |
| `Decrypted` | `Yes` lorsque la partie protégée a été ouverte (ou que la clé Wi-Fi est en clair), sinon `No`. |
| `KeySource` | Ce qui l'a ouvert : `Password`, `NTLMHash`, `CredHist` (un ancien mot de passe issu de CREDHIST), `DomainBackupKey`, `DPAPISystem`, `GivenKey` ou `Unprotected` (une clé Wi-Fi en clair). Pour une clé de navigateur liée à l'application, la source de chaque couche est indiquée. |
| `Reason` | Pourquoi l'élément n'a pas été ouvert : `No key given`, `Wrong password or key`, `Master key missing`, `Master key damaged`, `Vault policy missing`, `Damaged`, `Not supported`, `Not tried` ou `No secret stored`. |
| `MasterKeyGUID` | Le GUID de la clé maîtresse, ou de la clé maîtresse dont un élément a besoin (deux pour une clé liée à l'application : celle de SYSTEM, puis celle de l'utilisateur). |
| `User`, `UserSID`, `UserSource` | Le propriétaire, et ce qui l'indique : `Profile folder`, `Protect folder`, `System profile`, `Master key` ou `CREDHIST entry`. |
| `LastWritten` | La dernière écriture d'un identifiant (une fois ouvert) ou d'un identifiant du coffre, en UTC. |
| `PreferredExpiryTime`, `Preferred` | Pour une clé maîtresse : l'expiration que lui attribue le fichier `Preferred` (UTC), et si ce fichier la désigne. |
| `Version`, `Flags` | La version de la clé maîtresse ou de l'entrée CREDHIST et les indicateurs de la clé maîtresse ; les indicateurs d'un identifiant ; l'indicateur d'une clé liée à l'application. |
| `HashAlgorithm`, `CipherAlgorithm`, `Rounds` | La façon dont la clé maîtresse ou l'entrée CREDHIST est protégée, par exemple `SHA-512`, `AES-256` et `8000`. |
| `Sections` | Les sections du fichier de clé maîtresse : `MasterKey`, `BackupKey`, `CredHist` et `DomainKey`. |
| `CredHistGUID`, `DomainKeyGUID` | L'entrée CREDHIST à laquelle la clé maîtresse ou l'entrée est liée, et le GUID de la clé de sauvegarde du domaine. |
| `Description` | La description du blob, par exemple `Local Credential Data`, `Enterprise Credential Data` ou `Google Chrome`. |
| `Name` | Le nom du coffre, le nom convivial de l'identifiant du coffre ou le nom du profil Wi-Fi. |
| `Target`, `TargetAlias`, `Identity` | Ce à quoi sert un identifiant (par exemple `Domain:target=TERMSRV/rdp.example.test` ou `LegacyGeneric:target=...`), son alias et le nom d'utilisateur enregistré avec lui. Pour les identifiants du coffre, la ressource et le nom d'utilisateur. |
| `CredentialType`, `Persist` | `Generic`, `Domain password`, `Domain certificate`, `Domain visible password`, etc. ; `Session`, `Local machine` ou `Enterprise` (suit le profil itinérant). |
| `Comment`, `CredentialAttributes` | Le commentaire d'un identifiant et les noms de ses attributs. Les valeurs des attributs ne sont pas écrites, car elles peuvent contenir des secrets. |
| `Schema` | Le nom du schéma d'un identifiant du coffre, issu de son fichier `.vsch` ou des schémas connus de Windows, sinon son GUID. |
| `SSID`, `Authentication`, `Encryption`, `KeyType` | Le nom et la sécurité d'un réseau Wi-Fi, et le type de la clé (`passPhrase` ou `networkKey`) ; pour une clé de navigateur, `encrypted_key` ou `app_bound_encrypted_key`. |
| `Browser`, `ProfilePath` | Le navigateur, déduit du chemin de `Local State`, et son dossier `User Data`. |
| `Secret`, `SecretLength`, `SecretFormat` | Consultez [Secrets et `--reveal`](#reveal). |
| `SourceFile` | Le fichier, relatif au répertoire d'entrée. |
| `Problems` | Un fichier tronqué ou endommagé, un blob dont la signature ne correspond pas à sa clé maîtresse, une structure inconnue et d'autres remarques du même ordre. Ne les masquez pas. |

JSON et JSONL conservent les mêmes champs : les nombres sont des nombres, `Problems` est une liste et les valeurs
vides valent `null`.

## Analyse automatique { #automatic-parsing }

`auto-parse` exécute `parse-dpapi -d` sur chaque ordinateur collecté et enregistre les données dans
`Accounts/DPAPI.csv` (ou `.json`/`.jsonl`), avec `DPAPI-logs.txt`. Il ne fournit aucun mot de passe et ne révèle
jamais rien : les enregistrements contiennent les métadonnées décrites ci-dessus et ce qu'ouvre le propre
`DPAPI_SYSTEM` de l'ordinateur (profils Wi-Fi, identifiants de SYSTEM et clés machine), avec seulement la longueur
des secrets. Exécutez vous-même `parse-dpapi` avec des éléments de clé pour ouvrir le reste. Avec les images VHDX
et E01, les fichiers DPAPI, les schémas des coffres et les ruches `SYSTEM` et `SECURITY` sont extraits avant
l'analyse.

## Comportement dans la chronologie { #timeline-behavior }

`super-timeline` crée trois types d'événements, avec l'utilisateur, la clé maîtresse, la source de la clé ainsi que la
cible, le nom d'utilisateur, le type et le commentaire de l'identifiant dans les détails. Aucun événement ne
contient de secret, même à partir d'une sortie produite avec `--reveal`.

| Événement | Source | Chemin |
|---|---|---|
| `Credential Manager credential last written` | `LastWritten` d'un identifiant ouvert | La cible, sinon le fichier |
| `Vault credential last written` | `LastWritten` | La cible, sinon le fichier |
| `DPAPI preferred master key expires` | `PreferredExpiryTime` | Le GUID de la clé maîtresse |

L'expiration est une échéance, pas un événement qui s'est produit, mais elle date la clé actuelle : Windows l'a
fixée 90 jours après avoir créé la clé. Elle montre donc que DPAPI était utilisée dans ce profil environ 90 jours
avant l'expiration.

## Stratégie d'investigation { #investigation-strategy }

1. Exécutez d'abord `parse-dpapi` sans clé, ou lisez `Accounts/DPAPI.csv` : vous voyez ainsi quels profils
   contiennent des identifiants et des coffres, quels réseaux Wi-Fi l'ordinateur connaissait et ce qu'ouvrent les
   propres clés de l'ordinateur, sans toucher à aucun secret.
2. Lisez les identifiants de SYSTEM qui ont été ouverts : les cibles `Domain:batch=TaskScheduler:Task:{GUID}` sont
   des tâches planifiées stockées avec un mot de passe, et le nom d'utilisateur indique le compte sous lequel elles
   s'exécutent. Comparez-les avec [Fichiers des tâches planifiées](scheduled-tasks.md) et [TaskCache](taskcache.md).
3. Avec une autorisation et des éléments de clé, ouvrez les identifiants des utilisateurs. Les cibles
   `TERMSRV/<host>` sont des connexions Bureau à distance enregistrées, les cibles `Domain:target=<host>` des
   partages réseau et d'autres ouvertures de session Windows : comparez-les avec
   [Accès à distance (côté utilisateur)](remote-access.md), [Cache bitmap RDP](rdp-cache.md) et les événements
   d'ouverture de session des ordinateurs distants.
4. Utilisez `LastWritten` et l'expiration de la clé préférée pour situer l'enregistrement des identifiants dans la
   chronologie, et les entrées CREDHIST pour compter les changements de mot de passe.

## Versions testées { #tested-versions }

Les tests utilisent une collecte synthétique écrite par le propre générateur de Juntei (`test_files/dpapi/`) : un
compte local avec trois mots de passe, une clé maîtresse de style Vista en HMAC-SHA-1 et 3DES, une chaîne
CREDHIST, huit fichiers du Gestionnaire d'identification, un coffre contenant un identifiant web et un identifiant
d'application, des clés Chrome, Edge, Brave et Chromium avec les indicateurs liés à l'application 1, 2 et 3, deux
comptes de domaine avec une clé de sauvegarde du domaine, des ruches SYSTEM et SECURITY avec `DPAPI_SYSTEM`, des
clés machine et des clés utilisateur de SYSTEM, un identifiant de tâche planifiée, des profils Wi-Fi et 16 fichiers
endommagés. Des fichiers écrits par Windows 11 version 26H2 (build 26300) pour un compte local temporaire couvrent
un véritable changement de mot de passe : les clés maîtresses d'avant et d'après, CREDHIST, six identifiants, un
coffre avec deux identifiants et les clés d'Edge 159 et de Brave 1.101 (Chromium 159). Le module `dpapi` et `secretsdump`
d'impacket ouvrent chacun de ces secrets à l'identique ; consultez [Validation](../resources/validation.md#dpapi).
Edge et Brave n'ont pas écrit de clés liées à l'application sur l'ordinateur du laboratoire ; les étapes des
indicateurs ont donc été testées sur des contenus créés pour les tests : dans les fichiers synthétiques et, sur
l'ordinateur du laboratoire, à l'intérieur de deux couches DPAPI écrites par Windows. Aucune clé écrite par Chrome
lui-même n'était disponible.

## Plus de détails { #further-details }

- [Secrets LSA](lsa-secrets.md) : si l'ordinateur détient `DPAPI_SYSTEM` et quand il a été défini
- [Comptes locaux SAM](sam.md) et [Comptes Active Directory](ntds.md) : les comptes derrière les SID
- [Navigateurs web](browser.md) : l'historique, les téléchargements et les cookies des navigateurs
- [Réseaux](networks.md) : quand l'ordinateur s'est connecté à un réseau Wi-Fi
- [Microsoft : CryptProtectData](https://learn.microsoft.com/en-us/windows/win32/api/dpapi/nf-dpapi-cryptprotectdata)
- [Microsoft : résoudre les problèmes liés à l'API de protection des données](https://learn.microsoft.com/en-us/troubleshoot/windows-server/certificates-and-public-key-infrastructure-pki/troubleshoot-dpapi)
- [Microsoft : structure CREDENTIALW](https://learn.microsoft.com/en-us/windows/win32/api/wincred/ns-wincred-credentialw)
- [Module DPAPI d'impacket](https://github.com/fortra/impacket/blob/master/impacket/dpapi.py)
