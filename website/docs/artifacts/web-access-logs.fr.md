# Journaux d'accès web { #web-access-logs }

## Ce que les journaux enregistrent { #what-the-logs-record }

Apache httpd, Nginx et Apache Tomcat écrivent une ligne par requête dans leurs journaux d'accès. Sous Windows, ils sont
installés avec XAMPP ou WampServer, à partir des versions d'Apache Lounge et de nginx.org, ou dans des applications Java
qui embarquent Tomcat. La plupart des installations conservent les formats par défaut, qui sont tous des variantes du
Common Log Format :

```text
203.0.113.10 - analyst [26/Dec/2026:23:06:35 +0900] "GET /private/ HTTP/1.1" 200 42
host ident user [time] "request line" status bytes
```

- **Common** (`common` dans Apache et Tomcat) : l'adresse du client, l'ident (presque toujours `-`), l'utilisateur
  de l'authentification HTTP, l'heure avec le décalage UTC du serveur, la ligne de requête, le statut et la taille du
  corps de la réponse.
- **Combined** (`combined` dans les trois serveurs) : les mêmes champs, suivis des en-têtes `Referer` et `User-Agent`
  entre guillemets.
- **Hôte virtuel** : le `vhost_common` d'Apache et le `vhost_combined` de Debian placent le nom du site, ou
  `name:port`, en tête de ligne.
- **Champs supplémentaires** : tout ce qu'un format personnalisé ajoute après ces champs. Par exemple, la durée de
  traitement, les compteurs d'octets de mod_logio et l'adresse transmise (`"$http_x_forwarded_for"`) qu'ajoute le
  format `main` du `nginx.conf` de Nginx pour Windows.

<span class="evidence-strength">Meilleure conclusion :</span> un client situé à l'adresse journalisée a envoyé au
serveur la ligne de requête journalisée à l'heure journalisée, et le serveur a répondu avec le statut et la taille
journalisés. Le journal ne montre ni le corps de la requête, ni ce que l'application en a fait.

## Emplacement et collecte { #location-and-collection }

```text
C:\xampp\apache\logs\access.log
C:\xampp\tomcat\logs\localhost_access_log.<date>.txt
C:\wamp64\logs\access.log
C:\Apache24\logs\access.log
C:\Program Files\Apache Software Foundation\Apache2.4\logs\access.log
C:\nginx-<version>\logs\access.log
C:\Program Files\Apache Software Foundation\Tomcat <version>\logs\localhost_access_log.<date>.txt
```

Les administrateurs déplacent souvent les journaux sur un autre lecteur ou leur donnent le nom du site ; Juntei
reconnaît donc les journaux d'accès à leur contenu. L'entrée par répertoire et `auto-parse` lisent les 16 premiers Kio
de chaque fichier dont le nom ressemble à celui d'un journal : un fichier `.log` et ses copies issues de la rotation
(`access.log.1`, `access.log.2.gz`), ou un fichier dont le nom contient `access` et qui n'a pas d'extension, a une
extension `.txt` ou porte un numéro ou une date de rotation (`access_log`, `ssl_access_log-20261226`,
`localhost_access_log.2026-12-26.txt`). Le fichier est lu lorsqu'au moins une de ses 16 premières lignes est une ligne
de journal d'accès et qu'au moins la moitié d'entre elles le sont : les journaux d'erreurs, les journaux IIS et les
autres fichiers `.log` sont ainsi laissés de côté. Les copies compressées avec gzip sont lues de la même façon.
Utilisez `-f` pour un journal portant un autre nom.

Le serveur est déduit du nom du fichier (`nginx_access.log`, `tomcat_access.log`, le
`<prefix>_access_log.<date>.txt` de Tomcat) ou du plus proche des quatre dossiers parents qui en nomme un
(`xampp\apache`, `Apache24`, `nginx-1.30.6`, `Tomcat 10.1`, `apache-tomcat-10.1.63`, `wamp64`, `/var/log/nginx`,
`/var/log/httpd`). Un journal portant un autre nom dans un autre dossier est tout de même lu, avec un `Server` vide.

Collectez tout le dossier `logs`, y compris les copies issues de la rotation et les copies compressées. Le staging des
images disque copie les fichiers dont le nom contient `access` depuis les dossiers des serveurs, ainsi que tout autre
fichier portant l'un des noms ci-dessus et dont le début est un journal d'accès.

Juntei vérifie aussi les journaux archivés avec une date, comme `access.log-20261226.gz`. Si la première requête dépasse la taille de l’échantillon, Juntei examine son début puis valide l’enregistrement complet pendant l’analyse.

## Précautions d'analyse { #analyst-cautions }

