# Journaux du Pare-feu Windows { #windows-firewall-logs }

## Ce que le journal enregistre { #what-the-log-records }

Lorsque la journalisation est activée, le Pare-feu Windows écrit un journal texte : une ligne pour chaque connexion
qu'il a autorisée ou chaque paquet qu'il a rejeté. Chaque ligne donne le protocole, les adresses et les ports source
et destination, le sens, la taille du paquet et des détails TCP ou ICMP. Les versions récentes de Windows 11 ajoutent
l'ID du processus propriétaire du socket. Le journal est indépendant des journaux d'événements Security et Sysmon : il
peut donc montrer l'activité réseau d'un ordinateur sur lequel ceux-ci étaient désactivés, avaient été effacés ou
n'ont jamais été collectés.

Le journal commence par un en-tête de style W3C, et la ligne `#Fields` nomme les champs de chaque ligne qui la suit :

```text
#Version: 1.5
#Software: Microsoft Windows Firewall
#Time Format: Local
#Fields: date time action protocol src-ip dst-ip src-port dst-port size tcpflags tcpsyn tcpack tcpwin icmptype icmpcode info path pid

2026-12-26 22:59:39 ALLOW TCP 192.0.2.8 192.0.2.10 50438 5985 0 - 0 0 0 - - - RECEIVE 4
2026-12-26 22:59:47 INFO-EVENTS-LOST - - - - - - - - - - - - 495 -
```

Windows Vista à Windows 10 écrivent la même liste sans `pid`. Juntei lit chaque ligne d'après la ligne `#Fields` qui
la précède : il lit donc les deux dispositions, une liste de champs dans un autre ordre et des champs que Windows
n'écrit pas.

- **`ALLOW`** : le pare-feu a autorisé une connexion. Windows la journalise une seule fois, lorsque la connexion est
  établie, et non à chaque paquet. `SEND` désigne le sens sortant, `RECEIVE` le sens entrant.
- **`DROP`** : le pare-feu a rejeté un paquet, par exemple une tentative de connexion entrante bloquée par une règle.
- **`INFO-EVENTS-LOST`** : Windows n'a pas pu écrire toutes les lignes. `Info` indique combien de lignes ont été
  perdues.

<span class="evidence-strength">Meilleure conclusion :</span> le pare-feu de l'ordinateur a autorisé une connexion
entre ces adresses et ces ports, ou rejeté un paquet, à l'heure journalisée. Le journal n'indique pas si la connexion
a ensuite fonctionné, quel utilisateur en était à l'origine ni ce qui a été envoyé.

## Emplacement et collecte { #location-and-collection }

```text
C:\Windows\System32\LogFiles\Firewall\pfirewall.log
C:\Windows\System32\LogFiles\Firewall\pfirewall.log.old
```

La journalisation est désactivée par défaut. Elle se règle pour chaque profil (Domaine, Privé et Public), séparément
pour les connexions autorisées et pour les paquets rejetés, et seul un profil dont le pare-feu est activé écrit des
lignes. Un administrateur ou une stratégie de groupe peut définir un autre chemin et un autre nom de fichier, et
chaque profil peut avoir son propre journal. Lorsque le journal atteint sa taille maximale (4 096 Ko par défaut,
32 767 Ko au plus), Windows le renomme en `pfirewall.log.old`, en remplaçant le fichier `.old` précédent, et commence
un nouveau journal. Sur un ordinateur très actif, les deux fichiers peuvent se remplir en quelques heures.

Les paramètres se trouvent dans la ruche `SYSTEM`, sous
`ControlSet00n\Services\SharedAccess\Parameters\FirewallPolicy\<profile>\Logging`
(`LogFilePath`, `LogFileSize`, `LogDroppedPackets` et `LogSuccessfulConnections` ; les profils sont
`DomainProfile`, `StandardProfile` pour Privé et `PublicProfile`), et la stratégie de groupe les écrit sous
`SOFTWARE\Policies\Microsoft\WindowsFirewall\<profile>\Logging`. Vérifiez-les pour savoir si un journal manquant, ou
l'absence de connexions autorisées, signifie que la journalisation était désactivée. Sur un ordinateur en
fonctionnement, `Get-NetFirewallProfile` les affiche.

