# Base de données de l'autorité de certification AD CS { #ad-cs-certification-authority-database }

## Ce que la base de données enregistre { #what-the-database-records }

Une autorité de certification (AC) des Services de certificats Active Directory (AD CS) conserve chaque demande de
certificat qu'elle reçoit dans une base de données ESE qui porte son nom. Quatre de ses tables indiquent qui a demandé
quel certificat et ce qu'il est advenu de la demande :

- `Requests` : une ligne par demande, avec le compte auquel elle est destinée (`$RequesterName`), le compte qui l'a
  soumise (`$CallerName`), les heures auxquelles l'AC l'a reçue et traitée, son issue (délivré, en attente, refusé,
  en échec ou révoqué), le code et le message d'état, ainsi que l'heure et le motif de la révocation.
- `Certificates` : le certificat délivré et la copie de ses champs que conserve l'AC (numéro de série, validité,
  objet, modèle, longueur de clé, empreinte SHA-1).
- `RequestAttributes` : les paires nom-valeur qui accompagnaient la demande, comme le modèle, l'ordinateur demandeur
  et un attribut `SAN`.
- `CertificateExtensions` : les extensions du certificat, ou d'une demande qui n'a pas abouti à un certificat, avec
  l'auteur de chacune (la demande, le module de stratégie, un administrateur).

Juntei écrit un enregistrement par demande, joint aux trois autres tables. Il décode le certificat délivré : numéro de
série, validité, objet et émetteur, autres noms de l'objet (UPN, nom DNS, adresse e-mail, URL et autres),
utilisations améliorées de la clé et stratégies d'application, modèle et extension SID
(`szOID_NTDS_CA_SECURITY_EXT`, 1.3.6.1.4.1.311.25.2). Il signale les cas où la demande ou son certificat désigne une
identité autre que celle du demandeur, et indique si le certificat permet l'authentification du client. Dans une enquête ESC1, un utilisateur peut avoir obtenu un certificat au nom d’un administrateur du domaine. Vérifiez le mappage des certificats sur le contrôleur de domaine et recherchez des traces indépendantes d’authentification.

<span class="evidence-strength">Meilleure conclusion :</span> l'AC a reçu la demande du compte demandeur à l'heure
enregistrée et, comme enregistré, a délivré le certificat, refusé la demande ou échoué à la traiter ; un certificat
délivré désigne les identités enregistrées et autorise les usages enregistrés.

## Emplacement et collecte { #location-and-collection }

```text
C:\Windows\System32\CertLog\<CA name>.edb
C:\Windows\System32\CertLog\edb.chk, edb*.log, edbres*.jrs   (transaction logs)
```

Les valeurs de registre `DBDirectory` et `DBLogDirectory` sous
`HKLM\SYSTEM\CurrentControlSet\Services\CertSvc\Configuration` peuvent placer la base de données et ses journaux dans
un autre dossier. Le service CertSvc garde la base de données ouverte tant qu'il s'exécute : collectez l'intégralité
du dossier `CertLog` avec un collecteur forensique ou à partir d'un cliché instantané de volume, ou utilisez une
sauvegarde faite avec `certutil -backupDB`, qui contient la base de données et ses journaux.

!!! warning "Bases de données « dirty »"
    Une base de données copiée depuis une AC en cours d'exécution est généralement « dirty » : les demandes et les
    modifications les plus récentes peuvent encore ne se trouver que dans ses journaux de transactions. Juntei rejoue
    en mémoire les journaux situés à côté de la base de données, sans modifier aucun fichier, et l'indique.
    `--no-log-replay` lit la base de données telle qu'elle a été collectée. Voir
    [Rejeu des journaux ESE](../commands/ese-recover.md).