- **L'adresse du client est celle de la connexion.** Derrière un proxy inverse ou un répartiteur de charge, c'est celle
  du proxy, sauf si le serveur a été configuré pour journaliser l'adresse transmise (mod_remoteip, le module realip de
  Nginx ou le `RemoteIpValve` de Tomcat). Une adresse transmise provient d'un en-tête que n'importe quel client peut
  envoyer.
- **Les heures sont celles des requêtes, pas celles de l'écriture.** Apache et Tomcat journalisent l'heure d'arrivée de
  la requête, Nginx l'heure à laquelle elle s'est terminée. Chaque ligne est écrite à la fin de la requête : la ligne
  d'une requête lente, avec son heure plus ancienne, peut donc suivre celles de requêtes plus récentes. Triez par
  `Timestamp`, et non par ligne, pour reconstituer une séquence.
- **Le nom d'utilisateur est celui que le client a envoyé.** `User` est l'utilisateur de l'authentification HTTP. Avec
  un statut `401`, c'est le nom que le client a essayé, et non un compte vérifié.
- **Le journal ne contient pas le corps des requêtes.** D'un POST vers un web shell, on ne voit que le chemin et la
  chaîne de requête. Cherchez les fichiers eux-mêmes et les processus créés par le compte du serveur.
- **Le statut et la taille décrivent la réponse.** Un `404` ou un `400` signifie que l'attaque n'a atteint aucune page,
  pas qu'il ne s'est rien passé. `BytesSent` est la taille du corps dans `common` et `combined` (`-` en l'absence de
  corps), et la taille avec les en-têtes lorsque le format journalise `%O`.
- **Les séquences d'échappement sont décodées.** Les serveurs écrivent les guillemets, les barres obliques inverses et
  les octets qui ne sont pas de l'ASCII imprimable sous forme de séquences d'échappement : Apache `\"`, `\\` et `\xhh`,
  Nginx `\xHH` (`\x22` pour un guillemet), Tomcat `\"`, `\\` et `\uXXXX`. Juntei les décode : les octets échappés qui
  forment de l'UTF-8 deviennent des caractères, et les caractères de contrôle et les octets qui ne sont pas de l'UTF-8
  sont écrits sous la forme `\xhh`. De ce fait, `\x41` dans une valeur peut être du texte envoyé par le client ou un
  octet décodé. `Raw` conserve la ligne telle qu'elle a été journalisée.
- **Les lignes de requête binaires ne sont pas du HTTP.** Une ligne de requête comme `\x16\x03\x01...` est une
  négociation TLS envoyée à un port HTTP en clair : un scanner ou un client mal configuré.
- **Le nom du serveur vient des noms de fichiers et de dossiers.** Il détermine les règles Sigma propres à un serveur
  qui s'appliquent. Vérifiez `Server` pour les journaux qui ont été renommés ou déplacés.

## Analyser avec Juntei { #parse-with-juntei }

```text
Usage: juntei parse-file web-access-logs <INPUT> -o <DIR> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find access logs
  -f, --file <FILE>      Parse one access log (plain text or gzip)
      --computer <NAME>  Computer name for the Comp column

Output:
  -o, --output <DIR>        Save the result tables
  -t, --output-type <TYPE>  csv, json or jsonl
  -C, --clobber             Replace existing result tables

Sigma:
      --sigma               Scan the requests with the bundled webserver rules
      --sigma-rules <PATH>  Also load webserver rules
      --rule-notices        Print the bundled rules' credits and licenses
```

```bash
juntei parse-file web-access-logs -d evidence/ -o web-logs --sigma
juntei parse-file web-access-logs -f access.log.2.gz -o web-logs -t jsonl
juntei parse-file web-access-logs -d C/nginx/logs -o web-logs --sigma-rules local-rules
```

Juntei écrit `WebAccessLogs-Requests` et, avec `--sigma` ou `--sigma-rules`, `WebAccessLogs-SigmaAlerts` dans le répertoire de
sortie, en CSV par défaut, ou en JSON ou JSONL avec `-t`. Ajoutez `-C` pour remplacer des tables existantes. La sortie
n'est jamais écrite par-dessus un fichier d'entrée, même avec `-C`. Le résumé compte les journaux par serveur, les
requêtes, les lignes qui ne sont pas des lignes de journal d'accès et, en cas d'analyse Sigma, les règles et leurs
correspondances.

