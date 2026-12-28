# DPAPI क्रेडेंशियल और कुंजियाँ { #dpapi-credentials-and-keys }

## DPAPI क्या सुरक्षित रखता है { #what-dpapi-protects }

Data Protection API (DPAPI) वह तरीका है जिससे Windows और कई programs disk पर secrets रखते हैं: Credential
Manager और vault में saved passwords, Wi-Fi keys, scheduled tasks के passwords, और वह key जिससे कोई Chromium
browser अपने saved passwords और cookies encrypt करता है। हर secret एक DPAPI "blob" है जो किसी master key से
encrypt किया गया है, और हर master key ऐसी चीज़ से encrypt करके रखी जाती है जो केवल उसके owner के पास होती
है: उपयोगकर्ता का password, या computer के अपने secrets के लिए `DPAPI_SYSTEM` LSA secret।

`juntei parse-dpapi` इन files को एक साथ पढ़ता है, क्योंकि कोई blob उस master key के बिना, जिसका वह नाम
लेता है, ज़्यादा कुछ नहीं बताता:

- **बिना किसी key के** यह वह सब बताता है जो खुले रूप में (clear में) संग्रहित है: हर master key का version,
  algorithms, rounds और sections, और क्या वह preferred key है (उसकी expiry के साथ); हर CREDHIST entry के
  algorithms; हर vault credential का schema, friendly name और last write time; हर Wi-Fi profile का network
  name और security; हर browser का key type; और हर protected item के लिए, उसे कौन-सी master key चाहिए और
  वह key किसकी है।
- **किसी password, NT hash, domain backup key, master key या `DPAPI_SYSTEM` के साथ** यह master keys खोलता
  है, पुराने passwords के तहत बनी keys तक पहुँचने के लिए CREDHIST chain का अनुसरण करता है, और protected
  items पढ़ता है: हर credential का target, user name, type, persistence और last write time, और हर vault
  credential का target और user name।
