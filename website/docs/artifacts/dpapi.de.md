# DPAPI-Anmeldeinformationen und -Schlüssel { #dpapi-credentials-and-keys }

## Was DPAPI schützt { #what-dpapi-protects }

Mit der Data Protection API (DPAPI) bewahren Windows und viele Programme Geheimnisse auf dem Datenträger auf:
gespeicherte Kennwörter in der Anmeldeinformationsverwaltung (Credential Manager) und im Tresor (Vault),
WLAN-Schlüssel, Kennwörter geplanter Aufgaben und den Schlüssel, mit dem ein Chromium-Browser seine gespeicherten
Kennwörter und Cookies verschlüsselt. Jedes Geheimnis ist ein DPAPI-„Blob“, das mit einem Masterschlüssel
verschlüsselt ist. Jeder Masterschlüssel ist seinerseits verschlüsselt gespeichert, und zwar mit etwas, das nur
sein Besitzer hat: dem Kennwort des Benutzers oder, bei den Geheimnissen des Computers selbst, dem LSA-Secret
`DPAPI_SYSTEM`.

`juntei parse-dpapi` liest diese Dateien gemeinsam, denn ein Blob sagt wenig aus ohne den Masterschlüssel, den es
benennt:

- **Ohne Schlüssel** meldet es, was im Klartext gespeichert ist: für jeden Masterschlüssel Version, Algorithmen,
  Runden und Abschnitte und ob er der bevorzugte Schlüssel ist (mit seinem Ablaufdatum), für jeden
  CREDHIST-Eintrag die Algorithmen, für jede Tresor-Anmeldeinformation Schema, Anzeigenamen und letzte
  Schreibzeit, für jedes WLAN-Profil Netzwerknamen und Sicherheitseinstellungen, für jeden Browser den
  Schlüsseltyp und für jedes geschützte Element, welchen Masterschlüssel es benötigt und wem dieser gehört.
- **Mit einem Kennwort, NT-Hash, Domänen-Sicherungsschlüssel, Masterschlüssel oder `DPAPI_SYSTEM`** öffnet es
  die Masterschlüssel, folgt der CREDHIST-Kette zu Schlüsseln, die unter älteren Kennwörtern erzeugt wurden, und
  liest die geschützten Elemente: für jede Anmeldeinformation Ziel, Benutzername, Typ, Persistenz und letzte
  Schreibzeit, für jede Tresor-Anmeldeinformation Ziel und Benutzername.