Collectez le dossier `Firewall` et tout journal situé à un chemin indiqué par les paramètres. L'entrée par répertoire
et `auto-parse` lisent tous les fichiers `pfirewall.log` et `pfirewall.log.old`, ainsi que tout autre fichier `.log`
ou `.old` qui commence par l'en-tête du pare-feu (`#Software: Microsoft Windows Firewall`), comme `domainfw.log` à un
chemin défini par une stratégie.

## Précautions d'analyse { #analyst-cautions }

- **Les heures sont locales.** Windows écrit l'heure locale de l'ordinateur sans décalage, et l'en-tête indique
  `#Time Format: Local`. `TimeZone` vaut `Local`, ou `UTC` lorsque l'en-tête l'indique, ou `Unknown` lorsque l'en-tête
  ne le précise pas ou que le journal n'a pas d'en-tête. Juntei conserve l'heure telle qu'elle est écrite. Trouvez le
  fuseau horaire de l'ordinateur avec `parse-registry system-info` et passez son décalage à `super-timeline` avec
  `--assume-offset`. Si le journal couvre un passage à l'heure d'été ou à l'heure d'hiver, un décalage unique est faux
  pour une partie du journal.
- **Seul ce qui a été configuré est journalisé.** Sans journalisation des paquets rejetés, il n'y a pas de lignes
  `DROP`, et sans journalisation des connexions autorisées, pas de lignes `ALLOW`. Un profil dont le pare-feu est
  désactivé ne journalise rien. Lors de tests sous Windows 11, les tentatives de connexion vers un port sur lequel aucun
  programme n'écoutait n'ont laissé aucune ligne, tandis que les tentatives vers un port en écoute bloquées par une
  règle ont été journalisées en `DROP`. Un balayage de ports peut laisser bien moins de lignes qu'il n'a envoyé de
  paquets.
- **Une ligne `ALLOW` n'est pas une session réussie.** Le pare-feu a autorisé l'établissement de la connexion. Le
  service a pu la refuser malgré tout, et le journal n'indique ni la durée de la session ni les octets envoyés. `Size`
  est la taille d'un paquet rejeté ; Windows écrit 0 pour les connexions autorisées.
- **Le sens est celui de l'ordinateur.** Pour `SEND`, la source est l'ordinateur lui-même ; pour `RECEIVE`, c'est la
  destination. Un ordinateur qui a plusieurs adresses peut apparaître sous chacune d'elles.
- **L'ID de processus désigne un processus, pas un programme ni un utilisateur.** `ProcessID` n'existe que dans les
  journaux qui ont le champ `pid`. Les ID de processus sont réutilisés : rapprochez-les des événements de création de
  processus de la même période (Security 4688 ou Sysmon 1). L'ID de processus 4 est le processus System : le serveur
  SMB du noyau, HTTP.sys (qui sert WinRM et IIS) et ICMP sont journalisés avec cet ID.
- **Les lignes peuvent être dans le désordre et se perdre.** Windows écrit le journal par lots. Une ligne
  `INFO-EVENTS-LOST` porte l'heure à laquelle Windows l'a écrite, qui peut être postérieure à celle des lignes qui la
  suivent, et les lignes perdues le sont définitivement.
- **Le journal peut être modifié.** C'est un fichier texte : toute personne disposant de droits d'administrateur peut
  désactiver la journalisation, modifier le journal ou le supprimer. Une lacune ne prouve pas une altération, mais
  vérifiez les paramètres, ainsi que le `$MFT` et le journal USN pour ces fichiers.

## Analyser avec Juntei { #parse-with-juntei }

```text
Usage: juntei parse-file firewall <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find Windows Firewall logs
  -f, --file <FILE>      Parse one log

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json, or jsonl
  -C, --clobber             Overwrite an existing output
```

```bash
juntei parse-file firewall -d evidence/ -o firewall.csv
juntei parse-file firewall -d evidence/ -t jsonl | jq 'select(.Action == "DROP")'
juntei parse-file firewall -f Windows/System32/LogFiles/Firewall/pfirewall.log
```