Chaque ligne devient un enregistrement, fichier par fichier dans l'ordre des chemins, puis ligne par ligne. Les 64
premières lignes d'un fichier déterminent si ses lignes commencent par un hôte virtuel lorsqu'une ligne seule ne permet
pas de le savoir, par exemple quand le site et le client sont tous deux des noms d'hôte. Une ligne qui n'est pas une
ligne de journal d'accès conserve son enregistrement, avec une heure vide, `Raw` et la raison dans `Problems`. Les
lignes lues avec un problème, comme une requête contenant des guillemets que le serveur n'a pas échappés ou un agent
utilisateur sans guillemet fermant, conservent ce qui a été lu et indiquent ce qui n'allait pas. Les lignes de plus de
1 Mio sont signalées, mais pas lues. Un fichier gzip endommagé conserve les lignes situées avant le dommage, et
l'exécution se termine par une erreur.

## Règles Sigma { #sigma-rules }

`--sigma` analyse chaque requête avec les [règles webserver](https://github.com/Yamato-Security/iis-sigma-rules)
fournies qui ne sont pas réservées à IIS : les règles sans `service`, ou dont le service est `apache`, `nginx` ou
`tomcat` pour un journal de ce serveur. 21 des règles fournies s'appliquent (20 détections et une corrélation) : les
règles webserver génériques de SigmaHQ (injection SQL, script intersite, injection de modèle, traversée de répertoires,
charges utiles Java et JNDI, chaînes de web shells et de ReGeorg, chemins Windows, énumération du code source et des
noms courts, agents utilisateurs d'outils de reconnaissance et point de terminaison F5 iControl) et les règles de chemin
NemesIIS et IIS2Bleed de la communauté. Les règles du service IIS, comme celles de Yamato Security pour la traversée de
répertoires, la navigation forcée et les tentatives de deviner un mot de passe sous IIS, sont laissées de côté. Trois
règles lisent `sc-win32-status`, que les journaux d'accès n'ont pas : elles ne correspondent donc jamais ici, et la
corrélation IIS2Bleed fondée sur l'une d'elles ne se déclenche jamais.

Chaque requête est évaluée sous les noms de champs IIS W3C qu'utilisent les règles : `c-ip`, `cs-username`,
`cs-method`, `cs-uri-stem`, `cs-uri-query`, `cs-version`, `sc-status` et `sc-bytes`. Les lignes avec un hôte virtuel
ajoutent `s-sitename` et `s-port` ; les lignes combined ajoutent `cs(Referer)` et `cs(User-Agent)`. Un `-` journalisé
est une valeur nulle ; un champ que le format n'a pas est absent. Les vues décodées de l'URI de `parse-file iis` sont
ajoutées, si bien que les règles voient les mêmes valeurs pour une même requête dans l'un ou l'autre journal.
`--sigma-rules` ajoute vos propres règles et corrélations ; les règles destinées à un autre serveur ne sont pas
appliquées, et les règles réservées à IIS provoquent une erreur. Les corrélations regroupent les requêtes par
ordinateur, serveur, hôte virtuel et port, ou par dossier de journaux en l'absence d'hôte virtuel.

`--rule-notices` affiche les crédits et les textes de licence des règles fournies, comme avec
`parse-file iis`.

Avec `auto-parse`, les deux analyseurs partagent le chemin des règles personnalisées. Si celles-ci visent uniquement l’autre type de serveur, cet analyseur applique quand même les règles intégrées.

## Champs de sortie { #output-fields }

`WebAccessLogs-Requests` :

| Champ | Interprétation |
|---|---|
| `Comp` | Le nom d'ordinateur donné avec `--computer` (défini par `auto-parse`). |
| `Timestamp` | L'heure journalisée convertie en UTC (RFC 3339). Vide pour une ligne qui n'est pas une ligne de journal d'accès. |
| `TimeZoneOffset` | Le décalage UTC du serveur tel qu'il est journalisé, par exemple `+09:00`. |
| `SourceFile`, `SourceLine` | Le journal, relatif au répertoire d'entrée, et le numéro de ligne dans ce journal (après décompression). |
| `Server` | `Apache`, `Nginx` ou `Tomcat`, d'après le nom du fichier ou du dossier. Vide lorsque les noms ne l'indiquent pas. |
| `Site` | L'hôte virtuel, sans son port. |
| `ClientIP` | L'adresse ou le nom d'hôte du client tel qu'il est journalisé. |
| `Method`, `URIStem`, `URIQuery` | La méthode de la ligne de requête, son chemin et sa chaîne de requête (après le premier `?`), avec leur encodage URL tel qu'il est journalisé. Vides lorsque la ligne de requête n'a pas pu être découpée. |
| `Status` | Le statut HTTP. |
| `ServerPort` | Le port tiré du `name:port` placé en tête de ligne. |
| `BytesSent` | La taille journalisée. Vide pour `-`. |
| `User`, `Ident` | L'utilisateur de l'authentification HTTP et le champ ident. |
| `UserAgent`, `Referer` | Les en-têtes d'une ligne combined. |
| `HTTPVersion` | Le protocole, par exemple `HTTP/1.1`. Vide pour une requête HTTP/0.9. |
| `RequestLine` | La ligne de requête entière, décodée. |
| `LogFormat` | `common`, `combined`, `vhost_common` ou `vhost_combined`. |
| `ExtraFields` | Les champs qui suivent les champs common ou combined, décodés et sans leurs guillemets. |
| `Problems` | Pourquoi une ligne n'est pas une ligne de journal d'accès, ou ce qui n'allait pas dans une ligne lue. Ne les masquez pas. |
| `Raw` | La ligne telle qu'elle a été journalisée. |

`WebAccessLogs-SigmaAlerts` contient un enregistrement par correspondance de règle : les champs `Comp`, `Timestamp`,
`TimeZoneOffset`, `SourceFile`, `SourceLine`, `Server`, `Site`, `ClientIP`, `Method`, `URIStem`, `URIQuery` et
`Status` de la requête, puis `RuleTitle`, `RuleID`, `Level`, `RuleAuthor` et `RuleSource`.

JSON et JSONL conservent les mêmes champs : `SourceLine` est un nombre, `ExtraFields` et `Problems` sont des listes et
les valeurs vides valent `null`. En CSV, les éléments de `Problems` sont joints par `; ` et `ExtraFields` est écrit
sous forme de liste JSON, car les champs peuvent contenir n'importe quel texte.

## Comportement dans la chronologie { #timeline-behavior }

`auto-parse` enregistre les tables dans `NetworkActivity/WebAccessLogs-Requests.csv` et
`NetworkActivity/WebAccessLogs-SigmaAlerts.csv` (ou `.json`/`.jsonl`) et les ajoute à la chronologie combinée `-j`.
Ses options `--sigma` et `--sigma-rules` analysent ces journaux aussi bien que les journaux IIS. `super-timeline`
ajoute chaque correspondance Sigma à l'heure de sa requête, avec le titre de la règle comme type d'horodatage. Un
serveur très sollicité journalise des millions de requêtes ; les requêtes elles-mêmes ne sont donc ajoutées qu'avec
`--include-web-requests`, sous la forme `Apache HTTP request`, `Nginx HTTP request` ou `Tomcat HTTP request`.

## Stratégie d'investigation { #investigation-strategy }

1. Lancez l'analyse avec `--sigma` et partez des alertes : regroupez-les par `ClientIP` et par règle, puis lisez toutes
   les requêtes de ces adresses autour de la première alerte.
2. Recherchez les requêtes réussies (`200`) vers des fichiers de script dans des dossiers de dépôt et vers des pages
   inconnues, ainsi qu'un même chemin demandé encore et encore avec une chaîne de requête différente à chaque fois : ce
   sont les signes d'un web shell en cours d'utilisation.
3. Filtrez `Problems` et les lignes de requête qui ne sont pas du HTTP : les scanners et les exploits envoient souvent
   des lignes que le serveur n'a pas pu lire.
4. Comparez les heures avec la création de fichiers dans la racine web (`$MFT` et journal USN) et avec les processus
   lancés par le compte du serveur.

## Versions testées { #tested-versions }

Les tests utilisent des journaux écrits pour eux par Apache httpd 2.4.71, Nginx 1.30.6 et Apache Tomcat 10.1.63 dans
tous les formats par défaut, dans le format `vhost_common` d'Apache et le format `vhost_combined` de Debian, et avec des
champs supplémentaires, le journal de test Apache public de plaso, un journal Nginx public du DFIR Artifact Museum, et
des journaux synthétiques avec des variantes rares, des lignes endommagées, des copies issues de la rotation et
compressées, et des fichiers qui ne sont pas des journaux d'accès. Une lecture indépendante en Python et les valeurs
attendues par plaso concordent avec Juntei, et les mêmes requêtes écrites sous forme de journal IIS W3C donnent les
mêmes alertes avec `parse-file iis --sigma`. Voir [Validation des parseurs](../resources/validation.md).

## Plus de détails { #further-details }

- [Journaux W3C d'IIS et HTTPERR](../commands/execution.md#parse-file-iis) : les mêmes colonnes de requête et les
  mêmes règles pour IIS
- [Chronologie globale](../commands/super-timeline.md) : ajouter les requêtes avec `--include-web-requests`
- [Apache httpd: Log Files](https://httpd.apache.org/docs/2.4/logs.html) et
  [mod_log_config](https://httpd.apache.org/docs/2.4/mod/mod_log_config.html)
- [Nginx: ngx_http_log_module](https://nginx.org/en/docs/http/ngx_http_log_module.html)
- [Apache Tomcat: Access Log Valve](https://tomcat.apache.org/tomcat-10.1-doc/config/valve.html#Access_Log_Valve)
