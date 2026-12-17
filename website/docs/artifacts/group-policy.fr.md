# Stratégie de groupe { #group-policy }

**Quelle stratégie a pu distribuer un script de démarrage à cet ordinateur ?**

Windows peut conserver un lien malgré un cache incomplet. La présence d’un script dans la configuration ne prouve pas son exécution.

## Emplacements à examiner { #sources }

Conservez l’arborescence pour identifier la stratégie et sa portée. Recueillez les journaux de transactions voisins des ruches pour permettre leur relecture automatique. Sur un contrôleur de domaine, cherchez aussi les modèles dans SYSVOL.

- `%SystemRoot%\System32\GroupPolicy` · `%SystemRoot%\System32\GroupPolicyUsers\<SID>`
- `%SystemRoot%\System32\GroupPolicy\DataStore\0\sysvol\<domain>\Policies\{GUID}`
- `%ProgramData%\Microsoft\Group Policy\History` · `%LOCALAPPDATA%\Microsoft\Group Policy\History`
- `%SystemRoot%\SYSVOL\domain\Policies\{GUID}`
- `SOFTWARE\Microsoft\Windows\CurrentVersion\Group Policy`
- `NTUSER.DAT\Software\Microsoft\Windows\CurrentVersion\Group Policy`

## Analyser les deux sources { #commands }

```shell
juntei parse-file group-policy -d evidence/ -o policies.csv
juntei parse-registry group-policy -d evidence/ -o policy-state.csv
juntei parse-file group-policy -f Registry.pol -t jsonl
juntei parse-registry group-policy -f SOFTWARE -t jsonl
```

[`auto-parse`](../commands/auto-parse.md) → `<host>/SystemInformation/`

- `GroupPolicy.csv` (`group-policy`) — Stratégies locales, modèles en cache, paramètres du registre, modèles de sécurité, préférences et scripts déclarés
- `Registry-GroupPolicy.csv` (`registry-group-policy`) — Liens, listes et historique par ordinateur et par utilisateur, contrôleurs de domaine et heures de traitement

## Interpréter les résultats { #interpretation }

`GPO-GUID` · `Domain` · `Host` · `Scope` · `User` · `UserSID` · `ItemUID` · `ExtensionGUID`

Rapprochez le GUID et le domaine, puis distinguez les enregistrements de l’ordinateur et de l’utilisateur. Chaque préférence et extension possède son propre identifiant. Un champ vide indique une information absente de la source.

### Fichiers de stratégie de groupe { #files }

- `scripts.ini` · `psscripts.ini` → `Section`, `Order`, `Command`, `Parameters`. Examinez ensemble la commande et ses paramètres. L’ordre correspond au numéro du script, à l’index de l’entrée ou à la ligne du fichier INI. Juntei n’exécute aucune commande.
- `Registry.pol` · `GptTmpl.inf` · `Preferences\*.xml` → `Name`, `Action`, `KeyPath`, `ValueName`, `ValueType`, `ValueData`. Vérifiez le paramètre et son action. Une stratégie peut supprimer une valeur. Examinez les filtres de ciblage de l’élément d’origine avant de déterminer les destinataires.
- `GPT.ini` → `Version`, `UserVersion`, `MachineVersion`. Les 16 bits de poids fort de la version du modèle comptent les modifications utilisateur et les 16 bits de poids faible celles de l’ordinateur.
- `GPO.cmt` · `comment.cmtx` → `PolicyComment` (`ValueData`, `Raw`).

### État des stratégies dans le registre { #registry }

- `GPLink-List` → `PolicyLink`. `GPO-List` → `PolicyList`. `History` · `DataStore` · `Shadow` · `ExtensionState`.
- `DisplayName` · `DSPath` · `FileSysPath` · `Link` · `Enabled` · `NoOverride` · `Disabled` · `AccessDenied` · `WQLFilterPass` · `Status` · `DCName`. Un lien désigne une stratégie possible. Vérifiez séparément la liste, l’historique de traitement, la désactivation, les autorisations et le résultat du filtre WMI. Identifiez le contrôleur uniquement si son nom est consigné.
- `Version` → `ContainerVersion`, `FileSystemVersion`. La liste du registre compare les versions de l’annuaire et du système de fichiers pour une même portée. Examinez tout écart.

### [`super-timeline`](../commands/super-timeline.md) { #timeline }

`Changed` · `KeyLastWritten` · `StartTime` · `EndTime` · `RefreshDateTimeRaw`

La chronologie distingue la modification de la préférence en UTC, la dernière écriture de la clé et le début et la fin du traitement. Elle écarte la date d’actualisation sans décalage fiable et les scripts déclarés sans horodatage.

`RecordType` · `PolicySource` · `SourcePath` · `HiveType` · `TransactionLogStatus` · `LogsApplied` · `Problems` · `Raw`

Vérifiez le chemin source, l’état des journaux et les problèmes de lecture. Les données brutes conservent les autres paramètres. Les attributs de mot de passe du XML sont masqués. Les arguments et le registre peuvent encore contenir des secrets.

```text
SystemInformation/Registry-GroupPolicy.csv
PolicyLink   Machine   11111111-2222-3333-4444-555555555555   Enabled=1

SystemInformation/GroupPolicy.csv
Script       Machine   11111111-2222-3333-4444-555555555555   Startup   example.cmd
```

Une trace dans le registre sans fichier correspondant peut résulter d’une collecte incomplète ou d’une actualisation du cache. Cherchez des événements de création de processus sur l’hôte avant de conclure à une exécution.

Le lecteur accepte UTF-8 et UTF-16, signale les fichiers de plus de 32 MiB et refuse le XML avec DTD. La vue du registre porte sur les clés actives. Utilisez le lecteur général pour les entrées supprimées.

```shell
juntei parse-registry read -f SOFTWARE --recover-deleted --key-regex 'Group Policy' -o keys.csv
```

## Pour en savoir plus { #further-details }

- [Microsoft Learn · Group Policy processing](https://learn.microsoft.com/en-us/windows-server/identity/ad-ds/manage/group-policy/group-policy-processing)
- [MS-GPOL · GPO list](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-gpol/78591ad0-0aac-40fe-befd-5249191f9b66) · [GPT.ini](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-gpol/59bb540a-64f4-4c52-9c55-5ca2fd2c0270)
- [MS-GPREG · Registry.pol](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-gpreg/5c092c22-bf6b-4e7f-b180-b20743d368f5) · [MS-GPSB · GptTmpl.inf](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-gpsb/fa15485d-ae9f-456e-a08f-81f2e5725a7e)
- [MS-GPSCR · Scripts](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-gpscr/ff1fd13e-1e18-4160-9b50-0263e108e5e1) · [MS-GPPREF · XML](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-gppref/55d49337-d652-4268-95b2-cfdf21e99ca4)
- [Microsoft Learn · Group Policy Preferences history](https://learn.microsoft.com/en-us/troubleshoot/windows-server/group-policy/remove-this-item-if-it-is-no-longer-applied-option)