CSV est le format de fichier par défaut. Avec `-t csv`, `-t json` ou `-t jsonl` sans `-o`, les enregistrements sont
écrits sur stdout. Sans aucune de ces options, seul un résumé s'affiche : les journaux et les versions de leur en-tête,
les enregistrements par action et par sens, la première et la dernière heure telles qu'elles sont écrites, les lignes
que Windows n'a pas pu journaliser, les sources des paquets rejetés et les connexions entrantes autorisées par
protocole et par port local. Ajoutez `-C` pour écraser une sortie existante. La sortie n'est jamais écrite par-dessus
l'un des fichiers d'entrée, même avec `-C`.

Juntei écrit un enregistrement par ligne, journal par journal dans l'ordre des chemins, et lit chaque journal ligne par
ligne. Avec `-f`, n'importe quel nom de fichier est lu si le fichier commence par l'en-tête du pare-feu. Un journal
dont l'en-tête manque, par exemple parce que le début du fichier a été coupé, n'est lu que sous les noms de Windows
(`pfirewall.log` et `pfirewall.log.old`), dans l'ordre des champs de Windows, et `Problems` le signale. Les dommages
n'interrompent pas l'exécution : une ligne tronquée, qui a des valeurs après son dernier champ, dont une valeur ne
correspond pas à ce que contient son champ, qui contient des octets NUL ou qui dépasse 8 192 octets conserve ce qui a
pu être lu, et `Problems` indique ce qui n'allait pas.

## Champs de sortie { #output-fields }

| Champ | Interprétation |
|---|---|
| `Time` | Les champs `date` et `time` de la ligne tels qu'ils sont écrits (`YYYY-MM-DD HH:MM:SS`), ou avec un `Z` lorsque l'en-tête indique que le journal est en UTC. Vide lorsque la ligne n'a pas de date ou d'heure valide. |
| `TimeZone` | `Local`, `UTC` ou `Unknown`, d'après la ligne `#Time Format` du journal. Voir les précautions ci-dessus. |
| `Action` | `ALLOW`, `DROP` ou `INFO-EVENTS-LOST`. Toute autre action est conservée telle qu'elle est écrite. |
| `Protocol` | `TCP`, `UDP`, `ICMP` (y compris ICMPv6) ou un numéro de protocole, comme `2` pour IGMP. |
| `SourceIP`, `SourcePort` | L'origine de la connexion ou du paquet. |
| `DestinationIP`, `DestinationPort` | Sa destination. |
| `Direction` | Le champ `path` : `SEND` (sortant), `RECEIVE` (entrant), `FORWARD` ou `UNKNOWN`. |
| `ProcessID` | Le processus propriétaire du socket (`pid`, uniquement dans les versions récentes de Windows 11). |
| `Size` | La taille du paquet en octets. 0 pour les connexions autorisées. |
| `TcpFlags` | Les indicateurs d'un paquet TCP rejeté : `A` (ACK), `F` (FIN), `P` (PSH), `R` (RST), `S` (SYN) et `U` (URG). |
| `TcpSyn`, `TcpAck` | Les numéros de séquence et d'acquittement TCP. |
| `TcpWin` | La taille de la fenêtre TCP. |
| `IcmpType`, `IcmpCode` | Le type et le code d'un paquet ICMP. |
| `Info` | Pour `INFO-EVENTS-LOST`, le nombre de lignes perdues. |
| `Details` | Les champs que Windows n'écrit pas et les valeurs situées après le dernier champ (`Extra1`, `Extra2`, etc.), sous forme de paires `name: value`. |
| `SourceFile` | Le journal, relatif au répertoire d'entrée. |
| `Line` | Le numéro de ligne dans le journal. |
| `LinePart` | Position à partir de 1 lorsque des octets NUL divisent la ligne en plusieurs parties. Le champ reste vide pour une ligne intacte. |
| `Problems` | Une ligne tronquée ou endommagée, une valeur qui ne correspond pas à ce que contient son champ, un journal sans en-tête ou un en-tête sans format d'heure. Ne les masquez pas. |

Chaque `-` du journal est une valeur vide. JSON et JSONL conservent les mêmes champs : `Line` est un nombre, `Details`
un objet, `Problems` une liste, et les valeurs vides valent `null`. Le journal ne nomme ni ordinateur ni utilisateur :
l'ordinateur est celui dont le disque contenait le journal.