- **Die Geheimnisse selbst** (Kennwörter, WLAN-Schlüssel, Browserschlüssel, Masterschlüssel) werden nur mit
  `--reveal` geschrieben. Andernfalls zeigt die Ausgabe nur die Länge jedes Geheimnisses. Siehe
  [Geheimnisse und `--reveal`](#reveal).

<span class="evidence-strength">Bestmögliche Schlussfolgerung:</span> Dieses Konto hat für dieses Ziel eine
Anmeldeinformation mit diesem Benutzernamen gespeichert, die zuletzt zu diesem Zeitpunkt geschrieben wurde; oder
der Computer hat einen Schlüssel für dieses WLAN gespeichert. Eine gespeicherte Anmeldeinformation zeigt, dass
jemand sie in diesem Profil gespeichert hat, nicht, dass sie verwendet wurde, und auch nicht, wann.

## Dateien und was sie belegen { #files-and-what-each-proves }

| Datensatz | Datei | Was er belegt |
|---|---|---|
| `MasterKey` | `Protect\<SID>\<GUID>` | Das Konto hatte DPAPI-Schlüssel, und welcher Schlüssel bis wann bevorzugt war. Die Algorithmen des Schlüssels zeigen, welche Windows-Generation ihn erzeugt hat (SHA-512 und AES-256 seit Windows 7, davor ein SHA-1-HMAC und 3DES). Ein `DomainKey`-Abschnitt weist auf ein Domänenkonto hin; das Ablaufdatum aus `Preferred` minus 90 Tage ist ungefähr der Zeitpunkt, zu dem der aktuelle Schlüssel erzeugt wurde. |
| `MasterKey` | `Preferred` | Welcher Masterschlüssel aktuell ist und wann Windows einen neuen erzeugen wird. Das Ablaufdatum erscheint in der Zeile dieses Schlüssels. Mit `-f` wird der darin genannte Schlüssel aus demselben Ordner gelesen. |
| `CredHist` | `Protect\CREDHIST` | Das Kennwort des Kontos wurde geändert: ein Eintrag pro früherem Kennwort. Geöffnet liefert jeder Eintrag die Hashes dieses früheren Kennworts, mit denen sich Masterschlüssel öffnen lassen, die noch damit verschlüsselt sind. |
| `Credential` | `Microsoft\Credentials\<32 hex digits>` | Ein Eintrag der Anmeldeinformationsverwaltung: gespeicherte Anmeldeinformationen für Remotedesktop, Netzwerkfreigaben und andere Windows-Anmeldeinformationen (`cmdkey`, „Remember my credentials“) und im Profil von SYSTEM die Kennwörter geplanter Aufgaben, die unter einem anderen Konto laufen sollen. Ohne Schlüssel sind nur der Masterschlüssel und die Beschreibung lesbar. |
| `VaultPolicy` | `Vault\<GUID>\Policy.vpol` | Der Tresor (`Web Credentials` oder `Windows Credentials`) und der Masterschlüssel, der seine beiden Schlüssel öffnet. |
| `VaultCredential` | `Vault\<GUID>\<GUID>.vcrd` | Ein Eintrag im Tresor: Webkennwörter von Internet Explorer und Legacy Edge sowie Kennwörter, die Apps mit dem `PasswordVault` von Windows gespeichert haben. Schema, Anzeigename und letzte Schreibzeit stehen im Klartext; für Ziel, Benutzername und Geheimnis sind die Schlüssel des Tresors nötig. |
| `WifiProfile` | `Wlansvc\Profiles\Interfaces\<interface>\<profile>.xml` | Der Computer kannte dieses WLAN: seinen Namen, seine Authentifizierung und seine Verschlüsselung. Sein Schlüssel ist mit dem Maschinenschlüssel von SYSTEM geschützt. |
| `BrowserKey` | `User Data\Local State` | Der Chromium-Browser (Chrome, Edge, Brave, Opera, Vivaldi und andere) hatte ein Profil für diesen Benutzer, und der Schlüssel, mit dem er gespeicherte Kennwörter und Cookies verschlüsselt (`encrypted_key` und ab Chrome 127 der App-gebundene `app_bound_encrypted_key`). |

`parse-dpapi` liest nur die Schlüssel der Browser. `Login Data` und `Cookies` entschlüsselt es nicht; die Seite
[Webbrowser](browser.md) liest deren unverschlüsselte Felder.

## Speicherort und Sicherung { #location-and-collection }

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

Sichern Sie den gesamten `Protect`-Ordner eines Benutzers zusammen mit den Anmeldeinformationen und Tresoren: Ein
Blob lässt sich ohne seinen Masterschlüssel nicht öffnen, und ein Masterschlüssel, der unter einem älteren
Kennwort erzeugt wurde, benötigt `CREDHIST`. Die `Protect`-Ordner sind versteckt, und die Maschinenschlüssel kann
nur SYSTEM lesen. Bei Verzeichniseingabe werden diese Dateien anhand der Orte gefunden, an denen Windows sie
ablegt, und zwar in beliebiger Tiefe; die Ordner einer Sicherung oder eines eingebundenen Abbilds können also
unverändert übergeben werden. `DPAPI_SYSTEM` wird aus einem `SYSTEM`- und einem `SECURITY`-Hive im selben Ordner
gelesen oder aus dem einzigen gefundenen `SYSTEM`- und dem einzigen gefundenen `SECURITY`-Hive, wobei ihre
Transaktionsprotokolle eingespielt werden. `-f` liest eine einzelne Datei mit beliebigem Namen, die an ihrem Namen oder Inhalt erkannt wird, und `--master-keys <DIR>` fügt
einen Ordner mit Masterschlüsseln hinzu, die anderswo gesichert wurden.

## Schlüsselmaterial { #key-material }

Was womit geöffnet wird:

| Schlüsselmaterial | Öffnet |
|---|---|
| `--password [USER=]PASSWORD` | Die Masterschlüssel dieses Benutzers. Lokale Konten schützen sie mit dem SHA-1 des Kennworts, Domänenkonten mit dem NT-Hash und ab Windows 10 Version 1607 mit einem daraus per PBKDF2 abgeleiteten Schlüssel. Juntei probiert alle drei Formen aus. |
| `--ntlm-hash [USER=]HASH` | Die Masterschlüssel eines Domänenkontos, in beiden NT-Hash-Formen. Die Schlüssel eines lokalen Kontos öffnet diese Option nicht, denn dafür ist das Kennwort selbst nötig. |
| `--pvk FILE` | Die Masterschlüssel aller Domänenbenutzer, unabhängig von ihren Kennwörtern, über den `DomainKey`-Abschnitt des Masterschlüssels. Die Datei ist der DPAPI-Sicherungsschlüssel der Domäne als unverschlüsselte `.pvk`-Datei (ein privater RSA-Schlüssel), also in dem Format, in dem gängige Werkzeuge ihn exportieren. |
| `--dpapi-system HEX` | Die Maschinen- und Benutzerschlüssel von SYSTEM sowie die Schlüssel von LOCAL SERVICE und NETWORK SERVICE: WLAN-Schlüssel, die Anmeldeinformationen von SYSTEM (Kennwörter geplanter Aufgaben) und die SYSTEM-Schicht App-gebundener Browserschlüssel. Dieser Wert wird nur bei Masterschlüsseln im `Protect`-Ordner von SYSTEM (`Windows\System32\Microsoft\Protect\S-1-5-18` und dessen `User`-Ordner) und in den Profilen von LOCAL SERVICE und NETWORK SERVICE ausprobiert, außerhalb jedes `Users`-Ordners der Sicherung, sowie bei einem mit `-f` angegebenen Masterschlüssel, dessen SID unbekannt ist oder zu einem Dienst gehört. Geben Sie zuerst den Maschinenschlüssel und dann den Benutzerschlüssel an (zusammen 40 Byte, in Hexadezimal; `0x`, `:` und Leerzeichen werden ignoriert, und das 44 Byte lange Secret mit seiner Version funktioniert ebenfalls). Ohne diese Option wird der Wert aus den Hives `SYSTEM` und `SECURITY` gelesen, die `-d` findet, und zwar der aktuelle und der alte Wert. |
| `--master-key GUID:HEX` | Elemente, die mit diesem Masterschlüssel geschützt sind. Der Schlüssel wird als 64-Byte-Schlüssel oder als dessen 20-Byte-SHA-1 angegeben, etwa aus einem Speicherabbild. Jedes Element wird gegen die Signatur des Schlüssels geprüft, sodass ein falscher Schlüssel `Wrong password or key` ergibt. In der Zeile des Masterschlüssels selbst steht `GivenKey`, und der Schlüssel wird dort nicht wiederholt. |
| `CREDHIST` (mit `-d` gefunden) | Mit dem aktuellen Kennwort oder Hash geöffnet, liefert der neueste Eintrag die Hashes des vorherigen Kennworts, diese öffnen den nächsten Eintrag und so weiter. Masterschlüssel, die noch mit einem dieser Kennwörter verschlüsselt sind, lassen sich dann ebenfalls öffnen (`KeySource` `CredHist`). |

Ein Kennwort oder Hash wird mit `USER=` einem Benutzer zugeordnet. Dabei ist `USER` der Name eines Profilordners,
etwa `--password analyst=...`, oder eine SID, etwa `--ntlm-hash S-1-5-21-...-1105=...`. Ein Wert ohne `USER=`
wird für jeden Benutzer ausprobiert. Windows-Benutzernamen können kein `=` enthalten, daher beendet das erste `=`
die Benutzerangabe; geben Sie ein Kennwort, das ein `=` enthält, als `*=PASSWORD` an, um es für jeden Benutzer
auszuprobieren. Jede Option kann wiederholt werden. Ein Masterschlüssel außerhalb eines `Protect\<SID>`-Ordners
wird nur mit Werten ausprobiert, die für eine SID angegeben wurden, denn die SID ist Teil des Schlüssels.

Windows erzeugt alle 90 Tage einen neuen Masterschlüssel und behält die alten, sodass sich alte Blobs weiterhin
öffnen lassen. Ändert ein Benutzer sein Kennwort, verschlüsselt Windows die vorhandenen Masterschlüssel mit dem
neuen Kennwort neu und fügt das alte Kennwort zu CREDHIST hinzu. Eine Masterschlüsseldatei aus der Zeit vor der
Änderung, etwa aus einer Volumeschattenkopie oder einer früheren Sicherung, ist noch mit dem alten Kennwort
verschlüsselt, und CREDHIST öffnet sie. Setzt ein Administrator ein Kennwort zurück, wird das alte Kennwort nicht
zu CREDHIST hinzugefügt, weil Windows es nicht kennt: Schlüssel, die mit dem alten Kennwort verschlüsselt sind,
lassen sich nur mit diesem alten Kennwort selbst oder mit dem Domänen-Sicherungsschlüssel öffnen.

## Geheimnisse und `--reveal` { #reveal }

Wählen Sie für `-o` einen zugriffsbeschränkten Ordner außerhalb des Beweisverzeichnisses. Juntei lehnt symbolische Links als Berichtsdateien ab. Mit `-C` ersetzt es den bisherigen Bericht erst nach erfolgreichem Schreiben der neuen Datei. Unter Linux und macOS hat standardmäßig nur der Eigentümer Zugriff. Prüfen Sie unter Windows die Ordnerberechtigungen. Wenn Sie die Standardausgabe umleiten, erstellt die Shell die Datei.

Ohne `--reveal` hat die Ausgabe dieselben Spalten, aber `Secret` und `SecretFormat` sind leer, und `SecretLength`
gibt die Länge des Geheimnisses in Byte an. Es wird kein Hash und kein anderer aus einem Geheimnis abgeleiteter
Wert geschrieben. Mit `--reveal` gibt Juntei auf stderr eine einzeilige Warnung aus, dass die Ausgabe
entschlüsselte Kennwörter und Schlüssel enthält, und `Secret` enthält:

- das Geheimnis einer Anmeldeinformation oder Tresor-Anmeldeinformation als Text, wenn es gültiger Text ohne
  Steuerzeichen ist, andernfalls in Hexadezimal (`Hex`). Domänenkennwörter (`CredentialType` `Domain password` und
  `Domain visible password`) und Tresor-Anmeldeinformationen werden als UTF-16LE gelesen (`SecretFormat` `UTF-16LE`).
  Andere Anmeldeinformationen enthalten, was das Programm geschrieben hat, das sie gespeichert hat: UTF-16LE bei den
  Windows-eigenen Werkzeugen, bei anderen oft UTF-8, etwa bei Git-Credential-Helpern. Juntei zeigt sie als UTF-8, wenn
  sie gültiger UTF-8-Text sind, andernfalls als UTF-16LE. Manche Bytes lassen sich auf beide Arten als Text lesen (der
  UTF-16LE-Text `東山` ist der UTF-8-Text `qgq\`), und `Problems` vermerkt dann, dass sich das Geheimnis auch als
  UTF-16LE-Text lesen lässt;
- einen WLAN-Schlüssel so, wie er im Profil steht (eine Passphrase als Text, einen Rohschlüssel in Hexadezimal);
- in Hexadezimal: Masterschlüssel (64 Byte), die beiden Schlüssel der Tresorrichtlinie hintereinander,
  Browserschlüssel (32 Byte) und bei einem CREDHIST-Eintrag den SHA-1 und danach den NT-Hash des früheren
  Kennworts (36 Byte).

Kennwörter, Hashes und Schlüssel, die auf der Befehlszeile angegeben werden, werden nie in die Ausgabe, das
Protokoll, `Problems` oder Fehlermeldungen geschrieben. Bei einer Option mit fehlerhaftem Wert wird die Option
genannt, nicht der Wert. Diese Kennwörter, Hashes und Schlüssel können aber im Verlauf der Shell und in den
Prozessprotokollen des Analysecomputers verbleiben. Bewahren Sie eine Ausgabe mit offengelegten Geheimnissen
ebenso sorgfältig auf wie die Beweismittel, aus denen sie stammt. `auto-parse` legt nie etwas offen und nimmt
keine Kennwörter entgegen.

## Rechtliche und ethische Nutzung { #legal-and-ethical-use }

Das Entschlüsseln einer Anmeldeinformation kann eine rechtliche Befugnis erfordern, etwa einen richterlichen
Beschluss, die Einwilligung des Eigentümers oder die Richtlinien Ihrer Organisation, selbst wenn Sie die
Beweismittel in Ihrem Besitz haben. Verwenden Sie nur Kennwörter, Hashes und Schlüssel, zu deren Verwendung Sie
befugt sind, öffnen Sie nur, was die Untersuchung erfordert, und behandeln Sie alles, was Sie offenlegen, als
Beweismittel. Verwenden Sie eine wiederhergestellte Anmeldeinformation nicht, um sich an einem System oder Dienst
anzumelden, es sei denn, dies ist ausdrücklich genehmigt.

## Hinweise für die Analyse { #analyst-cautions }

- **Zeiten stammen nur aus dem Inhalt der Dateien.** Masterschlüssel und CREDHIST-Einträge enthalten keine Zeit,
  und die letzte Schreibzeit einer Datei der Anmeldeinformationsverwaltung liegt im verschlüsselten Teil; sie
  erscheint also nur, wenn die Datei geöffnet wird. Die letzte Schreibzeit einer Tresor-Anmeldeinformation steht
  im Klartext. Zeiten des Dateisystems werden nie verwendet.
- **Eine Anmeldeinformation ist keine Anmeldung.** Eine gespeicherte Anmeldeinformation belegt, dass das Profil
  sie gespeichert hat. Prüfen Sie Anmeldeereignisse sowie RDP- und SMB-Protokolle auf beiden Seiten, bevor Sie
  sagen, dass sie verwendet wurde.
- **`Wrong password or key` hat mehrere mögliche Ursachen:** das falsche Kennwort, ein Kennwort eines anderen
  Kontos, ein NT-Hash für ein lokales Konto, ein unter einem älteren Kennwort erzeugter Schlüssel ohne das
  zugehörige CREDHIST oder ein Masterschlüssel von einem anderen Computer. `Master key missing` bedeutet, dass das
  Element einen Masterschlüssel benennt, der nicht gefunden wurde: Sichern Sie den `Protect`-Ordner des Besitzers,
  oder übergeben Sie ihn mit `--master-keys`.
- **Der Benutzer** ergibt sich aus dem Profilordner und dem `Protect\<SID>`-Ordner im selben Profil (`UserSource`).
  Ein Element, dessen Masterschlüssel gefunden wurde, erhält den Besitzer dieses Schlüssels (`Master key`), wenn das
  Profil keinen oder einen anderen ergibt: WLAN-Schlüssel, die mit den Schlüsseln von SYSTEM geöffnet werden, oder
  Elemente in einem Profilordner, der Schlüssel für zwei SIDs enthält. Ein CREDHIST-Eintrag nennt die SID, zu der er
  gehört.
- **App-gebundene Browserschlüssel.** Chrome 127 und neuer verschlüsseln den Schlüssel in drei Schichten: mit einem
  Schritt des Elevation Service von Chrome, der durch ein Flag gekennzeichnet ist, dann mit dem DPAPI-Schlüssel des
  Benutzers und dann mit dem Benutzerschlüssel von SYSTEM. Juntei öffnet sie in umgekehrter Reihenfolge. Die Flags `1`
  (AES-256-GCM) und `2` (ChaCha20-Poly1305) werden geöffnet; bei Flag `3` ist der Schlüssel mit einem Schlüssel aus
  dem CNG-Schlüsselspeicher von Windows verschlüsselt, den Juntei nicht liest, und wird als `Not supported` gemeldet,
  mit dem Flag in `Flags`. Ein ohne den Flag-Schritt gespeicherter Schlüssel (32 Byte) wird unverändert gelesen.
- **Beschädigungen** werden gemeldet und brechen den Lauf nicht ab: Eine abgeschnittene oder beschädigte Datei behält,
  was gelesen werden konnte, und `Problems` nennt, was nicht stimmte. Ein beschädigter CREDHIST-Eintrag beendet die
  Kette an diesem Eintrag, sodass ältere Kennwörter nicht erreichbar sind. Masterschlüssel und CREDHIST-Einträge mit
  mehr als 100.000 PBKDF2-Runden (Windows 10 und 11 schreiben 8.000) werden nicht ausprobiert, und ein Lauf hört nach
  100.000.000 PBKDF2-Runden (etwa einer Minute) auf, Schlüssel auszuprobieren, damit untergeschobene Dateien ihn nicht
  aufhalten können: Beides wird als `Not tried` gemeldet. Erreicht ein Lauf diese Grenze, geben Sie jedes Kennwort und
  jeden Hash nur für den zugehörigen Benutzer an (`USER=`) oder verarbeiten Sie weniger Dateien.

## Mit Juntei parsen { #parse-with-juntei }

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

Ohne `-o` oder `-t` wird nur eine Zusammenfassung angezeigt: die gefundenen Dateien, die Masterschlüssel, wie viele
`DPAPI_SYSTEM`-Werte die Hives geliefert haben, und die Datensätze jedes Typs mit der Anzahl der entschlüsselten.
Mit `-t csv`, `-t json` oder `-t jsonl` ohne `-o` werden die Datensätze auf stdout ausgegeben. Mit `-C`
überschreiben Sie eine vorhandene Ausgabe. Wird keine Datei gefunden, gibt Juntei
`No DPAPI files (...) were found in <DIR>` aus. Dateien, die größer als 16 MiB sind (64 MiB bei `Local State`),
werden gemeldet und nicht gelesen.

## Ausgabefelder { #output-fields }

| Feld | Interpretation |
|---|---|
| `RecordType` | `MasterKey`, `CredHist`, `Credential`, `VaultPolicy`, `VaultCredential`, `WifiProfile` oder `BrowserKey`. |
| `Decrypted` | `Yes`, wenn der geschützte Teil geöffnet wurde (oder der WLAN-Schlüssel im Klartext vorliegt), sonst `No`. |
| `KeySource` | Womit geöffnet wurde: `Password`, `NTLMHash`, `CredHist` (ein früheres Kennwort aus CREDHIST), `DomainBackupKey`, `DPAPISystem`, `GivenKey` oder `Unprotected` (ein WLAN-Schlüssel im Klartext). Bei einem App-gebundenen Browserschlüssel wird die Quelle jeder Schicht aufgeführt. |
| `Reason` | Warum nicht geöffnet wurde: `No key given`, `Wrong password or key`, `Master key missing`, `Master key damaged`, `Vault policy missing`, `Damaged`, `Not supported`, `Not tried` oder `No secret stored`. |
| `MasterKeyGUID` | Die GUID des Masterschlüssels oder des Masterschlüssels, den ein Element benötigt (bei einem App-gebundenen Schlüssel zwei: zuerst der von SYSTEM, dann der des Benutzers). |
| `User`, `UserSID`, `UserSource` | Der Besitzer und die Quelle dieser Angabe: `Profile folder`, `Protect folder`, `System profile`, `Master key` oder `CREDHIST entry`. |
| `LastWritten` | Die letzte Schreibzeit einer Anmeldeinformation (nach dem Öffnen) oder einer Tresor-Anmeldeinformation, UTC. |
| `PreferredExpiryTime`, `Preferred` | Bei einem Masterschlüssel: das Ablaufdatum, das die Datei `Preferred` für ihn angibt (UTC), und ob diese Datei ihn nennt. |
| `Version`, `Flags` | Die Version des Masterschlüssels oder CREDHIST-Eintrags und die Flags des Masterschlüssels; die Flags einer Anmeldeinformation; das Flag eines App-gebundenen Schlüssels. |
| `HashAlgorithm`, `CipherAlgorithm`, `Rounds` | Wie der Masterschlüssel oder CREDHIST-Eintrag geschützt ist, etwa `SHA-512`, `AES-256` und `8000`. |
| `Sections` | Die Abschnitte der Masterschlüsseldatei: `MasterKey`, `BackupKey`, `CredHist` und `DomainKey`. |
| `CredHistGUID`, `DomainKeyGUID` | Der CREDHIST-Eintrag, auf den der Masterschlüssel oder Eintrag verweist, und die GUID des Domänen-Sicherungsschlüssels. |
| `Description` | Die Beschreibung des Blobs, etwa `Local Credential Data`, `Enterprise Credential Data` oder `Google Chrome`. |
| `Name` | Der Name des Tresors, der Anzeigename der Tresor-Anmeldeinformation oder der Name des WLAN-Profils. |
| `Target`, `TargetAlias`, `Identity` | Wofür eine Anmeldeinformation bestimmt ist (etwa `Domain:target=TERMSRV/rdp.example.test` oder `LegacyGeneric:target=...`), ihr Alias und der mit ihr gespeicherte Benutzername. Bei Tresor-Anmeldeinformationen die Ressource und der Benutzername. |
| `CredentialType`, `Persist` | `Generic`, `Domain password`, `Domain certificate`, `Domain visible password` usw.; `Session`, `Local machine` oder `Enterprise` (wandert mit dem servergespeicherten Profil). |
| `Comment`, `CredentialAttributes` | Der Kommentar einer Anmeldeinformation und die Namen ihrer Attribute. Attributwerte werden nicht geschrieben, da sie Geheimnisse enthalten können. |
| `Schema` | Der Schemaname einer Tresor-Anmeldeinformation aus ihrer `.vsch`-Datei oder aus den bekannten Schemas von Windows, sonst ihre GUID. |
| `SSID`, `Authentication`, `Encryption`, `KeyType` | Name und Sicherheitseinstellungen eines WLANs und der Typ des Schlüssels (`passPhrase` oder `networkKey`); bei einem Browserschlüssel `encrypted_key` oder `app_bound_encrypted_key`. |
| `Browser`, `ProfilePath` | Der Browser, ermittelt aus dem Pfad von `Local State`, und sein `User Data`-Ordner. |
| `Secret`, `SecretLength`, `SecretFormat` | Siehe [Geheimnisse und `--reveal`](#reveal). |
| `SourceFile` | Die Datei, relativ zum Eingabeverzeichnis. |
| `Problems` | Eine abgeschnittene oder beschädigte Datei, ein Blob, dessen Signatur nicht zu seinem Masterschlüssel passt, ein unbekanntes Layout und ähnliche Hinweise. Nicht unterdrücken. |

JSON und JSONL behalten dieselben Felder: Zahlen sind Zahlen, `Problems` ist eine Liste, und leere Werte sind
`null`.

## Automatisches Parsen { #automatic-parsing }

`auto-parse` führt `parse-dpapi -d` auf jedem gesicherten Computer aus und speichert die Datensätze als
`Accounts/DPAPI.csv` (bzw. `.json`/`.jsonl`), zusammen mit `DPAPI-logs.txt`. Es übergibt keine Kennwörter und
legt nie etwas offen: Die Datensätze enthalten die oben beschriebenen Metadaten und das, was das eigene
`DPAPI_SYSTEM` des Computers öffnet (WLAN-Profile, die Anmeldeinformationen von SYSTEM und die
Maschinenschlüssel), von den Geheimnissen aber nur deren Länge. Führen Sie `parse-dpapi` selbst mit
Schlüsselmaterial aus, um den Rest zu öffnen. Aus VHDX- und E01-Abbildern werden die DPAPI-Dateien, die
Tresorschemas und die Hives `SYSTEM` und `SECURITY` vor dem Parsen bereitgestellt.

## Verhalten in der Zeitleiste { #timeline-behavior }

`super-timeline` erzeugt drei Arten von Ereignissen, mit dem Benutzer, dem Masterschlüssel, der Schlüsselquelle sowie Ziel,
Benutzername, Typ und Kommentar der Anmeldeinformation in den Details. Kein Ereignis enthält ein Geheimnis, auch
nicht aus einer Ausgabe, die mit `--reveal` erzeugt wurde.

| Ereignis | Quelle | Pfad |
|---|---|---|
| `Credential Manager credential last written` | `LastWritten` einer geöffneten Anmeldeinformation | Das Ziel, sonst die Datei |
| `Vault credential last written` | `LastWritten` | Das Ziel, sonst die Datei |
| `DPAPI preferred master key expires` | `PreferredExpiryTime` | Die GUID des Masterschlüssels |

Das Ablaufdatum ist eine Frist, kein eingetretenes Ereignis, aber es datiert den aktuellen Schlüssel: Windows hat
es 90 Tage nach der Erzeugung des Schlüssels festgelegt. Es zeigt also, dass DPAPI etwa 90 Tage vor dem
Ablaufdatum in diesem Profil verwendet wurde.

## Untersuchungsstrategie { #investigation-strategy }

1. Führen Sie `parse-dpapi` zuerst ohne Schlüssel aus, oder lesen Sie `Accounts/DPAPI.csv`: Daraus geht hervor,
   welche Profile Anmeldeinformationen und Tresore enthalten, welche WLANs der Computer kannte und was die eigenen
   Schlüssel des Computers öffnen, ohne dass ein Geheimnis angetastet wird.
2. Lesen Sie die geöffneten Anmeldeinformationen von SYSTEM: Ziele der Form
   `Domain:batch=TaskScheduler:Task:{GUID}` sind geplante Aufgaben, die mit einem Kennwort gespeichert wurden, und
   der Benutzername zeigt das Konto, unter dem sie laufen. Vergleichen Sie sie mit
   [Dateien geplanter Aufgaben](scheduled-tasks.md) und [TaskCache](taskcache.md).
3. Öffnen Sie mit entsprechender Befugnis und mit Schlüsselmaterial die Anmeldeinformationen der Benutzer. Ziele
   der Form `TERMSRV/<host>` sind gespeicherte Remotedesktop-Anmeldungen, Ziele der Form `Domain:target=<host>`
   Netzwerkfreigaben und andere Windows-Anmeldungen: Vergleichen Sie sie mit
   [Fernzugriff (Benutzerseite)](remote-access.md), [RDP-Bitmap-Cache](rdp-cache.md) und den Anmeldeereignissen
   der entfernten Computer.
4. Ordnen Sie das Speichern von Anmeldeinformationen anhand von `LastWritten` und des Ablaufdatums des bevorzugten
   Schlüssels in die Zeitleiste ein, und zählen Sie Kennwortänderungen anhand der CREDHIST-Einträge.

## Getestete Versionen { #tested-versions }

Die Tests verwenden eine synthetische Sammlung, die Junteis eigener Generator schreibt (`test_files/dpapi/`): ein
lokales Konto mit drei Kennwörtern, einen Masterschlüssel im Vista-Stil mit HMAC-SHA-1 und 3DES, eine
CREDHIST-Kette, acht Dateien der Anmeldeinformationsverwaltung, einen Tresor mit einer Web- und einer
App-Anmeldeinformation, Schlüssel von Chrome, Edge, Brave und Chromium mit den App-gebundenen Flags 1, 2 und 3,
zwei Domänenkonten mit einem Domänen-Sicherungsschlüssel, die Hives SYSTEM und SECURITY mit `DPAPI_SYSTEM`,
Maschinen- und SYSTEM-Benutzerschlüssel, die Anmeldeinformation einer geplanten Aufgabe, WLAN-Profile und 16
beschädigte Dateien. Dateien, die Windows 11 Version 26H2 (Build 26300) für ein temporäres lokales Konto
geschrieben hat, decken eine echte Kennwortänderung ab: Masterschlüssel aus der Zeit vor und nach der Änderung, CREDHIST,
sechs Anmeldeinformationen, einen Tresor mit zwei Anmeldeinformationen und die Schlüssel von Edge 159 und Brave
1.101 (Chromium 159). Das `dpapi`-Modul und `secretsdump` von impacket öffnen jedes dieser Geheimnisse mit demselben Ergebnis;
siehe [Validierung](../resources/validation.md#dpapi). Edge und Brave haben auf dem Laborcomputer keine
App-gebundenen Schlüssel geschrieben. Die Flag-Schritte wurden daher an eigens für die Tests erstellten Inhalten
getestet: in den synthetischen Dateien und auf dem Laborcomputer innerhalb von zwei DPAPI-Schichten, die Windows
geschrieben hat. Ein Schlüssel, den Chrome selbst geschrieben hat, stand nicht zur Verfügung.

## Weitere Informationen { #further-details }

- [LSA-Secrets](lsa-secrets.md): ob der Computer `DPAPI_SYSTEM` enthält und wann es gesetzt wurde
- [Lokale SAM-Konten](sam.md) und [Active-Directory-Konten](ntds.md): die Konten hinter den SIDs
- [Webbrowser](browser.md): Verlauf, Downloads und Cookies der Browser
- [Netzwerke](networks.md): wann der Computer mit einem WLAN verbunden war
- [Microsoft: CryptProtectData](https://learn.microsoft.com/en-us/windows/win32/api/dpapi/nf-dpapi-cryptprotectdata)
- [Microsoft: Problembehandlung bei der Datenschutz-API (DPAPI)](https://learn.microsoft.com/en-us/troubleshoot/windows-server/certificates-and-public-key-infrastructure-pki/troubleshoot-dpapi)
- [Microsoft: CREDENTIALW-Struktur](https://learn.microsoft.com/en-us/windows/win32/api/wincred/ns-wincred-credentialw)
- [DPAPI-Modul von impacket](https://github.com/fortra/impacket/blob/master/impacket/dpapi.py)