- **Secrets स्वयं** (passwords, Wi-Fi keys, browser keys, master keys) केवल `--reveal` के साथ लिखे जाते हैं।
  अन्यथा output हर secret की केवल length दिखाता है। [Secrets और `--reveal`](#reveal) देखें।

<span class="evidence-strength">सर्वोत्तम निष्कर्ष:</span> इस account ने इस target के लिए इस user name के
साथ एक credential save किया, जो आख़िरी बार इस समय लिखा गया; या computer ने इस Wi-Fi network के लिए एक key
संग्रहित की। Saved credential दिखाता है कि किसी ने उसे उस profile में save किया, यह नहीं कि उसका उपयोग हुआ,
और न यह कि कब हुआ।

## Files और हर एक क्या सिद्ध करती है { #files-and-what-each-proves }

| Record | File | यह क्या सिद्ध करता है |
|---|---|---|
| `MasterKey` | `Protect\<SID>\<GUID>` | Account के पास DPAPI keys थीं, और कौन-सी key कब तक preferred थी। Key के algorithms बताते हैं कि उसे Windows की किस पीढ़ी ने बनाया (Windows 7 से SHA-512 और AES-256; उससे पहले SHA-1 HMAC और 3DES)। `DomainKey` section domain account दिखाता है; `Preferred` expiry में से 90 दिन घटाने पर लगभग वह समय मिलता है जब current key बनी थी। |
| `MasterKey` | `Preferred` | कौन-सी master key current है और Windows नई key कब बनाएगा। उसकी expiry उसी key की row में बताई जाती है। `-f` के साथ, यह जिस key का नाम लेती है वह उसी folder से पढ़ी जाती है। |
| `CredHist` | `Protect\CREDHIST` | Account का password बदला गया था: हर पिछले password के लिए एक entry। खोलने पर हर entry उस पिछले password के hashes देती है, जो उन master keys को खोलते हैं जो अब भी उसी से encrypted हैं। |
| `Credential` | `Microsoft\Credentials\<32 hex digits>` | एक Credential Manager entry: saved Remote Desktop, network share और अन्य Windows credentials (`cmdkey`, "Remember my credentials"), और SYSTEM के profile पर, उन scheduled tasks के passwords जिन्हें किसी दूसरे account के रूप में चलने के लिए set किया गया है। Keys के बिना केवल उसकी master key और description पढ़ी जा सकती हैं। |
| `VaultPolicy` | `Vault\<GUID>\Policy.vpol` | Vault (`Web Credentials` या `Windows Credentials`) और वह master key जो उसकी दो keys खोलती है। |
| `VaultCredential` | `Vault\<GUID>\<GUID>.vcrd` | एक vault entry: Internet Explorer और legacy Edge के web passwords, और वे passwords जिन्हें apps ने Windows `PasswordVault` से save किया। उसका schema, friendly name और last write time clear में होते हैं; target, user name और secret के लिए vault की keys चाहिए। |
| `WifiProfile` | `Wlansvc\Profiles\Interfaces\<interface>\<profile>.xml` | Computer इस wireless network को जानता था: उसका नाम, authentication और encryption। उसकी key SYSTEM की machine key से protected होती है। |
| `BrowserKey` | `User Data\Local State` | Chromium browser (Chrome, Edge, Brave, Opera, Vivaldi और अन्य) में इस उपयोगकर्ता का एक profile था, और वह key जिससे browser saved passwords और cookies encrypt करता है (`encrypted_key`, और Chrome 127 से app-bound `app_bound_encrypted_key`)। |

`parse-dpapi` केवल browsers की keys पढ़ता है। यह `Login Data` या `Cookies` को decrypt नहीं करता; उनके
unencrypted fields [वेब ब्राउज़र](browser.md) page पढ़ता है।

## स्थान और संग्रह { #location-and-collection }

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

किसी उपयोगकर्ता का पूरा `Protect` folder उसके credentials और vaults के साथ collect करें: कोई blob अपनी master
key के बिना नहीं खुल सकता, और पुराने password के तहत बनी master key के लिए `CREDHIST` चाहिए। `Protect`
folders hidden होते हैं और machine keys केवल SYSTEM पढ़ सकता है। Directory input इन files को उस जगह से
पहचानता है जहाँ Windows इन्हें रखता है, किसी भी गहराई पर, इसलिए किसी collection या mounted image के folders
जैसे हैं वैसे ही दिए जा सकते हैं। `DPAPI_SYSTEM` एक ही folder में मौजूद `SYSTEM` और `SECURITY` hive से, या मिली इकलौती `SYSTEM` और
इकलौती `SECURITY` hive से पढ़ा जाता है, और उनके transaction logs replay किए जाते हैं। `-f` किसी भी नाम की एक file
पढ़ता है, जिसे उसके नाम या content से पहचाना जाता है, और `--master-keys <DIR>` कहीं और से collect की गई master
keys का एक folder जोड़ता है।

## Key material { #key-material }

कौन-सी key क्या खोलती है:

| Key material | क्या खोलता है |
|---|---|
| `--password [USER=]PASSWORD` | उस उपयोगकर्ता की master keys। Local accounts इन्हें password के SHA-1 से protect करते हैं; domain accounts NT hash से, और Windows 10 version 1607 से उससे derive की गई PBKDF2 key से। Juntei तीनों रूप आज़माता है। |
| `--ntlm-hash [USER=]HASH` | किसी domain account की master keys, NT hash के दोनों रूपों में। यह local account की keys नहीं खोलता, जिनके लिए password स्वयं चाहिए। |
| `--pvk FILE` | हर domain user की master keys, उनके passwords चाहे जो हों, master key के `DomainKey` section के ज़रिए। File domain की DPAPI backup key है, unencrypted `.pvk` file के रूप में (एक RSA private key), उसी format में जिसमें आम tools इसे export करते हैं। |
| `--dpapi-system HEX` | SYSTEM की machine और user keys, और LOCAL SERVICE और NETWORK SERVICE की keys: Wi-Fi keys, SYSTEM के credentials (scheduled tasks के passwords) और app-bound browser keys की SYSTEM layer। इसे केवल उन master keys पर आज़माया जाता है जो SYSTEM के `Protect` folder (`Windows\System32\Microsoft\Protect\S-1-5-18` और उसका `User` folder) में और LOCAL SERVICE तथा NETWORK SERVICE profiles में हों, collection के किसी भी `Users` folder के बाहर, और `-f` से दी गई ऐसी master key पर जिसका SID अज्ञात हो या किसी service का हो। पहले machine key दें, फिर user key (दोनों मिलाकर hexadecimal में 40 bytes; `0x`, `:` और spaces अनदेखे किए जाते हैं, और version सहित 44-byte secret भी चलता है)। इस option के बिना यह उन `SYSTEM` और `SECURITY` hives से पढ़ा जाता है जिन्हें `-d` खोजता है: current और old दोनों values। |
| `--master-key GUID:HEX` | उस master key से protected items; key 64-byte key के रूप में या उसके 20-byte SHA-1 के रूप में दी जाती है, उदाहरण के लिए किसी memory image से। हर item को key के signature से जाँचा जाता है, इसलिए गलत key पर `Wrong password or key` मिलता है। Master key की अपनी row में `GivenKey` लिखा होता है और key दोहराई नहीं जाती। |
| `CREDHIST` (`-d` से मिलता है) | Current password या hash से खोलने पर इसकी सबसे नई entry पिछले password के hashes देती है, वे अगली entry खोलते हैं, और इसी तरह आगे। फिर वे master keys भी खुल जाती हैं जो अब भी इनमें से किसी password से encrypted हैं (`KeySource` `CredHist`)। |

किसी password या hash को `USER=` से किसी उपयोगकर्ता से जोड़ा जाता है, जहाँ `USER` profile folder का नाम होता
है, जैसे `--password analyst=...`, या SID, जैसे `--ntlm-hash S-1-5-21-...-1105=...`। `USER=` के बिना दी गई
value हर उपयोगकर्ता के लिए आज़माई जाती है। Windows user names में `=` नहीं हो सकता, इसलिए पहला `=` user को
समाप्त करता है; जिस password में `=` हो, उसे हर उपयोगकर्ता के लिए आज़माने हेतु `*=PASSWORD` के रूप में दें।
हर option दोहराया जा सकता है। `Protect\<SID>` folder के बाहर की master key केवल SID के लिए दी गई values से
आज़माई जाती है, क्योंकि SID key का हिस्सा है।

Windows हर 90 दिन में नई master key बनाता है और पुरानी keys रखता है, इसलिए पुराने blobs अब भी खुलते हैं। जब
कोई उपयोगकर्ता अपना password बदलता है, तो Windows मौजूदा master keys को नए password से फिर से encrypt करता है
और पुराना password CREDHIST में जोड़ देता है। बदलाव से पहले की master key file, जैसे किसी shadow copy या
पहले के collection में मौजूद file, अब भी पुराने password के तहत होती है, और CREDHIST उसे खोलता है। जब कोई
administrator password reset करता है, तो पुराना password CREDHIST में नहीं जुड़ता, क्योंकि Windows उसे नहीं
जानता: उसके तहत बनी keys केवल पुराने password से स्वयं या domain backup key से खुलती हैं।

## Secrets और `--reveal` { #reveal }

`-o` के लिए साक्ष्य की डायरेक्टरी से बाहर ऐसा फ़ोल्डर चुनें जिसकी पहुँच सीमित हो। Juntei रिपोर्ट की फ़ाइल के लिए सिंबॉलिक लिंक स्वीकार नहीं करता। `-C` के साथ भी पुरानी रिपोर्ट तभी बदली जाती है जब नई फ़ाइल सफलतापूर्वक लिखी जा चुकी हो। Linux और macOS पर डिफ़ॉल्ट रूप से केवल मालिक को पहुँच मिलती है। Windows पर फ़ोल्डर की अनुमतियाँ जाँचें। मानक आउटपुट को रीडायरेक्ट करने पर फ़ाइल बनाने का काम शेल करता है।

`--reveal` के बिना output में वही columns होते हैं, लेकिन `Secret` और `SecretFormat` खाली रहते हैं और
`SecretLength` secret की length bytes में देता है। किसी secret से derive किया गया कोई hash या अन्य value नहीं
लिखी जाती। `--reveal` के साथ Juntei stderr पर एक line की चेतावनी लिखता है कि output में decrypted passwords और keys हैं,
और `Secret` में होता है:

- किसी credential या vault credential का secret, text के रूप में जब वह control characters के बिना valid text
  हो, अन्यथा hexadecimal में (`Hex`)। Domain passwords (`CredentialType` `Domain password` और
  `Domain visible password`) और vault credentials UTF-16LE के रूप में पढ़े जाते हैं (`SecretFormat` `UTF-16LE`)।
  अन्य credentials में वही होता है जो उन्हें save करने वाले program ने लिखा: Windows के अपने tools से
  UTF-16LE, और दूसरे programs से, जैसे Git credential helpers, अक्सर UTF-8। Juntei इन्हें valid UTF-8 text
  होने पर UTF-8 के रूप में दिखाता है, अन्यथा UTF-16LE के रूप में। कुछ bytes दोनों तरह से text के रूप में पढ़े
  जाते हैं (UTF-16LE text `東山` ही UTF-8 text `qgq\` है), और तब `Problems` बताता है कि secret UTF-16LE text
  के रूप में भी पढ़ा जाता है;
- Wi-Fi key, जैसी profile में लिखी है (passphrase text के रूप में, raw key hexadecimal में);
- hexadecimal में: master keys (64 bytes), vault policy की दोनों keys एक के बाद एक, browser keys (32 bytes),
  और CREDHIST entry से मिला पिछले password का पहले SHA-1 और फिर NT hash (36 bytes)।

Command line पर दिए गए passwords, hashes और keys कभी भी output, log, `Problems` या error messages में नहीं
लिखे जाते। गलत format की value वाले option के लिए message में option का नाम आता है, value नहीं। फिर भी ये
shell की history में और analysis computer के process logs में रह सकते हैं। Reveal किए गए output को उतनी ही
सावधानी से रखें जितनी सावधानी से वह evidence रखा जाता है जिससे वह बना। `auto-parse` कभी reveal नहीं करता और
कोई password नहीं लेता।

## कानूनी और नैतिक उपयोग { #legal-and-ethical-use }

किसी credential को decrypt करने के लिए कानूनी अधिकार की ज़रूरत हो सकती है, जैसे warrant, owner की सहमति या
आपके संगठन की policy, भले ही evidence आपके पास हो। केवल वही passwords, hashes और keys इस्तेमाल करें जिनके
उपयोग का आपको अधिकार है, केवल वही खोलें जिसकी जाँच को ज़रूरत है, और जो कुछ reveal करें उसे evidence मानें।
किसी recovered credential से किसी system या service में log on न करें, जब तक कि इसकी स्पष्ट अनुमति न हो।

## विश्लेषक के लिए सावधानियाँ { #analyst-cautions }

- **समय केवल files के content से आते हैं।** Master keys और CREDHIST entries में कोई समय नहीं होता, और
  Credential Manager file का last write time encrypted हिस्से के अंदर होता है, इसलिए वह केवल file खुलने पर
  दिखता है। Vault credential का last write time clear में होता है। File system के समय कभी उपयोग नहीं किए
  जाते।
- **Credential, logon नहीं है।** Saved credential सिद्ध करता है कि profile ने उसे save किया। यह कहने से पहले
  कि उसका उपयोग हुआ, दोनों तरफ़ के logon events, RDP और SMB logs जाँचें।
- **`Wrong password or key` के कई कारण हो सकते हैं:** गलत password, किसी दूसरे account का password, local
  account को दिया गया NT hash, पुराने password के तहत बनी key जिसका CREDHIST न हो, या किसी दूसरे computer की
  master key। `Master key missing` का अर्थ है कि item जिस master key का नाम लेता है वह नहीं मिली: owner का
  `Protect` folder collect करें या उसे `--master-keys` से दें।
- **उपयोगकर्ता** उसी profile के profile folder और `Protect\<SID>` folder से तय होता है (`UserSource`)। जिस
  item की master key मिल गई, वह उस key का owner लेता है (`Master key`), जब profile कोई owner नहीं बताता या
  कोई दूसरा owner बताता है: जैसे Wi-Fi keys, जिन्हें SYSTEM की keys खोलती हैं, या ऐसे profile folder के items
  जिसमें दो SIDs की keys हों। CREDHIST entry उस SID का नाम बताती है जिसकी वह है।
- **App-bound browser keys।** Chrome 127 और बाद के versions key को तीन layers में encrypt करते हैं: पहले
  Chrome की elevation service का एक step, जिसे एक flag से चिह्नित किया जाता है, फिर उपयोगकर्ता की DPAPI key,
  और फिर SYSTEM की user key। Juntei इन्हें उल्टे क्रम में खोलता है। Flags `1` (AES-256-GCM) और `2`
  (ChaCha20-Poly1305) खोले जाते हैं; flag `3` key को Windows के CNG key storage की एक key से encrypt करता है,
  जिसे Juntei नहीं पढ़ता, इसलिए उसे `Not supported` बताया जाता है और flag `Flags` में लिखा जाता है। Flag step
  के बिना संग्रहित key (32 bytes) जैसी है वैसी पढ़ी जाती है।
- **क्षति** बताई जाती है, उससे run नहीं रुकता: अधूरी (cut-short) या क्षतिग्रस्त file में से जितना पढ़ा जा सका
  वह रखा जाता है और `Problems` बताता है कि क्या गलत था। क्षतिग्रस्त CREDHIST entry chain को उसी entry पर रोक
  देती है, इसलिए पुराने passwords तक नहीं पहुँचा जा सकता। 100,000 से अधिक PBKDF2 rounds वाली master keys और CREDHIST entries
  नहीं आज़माई जातीं (Windows 10 और 11 8,000 लिखते हैं), और कोई run 100,000,000 PBKDF2 rounds (लगभग एक मिनट)
  के बाद keys आज़माना बंद कर देता है, ताकि planted files उसे अटका न सकें: दोनों `Not tried` के रूप में report
  होते हैं। अगर कोई run इस सीमा तक पहुँचे, तो हर password या hash केवल उसके उपयोगकर्ता के लिए दें (`USER=`)
  या कम files parse करें।

## Juntei से parse करें { #parse-with-juntei }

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

`-o` या `-t` के बिना केवल एक summary दिखाई जाती है: मिली files, master keys, hives ने कितनी `DPAPI_SYSTEM`
values दीं, और हर type के records तथा उनमें से कितने decrypt हुए। `-t csv`, `-t json` या `-t jsonl` के साथ और
`-o` के बिना records stdout पर जाते हैं। मौजूदा output को overwrite करने के लिए `-C` जोड़ें। जब कोई file नहीं
मिलती, तो Juntei `No DPAPI files (...) were found in <DIR>` print करता है। 16 MiB से बड़ी files (`Local State`
के लिए 64 MiB) report की जाती हैं और पढ़ी नहीं जातीं।

## आउटपुट fields { #output-fields }

| Field | व्याख्या |
|---|---|
| `RecordType` | `MasterKey`, `CredHist`, `Credential`, `VaultPolicy`, `VaultCredential`, `WifiProfile` या `BrowserKey`। |
| `Decrypted` | Protected हिस्सा खुलने पर (या Wi-Fi key clear में होने पर) `Yes`, अन्यथा `No`। |
| `KeySource` | इसे किसने खोला: `Password`, `NTLMHash`, `CredHist` (CREDHIST से मिला पिछला password), `DomainBackupKey`, `DPAPISystem`, `GivenKey` या `Unprotected` (clear में रखी Wi-Fi key)। App-bound browser key में हर layer का source सूचीबद्ध होता है। |
| `Reason` | यह क्यों नहीं खुला: `No key given`, `Wrong password or key`, `Master key missing`, `Master key damaged`, `Vault policy missing`, `Damaged`, `Not supported`, `Not tried` या `No secret stored`। |
| `MasterKeyGUID` | Master key का GUID, या वह master key जिसकी किसी item को ज़रूरत है (app-bound key के लिए दो: पहले SYSTEM की, फिर उपयोगकर्ता की)। |
| `User`, `UserSID`, `UserSource` | Owner, और यह किस आधार पर: `Profile folder`, `Protect folder`, `System profile`, `Master key` या `CREDHIST entry`। |
| `LastWritten` | किसी credential (खुलने के बाद) या vault credential का last write time, UTC। |
| `PreferredExpiryTime`, `Preferred` | Master key के लिए: `Preferred` file उसे जो expiry देती है (UTC), और क्या वह file उसका नाम लेती है। |
| `Version`, `Flags` | Master key या CREDHIST entry का version और master key के flags; credential के flags; app-bound key का flag। |
| `HashAlgorithm`, `CipherAlgorithm`, `Rounds` | Master key या CREDHIST entry कैसे protected है, जैसे `SHA-512`, `AES-256` और `8000`। |
| `Sections` | Master key file के sections: `MasterKey`, `BackupKey`, `CredHist` और `DomainKey`। |
| `CredHistGUID`, `DomainKeyGUID` | वह CREDHIST entry जिससे master key या entry जुड़ी है, और domain backup key का GUID। |
| `Description` | Blob का description, जैसे `Local Credential Data`, `Enterprise Credential Data` या `Google Chrome`। |
| `Name` | Vault का नाम, vault credential का friendly name या Wi-Fi profile का नाम। |
| `Target`, `TargetAlias`, `Identity` | Credential किस लिए है (जैसे `Domain:target=TERMSRV/rdp.example.test` या `LegacyGeneric:target=...`), उसका alias और उसके साथ save किया गया user name। Vault credentials के लिए resource और user name। |
| `CredentialType`, `Persist` | `Generic`, `Domain password`, `Domain certificate`, `Domain visible password` आदि; `Session`, `Local machine` या `Enterprise` (profile के साथ roam करता है)। |
| `Comment`, `CredentialAttributes` | Credential का comment और उसके attributes के नाम। Attribute values नहीं लिखी जातीं, क्योंकि उनमें secrets हो सकते हैं। |
| `Schema` | Vault credential का schema name, उसकी `.vsch` file से या Windows के known schemas से, अन्यथा उसका GUID। |
| `SSID`, `Authentication`, `Encryption`, `KeyType` | Wi-Fi network का नाम और security, और key का type (`passPhrase` या `networkKey`); browser key के लिए `encrypted_key` या `app_bound_encrypted_key`। |
| `Browser`, `ProfilePath` | Browser, जो `Local State` path से तय होता है, और उसका `User Data` folder। |
| `Secret`, `SecretLength`, `SecretFormat` | [Secrets और `--reveal`](#reveal) देखें। |
| `SourceFile` | File, input directory के सापेक्ष। |
| `Problems` | अधूरी या क्षतिग्रस्त file, ऐसा blob जिसका signature उसकी master key से मेल नहीं खाता, अज्ञात layout और इसी तरह के notes। इन्हें दबाएँ नहीं। |

JSON और JSONL वही fields रखते हैं: numbers, numbers ही रहते हैं, `Problems` एक list है और खाली values `null`
होती हैं।

## स्वचालित विश्लेषण { #automatic-parsing }

`auto-parse` हर संग्रहित computer पर `parse-dpapi -d` चलाता है और records को `DPAPI-logs.txt` के साथ
`Accounts/DPAPI.csv` (या `.json`/`.jsonl`) के रूप में सहेजता है। यह कोई password नहीं देता और कभी reveal नहीं
करता: records में ऊपर बताया गया metadata और वह होता है जो computer का अपना `DPAPI_SYSTEM` खोलता है (Wi-Fi
profiles, SYSTEM के credentials और machine keys), secrets की केवल lengths के साथ। बाकी के लिए key material के
साथ `parse-dpapi` स्वयं चलाएँ। VHDX और E01 images से DPAPI files, vault schemas और `SYSTEM` तथा `SECURITY`
hives stage किए जाते हैं।

## Timeline व्यवहार { #timeline-behavior }

`super-timeline` तीन तरह के events बनाता है, जिनके details में उपयोगकर्ता, master key, key source और credential का
target, user name, type और comment होते हैं। कोई भी event कोई secret नहीं रखता, चाहे output `--reveal` से
बनाया गया हो।

| Event | स्रोत | Path |
|---|---|---|
| `Credential Manager credential last written` | खोले गए credential का `LastWritten` | Target, अन्यथा file |
| `Vault credential last written` | `LastWritten` | Target, अन्यथा file |
| `DPAPI preferred master key expires` | `PreferredExpiryTime` | Master key का GUID |

Expiry एक deadline है, कोई घटना नहीं जो हुई हो, लेकिन इससे current key का समय पता चलता है: Windows ने इसे key
बनाने के 90 दिन बाद का set किया था, इसलिए यह दिखाता है कि उस profile में expiry से लगभग 90 दिन
पहले DPAPI उपयोग में था।

## जाँच की रणनीति { #investigation-strategy }

1. पहले `parse-dpapi` बिना keys के चलाएँ, या `Accounts/DPAPI.csv` पढ़ें: यह किसी secret को छुए बिना दिखाता है
   कि किन profiles में credentials और vaults हैं, computer किन Wi-Fi networks को जानता था, और computer की
   अपनी keys क्या खोलती हैं।
2. खोले गए SYSTEM credentials पढ़ें: `Domain:batch=TaskScheduler:Task:{GUID}` targets password के साथ संग्रहित
   scheduled tasks हैं, और user name दिखाता है कि वे किस account के रूप में चलते हैं। उनकी तुलना
   [शेड्यूल्ड टास्क फ़ाइलें](scheduled-tasks.md) और [TaskCache](taskcache.md) से करें।
3. अधिकार और key material होने पर users के credentials खोलें। `TERMSRV/<host>` targets saved Remote Desktop
   logons हैं, और `Domain:target=<host>` network shares तथा अन्य Windows logons: उनकी तुलना
   [रिमोट एक्सेस (उपयोगकर्ता पक्ष)](remote-access.md), [RDP बिटमैप कैश](rdp-cache.md) और remote computers के
   logon events से करें।
4. Credentials कब save हुए, इसे timeline में रखने के लिए `LastWritten` और preferred key की expiry का उपयोग
   करें, और password बदलावों को गिनने के लिए CREDHIST entries का।

## परीक्षित संस्करण { #tested-versions }

Tests एक synthetic collection का उपयोग करते हैं जिसे Juntei का अपना generator लिखता है (`test_files/dpapi/`):
तीन passwords वाला एक local account, Vista-style HMAC-SHA-1 और 3DES master key, एक CREDHIST chain, आठ
Credential Manager files, एक web credential और एक app credential वाला vault, app-bound flags 1, 2 और 3 वाली
Chrome, Edge, Brave और Chromium keys, domain backup key के साथ दो domain accounts, `DPAPI_SYSTEM` वाली SYSTEM
और SECURITY hives, machine और SYSTEM user keys, एक scheduled task credential, Wi-Fi profiles और 16
क्षतिग्रस्त files। Windows 11 version 26H2 (build 26300) ने एक अस्थायी local account के लिए जो files लिखीं,
वे एक वास्तविक password बदलाव को cover करती हैं: बदलाव से पहले और बाद की master keys, CREDHIST, छह credentials,
दो credentials वाला एक vault, और Edge 159 और Brave 1.101 (Chromium 159) की keys। Impacket का `dpapi` module और `secretsdump`
इनमें से हर secret को एक जैसा खोलते हैं; [पार्सर सत्यापन](../resources/validation.md#dpapi) देखें। Lab computer
पर Edge और Brave ने app-bound keys नहीं लिखीं, इसलिए flag steps को tests के लिए बनाए गए contents पर test किया
गया: synthetic files में, और lab computer पर Windows द्वारा लिखी गई दो DPAPI layers के अंदर। Chrome द्वारा
स्वयं लिखी गई कोई key उपलब्ध नहीं थी।

## अधिक जानकारी { #further-details }

- [LSA सीक्रेट](lsa-secrets.md): क्या computer के पास `DPAPI_SYSTEM` है और वह कब set किया गया
- [SAM स्थानीय खाते](sam.md) और [Active Directory खाते](ntds.md): SIDs के पीछे के accounts
- [वेब ब्राउज़र](browser.md): browsers की history, downloads और cookies
- [नेटवर्क](networks.md): computer किसी Wi-Fi network से कब जुड़ा
- [Microsoft: CryptProtectData](https://learn.microsoft.com/en-us/windows/win32/api/dpapi/nf-dpapi-cryptprotectdata)
- [Microsoft: How to troubleshoot the Data Protection API](https://learn.microsoft.com/en-us/troubleshoot/windows-server/certificates-and-public-key-infrastructure-pki/troubleshoot-dpapi)
- [Microsoft: CREDENTIALW structure](https://learn.microsoft.com/en-us/windows/win32/api/wincred/ns-wincred-credentialw)
- [impacket का DPAPI module](https://github.com/fortra/impacket/blob/master/impacket/dpapi.py)