## Comportement dans la chronologie { #timeline-behavior }

`auto-parse` enregistre les données dans `NetworkActivity/FirewallLogs.csv` (ou `.json`/`.jsonl`) et les ajoute à la
chronologie combinée `-j`. Avec `-Z`, les heures UTC sont affichées avec ce décalage ; les heures locales et inconnues
restent telles quelles. `super-timeline` crée un événement à partir du `Time` de chaque ligne :
`Windows Firewall allowed outbound connection`, `Windows Firewall allowed inbound connection`,
`Windows Firewall dropped inbound packet`, `Windows Firewall dropped outbound packet` ou
`Windows Firewall could not log every event`, avec `TCP 192.0.2.8:50438 -> 192.0.2.10:5985` comme chemin (une adresse
IPv6 entre crochets). Une heure locale ne devient un événement qu'avec `--assume-offset`.

Toutes les lignes sont incluses. Windows conserve au plus deux fichiers de 32 Mo chacun au maximum, soit quelques
centaines de milliers de lignes par fichier, et les balayages bloqués et les connexions inattendues sont précisément ce
qu'un enquêteur cherche dans une chronologie.

## Stratégie d'investigation { #investigation-strategy }

1. Lisez le résumé : les sources des paquets rejetés et les connexions entrantes autorisées par port local révèlent
   d'un coup d'œil les balayages et les services exposés.
2. Recherchez les connexions entrantes vers des ports d'accès à distance (RDP 3389, SMB 445, WinRM 5985 et 5986,
   SSH 22) depuis des adresses inattendues, et les connexions sortantes vers des adresses inconnues, en particulier
   depuis un ID de processus qui correspond à un processus suspect.
3. Vérifiez les paramètres de journalisation et les lignes `INFO-EVENTS-LOST` avant de conclure qu'une connexion n'a
   pas eu lieu.
4. Convertissez les heures avec le décalage de l'ordinateur, puis comparez-les avec les événements d'ouverture de
   session (Security 4624 avec le type d'ouverture de session 3 ou 10), les événements de création de processus,
   l'utilisation du réseau dans [SRUM](srum.md) et les journaux de l'ordinateur distant. Là où l'audit Filtering
   Platform Connection était activé, les événements Security 5156 (autorisé) et 5157 (bloqué) enregistrent les mêmes
   décisions avec le chemin du programme.

## Versions testées { #tested-versions }

Les tests utilisent des journaux écrits par Windows 11 version 26H2 (build 26300) sur une VM de laboratoire, avec du
trafic TCP, UDP et ICMP autorisé et rejeté sur IPv4 et IPv6, une rotation vers `pfirewall.log.old`, le remplissage de
NUL que Windows a écrit après l'en-tête et une vraie ligne `INFO-EVENTS-LOST`. Les adresses ont été remplacées par des
adresses de documentation. Le journal de test public de plaso et des journaux synthétiques couvrent la disposition à
17 champs de Windows Vista à Windows 10, et des journaux synthétiques couvrent aussi des journaux situés à un autre
chemin, des en-têtes répétés, d'autres ordres de champs et formats d'heure, des en-têtes absents et des lignes
endommagées. Juntei donne les valeurs qu'attend le test de plaso lui-même, et un lecteur Python distinct trouve la même
valeur dans chaque champ de chaque ligne. Voir [Validation](../resources/validation.md#windows-firewall-logs).

## Plus de détails { #further-details }

- [Paramètres de sécurité](security-settings.md) : si les profils du pare-feu sont activés
- [Informations système](system-info.md) : le fuseau horaire de l'ordinateur, pour `--assume-offset`
- [SRUM](srum.md) : utilisation du réseau par application
- [Microsoft : configurer la journalisation du Pare-feu Windows](https://learn.microsoft.com/en-us/windows/security/threat-protection/windows-firewall/configure-the-windows-firewall-log)
- [Microsoft : Set-NetFirewallProfile](https://learn.microsoft.com/en-us/powershell/module/netsecurity/set-netfirewallprofile)
- [Parseur du Pare-feu Windows de plaso](https://github.com/log2timeline/plaso/blob/main/plaso/parsers/text_plugins/winfirewall.py)