`-d` examine les fichiers `.edb` de `CertLog` et reconnaît les autres bases de la CA grâce à la table `Requests`. Pour une base déplacée, indiquez la collecte complète de l’hôte avec la ruche `SYSTEM`. `auto-parse` utilise `DBDirectory`, `DBLogDirectory` et `DBSystemDirectory` pour retrouver la base, les journaux et le point de contrôle sur les volumes collectés du même hôte. Si vous indiquez un seul volume, la recherche s’y limite. Pour les sauvegardes non enregistrées dans une image, Juntei examine les 4 premiers Mio du fichier ESE. Utilisez `-f` si une base connue manque.

## Précautions d'analyse { #analyst-cautions }

- **Une note est une piste, pas un verdict.** Les certificats de serveur web désignent des noms d'hôte, les agents
  d'inscription demandent des certificats pour d'autres utilisateurs, et un compte renommé conserve ses certificats.
  Lisez le modèle, l'appelant et les attributs de la demande avant de conclure.
- **Demandeur et appelant.** `Requester` est le compte auquel le certificat est destiné ; `Caller` a soumis la
  demande. Ils diffèrent lorsqu'un agent d'inscription demande un certificat pour le compte d'un autre utilisateur
  (ce qu'exploite ESC3).
- Comparez la colonne `UPN` de la CA (`$UPN`) au SAN du certificat. La CA peut enregistrer un nom modifié avant l’inscription. Même si les deux concordent, un certificat d’authentification client reçoit une note si une demande antérieure acceptée pour ce compte diffère. Il en reçoit une aussi si l’UPN diffère du nom du compte et n’a pas de partie domaine, ou désigne un compte d’ordinateur, le compte Administrator intégré ou un autre compte ayant demandé des certificats à cette CA. Un UPN qui diffère seulement du nom du compte, comme un UPN au format e-mail, ne reçoit pas de note. Vérifiez les modifications de `userPrincipalName` dans l’événement [5136](https://learn.microsoft.com/en-us/windows/security/threat-protection/auditing/event-5136) du contrôleur de domaine. La base seule ne permet pas de conclure à ESC9 ou ESC10.
- **Les SID sont comparés au sein de la base de données.** Un SID n'est associé à un compte que par les propres
  certificats de ce compte dans la même base de données. Sans eux, seul le compte Administrateur intégré d'un domaine
  (RID 500) est reconnu.
- **Une demande refusée ou en échec montre ce qui a été demandé.** Ses noms et ses usages proviennent de ses lignes
  dans `CertificateExtensions` (`ExtensionSource` vaut `CertificateExtensions`), et non d'un certificat.
- **L'horloge de l'AC.** `SubmittedTime`, `ResolvedTime` et `RevokedTime` sont les heures de l'AC, en UTC.
  `NotBefore` précède généralement la soumission de 10 minutes, pour tenir compte des écarts d'horloge.
  `RevocationEffectiveTime` est choisi par l'administrateur qui a révoqué le certificat et peut être fixé dans le
  passé.
- La publication ne prouve ni la consultation de la liste par un contrôleur de domaine ni la réussite d’une connexion.
- **Un trou ne prouve pas une suppression.** Les administrateurs peuvent supprimer des lignes
  (`certutil -deleterow`), mais ESE peut aussi sauter un `RequestID` après un redémarrage de l'AC : la base de données
  de test synthétique de Juntei, écrite avec le moteur ESE de Windows lui-même, présente un tel trou.

## Analyser avec Juntei { #parse-with-juntei }

```text
Usage: juntei parse-ese certlog <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find CA databases (.edb in CertLog folders, or with the CA tables)
  -f, --file <FILE>      Parse one CA database, whatever its name
      --no-log-replay    Read a dirty database as it is

Output:
  -o, --output <FILE>       Save records
      --crl-output <FILE>   Also save certificate revocation lists in this format
  -t, --output-type <TYPE>  csv, json, or jsonl
  -C, --clobber             Overwrite an existing output
```

```bash
juntei parse-ese certlog -d CertLog -o certlog.csv --crl-output crls.csv
juntei parse-ese certlog -f EXAMPLE-CA.edb -t jsonl | jq 'select(.IdentityNotes | length > 0)'
juntei parse-ese certlog -f EXAMPLE-CA.edb -t jsonl \
  | jq 'select(.ClientAuthentication | length > 0) | {RequestID, Requester, SanUPN, Template}'
```

CSV est le format de fichier par défaut. Avec `-t json` ou `-t jsonl` et sans `-o`, les enregistrements sont écrits
sur stdout. Sinon, sans `-o`, seul un résumé s'affiche : les demandes par issue, les certificats décodés, les demandes
comportant des notes d'identité et celles dont le certificat permet l'authentification du client pour une autre
identité. Ajoutez `-C` pour écraser une sortie existante. La sortie n'est jamais écrite par-dessus l'un des fichiers
d'entrée, même avec `-C`.

Les demandes sont triées par chemin de base puis par `RequestID`. Les certificats sans demande sont conservés. Consultez `Problems` et le journal pour les lacunes et erreurs de décodage.

## Champs de sortie { #output-fields }

| Champ | Interprétation |
|---|---|
| `SubmittedTime` | Heure à laquelle l'AC a reçu la demande (`SubmittedWhen`, UTC). |
| `ResolvedTime` | Heure à laquelle elle a délivré le certificat, refusé la demande ou échoué à la traiter (`ResolvedWhen`, UTC) ; pour une demande délivrée depuis la file des demandes en attente, heure de la délivrance. |
| `RevokedTime` | Heure à laquelle la révocation a été enregistrée (`RevokedWhen`, UTC). |
| `RevocationEffectiveTime` | Date à partir de laquelle la révocation s'applique (`RevokedEffectiveWhen`, UTC), telle que l'administrateur l'a fixée. |
| `RequestID` | Le numéro de la demande dans la base de données. |
| `Disposition`, `DispositionValue` | L'issue de la demande, et le nombre stocké (voir [Dispositions](#dispositions)). |
| `Requester` | Le compte auquel la demande est destinée (`DOMAIN\user` ; les comptes d'ordinateur se terminent par `$`). |
| `Caller` | Le compte qui a soumis la demande. |
| `RequestMachine` | Le nom DNS de l'ordinateur demandeur, tiré de l'attribut `rmd`, ou son nom, tiré de `ccm`. |
| `Template` | Le nom du modèle : l'attribut `CertificateTemplate`, l'extension de nom de modèle du certificat, ou le `$CertificateTemplate` de l'AC lorsqu'il s'agit d'un nom. |
| `TemplateOID` | L'identificateur d'objet du modèle, pour les modèles de version 2 et ultérieures. |
| `SubjectDN` | L'objet du certificat tel que l'AC l'a enregistré, ou tel que le certificat le contient. |
| `RequestSubjectDN` | L'objet que la demande a demandé. |
| `UPN` | Le `$UPN` de l'AC (voir les précautions ci-dessus). |
| `SanUPN`, `SanDNS`, `SanEmail`, `SanURL` | Les autres noms de l'objet de ces types. |
| `SanSID` | Les SID des URL de SAN de la forme de mappage fort `tag:microsoft.com,2022-09-14:sid:<SID>`. |
| `SanOther` | Les autres noms de l'objet restants : `GUID={…}` (le GUID de l'objet d'annuaire d'un ordinateur), `IP=`, `DirName=`, `RID=`, et `<OID>=#<hex>` pour les autres noms. |
| `ExtensionSID` | Le SID de l'extension SID, que Windows utilise pour le mappage fort des certificats. |
| `ExtensionSource` | L'endroit où les noms, les usages et le SID ont été lus : `Certificate`, ou `CertificateExtensions` pour une demande sans certificat. |
| `RequestedSAN` | L'attribut de demande `SAN`, tel que le demandeur l'a envoyé (`upn=…&dns=…`). L'AC ne l'utilise que lorsque `EDITF_ATTRIBUTESUBJECTALTNAME2` est activé (ESC6). |
| `EnhancedKeyUsage`, `ApplicationPolicies` | Les usages figurant dans les deux extensions, par leur nom (les identificateurs d'objet sans nom restent tels quels). |
| `ClientAuthentication` | Les usages qui permettent au certificat d'authentifier un client : `Client Authentication`, `Smart Card Logon`, `PKINIT Client Authentication` ou `Any Purpose`, ou `No EKU (any purpose)` pour un certificat qui n'a aucune des deux extensions. Vide lorsqu'aucun certificat n'a été décodé. |
| `IdentityNotes` | Les cas où la demande ou son certificat désigne une autre identité (voir [Notes d'identité](#identity-notes)). |
| `SerialNumber` | Le numéro de série du certificat, en hexadécimal minuscule. |
| `NotBefore`, `NotAfter` | La validité du certificat (UTC, secondes entières). |
| `CertificateHash` | L'empreinte numérique (thumbprint) SHA-1 du certificat. |
| `KeyAlgorithm`, `KeyLength` | L'algorithme de la clé publique et sa longueur en bits. |
| `IssuerDN` | L'émetteur du certificat. |
| `RequestType`, `RequestTypeValue` | Le format de la demande et la façon dont elle est arrivée (`PKCS10, Full Response`), et le nombre stocké. |
| `RequestFlags`, `RequestFlagsValue` | Les indicateurs de la demande, par leur nom (`Force UTF-8`, `Enroll on behalf of`, `Renewal`, `Publish error` et autres), et le nombre stocké. |
| `StatusCode`, `Status` | Le résultat sous forme de HRESULT, et son nom (`CERTSRV_E_TEMPLATE_DENIED`). |
| `DispositionMessage` | Le message de l'AC, par exemple `Denied by Policy Module` avec le motif, ou `Resubmitted by DOMAIN\admin`. |
| `RevocationReason`, `RevocationReasonValue` | Le motif de révocation du certificat (`Key compromise`, `Superseded`, `Certificate hold` et autres), et le nombre stocké. Vide si le certificat n'a pas été révoqué. |
| `RequestAttributes` | Chaque attribut de la demande sous la forme `name=value`. |
| `Extensions` | Chaque ligne de `CertificateExtensions` pour la demande : identificateur d'objet, nom, auteur de l'ajout, et si l'extension est critique ou désactivée. |
| `SourceFile` | La base de données, relative au répertoire d'entrée. |
| `Problems` | Ce qui n'a pas pu être lu, et les colonnes de l'AC qui ne correspondent pas au certificat. Ne les masquez pas. |

JSON et JSONL conservent les mêmes champs dans le même ordre : les nombres restent des nombres, les listes sont des
tableaux et les valeurs vides valent `null`. En CSV, les éléments d'une liste sont séparés par `|`.

## Dispositions { #dispositions }

| Valeur | `Disposition` | Signification |
|---:|---|---|
| 8 | `Active` | En cours de traitement |
| 9 | `Pending` | En attente qu'un gestionnaire de certificats l'approuve ou la refuse |
| 12 | `Foreign certificate` | Un certificat importé d'une autre AC |
| 15 | `CA certificate` | Le propre certificat de l'AC |
| 16 | `CA certificate chain` | Un certificat de la chaîne de l'AC |
| 17 | `KRA certificate` | Un certificat d'agent de récupération de clé |
| 20 | `Issued` | Délivré |
| 21 | `Revoked` | Délivré, puis révoqué |
| 30 | `Failed` | L'AC n'a pas pu la traiter, par exemple dans le cas d'une demande qui ne désigne aucun modèle |
| 31 | `Denied` | Refusée par le module de stratégie ou par un gestionnaire de certificats |

## Notes d'identité { #identity-notes }

Chaque note indique ce qui a été trouvé, dans cet ordre :

| Note | Quand |
|---|---|
| `Allows client authentication for an identity other than the requester: …` | L'une des six notes qui la suivent, jusqu'à celle du RID 500, est présente et le certificat permet l'authentification du client (les usages sont listés). |
| `SAN UPN … does not match the requester …` | La partie utilisateur de l'UPN n'est pas le nom du compte demandeur, et l'UPN n'est pas le `$UPN` de l'AC. |
| `SAN DNS name … does not match the requesting computer …` | Un ordinateur a demandé un certificat pour un nom d'hôte qui n'est pas le sien (les domaines parents de son propre nom ne sont pas signalés). |
| `SAN DNS name … is in a client authentication certificate requested by a user account` | Un utilisateur a demandé un certificat d'authentification du client qui désigne un hôte. |
| `SID … is in the SID extension of the certificate that … requested (request …)` | Le SID de l'extension SID ou d'une URL de SAN appartient à un autre compte, d'après le propre certificat de ce compte dans la base de données. |
| `SID … differs from SID … in the SID extension of the requester's certificate of request …` | Les propres certificats du demandeur portent un autre SID. |
| `SID … is a domain's built-in Administrator account (RID 500)` | Le SID se termine par `-500`, le demandeur n'est pas un compte nommé `Administrator`, et aucun certificat de la base de données n'indique à qui il appartient. |
| `SAN URL SID … differs from the SID extension …` | Le certificat désigne deux SID différents. |
| `The SAN request attribute asked for … (…)` | L'attribut `SAN` demandait un UPN, un nom DNS ou une URL de SID qui n'est pas celui du demandeur ; la note précise si le certificat délivré le contient. |
| `Submitted by … on behalf of …` | L'appelant n'est pas le demandeur. |
| `SAN UPN … matches the CA record …` | Le SAN correspond à l’UPN enregistré par la CA, mais diffère d’une demande antérieure du même compte ou, de façon suspecte, du nom du compte (voir les précautions ci-dessus). Recherchez un changement d’UPN avant l’inscription. |

## Listes de révocation de certificats (CRL) { #crls }

Ajoutez `--crl-output` à `-o` pour enregistrer la table `CRLs` au même format avec une ligne par liste, même vide. `auto-parse` écrit `Accounts/CertLog-CRLs.csv` ou son équivalent JSON. `super-timeline` affiche la publication initiale et la dernière tentative si elle est distincte, sans les dates prévues.

| Champ | Interprétation |
|---|---|
| `IssuerDN`, `CA-KeyID`, `CRL-RowID`, `PartitionIndex`, `CRL-Number`, `Kind`, `MinBase` | Émetteur et clé de CA, ligne, partition, numéro, type et numéro de base minimal. |
| `ThisUpdateTime`, `NextUpdateTime`, `EffectiveTime`, `PropagationCompleteTime` | Validité, prise d’effet et fin estimée de propagation. |
| `ThisPublishTime`, `LastPublishTime`, `NextPublishTime` | Publication initiale, dernière tentative et prochaine publication prévue. |
| `PublishAttempts`, `PublishFlags`, `PublishFlagsValue`, `PublishStatusCode`, `PublishError` | Tentatives, indicateurs, valeur brute, état et détails. Zéro indique un succès déclaré par la CA. |
| `EntryCount`, `SerialNumbers`, `RemovedSerialNumbers` | Nombre enregistré, numéros de série et sous-ensemble retiré. |
| `SHA256`, `SourceFile`, `Problems` | Empreinte de la liste encodée, base source et erreurs de lecture. |

Comparez le numéro de série à la liste de base et aux listes delta applicables. Un retrait (motif 8) peut lever une suspension. Les 65 536 premiers numéros de série de chaque liste sont affichés et toute troncature est signalée. Juntei ne vérifie pas la signature. Les valeurs longues sont limitées à 16 Mio par ligne. Vérifiez les erreurs de lecture avant de conclure à l’absence d’un numéro dans une grande liste.

## Comportement dans la chronologie { #timeline-behavior }

`auto-parse` enregistre les données dans `Accounts/CertLog.csv` (ou `.json`/`.jsonl`) et les ajoute à la chronologie
combinée `-j` ; `-Z` convertit tous les champs horaires, y compris `NotBefore` et `NotAfter`. `super-timeline` crée
jusqu'à trois événements par demande, avec le demandeur comme utilisateur et, comme chemin, le premier UPN de SAN, à
défaut le premier nom DNS de SAN, à défaut l'objet :

| Champ | Événement |
|---|---|
| `SubmittedTime` | `AD CS certificate request submitted` |
| `ResolvedTime` | `AD CS certificate issued`, `AD CS certificate request denied`, `AD CS certificate request failed`, ou `AD CS certificate request resolved` pour les autres dispositions |
| `RevokedTime` | `AD CS certificate revoked` |

La validité, l'heure effective de la révocation et les notes d'identité restent dans les détails.

## Stratégie d'investigation { #investigation-strategy }

1. Commencez par le nombre, indiqué dans le résumé, de certificats d'authentification du client pour une autre
   identité, et lisez les champs `IdentityNotes`, `Template` et `RequestAttributes` de ces enregistrements.
2. Pour un certificat suspect, recherchez dans les journaux Security des contrôleurs de domaine les authentifications
   Kerberos effectuées avec lui (événement 4768 avec champs de certificat) et les ouvertures de session Schannel, et
   cherchez son numéro de série et son empreinte numérique dans d'autres éléments de preuve.
3. Vérifiez quels modèles ont été utilisés avec un attribut `SAN` ou un objet fourni dans la demande, et quels comptes
   les ont demandés ; comparez avec les paramètres des modèles dans Active Directory.
4. Comparez `Caller` et `Requester` pour repérer l'activité d'agents d'inscription, et examinez `DispositionMessage`
   pour trouver les demandes qu'un gestionnaire de certificats a soumises de nouveau.
5. Vérifiez si les certificats suspects ont été révoqués (`RevokedTime`) et si une CRL qui les liste a été publiée
   depuis.

## Versions testées { #tested-versions }

Les tests utilisent une base de données publique d'une AC Windows Server 2019 issue des tests de
fox-it/dissect.database, avec trois demandes ESC1, et une base de données synthétique écrite avec le moteur ESE de
Windows 11 lui-même selon la même disposition, laissée « dirty » avec ses journaux de transactions. Chaque champ de
chaque demande a été comparé à une lecture faite par dissect.database et le package Python `cryptography` ; voir
[Validation des parseurs](../resources/validation.md#ad-cs-certification-authority-database).

## Plus de détails { #further-details }

- [Microsoft : MS-CSRA, Certificate Services Remote Administration Protocol](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-csra/)
- [Microsoft : KB5014754, modifications de l'authentification par certificat sur les contrôleurs de domaine Windows](https://support.microsoft.com/en-us/topic/kb5014754-certificate-based-authentication-changes-on-windows-domain-controllers-ad2c23b0-15d8-4340-a468-4d4f3b188f16)
- [Microsoft : certutil](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/certutil)
- [SpecterOps : Certified Pre-Owned](https://specterops.io/wp-content/uploads/sites/3/2022/06/Certified_Pre-Owned.pdf)
- [fox-it/dissect.database](https://github.com/fox-it/dissect.database)
- [Velociraptor : Windows.ADCS.CertificateAuthority.EDB](https://docs.velociraptor.app/exchange/artifacts/pages/windows.adcs.certificateauthority.edb/)
- [Journalisation des accès utilisateur (UAL)](ual.md) : clients du rôle de l'AC, par jour
- [Microsoft MS-CSRA §3.1.1.4.1](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-csra/57f94966-f12a-479b-8ba6-f085704f274e)
- [Microsoft MS-CSRA §3.1.1.4.2](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-csra/814bb512-c0be-4812-867c-c2603a12ac8c)
- [RFC 5280 §5.3.1](https://www.rfc-editor.org/rfc/rfc5280.html#section-5.3.1)
- [Microsoft AD CS · DBDirectory](https://learn.microsoft.com/en-us/troubleshoot/windows-server/certificates-and-public-key-infrastructure-pki/move-certificate-server-database-log-files)
