# पार्सर सत्यापन { #parser-validation }

Juntei के अनुरक्षित parser crates का परीक्षण सार्वजनिक साक्ष्य और स्वतंत्र
implementations के विरुद्ध किया जाता है। ये तुलनाएँ regressions और व्याख्या के अंतरों का पता लगाने में मदद करती हैं; ये
किसी parser को अचूक नहीं बनातीं। Source साक्ष्य सुरक्षित रखें, प्रत्येक record के problem या
damage fields की समीक्षा करें, और महत्वपूर्ण findings को किसी अन्य आर्टिफ़ैक्ट या implementation से सत्यापित करें।

नीचे दिए गए कथन वह सत्यापन जानकारी सुरक्षित रखते हैं जो पहले Juntei के मुख्य
README में रखी जाती थी। वर्तमान test fixtures और implementation विवरण के लिए linked parser repositories देखें।

## Amcache { #amcache }

Juntei [ys-amcache-parser](https://github.com/Yamato-Security/ys-amcache-parser) का उपयोग करता है, जो
Security Ronin के
[amcache-forensic](https://github.com/SecurityRonin/amcache-forensic) का Apache-2.0 fork है। इसका
[output documentation](https://github.com/Yamato-Security/ys-amcache-parser/blob/main/docs/output.md)
हर executable, device, finding और summary field को परिभाषित करता है।

## BITS जॉब्स { #bits-jobs }

`parse-ese bits` `qmgr.db` को
[ys-srum-parser](https://github.com/Yamato-Security/ys-srum-parser) के ESE reader से पढ़ता है और job तथा
file records को स्वयं decode करता है; Microsoft इन्हें document नहीं करता। कोई सार्वजनिक queue उपलब्ध नहीं
थी, इसलिए tests एक वास्तविक Windows 11 queue (build 26300) का उपयोग करते हैं, जिसमें इसी उद्देश्य से एक lab
computer पर बनाए गए 16 jobs हैं, sanitize किए हुए। उन jobs के लिए 568 values ठीक वैसी ही निकलीं जैसा Windows ने
BITS द्वारा copy की गई queue load करने के तुरंत बाद रिपोर्ट किया (`Get-BitsTransfer -AllUsers` और
`bitsadmin /info /verbose`): नाम, descriptions, types, states, priorities, owners उनके integrity levels के साथ,
notification command lines और flags, job के तीनों times, proxies, ACL flags, errors, retry settings, transfer
policies, HTTP methods, reply files, और हर file का URL, local path, size और transfer हुए bytes। Fox-IT के
`dissect.esedb` से rows पढ़ने वाली एक स्वतंत्र Python decoding ने वही 58 records सभी 2,552 values के साथ दिए,
carved records सहित। Mandiant के [BitsParser](https://github.com/fireeye/BitsParser) ने, जहाँ तक उसका layout
पहुँचता है, वही नाम, descriptions, states, priorities, owners, notification commands, creation times, paths,
URLs और sizes पढ़े; वह upload jobs या upload files नहीं पढ़ता, न ही error वाले job के times, और उसका
`ModifiedTime` job में संग्रहीत एक अलग time है, वह modification time नहीं जो Windows रिपोर्ट करता है।

Windows के अपने ESE से बनाई गई एक dirty queue (committed changes, एक removal और एक open transaction) उसके log
को replay करके वैसे ही पढ़ी जाती है जैसे Windows का `esentutl /r` उसे recover करता है: वही 15 jobs और 18 files।
एक वास्तविक dirty copy, जो प्रकाशित नहीं की गई क्योंकि उसका log sanitize नहीं किया जा सका, ने वही rows दीं जो
Windows की recovery ने उससे दीं। ANSSI का [bits_parser](https://github.com/ANSSI-FR/bits_parser) Windows Vista से
8.1 तक की `qmgr0.dat` और `qmgr1.dat` queues पढ़ता है, जिन्हें Juntei अभी नहीं पढ़ता: उनका कोई सार्वजनिक sample
उपलब्ध नहीं था जिससे किसी reader को उसी मानक तक validate किया जा सके।

## AD CS प्रमाणन प्राधिकरण डेटाबेस { #ad-cs-certification-authority-database }

`parse-ese certlog` CA database को
[ys-srum-parser](https://github.com/Yamato-Security/ys-srum-parser) के ESE reader से पढ़ता है, और certificates को
उनके DER encoding के अपने reader से decode करता है। इसकी तुलना एक स्वतंत्र reading से की गई: rows के लिए
`dissect.database` का ESE reader, certificates और Microsoft extensions के लिए Python का `cryptography` package
और `pyasn1`, और names, codes और identity notes के लिए documented नियम। dissect.database के tests से लिए गए
Windows Server 2019 CA के सार्वजनिक database पर, उसके 11 requests के सभी 528 fields मेल खाए। Windows 11 के
अपने ESE से उसी layout में लिखा गया एक synthetic database उसके transaction logs के साथ dirty छोड़ा गया: Juntei
के मेमोरी में किए गए replay ने वही 16 records दिए जो `esentutl /r` से recover की गई उसकी copy में थे, और सभी
768 fields उस copy की स्वतंत्र reading से मेल खाए (dissect.database को `dissect.util` के decoder की मदद से
Windows 11 के ESE का LZ4 compression पढ़ना सिखाया गया)। CA द्वारा stored serial numbers, hashes और validity
दोनों databases में certificates से मेल खाए।

## CryptnetUrlCache { #cryptneturlcache }

`parse-file cryptnet-url-cache` files को स्वयं पढ़ता है, उन structures के अनुसार जिन्हें Microsoft ने
`wincrypt.h` में document किया है। किसी भी सार्वजनिक collection में ये files नहीं हैं, इसलिए tests
synthetic caches का उपयोग करते हैं। AbdulRhman Alfaifi का
[CryptnetURLCacheParser](https://github.com/AbdulRhmanAlfaifi/CryptnetURLCacheParser) हर उस entry से, जिसे
वह पढ़ सकता है, वही URL, last sync time, Last-Modified time, content size, ETag और Content MD5 पढ़ता है।
Layout को ऐसे वास्तविक caches पर भी जाँचा गया जो सार्वजनिक नहीं हैं।

## DPAPI { #dpapi }

`parse-dpapi` files को स्वयं पढ़ता है और cryptography भी स्वयं करता है: hashes और ciphers के लिए RustCrypto
के crates, और domain backup keys के RSA step के लिए `num-bigint` (`rsa` crate का उपयोग नहीं किया गया,
क्योंकि उस पर timing से जुड़ी एक advisory, RUSTSEC-2023-0071, अब भी खुली है)। हर secret की तुलना Fortra के
impacket 0.13.1 से की गई: master keys, CREDHIST, credentials, vaults और Wi-Fi keys के लिए उसका `dpapi`
module, और `SYSTEM` तथा `SECURITY` hives से `DPAPI_SYSTEM` के लिए `secretsdump`; app-bound browser steps
(AES-GCM और ChaCha20-Poly1305) अलग से pycryptodome से किए गए। तुलना में impacket को केवल चलाया गया; उसका
कोई code Juntei में नहीं है।

| Test files | Key material | तुलना किए गए secrets | अलग |
|---|---|---:|---:|
| Synthetic collection (`synthetic/C`) | Local password, दो NT hashes, hives से `DPAPI_SYSTEM` | 29, और दोनों `DPAPI_SYSTEM` values | 0 |
| Synthetic domain accounts (`synthetic/C/Users`) | Domain backup key (`.pvk`) | 3 | 0 |
| Password बदलने के बाद Windows 11 26H2 का account (`lab/after`) | नया password, CREDHIST chain के साथ | 15 | 0 |
| वही account बदलाव से पहले (`lab/before`) | पुराना password | 1 | 0 |

Synthetic secrets collection के सभी secrets हैं, clear में रखी एक Wi-Fi key को छोड़कर। इनमें Windows Vista
style की HMAC-SHA-1 और 3DES master key, केवल CREDHIST के ज़रिए खुलने वाली keys, domain accounts के दोनों NT
hash रूप, और current तथा old `DPAPI_SYSTEM` के तहत machine और SYSTEM user keys शामिल हैं। Lab computer पर,
उसकी अपनी `SYSTEM` और `SECURITY` hives और machine keys के साथ किए गए run ने ये भी खोले: Windows द्वारा account
के लिए संग्रहित एक scheduled task credential, machine key से protected एक Wi-Fi key, और app-bound browser
keys, जिनकी दो DPAPI layers Windows ने, SYSTEM के रूप में और account के रूप में, test के लिए बनाए गए contents
के चारों ओर लिखीं (flags 1, 2 और 3 और एक plain key): impacket ने वही 24 secrets दिए। इन files में computer
की keys हैं, इसलिए ये प्रकाशित नहीं की गईं। Juntei के tests यह भी जाँचते हैं कि `--reveal` के बिना कोई secret
CSV, JSON या JSONL output, summary, log या super timeline तक नहीं पहुँचता, और क्षतिग्रस्त तथा अधूरी files
run रोके बिना report की जाती हैं। विवरण और checksums `test_files/dpapi/README.md` में हैं।

## मास्टर फ़ाइल टेबल { #master-file-table }

[ys-ntfs-parser](https://github.com/Yamato-Security/ys-ntfs-parser) का mft crate Omer
Ben-Amram के [mft](https://github.com/omerbenamram/mft) crate का अनुरक्षित fork है। आठ `$MFT` files में—crate का
sample, NIST hacking case और छह DFIR Artifact Museum files—1,048,733 CSV rows और columns
क्रम में एक संदर्भ parser से मेल खाए। तुलनाओं में default output, `--all-times`,
`--short-names` और `--cutoff` शामिल थे; timestamp की प्रस्तुति जानबूझकर रखा गया अंतर था।

## NTFS ट्रांज़ैक्शन लॉग ($LogFile) { #ntfs-transaction-log-logfile }

[ys-ntfs-parser](https://github.com/Yamato-Security/ys-ntfs-parser) का logfile crate
[Sootmark ntfslog](https://github.com/Sootmark/ntfslog) से अनुरक्षित है। इसके सत्यापन में छह पूर्ण DFIR
Artifact Museum logs, सार्वजनिक version 1.1 और 2.0 fixtures, decode किया गया redo/undo metadata, और
स्वतंत्र रूप से parse किए गए NTFS डेटा से तुलना किए गए journal writes शामिल हैं। विस्तृत
coverage और ज्ञात अंतरों के लिए parser repository देखें।

Juntei ऐसे CLI tests जोड़ता है जो सार्वजनिक go-ntfs test
volume (2,129 records) पर हर CSV field की JSON और JSONL से तुलना करते हैं, अलग redo/undo डेटा और raw payload lengths सत्यापित करते हैं, क्षतिग्रस्त logs का परीक्षण करते हैं,
साक्ष्य overwrites को अस्वीकार करते हैं, और वर्तमान MFT paths को पुनः उपयोग हुए record numbers का अनुसरण करने से रोकते हैं।
Regression cases प्रभावित MFT records को उस खुले attribute से अलग करते हैं जिसके माध्यम से वे लिखते हैं,
flat directory-entry/data-attribute metadata की जाँच करते हैं, और cross-volume MFT pairing को रोकते हैं।
Multi-volume `auto-parse` tests अलग CSV files और provenance के साथ एक एकल JSONL file को कवर करते हैं।

Command को छह निजी रूप से संग्रहित Windows logs पर भी जाँचा गया: export किए गए सभी 708,465 CSV
records field-दर-field JSONL से मेल खाए, और प्रत्येक host के `auto-parse` exports ने समान record
counts बनाए रखे। Source साक्ष्य repository के साथ वितरित नहीं किया जाता। ये जाँचें आउटपुट की
सुसंगतता सत्यापित करती हैं, यह नहीं कि हर logged transaction किसी पूर्ण उपयोगकर्ता क्रिया को दर्शाता है।

## PowerShell ट्रांसक्रिप्ट { #powershell-transcripts }

`parse-file powershell-transcript` files को स्वयं पढ़ता है। plaso के English और German Windows PowerShell 5.1
transcripts वही header values, commands और output देते हैं जिनकी plaso के tests अपेक्षा करते हैं। PowerShell
7.6.6 द्वारा लिखे गए transcripts (invocation headers वाला interactive session, एक `-Command` run, append किए
गए session के साथ एक minimal header, kill किया गया session और नीति द्वारा transcription) session-दर-session
पढ़े जाते हैं।

## Unix शेल और REPL इतिहास { #unix-shell-and-repl-histories }

`parse-file shell-history` files को स्वयं पढ़ता है, और उन्हें लिखने व पढ़ने वाले हर program के code का अनुसरण
करता है: bash 5.3, zsh, fish, ksh93, CPython 3.14, libedit और Node.js 22 और 24। plaso के bash, zsh और fish
samples वही entries और समय देते हैं जिनकी plaso के tests अपेक्षा करते हैं। bash, zsh, fish, ksh93, Python,
libedit और Node.js ने tests के लिए histories लिखीं, और हर program ने अपनी file वापस पढ़ी तो उसे वही commands
और समय मिले जो Juntei को मिलते हैं: `history -r` (bash, `HISTTIMEFORMAT` के साथ), `fc -R` (zsh), `history`
(fish), `hist -l` (ksh93), `read_history_file` (Python का नया REPL), `read_history()` (libedit) और
`setupHistory()` (Node.js 24)। हर test file की एक अलग Python reading वही rows देती है, CSV और JSON दोनों में।

## Prefetch { #prefetch }

[ys-prefetch-parser](https://github.com/Yamato-Security/ys-prefetch-parser)
ForensicRS के [frnsc-prefetch](https://github.com/ForensicRS/frnsc-prefetch) का अनुरक्षित fork है। इसके decode किए गए आउटपुट की
तुलना libyal के स्वतंत्र Prefetch implementation [libscca](https://github.com/libyal/libscca) से की गई।

## प्रोग्राम संगतता सहायक लॉग { #program-compatibility-assistant-logs }

`parse-file pca` files को स्वयं पढ़ता है। DFIRArtifactMuseum की Windows 11 22H2 files पर, Andrew Rathbun के
[PCAParser](https://github.com/AndrewRathbun/PCAParser) की सभी 231 rows हर field में बराबर हैं, और plaso की
test files वही values देती हैं जिनकी plaso के PCA parsers अपेक्षा करते हैं।

## .NET CLR उपयोग लॉग { #net-clr-usage-logs }

`parse-file clr-usage-logs` logs को स्वयं पढ़ता है। तुलना के लिए Python में लिखी गई एक स्वतंत्र reading, जो
Juntei के साथ कोई code साझा नहीं करती (values के लिए Python का `csv` module और runtime के तीन line formats के
लिए regular expressions), test set के सभी 31 logs के हर column में वही value पाती है, CSV, JSON और JSONL
output में समान रूप से, और ठीक उन्हीं logs के लिए problems report करती है जिनके लिए Juntei problems report
करता है। इनमें से 19 logs `clr.dll` 4.8.10011.0 ने Windows 11 version 26H2 (ARM64) की एक lab VM पर test
programs और Windows PowerShell के लिए लिखे, जिन्हें एक user, SYSTEM, LocalService और NetworkService के रूप
में x64, x86 और ARM64 runtimes में चलाया गया, और 12 synthetic logs हैं: खाली, NUL से भरा, कटा हुआ, padded,
UTF-16 और byte order mark वाला UTF-8, LF line breaks, ऐसे bytes जो UTF-8 नहीं हैं, 60,000 characters की एक
line, malformed lines, mixed architectures और एक packaged app का folder। VM runs से यह भी तय हुआ कि runtime
log कब लिखता है: केवल सामान्य shutdown पर, 24 घंटे में अधिकतम एक बार, file को बदलते हुए, कभी 32 KiB से
अधिक नहीं, और उस build पर केवल तब जब `AllowPotentiallyInsecureAutoNgenBehaviors` set हो।

## USN जर्नल { #usn-journal }

[ys-ntfs-parser](https://github.com/Yamato-Security/ys-ntfs-parser) का usn crate
[Sootmark usn](https://github.com/Sootmark/usn) का अनुरक्षित fork है। छह वास्तविक journals पर, Juntei के
समय को ध्यान में रखने वाले parent paths एक स्वतंत्र parser से हर उस स्थान पर मेल खाए जहाँ उस parser ने path resolve किया। Juntei
ने ऐसे 4,321 records भी resolve किए जिन्हें तुलना ने unresolved छोड़ दिया था। 880 MB `$MFT` डेटा के विरुद्ध परीक्षण के दौरान
इसके carver ने कोई false records उत्पन्न नहीं किए।

## डायरेक्टरी इंडेक्स ($I30) { #directory-indexes-i30 }

[ys-ntfs-parser](https://github.com/Yamato-Security/ys-ntfs-parser) के mft crate का `i30` module INDX
records और उनके slack को पढ़ता है। ntfs-3g से बनाए गए volume के दो `$I30` streams (Juntei के
`test_files/i30/`) पर और Windows द्वारा लिखे गए तीन सार्वजनिक `$I30` samples पर, इसकी उपयोग में और
slack में मौजूद entries Maxim Suhanov के [dfir_ntfs](https://github.com/msuhanov/dfir_ntfs) की entries से
समान नामों और times के साथ मेल खाईं। जहाँ dfir_ntfs 32 bits से आगे का parent reference रिपोर्ट करता है (parent पर
overwrite हुए bytes), वहाँ Juntei parent को खाली छोड़ता है।

## बूट सेक्टर ($Boot) { #boot-sector-boot }

[ys-ntfs-parser](https://github.com/Yamato-Security/ys-ntfs-parser) का boot crate Yamato
Security का अपना है। DFIR Artifact Museum की पाँच सार्वजनिक `$Boot` files (Windows 10, 11 और
Server 2012 R2) पर, हर field एक संदर्भ parser से मेल खाया। 512-,
1,024- और 4,096-byte sectors तथा 4 KiB से 64 KiB clusters के साथ `mkntfs` से बनाए गए volumes पर, sizes, `$MFT` और `$MFTMirr`
clusters तथा serial numbers The Sleuth Kit के `fsstat` से मेल खाए। Museum के Windows 11 `$Boot`
में वही volume serial number है जो उसी host की LNK file दर्ज करती है, और पाँचों files में
समान boot code है।

## सुरक्षा विवरणक ($Secure:$SDS) { #security-descriptors-securesds }

[ys-ntfs-parser](https://github.com/Yamato-Security/ys-ntfs-parser) का secure crate Yamato
Security का अपना है। Museum के पाँच `$SDS` streams (7,808 descriptors, 60,781 ACEs) में,
security IDs, hashes, offsets, owners, groups, control flags और ACE counts एक संदर्भ
parser से मेल खाए, और हर ACE का type, flags, mask, SID और object types `dissect.ntfs` से मेल खाए। हर
दर्ज hash उसी के descriptor का है, हर mirror copy अपनी entry से मेल खाती है, और हर descriptor में
SDDL है, जिसमें उसके 3,384 callback ACEs की conditions भी शामिल हैं।

## SRUM { #srum }

[ys-srum-parser](https://github.com/Yamato-Security/ys-srum-parser) Sootmark के
[ese](https://github.com/Sootmark/ese) और [srum](https://github.com/Sootmark/srum) crates पर आधारित है।
11 वास्तविक databases में, उत्पन्न 45,255 entries का हर column
`dissect.esedb` द्वारा उजागर values की स्वतंत्र decoding से मेल खाया।

## उपयोगकर्ता एक्सेस लॉगिंग { #user-access-logging }

`parse-ese ual` उसी ESE reader से UAL databases पढ़ता है। 16 वास्तविक databases (308 rows, जिनमें से 145
client rows) में, हर value `dissect.esedb` द्वारा उजागर values की स्वतंत्र decoding से मेल खाई। हर client row में,
गिनती वाला पहला दिन `InsertDate` का UTC दिन था, आखिरी दिन `LastAccess` का UTC दिन, और गिनतियों का योग
`TotalAccesses` के बराबर था।

## Active Directory खाते { #active-directory-accounts }

`parse-ese ntds` `ntds.dit` को उसी ESE reader और उसी transaction log replay से पढ़ता है जिनका उपयोग
`gpo-analysis` करता है। हर principal के हर exported column (`SourceFile` और `Problems` को छोड़कर सभी) की तुलना
एक स्वतंत्र reading से की गई: objects और उनके attributes के लिए Fox-IT का dissect.database 1.1, और
`link_table` की rows के लिए dissect का ESE reader, जिन्हें impacket के ESE reader (0.13.1) ने भी row दर row ठीक
वैसा ही पढ़ा। तुलना करने वाली script ने group membership metadata, deletions का replication metadata,
LargeInteger समय और account तथा group flags खुद, Microsoft के specifications के आधार पर decode किए।

| Database | Principals | तुलना की गई values | अलग |
|---|---:|---:|---:|
| DFIR Artifact Museum का domain controller, जैसा है वैसा (`--no-log-replay`) | 97 | 4,365 | 0 |
| वही database, logs replay करके (dissect ने वह copy पढ़ी जो `ese-recover` ने लिखी) | 97 | 4,365 | 0 |
| GOAD domain controller (dissect.database के tests) | 183 | 8,235 | 0 |
| dissect.database का `fve` sample | 93 | 4,185 | 0 |
| dissect.database का `large` sample | 41,346 | 1,860,570 | 0 |

दोनों ESE readers `link_table` की हर row पर सहमत रहे (84, 137, 90 और 29,063 rows)। GOAD database में एक हटाई
गई group membership है: उसकी value का metadata हटाए जाने का समय उसके `link_deltime` के ठीक उसी second पर
बताता है। किसी भी sample में constrained या resource-based delegation, group managed service account, expiry date वाला
account या deactivated membership नहीं है, इसलिए unit tests इन्हें synthetic values से जाँचते हैं। Tests यह भी
जाँचते हैं कि किसी secret attribute (password hashes, supplemental credentials, trust और LSA secret values,
PEK) की कोई value किसी भी output format तक नहीं पहुँचती। AD LDS database की सूचना दी जाती है पर उसे पढ़ा नहीं
जाता, और अधूरी और क्षतिग्रस्त copies में जो पढ़ा जा सकता है वह बना रहता है। विवरण और checksums
`test_files/ntds/README.md` में हैं।

## वेब ब्राउज़र { #web-browsers }

[ys-browser-parser](https://github.com/Yamato-Security/ys-browser-parser) Sootmark के browser, sqlite और plist
crates का अनुरक्षित fork है, जिसे एक अन्य Rust library से, और उन्हीं databases पर Plaso, Velociraptor
(SQLiteHunter) और Hindsight से तुलना करने के बाद चुना गया। `parse-sqlite browser` की तुलना `sqlite3` library
से की गई, जो हर database की एक copy को उसकी `-wal` file के साथ पढ़ती है; यह तुलना 38 सार्वजनिक databases पर हुई:
Plaso की test files (Chrome 8 से 68, Firefox 2 से 118), Chromium 150 और Firefox 140 द्वारा बनाई गई profiles, और
ys-browser-parser के form history test databases। सभी 293 visits, 21 downloads, 692 cookies और 41 form entries
मेल खाईं। Deleted entries केवल वहीं recover हुईं जहाँ entries सचमुच delete की गई थीं: Firefox 140 history से
delete किए गए दो pages और दो visits, उनके समय, URLs और titles के साथ, और test databases की deleted form entries।

## Windows टाइमलाइन { #windows-timeline }

`parse-sqlite activities-cache` `ActivitiesCache.db` को
[ys-browser-parser](https://github.com/Yamato-Security/ys-browser-parser) के SQLite reader से पढ़ता है, और
`-wal` file लागू करता है। इसकी तुलना DFIR Artifact Museum के तीन सार्वजनिक databases (दो Windows 10 के और
एक Windows 11 का, जिसकी सभी tables `-wal` file में हैं) और synthetic databases पर की गई:

- Python की `sqlite3` library से, जो हर database की एक copy को उसकी `-wal` file के साथ पढ़ती है, और fields को
  अलग से decode करके: 84 activities के सभी 2,637 values मेल खाए, और synthetic records के सभी 285 values;
- `dissect.database` के अपने SQLite और WAL reader से: तुलना किए गए सभी 1,255 values मेल खाए;
- Plaso के `windows_timeline` parser से: उसके 33 application-in-use events के start times, applications और
  durations समान हैं, और उसके 44 अन्य events के start times, display names और descriptions समान हैं
  (settings activities के बिना की copies से पढ़े गए, जिनके base64 payloads Plaso की query को रोक देते हैं)।

Museum databases की `-wal` files की हर committed state (57 और 146 commits) को भी `sqlite3` से पढ़ा गया:
उनमें कोई activity delete नहीं हुई थी, और Juntei भी कोई recover नहीं करता। Logs में रखे गए पुराने row versions
उन activities की पहले की states हैं जो अब भी table में हैं। Synthetic database में, deleted activity और
uploaded operation वे दो rows हैं जिन्हें Juntei recover करता है।

## Capability Access Manager { #capability-access-manager }

`parse-sqlite capability-access` `CapabilityAccessManager.db` और
`CapabilityConsentStorage.db` को [ys-browser-parser](https://github.com/Yamato-Security/ys-browser-parser)
के SQLite reader से पढ़ता है, और `-wal` files लागू करता है। ऐसा कोई सार्वजनिक database नहीं मिला जिसका
license उसे commit करने की अनुमति देता हो, इसलिए rows का अर्थ एक Windows 11 lab VM (build 26300) पर जाँचा
गया: PowerShell और एक test program ने location का उपयोग किया, एक user के रूप में और SYSTEM के रूप में, और
scripts साथ-साथ समय log करती रहीं। हर उपयोग के रुकने पर उसकी एक row बनी, जिसके start और stop times log किए
गए समयों से 0.05 seconds के भीतर थे; `FileID` strings में `0000` के बाद program files का SHA-1 है (`sha1sum` से
जाँचा गया); 14 settings registry की `ConsentStore` keys के `Value` से मेल खाती हैं (1 `Allow`, 2 `Deny`,
3 `Prompt`)।

- Python की `sqlite3` library से, जो हर database की एक copy को उसकी `-wal` file के साथ पढ़ती है, और
  lookups, समय, SHA-1 और setting names को अलग से decode करके: test databases के 44 live records के सभी
  434 values मेल खाए, और test के दौरान ली गई VM के अपने databases की चार copies (हर एक में अधिकतम 89
  records) का हर value भी।
- हर `-wal` file की हर committed state को `sqlite3` से पढ़ा गया: Juntei `-wal` frames से जिन deleted rows को
  recover करता है, वे किसी पहले की state में हैं और आख़िरी state में नहीं, और uncommitted row किसी में भी
  नहीं है।
- dissect.target के `cam` plugin का test और उसका test database (local रूप से उपयोग किया गया, commit नहीं
  किया गया): वही Edge microphone उपयोग, Sound Recorder उपयोग और identity row, और उसकी तीन live rows के सभी
  38 values।

## डायग्नोस्टिक डेटा { #diagnostic-data }

`parse-sqlite event-transcript` `EventTranscript.db` को उसी SQLite reader से पढ़ता है। इसकी तुलना Plaso के
सार्वजनिक database (Windows 10, 2,526 events), एक Windows 11 lab VM के database (22 events, उसकी `-wal`
file के साथ) और synthetic databases पर की गई:

- Plaso के test से: 2,526 events, और पहले event का name, hash, समय, keywords, logging binaries, producer,
  provider group, payload size, iKey और version;
- Python की `sqlite3` library से, जो हर database की एक copy को उसकी `-wal` file के साथ पढ़ती है, और समय,
  lookups, tags और payloads को अलग से decode करके: test databases के 2,543 live events के सभी 50,860 values
  मेल खाए, और VM के 22 events के सभी 440 values;
- synthetic database की `-wal` file की हर committed state को `sqlite3` से पढ़ा गया: Juntei किसी `-wal` frame
  से जिस deleted event को recover करता है, वह किसी पहले की state में है और आख़िरी state में नहीं, और
  uncommitted event किसी में भी नहीं है।

Plaso के database में हर event का `timestamp` उसके payload का `time` है। Lab VM पर event times system
clock से 4 दिन और 10 घंटे पीछे थे, हर event के लिए उतने ही; एक `AppInteractivitySummary` payload का
`AggregationStartTime` system clock के अनुसार था।

## Windows सूचनाएँ { #windows-notifications }

`parse-sqlite notifications` `wpndatabase.db` को
[ys-browser-parser](https://github.com/Yamato-Security/ys-browser-parser) के SQLite reader से पढ़ता है, और
`-wal` file लागू करता है। इसकी तुलना Plaso के सार्वजनिक Windows 10 database और tests के लिए बनाए गए
databases पर की गई: दो databases जो वह replay करते हैं जो Windows 11 build 26300 ने एक lab VM पर
PowerShell से तीन app IDs के तहत भेजे गए काल्पनिक toasts के लिए संग्रहीत किया (एक में हर बदलाव अब भी
`-wal` file में है, दूसरा condensing, removals और एक checkpoint के बाद का है), और synthetic databases
जिनमें हर notification type, असामान्य values और क्षतिग्रस्त payloads हैं।

- Juntei के साथ कोई code साझा न करने वाली एक Python script ने हर database की एक copy को Python की
  `sqlite3` library से पढ़ा, समयों को स्वयं convert किया और payloads को ElementTree से पढ़ा: 122 live
  records के 1,566 values में से एक को छोड़कर सभी मेल खाए। वह एक entity है जिसे एक synthetic payload का
  document type declaration परिभाषित करता है; ElementTree उसे expand करता है और Juntei उसे जैसा लिखा है
  वैसा रखता है। Lab VM के अपने database की चार copies पर, जिनमें अन्य apps के असली notifications हैं
  (प्रकाशित नहीं), हर copy में 263 से 274 records और 2,724 तक values मेल खाए।
- हर `-wal` file की हर committed state को `sqlite3` से पढ़ा गया: Juntei बिना किसी problem के जो भी deleted
  notification recover करता है, वह किसी पहले की state की row है, उसी ID, type, order, tag, arrival time और
  payload के साथ (दोनों replays में 2 में से 2 और 34 में से 33, VM से ली गई एक copy में 79 में से 77)। बाकी
  ऐसे shapes हैं जो किसी row में fit होते हैं लेकिन उनमें कोई valid समय नहीं होता, और `Problems` में यह बताया
  जाता है।
- Plaso के database के लिए उसके test values (पहला handler और toast, उनके समयों के साथ) समान हैं।
- Lab VM पर, हर toast का arrival time उन समयों के बीच पड़ा जो script ने उसे भेजने से ठीक पहले और बाद में
  log किए; expiry वही थी जो script ने set की (अन्यथा तीन दिन बाद); boot time WMI द्वारा report किए गए समय
  से मेल खाया; और किसी handler का creation time app के पहले toast से मेल खाया।

## Internet Explorer और लेगेसी Edge (WebCache) { #internet-explorer-and-legacy-edge-webcache }

`parse-ese webcache` `WebCacheV01.dat` को
[ys-browser-parser](https://github.com/Yamato-Security/ys-browser-parser) से पढ़ता है। इसकी तुलना `dissect.database`
के ESE reader से Plaso के दो सार्वजनिक WebCache databases पर की गई: एक Internet Explorer 11 का, और एक Windows 10
का dirty database जिसमें legacy Edge का history, downloads और cookies हैं। सभी 4,156 rows value-दर-value मेल
खाईं: 44 containers, 182 history entries, 6 downloads, 170 cookies और 3,754 अन्य entries। तुलना ने download
records को स्वतंत्र रूप से, अपने तरीके से decode किया। जिन records को databases deleted के रूप में चिह्नित करते हैं,
उन्हें दोनों में से किसी में भी शामिल नहीं किया गया।

## Windows Search इंडेक्स { #windows-search-index }

`parse-ese windows-search` `Windows.edb` को
[ys-srum-parser](https://github.com/Yamato-Security/ys-srum-parser) के ESE reader से पढ़ता है। इसकी तुलना
libyal के `esedbexport` और Stroz Friedberg के SIDR से तीन सार्वजनिक indexes पर की गई, सभी dirty छोड़े हुए:
Plaso का Windows 7 index (`SystemIndex_0A`) और DFIR Artifact Museum के Windows 10 और Windows 11 indexes
(`SystemIndex_PropertyStore`, ESE format revisions 110 और 200)। हर path, owner, type, computer name, आकार
और समय बराबर मेल खाया: Windows 11 property store की 6,691 values `esedbexport` के विरुद्ध, Windows 10 वाले
की 6,332 values SIDR के विरुद्ध, और Windows 7 की strings अपनी तीन encodings में `esedbexport` के विरुद्ध।
Windows 10 index का एक हिस्सा केवल ऐसे leaf pages में है जिन तक उसके branch pages नहीं पहुँचते; दोनों tools
उन्हें पढ़ते हैं, और Juntei भी। Gatherer का एक column design के अनुसार भिन्न है: item के crawl हो जाने पर ESE
`Priority` को NULL चिह्नित कर देता है, जिसे दोनों tools record में बचे bytes से print करते हैं।

`parse-sqlite windows-search` Windows 11 22H2 और बाद के SQLite index को
[ys-browser-parser](https://github.com/Yamato-Security/ys-browser-parser) के SQLite reader से पढ़ता है।
DFIR Artifact Museum की 22H2 pair पर इसकी तुलना Python के `sqlite3` module से की गई, जिसे
`Windows-gather.db` खोलने के लिए gatherer का linguistic collation register करना पड़ता है, और हर value की
उस variant type के अनुसार एक स्वतंत्र decoding से, जिसका नाम उसकी metadata row बताती है। सभी 572 items मेल
खाए, सभी 20,646 property values और 572 gatherer rows के साथ: 13,536 CSV values और 25,954 JSON values।
Fox-IT का dissect.target `search` plugin, जो केवल `Windows.db` पढ़ता है, 3,736 paths, sizes, types,
summaries और समयों पर सहमत रहा (उन 2 microseconds के भीतर जो उसका floating-point conversion खो देता है)।
उसका अपना SQLite reader interior b-tree cells में संग्रहीत 227 values छोड़ देता है, जिन्हें SQLite और
Juntei पढ़ते हैं। एक synthetic pair, जिसकी सबसे नई rows केवल उसके write-ahead logs में हैं, वैसे ही पढ़ा
गया जैसे SQLite उसे पढ़ता है, किसी भी फ़ाइल को बदले बिना।

## Outlook { #outlook }

`parse-file outlook` PST, OST, `.msg` और `.oft` files को
[ys-outlook-parser](https://github.com/Yamato-Security/ys-outlook-parser) से पढ़ता है, जिसका PST और OST
reader Microsoft के [outlook-pst-rs](https://github.com/microsoft/outlook-pst-rs) का fork है और जिसका
`.msg` reader Microsoft के open specifications से लिखा गया है।

- **PST और OST**: 66 सार्वजनिक PST और OST files (Apache Tika, artemis, Aspose.Email के examples, DFIR
  Artifact Museum, Enron, GroupDocs के examples, java-libpst, libyal का test data, outlook-pst-rs और
  pst-extractor) की तुलना libpff से property-दर-property की गई: हर store, folder, message, recipient और
  attachment की हर property, और हर attachment का data। 324,175 तथ्य समान थे और कोई भी बिना स्पष्टीकरण के
  अलग नहीं था। बाकी तथ्य ये हैं: जो केवल ys-outlook-parser पढ़ता है (उन messages, recipients और attachments के
  15,846 तथ्य जिन पर libpff विफल होता है, और एक ऐसे store के जिसे वह खोल नहीं पाता; hidden items के 8,223),
  recipient cells जिन्हें libpff खाली या शून्य देता है जबकि उनकी rows कहती हैं कि वे अनुपस्थित हैं (49,077),
  folder entry ids और types जिनकी गणना MAPI की तरह की गई (2,004), और objects तथा embedded messages जिन्हें
  libpff उनके raw data के रूप में देता है (480)। दो files को दोनों में से कोई भी reader बिल्कुल नहीं पढ़ता।
- **`.msg` और `.oft`**: 214 सार्वजनिक files की, जिनमें 2,404 messages, recipients और attachments और 41,002
  properties हैं, तुलना extract-msg से की गई: 110,114 तथ्य समान थे, और जो 791 अलग हैं उनमें से हर एक का
  स्पष्टीकरण है: 601 समयों में extract-msg की त्रुटियाँ हैं, 35 उन ANSI files से आते हैं जिन्हें वह गलत code
  page में decode करता है, और बाकी वह है जो वह छोड़ देता है या जोड़ देता है।
- **क्षतिग्रस्त input**: 260,000 से अधिक mutated `.msg` files और 160,000 mutated PSTs, और crafted files,
  बिना crash, hang या असीमित memory के पढ़ी गईं।

## LNK शॉर्टकट { #lnk-shortcuts }

[ys-lnk-parser](https://github.com/Yamato-Security/ys-lnk-parser)
Sootmark के [shell](https://github.com/Sootmark/shell) crate का अनुरक्षित fork है। इसकी तुलना 1,118 सार्वजनिक
shortcuts पर की गई। संदर्भ parser के साथ साझा 30 CSV columns में, 16 अलग-अलग values भिन्न थीं:
क्षतिग्रस्त, truncated, placeholder, MTP या Control Panel items वाले 13 target paths; अज्ञात या truncated blocks वाली दो
extra-data-block lists; और एक MFT reference जिसे
संदर्भ parser ने अलग bytes से पढ़ा। Juntei क्षतिग्रस्त संरचनाओं को चुपचाप
normalize करने के बजाय उनकी रिपोर्ट करता है।

## Jump Lists { #jump-lists }

[ys-jump-lists-parser](https://github.com/Yamato-Security/ys-jump-lists-parser) Sootmark के
compound-file और Jump List कार्य का उपयोग करता है, जिसमें embedded links `ys-lnk-parser` द्वारा decode किए जाते हैं। 77 सार्वजनिक
Jump Lists में, सभी 13,057 साझा तुलना cells—100 ns तक के timestamps सहित—संदर्भ
parser से मेल खाए। जिन छह files को संदर्भ ने अस्वीकार किया (खाली custom lists, अनुपस्थित footer, या ऐसी file
जो Jump List नहीं थी), उन्हें Juntei ने या तो decode किया या स्पष्ट रूप से रिपोर्ट किया।

## Notepad टैब { #notepad-tabs }

`parse-file notepad-tabs` files को स्वयं पढ़ता है। तुलना के लिए ogmini और AbdulRhman Alfaifi के format विवरणों से लिखा गया एक स्वतंत्र Python reader, जो Juntei के साथ कोई code साझा नहीं करता, lab, ogmini और synthetic test files के 63 records के सभी 1,449 fields में वही value देता है, और lab session के चार और snapshots में भी। अंतर केवल क्षतिग्रस्त synthetic files पर हैं, जहाँ Juntei जो पढ़ा जा सके वह रखता है और ज़्यादा सख़्त reader नहीं रखता: एक कटा हुआ text, एक कटे हुए edit chunk का पढ़ा जा सकने वाला हिस्सा, tab file के बिना state files के और एक कटी हुई window copy के records, और वह tab जिसकी जगह पूरी tab list वाली एकमात्र window copy (जो अपनी CRC32 check में fail होती है) से तय होती है। वर्ष 9999 के बाद का file time Juntei में खाली होता है, एक problem के साथ।

Source से build किया गया Alfaifi का [notepad_parser](https://github.com/AbdulRhmanAlfaifi/notepad_parser) 0.2.0 125 tab files पढ़ता है: session के आठ points पर ली गई lab files, ogmini की files, synthetic files और notepad_parser के अपने samples, जिनमें से बड़े samples Juntei के tests में शामिल नहीं हैं। तुलना किए गए सभी 1,541 values Juntei के values से मेल खाते हैं: tab type, path, size, file time (seconds तक, जैसा notepad_parser दिखाता है), SHA-256, encoding, line endings, edit chunks लागू करके text, chunks की संख्या और, state file के बिना tabs के लिए, selection और settings।

Lab files Windows 11 पर Notepad 11.2609 की हैं, जिसे एक VM पर keystrokes से चलाया गया। हर file tab का संग्रहीत time file के last write time के बराबर है, 100 nanoseconds तक, जैसा वह Notepad के file खोलने से पहले set किया गया था या जैसा Notepad के अपने save ने छोड़ा, और हर tab का replay किया गया text वही है जो टाइप किया गया था।

## रीसायकल बिन { #recycle-bin }

`parse-file recycle-bin` Juntei का अपना parser है। [rifiuti2](https://github.com/abelcheung/rifiuti2) के
सार्वजनिक samples पर, rifiuti2 द्वारा पढ़े जाने वाले हर record का deletion time (seconds तक, जैसा
rifiuti2 उसे दिखाता है), size और path समान थे: 25 records, जो Windows Vista और Windows 10 की `$I` files
वाले तीन folders में थे। Juntei वह भी पढ़ता है जिसे rifiuti2 अस्वीकार करता है: दोनों `$I` versions को
मिलाने वाला folder, बिना path वाला `$I` header, और truncated records, हर एक की क्षति की रिपोर्ट के साथ।
Plaso के test data की `$I` files वही times, sizes और paths देती हैं जिनकी Plaso के tests अपेक्षा करते हैं।

## RDP बिटमैप कैश { #rdp-bitmap-cache }

`parse-file rdp-cache` Juntei का अपना parser है। CODE BLUE 2026 CTF collection के छह hosts में से एक, kofu
पर, उसकी तीन `Cache????.bin` files के सभी 1,911 tiles pixel-दर-pixel वही image हैं जो
[bmc-tools](https://github.com/ANSSI-FR/bmc-tools) बनाता है। ApoorvCTF 2025 के "Phantom Connection"
challenge की सार्वजनिक `Cache0000.bin` के 1,980 tiles भी ऐसे ही हैं, जिनमें से 105 tiles 64 × 48 pixels के
हैं। bmc-tools हर tile को 64 pixels चौड़ा मानकर पढ़ता है, इसलिए screen के दाएँ किनारे वाले संकरे tiles तिरछे
निकलते हैं; Juntei हर tile को उसकी अपनी चौड़ाई में पढ़ता है।

tiles वाला कोई सार्वजनिक `.bmc` cache नहीं मिला: ऊपर के samples में, Windows 10 और बाद के संस्करणों के दूसरे
clients की तरह, केवल एक खाली `bcache24.bmc` है। इसलिए `.bmc` reading का परीक्षण format के अनुसार बनाई गई
files से किया गया: चारों color depths के uncompressed tiles, ऐसे छोटे tiles जिनके बाद किसी पहले वाले tile का
अंतिम हिस्सा आता है, क्षतिग्रस्त slots, और 3,000 random RLE-compressed 16-bit tiles जो MS-RDPBCGR 3.1.9 के
हर order का उपयोग करते हैं, और जिनमें कोई भी order tile की पहली row के अंत से आगे नहीं जाता। Juntei और
bmc-tools सभी 3,000 को समान pixels में decode करते हैं। जब कोई order पहली row पर शुरू होकर उससे आगे चला
जाता है, तब दोनों के परिणाम अलग होते हैं: Juntei specification और FreeRDP के decoder का पालन करता है, जो
पूरे order के लिए पहली row के नियम बनाए रखते हैं, जबकि bmc-tools order के बीच में ही नियम बदल देता है।

## थंबनेल कैश { #thumbnail-caches }

`parse-file thumbcache` Juntei का अपना parser है। तुलना के लिए Python में लिखी गई एक स्वतंत्र reading, जो
Juntei के साथ कोई code साझा नहीं करती, हर format version के caches की 830 entries और index entries (18,234
fields) के हर field में वही value पाती है: DFIR Artifact Museum के Windows 10 और Windows 11 caches,
[dissect.thumbcache](https://github.com/fox-it/dissect.thumbcache) के Windows Vista, 7, 8.1, 10 और 11 के test
caches, dfirlabs के [Greendale specimens](https://github.com/dfirlabs/greendale-specimens) के Windows 7 caches,
वे caches जो Windows 11 version 26H2 ने एक lab VM पर tests के लिए बनाई गई images के thumbnails बनाने से पहले और
बाद में लिखे, और Windows Vista से 11 तक के synthetic caches। Windows द्वारा लिखे गए caches का हर header और data
checksum मेल खाता है, और उनसे कोई entry carve नहीं हुई। Juntei के tests में museum के Windows 11 caches, lab VM
से तीन test images की entries और क्षतिग्रस्त files सहित synthetic caches शामिल हैं।

अलग program के रूप में चलाया गया dissect.thumbcache वही 820 entries पढ़ता है, उन्हीं cache IDs, identifiers,
extensions और image SHA-256s के साथ; यह Windows 8 caches (format version 30) नहीं पढ़ता। यह वही index entries भी
पढ़ता है, सिवाय Windows 8.1 indexes के, जहाँ यह हर slot को 4 bytes देर से पढ़ता है: वहाँ इसके cache IDs में flag
bytes होते हैं, और अपने ही Windows 8.1 test index से पढ़े गए इसके 51 cache IDs में से कोई भी बगल वाले caches की
किसी entry का ID नहीं है। Juntei slots को byte 120 से पढ़ता है, जहाँ slot count और file size उन्हें रखते हैं और
जहाँ से उनके offsets उन्हीं cache IDs वाली entries की ओर point करते हैं। Windows 8 द्वारा लिखा कोई cache उपलब्ध
नहीं था; synthetic caches libwtcdb के विवरण का पालन करते हैं।

Cache IDs वही हैं जो Windows Search रखता है। Lab VM पर, Windows ने अपने thumbnail API (`IThumbnailCache`) के ज़रिए
जो thumbnail IDs लौटाए और files के `System.ThumbnailCacheId`, उनकी entries के `CacheID` values थे, और VM के
`Windows.db` के 13 items उसके caches से जुड़ते हैं। Museum के Windows 11 और Windows 10 indexes क्रमशः 7 और 8 items
जोड़ते हैं (Windows 10 वाला अपनी clean और dirty, दोनों copies में), और Greendale का Windows 7 index 5, जैसा
[Thumbnail को उसकी फ़ाइल से जोड़ें](../artifacts/thumbcache.md#link-a-thumbnail-to-its-file) में बताया गया है।

## ShimCache { #shimcache }

[ys-shimcache-parser](https://github.com/Yamato-Security/ys-shimcache-parser) Security Ronin के
[shimcache-forensic](https://github.com/SecurityRonin/shimcache-forensic) का अनुरक्षित fork है, जिसमें registry-hive और
transaction-log समर्थन है। 20 सार्वजनिक `SYSTEM` hives (24 control sets और 7,290 entries) तथा 17
स्वतंत्र AppCompatCache values पर, हर entry संदर्भ parser द्वारा उत्पन्न path, time, execution flag, flags और
position से मेल खाई।

## Microsoft Defender क्वारंटीन { #microsoft-defender-quarantine }

[ys-defender-history-parser](https://github.com/Yamato-Security/ys-defender-history-parser)
Sootmark के [defender](https://github.com/Sootmark/defender) crate का अनुरक्षित fork है।
Parser के test tooling द्वारा Defender के format में लिखा गया quarantine folder स्वतंत्र
`dissect.target` quarantine reader द्वारा सुसंगत रूप से decode किया जाता है।

## Microsoft Defender सुरक्षा लॉग { #microsoft-defender-protection-logs }

`parse-file defender-logs` इन logs को उसी parser के `read_mplog` से पढ़ता है। DFIRArtifactMuseum के तीन
सार्वजनिक protection logs पर, parser हर वह row पढ़ता है जो Intrinsec का
[mplog_parser](https://github.com/Intrinsec/mplog_parser) पढ़ता है, और वे entries भी जो उससे छूट जाती हैं।
Juntei के tests logs के अपने text में हर प्रकार की entries गिनते हैं और जाँचते हैं कि parser द्वारा पढ़ी गई
हर value किसी column में या `Details` में मौजूद है।

## रिमोट एक्सेस टूल लॉग { #remote-access-tool-logs }

`parse-file remote-access` tools के text logs को स्वयं पढ़ता है। DLEAPP के lab data से Windows 11 पर AnyDesk
9.8.3 और Ubuntu पर AnyDesk 8.1.0 ने वे सभी connection rows, transfer rows और trace events दिए जिनकी DLEAPP
अपेक्षा करता है, उन्हीं lines और समयों पर; केवल दो command lines अलग हैं, उस trailing space के कारण जिसे
Juntei हटा देता है। plaso की test files से TeamViewer 15.50.5 की connection lists ने plaso की values दीं, और
उसके log ने plaso की 1,013 entries दीं; उसकी `Start:` lines के offset से convert करने पर log का session
incoming connection की शुरुआत और अंत से मेल खाता है। Tests एक ही requests के लिए AnyDesk की connection list की
तुलना उसके traces से भी करते हैं। ऐसी असली Atera या ScreenConnect files नहीं मिलीं जिन्हें प्रकाशित किया जा सके: उनके tests ऐसी files
का उपयोग करते हैं जो Synacktiv, JPCERT/CC और Trend Micro द्वारा प्रकाशित lines (Atera) और .NET के settings
format (ScreenConnect) से लिखी गईं।

## शेड्यूल्ड टास्क फ़ाइलें { #scheduled-task-files }

`parse-file scheduled-tasks` Microsoft के Task Scheduler schema का पालन करते हुए XML को स्वयं पढ़ता है। तुलना के
लिए Python के ElementTree से लिखी गई एक स्वतंत्र reading, DFIR Artifact Museum की Windows 10 और Windows Server
2022 machines की सभी 204 task files में वही registration details, settings, triggers (हर boundary के आधार के
साथ), principal और action values पाती है, कुल 5,976 fields, और CSV output में वही values होती हैं जो JSONL में।
Synthetic test files हर trigger और action type, हर setting, दोनों byte orders में UTF-16, UTF-8, padding, unknown
elements और क्षतिग्रस्त files को cover करती हैं; ElementTree क्षतिग्रस्त files को अस्वीकार कर देता है, इसलिए tests
यह जाँचते हैं कि Juntei उनसे क्या रखता है।

Task Scheduler 1.0 की `.job` files Microsoft के
[MS-TSCH](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-tsch/96446df7-7683-40e0-a713-b01933b93b18)
के section 2.4 के अनुसार पढ़ी जाती हैं, और plaso का `winjob` parser दूसरा संदर्भ है। तुलना के लिए केवल
specification के आधार पर Python के `struct` module से लिखी गई एक स्वतंत्र reading fixed-length हिस्से का हर
field, last run time, strings, user और reserved data, हर trigger value (हर trigger type के days, weeks और months
के साथ) और job signature पढ़ती है। वह `SCHED_*` नाम Task Scheduler के error और success constants की Microsoft
की सूची से लेती है, जिसमें वही 43 नाम हैं जो Juntei की table में हैं। plaso की Windows 7 test file `wintask.job`
और `.job` content वाली 17 synthetic files पर वह सभी 3,181 fields में वही values पाती है, और CSV output में वही
values होती हैं जो JSONL में (792 cells)। `wintask.job` वे values भी देती है जिनकी plaso के tests अपेक्षा करते
हैं: 2013-08-24 12:42:00.112 पर last run, 2013-07-12 15:42 से शुरू होने वाला बिना end date का एक daily trigger,
program, parameters और author `Brian`। Synthetic files Windows Vista, 7, 8, 8.1 और 10 के product
versions, हर field और trigger type, status codes, job signature, unknown versions और values, file के बाहर के
offsets, file से लंबी strings, file से बड़े trigger counts, 300 triggers और बीच में कटी files को cover करती हैं।
इन files की 3,000 copies पर, जिनमें random bytes बदले, जोड़े या काटे गए, दोनों readings उन 2,952 copies के
सभी 280,413 fields पर सहमत होती हैं जिनमें अब भी कोई task है, और Juntei हर copy को बिना रुके पढ़ता है।
Specification जिस field को trigger array का size कहती है, उसे Juntei triggers की संख्या के रूप में पढ़ता है,
जैसे Windows उसे लिखता है और plaso उसे पढ़ता है। Compatible license वाली कोई दूसरी सार्वजनिक `.job` files नहीं
मिलीं (DFIR Artifact Museum में केवल task XML है)।

## Windows फ़ायरवॉल लॉग { #windows-firewall-logs }

`parse-file firewall` logs को स्वयं पढ़ता है, हर log के `#Fields` header के अनुसार। तुलना के लिए Python में
लिखी गई एक स्वतंत्र reading, जो Juntei के साथ कोई code साझा नहीं करती, 16 test logs के सभी 530 records के हर
field में वही value पाती है (11,660 fields), CSV, JSON और JSONL तीनों outputs में, और हर record पर problems की
संख्या भी वही होती है। ये logs हैं: Windows 11 version 26H2 द्वारा एक lab VM पर लिखे गए तीन logs (एक `INFO-EVENTS-LOST`
line वाला current log, और अलग-अलग rotations से दो `pfirewall.log.old` files, जिनमें से एक में NUL padding है;
हर address बदल दिया गया है), 17-field layout में plaso का सार्वजनिक test log, और synthetic logs, जिनमें Windows Vista से Windows 10 तक
का layout, दूसरे field orders और time formats, दोहराए गए और गायब headers तथा क्षतिग्रस्त lines हैं। plaso का log
वे 15 entries देता है जिनकी plaso के tests अपेक्षा करते हैं, और उनमें से एक के लिए वे सभी दस values भी जिन्हें
tests जाँचते हैं: time, दोनों addresses और ports, size, TCP flags, और sequence, acknowledgment और window numbers।
Juntei के tests Windows 11 logs के हर record की तुलना उसकी line के fields से भी करते हैं।

## वेब सर्वर एक्सेस लॉग { #web-server-access-logs }

`parse-file web-access-logs` Apache httpd के mod_log_config, Nginx के log module और Tomcat के AccessLogValve
के documented formats का पालन करते हुए logs को स्वयं पढ़ता है। Test logs ये हैं: plaso का Apache test log,
DFIR Artifact Museum का एक Nginx log, वे logs जिन्हें Apache httpd 2.4.71, Nginx 1.30.6 और Apache Tomcat
10.1.63 ने tests के लिए लिखा (common और combined formats, Apache के `vhost_common`, Debian के `vhost_combined`,
Nginx के `main` और extra fields वाले formats में दस logs), एक जैसी 29 requests के साथ, जिनमें attacks और हर
server द्वारा लिखे जाने वाले escapes शामिल हैं, और दुर्लभ variants, क्षतिग्रस्त lines, rotated और gzip copies और access log
न होने वाली files वाली synthetic files।

तुलना के लिए Python में लिखी गई एक स्वतंत्र reading हर line का मिलान documented formats से बनाए गए regular
expressions से करती है, और escapes को हर server के नियमों से decode करती है, जो उसके source code से लिए गए
हैं। 23 access logs की 391 lines पर वह वही 11 lines पाती है जो access log lines नहीं हैं, और बाकी 380 lines
में से हर एक में वही 18 values (6,840 values), और CSV output में वही values होती हैं जो JSONL में (9,384
cells)। plaso का Apache test log वे 14 entries और values देता है जिनकी plaso के tests अपेक्षा करते हैं; Juntei
line 8 भी रखता है, जिसे plaso एक warning के साथ छोड़ देता है, और उस `\"` को decode करता है जिसे plaso
वैसा ही रखता है।

Sigma scan के लिए हर file की requests को उन्हीं fields वाले एक IIS W3C log में लिखा गया और
`parse-file iis --sigma` से scan किया गया। दोनों पर लागू होने वाले 20 bundled detection नियमों ने उन्हीं 362
requests पर वही 148 alerts दिए। Test files की 3,000 copies पर, जिनमें random bytes बदले, जोड़े या काटे गए,
Juntei ने हर file को बिना रुके पढ़ा।

## Registry से प्राप्त आर्टिफ़ैक्ट { #registry-derived-artifacts }

[ys-registry-parser](https://github.com/Yamato-Security/ys-registry-parser) की तुलना
[yarp](https://github.com/msuhanov/yarp) से allocated keys, values, dirty-hive transaction replay,
free-cell recovery, cell slack, hive bins से परे के डेटा, और replay द्वारा हटाए या बदले गए records के लिए की जाती है।
आर्टिफ़ैक्ट-विशिष्ट तुलनाओं में शामिल हैं:

- Windows 7 और dirty Windows 11 `SYSTEM` hives से services, values और failure actions;
- नौ सार्वजनिक `NTUSER.DAT` hives में yarp और libfwsi से decode किए गए RecentDocs;
- Windows 7–11, Server 2012 R2 और Server 2022 को कवर करने वाले सात सार्वजनिक `SOFTWARE` hives में
  yarp से स्वतंत्र रूप से decode किए गए scheduled tasks; और
- सात सार्वजनिक `SAM` hives में `dissect.target` से तुलना की गई SAM account संरचनाएँ।

संदर्भ tools, format
शोध, specifications और सार्वजनिक साक्ष्य स्रोतों की पूरी सूची के लिए [आभार](../acknowledgements.md) देखें।

## WMI रिपॉज़िटरी { #wmi-repository }

Windows 7, Windows 10 22H2, Windows 11 और Windows Server 2016 व 2019 के डेटा से परीक्षण किया गया।

तीन सार्वजनिक Windows 7 रिपॉज़िटरी के सभी 5,936 इंडेक्स किए गए इंस्टेंस सुधारे गए python-cim संदर्भ से मेल खाए। नेमस्पेस, क्लास, 24,356 प्रॉपर्टी मान और दोनों हेडर समय माइक्रोसेकंड तक जाँचे गए। अंदर के ऑब्जेक्ट की तुलना ऑफ़सेट से की गई।

[Mandiant FLARE, Windows 7](https://github.com/mandiant/flare-wmi/tree/b0a5a094ff9ca7d7a1c4fc711dc00c74dec4b6b1/python-cim/tests/repos/win7) · [Sootmark WMI, python-cim](https://github.com/Sootmark/wmi/tree/68c85870619a2a081d96857ab4da584858ddf360/tests/oracle)

```bash
cargo test --locked --test wmi_repository_cli
```
