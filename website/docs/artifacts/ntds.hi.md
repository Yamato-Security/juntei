# Active Directory खाते { #active-directory-accounts }

## Database क्या दर्ज करता है { #what-the-database-records }

Domain controller Active Directory की अपनी copy `ntds.dit` में रखता है, जो एक ESE database है। Domain का
हर object उसकी `datatable` की एक row है: users, computers, groups, managed service accounts, trust
accounts और foreign security principals, जो दूसरे domains के accounts और well-known identities का
प्रतिनिधित्व करते हैं। Global catalog में forest के दूसरे domains की एक read-only आंशिक copy भी होती है।
Group memberships `link_table` की rows हैं: हर group के `member` attribute की हर value के लिए एक row।

`parse-ese ntds` database के हर security principal को, हटाए गए principals सहित, इन जानकारियों के साथ
सूचीबद्ध करता है:

- उसकी पहचान: account name, UPN, SID, RID, distinguished name और object GUID
- उसके account की स्थिति: नाम से `userAccountControl` flags, `adminCount`, primary group, group का scope
  और प्रकार, SPNs और delegation
- उसका description, host name और operating system
- उसके समय: बनाए जाने, बदले जाने और password set होने का समय, दोनों तरह के last logon, आख़िरी गलत
  password, expiry और हटाए जाने का समय
- नाम और SID से उसकी direct group memberships, हर membership के जोड़े जाने के समय के साथ, और बाद में
  हटाई गई memberships, हटाए जाने के समय के साथ

इससे ऐसे सवालों के जवाब मिलते हैं: किसी intrusion के आसपास कौन-से accounts बनाए या हटाए गए, कौन-से
accounts delegate कर सकते हैं, `adminCount` से कौन-से accounts protected के रूप में चिह्नित हैं, किन
accounts ने इस domain controller पर कब logon किया, और किसे कब किसी privileged group में जोड़ा गया।

Password hashes, password histories, Kerberos keys, trust passwords और अन्य secrets कभी नहीं पढ़े जाते।
[Secrets](#secrets) देखें।

## स्थान और संग्रह { #location-and-collection }

```text
C:\Windows\NTDS\ntds.dit, edb.log, edbNNNNN.log, edb.chk
C:\Windows\Logs\edb*.log
C:\Windows\System32\config\SYSTEM
```

Database का folder अलग हो सकता है: domain controller का `SYSTEM` hive उसे
`Services\NTDS\Parameters` में बताता है, साथ में उसके transaction logs और checkpoint के folders भी, जो
किसी दूसरे volume पर हो सकते हैं। Logs सहित पूरा folder संग्रहित करें। Domain controller के चलते समय
database खुला रहता है, इसलिए volume shadow copy से ली गई copy आमतौर पर dirty होती है: उसके सबसे नए
बदलाव केवल logs में होते हैं। Juntei उन्हें मेमोरी में replay करता है, जैसा
[ESE लॉग रीप्ले](../commands/ese-recover.md) में बताया गया है। Install-from-media copy (`ntdsutil ifm`)
पहले से ही consistent होती है।

Database में domain का हर password hash होता है, जो `SYSTEM` hive में रखी एक key से encrypted रहता है।
Juntei उन्हें कभी नहीं पढ़ता, लेकिन file में वे फिर भी मौजूद रहते हैं: इसे साक्ष्य का सबसे संवेदनशील हिस्सा
मानकर store और share करें।

हर domain controller की अपनी copy होती है। Replication पूरा हो जाने पर replicated attributes सभी पर एक
जैसे होते हैं; जो attributes replicate नहीं होते, जैसे `lastLogon` और `badPasswordTime`, वे अलग-अलग होते
हैं, इसलिए जब logons मायने रखते हों तो हर domain controller से संग्रह करें।

AD LDS (ADAM) instance अपनी directory `adamntds.dit` में रखता है। उसके schema में account attributes नहीं
होते, इसलिए `parse-ese ntds` उसके objects सूचीबद्ध करने के बजाय बताता है कि उसे पढ़ा नहीं गया।

## विश्लेषक के लिए सावधानियाँ { #analyst-cautions }

- **अलग-अलग समयों के अर्थ अलग हैं।** `Created`, `PasswordLastSet`, `LastLogonTimestamp`,
  `AccountExpiration` और `DeletionTime` replicated हैं: हर domain controller पर इनकी value एक ही होती है।
  `LastLogon` और `BadPasswordTime` केवल इसी domain controller के हैं, और `Changed` वह समय है जब इस domain
  controller ने object को आख़िरी बार लिखा, चाहे बदलाव replication से आया हो।
- **`LastLogonTimestamp` पीछे रहता है।** Windows इसे तभी update करता है जब संग्रहित value
  `msDS-LogonTimeSyncInterval` (default रूप से 14 दिन, जिसमें से 5 दिन तक का एक random हिस्सा घटाया जाता
  है) से पुरानी हो, इसलिए यह सबसे हाल के logon से 14 दिन तक पीछे हो सकता है। यह पुराने, अनुपयोगी
  accounts खोजने के लिए है, किसी logon का समय तय करने के लिए नहीं।
- **खाली समय का अर्थ 0 हो सकता है।** जो logon या गलत password कभी हुआ ही नहीं, उसके लिए Windows 0 लिखता है,
  और ऐसे `accountExpires` के लिए भी जो कभी नहीं आता; यही अर्थ 0x7FFFFFFFFFFFFFFF का भी है। Juntei इन्हें
  1601 या 30828 लिखने के बजाय खाली छोड़ता है। 0 वाले `PasswordLastSet` का अर्थ है कि password कभी set
  नहीं हुआ या उसे अगले logon पर बदलना होगा।
- **हटाए गए objects attributes खो देते हैं।** AD Recycle Bin के बिना हटाया गया object tombstone बन जाता है,
  जो केवल कुछ attributes रखता है (उनमें उसका SID, account name और last parent) और अपनी group memberships
  खो देता है। Recycle Bin होने पर हटाया गया object deleted object lifetime (default रूप से 180 दिन) तक अपने
  attributes रखता है और फिर tombstone बन जाता है। Tombstones, tombstone lifetime (default रूप से 180 दिन) के
  बाद हटा दिए जाते हैं। दोनों के लिए `Deleted` `true` होता है।
- **आंशिक copy आंशिक ही होती है।** Global catalog में किसी दूसरे domain की copy में केवल partial
  attribute set के attributes होते हैं। Default रूप से इसमें `PasswordLastSet`, `LastLogon`,
  `BadPasswordTime`, `AdminCount` और operating system नहीं होते, और केवल universal groups के members बचते
  हैं। `PartialReplica` इन principals को चिह्नित करता है; बाकी जानकारी के लिए उस domain के अपने domain
  controller का database पढ़ें।
- **Membership के समयों के लिए linked value replication ज़रूरी है।** Forest में linked value replication
  (Windows Server 2003 forest functional level) शुरू होने से पहले जोड़ी गई memberships के कोई समय नहीं होते।
  हटाई गई membership, tombstone lifetime बीतने तक database में बनी रहती है।
- **`adminCount` अपने-आप नहीं हटता।** Account के किसी protected group में होने पर इसे 1 set किया जाता है,
  और account के group छोड़ने पर Windows इसे साफ़ नहीं करता। यह एक सुराग है, वर्तमान membership का प्रमाण
  नहीं।
- **Delegation setting केवल एक configuration है।** यह बताती है कि Kerberos उस account के लिए क्या अनुमति
  देता है, यह नहीं कि delegation का उपयोग हुआ। उपयोग के लिए domain controllers के Security event logs
  (events 4769 और 4624) देखें।
- **Group memberships direct हैं।** Nested groups के ज़रिए मिली membership और primary group को expand नहीं
  किया जाता: `MemberOf` से groups के records तक जाएँ, और `PrimaryGroup` पढ़ें।

## Juntei से parse करें { #parse-with-juntei }

```text
Usage: juntei parse-ese ntds <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find ntds.dit
  -f, --file <FILE>      Parse one ntds.dit
      --no-log-replay    Read the database without replaying its transaction logs

Output:
  -o, --output <FILE>       Save every security principal
  -t, --output-type <TYPE>  csv, json or jsonl
  -C, --clobber             Overwrite an existing output
```

```bash
juntei parse-ese ntds -f NTDS/ntds.dit -o accounts.csv
juntei parse-ese ntds -d evidence/ -o accounts.jsonl -t jsonl
juntei parse-ese ntds -f NTDS/ntds.dit -t jsonl | jq 'select(.Delegation | index("unconstrained"))'
```

CSV डिफ़ॉल्ट फ़ाइल format है। `-t json` या `-t jsonl` के साथ `-o` न देने पर records stdout पर लिखे जाते
हैं। दोनों में से कोई विकल्प न देने पर केवल सारांश दिखता है:

```text
Databases read: 1
Domain controllers: KINGSLANDING
Domains: sevenkingdoms.local, north.sevenkingdoms.local (partial replica)
Security principals: 183 (31 users, 1 computer, 2 domain controllers, 3 trust accounts, 102 groups, 44 foreign security principals)
Deleted: 3
From global catalog partial replicas: 72
Group memberships: 48 in effect, 1 removed
Problems: 0
```

सारांश यह भी बताता है कि logs replay हुए या नहीं, और AD LDS databases, ऐसी files जो Active Directory
databases नहीं हैं, और problems सूचीबद्ध करता है। मौजूदा output को overwrite करने के लिए `-C` जोड़ें।
Output कभी भी किसी input फ़ाइल के ऊपर नहीं लिखा जाता, `-C` के साथ भी नहीं।

Juntei हर security principal के लिए एक record लिखता है, database के क्रम में, एक-एक database करके।
प्रकार object की classes से तय होता है, और accounts के लिए `userAccountControl` से भी: `server_trust_account`
वाला computer domain controller है और `partial_secrets_account` वाला computer read-only domain controller,
और `interdomain_trust_account` वाला user एक trust account है। दूसरी classes के objects, जैसे contacts और
`trustedDomain` objects, security principals नहीं हैं, इसलिए छोड़ दिए जाते हैं।

जो database पूरा नहीं पढ़ा जा सकता, उसमें से जितना पढ़ा गया वह रखा जाता है: अधूरी या क्षतिग्रस्त file से
उन pages के principals मिलते हैं जिन्हें पढ़ा जा सका, या एक message जो बताता है कि वह Active Directory
database क्यों नहीं है। क्षति मिलने पर भी Juntei कभी नहीं रुकता।

## आउटपुट fields { #output-fields }

CSV में lists `|` से जोड़ी जाती हैं, और JSON और JSONL में वे arrays होती हैं। समय UTC में, RFC 3339 format
में होते हैं।

| Field | व्याख्या |
|---|---|
| `Domain` | उस domain का DNS नाम जिसका यह principal है। Configuration partition के well-known security principals के लिए खाली। |
| `AccountName` | `sAMAccountName`। Computer, managed service और trust accounts के नाम `$` पर ख़त्म होते हैं। Foreign security principals के लिए खाली। |
| `UserPrincipalName` | `userPrincipalName`, यदि set हो। |
| `ObjectType` | `User`, `Computer`, `Domain controller`, `Read-only domain controller`, `Managed service account`, `Group managed service account`, `Delegated managed service account`, `Trust account`, `Group` या `Foreign security principal`। |
| `ObjectClass` | Object की सबसे विशिष्ट class, जैसे `user`, `inetOrgPerson`, `computer` या `msDS-GroupManagedServiceAccount`। |
| `SID` | `objectSid`। |
| `RID` | SID का relative identifier, दो या अधिक subauthorities वाले SIDs के लिए। |
| `DistinguishedName` | Object का DN, database के tree से बनाया गया, जिसमें commas और अन्य विशेष अक्षर escape किए जाते हैं। हटाए गए object का DN `CN=Deleted Objects` के नीचे होता है, और उसके नाम में `\0ADEL:<GUID>` होता है। |
| `ObjectGUID` | `objectGUID`। |
| `Deleted` | हटाए गए object (`isDeleted`) के लिए `true`, चाहे वह tombstone हो या Recycle Bin में हो। |
| `Enabled` | जब `userAccountControl` में `disabled` हो तो `false`। Groups और foreign security principals के लिए खाली। |
| `UserAccountControlFlags` | नाम से `userAccountControl` flags: `script`, `disabled`, `home_directory_required`, `locked_out`, `password_not_required`, `password_cant_change`, `encrypted_text_password_allowed`, `temporary_duplicate_account`, `normal_account`, `interdomain_trust_account`, `workstation_trust_account`, `server_trust_account`, `dont_expire_password`, `mns_logon_account`, `smartcard_required`, `trusted_for_delegation`, `not_delegated`, `use_des_key_only`, `dont_require_preauth`, `password_expired`, `trusted_to_auth_for_delegation`, `no_auth_data_required`, `partial_secrets_account` और `use_aes_keys`। बाकी bits hex में लिखे जाते हैं। `locked_out` और `password_expired` को Windows माँगे जाने पर गणना करके देता है और संग्रहित value में इन्हें अद्यतन नहीं रखता। |
| `UserAccountControl` | संग्रहित value, संख्या के रूप में। |
| `AdminCount` | `adminCount`: 1, जब account किसी protected group में है या था। |
| `PrimaryGroupID` | `primaryGroupID`: account के primary group का RID (513 Domain Users, 515 Domain Computers, 516 Domain Controllers)। |
| `PrimaryGroup` | Primary group का नाम, यदि वह database में हो। |
| `GroupType` | Group का scope और प्रकार: `builtin`, `global`, `domain_local` या `universal` (और `app_basic` या `app_query`), उसके बाद `security` या `distribution`। |
| `ServicePrincipalNames` | `servicePrincipalName`। SPN वाले user account के लिए कोई भी domain user service ticket माँग सकता है। |
| `Delegation` | `unconstrained` (`trusted_for_delegation`), `protocol_transition` (`trusted_to_auth_for_delegation`), `constrained` (`msDS-AllowedToDelegateTo` set है) और `resource_based` (`msDS-AllowedToActOnBehalfOfOtherIdentity` set है)। |
| `AllowedToDelegateTo` | Constrained delegation की services, `msDS-AllowedToDelegateTo` से। |
| `AllowedToActOnBehalfOf` | `msDS-AllowedToActOnBehalfOfOtherIdentity` में संसाधन-आधारित प्रत्यायोजन के प्रत्यक्ष उम्मीदवार `name (SID)` या SID के रूप में दिखते हैं। Juntei नियंत्रण पहुँच अधिकार और लागू प्रत्यक्ष निषेधों की जाँच करता है। समूह सदस्यता और सशर्त अनुमतियों से वास्तविक पहुँच बदल सकती है। |
| `Description` | `description`। |
| `HostName` | Computer का `dNSHostName`। |
| `OperatingSystem`, `OperatingSystemVersion` | Computer का `operatingSystem` और `operatingSystemVersion`, जैसा computer ने उन्हें आख़िरी बार लिखा। |
| `Created` | `whenCreated`: object कब बनाया गया, उस domain controller के अनुसार जिसने उसे बनाया (पूरे seconds)। |
| `Changed` | `whenChanged`: इस domain controller ने object को आख़िरी बार कब लिखा (पूरे seconds)। |
| `PasswordLastSet` | `pwdLastSet`। 0 के लिए खाली: password कभी set नहीं हुआ, या उसे अगले logon पर बदलना होगा। |
| `LastLogon` | `lastLogon`: वह आख़िरी logon जिसे इस domain controller ने संभाला। Replicate नहीं होता। |
| `LastLogonTimestamp` | `lastLogonTimestamp`: replicated last logon, जो 14 दिन तक पीछे हो सकता है। |
| `BadPasswordTime` | `badPasswordTime`: इस domain controller पर आज़माया गया आख़िरी गलत password। Replicate नहीं होता। |
| `AccountExpiration` | `accountExpires`, जब वह एक तारीख हो। 0 और "never" (0x7FFFFFFFFFFFFFFF) के लिए खाली। |
| `DeletionTime` | Object कब हटाया गया: उसके `isDeleted` attribute के replication metadata में दर्ज समय, उस domain controller के अनुसार जहाँ उसे हटाया गया (पूरे seconds)। |
| `LastKnownParent` | हटाए गए object का, हटाए जाने से पहले का container। |
| `MemberOf`, `MemberOfSID` | वे groups जिनका principal अभी direct member है, नाम और SID से। Domain principals के नाम `DOMAIN\name` रूप में होते हैं, built-in groups के `BUILTIN\name` रूप में, और well-known identities के नाम वैसे ही जैसे Windows उन्हें दिखाता है। |
| `MemberOfAddedTime` | `MemberOf` के हर group के लिए, membership आख़िरी बार कब जोड़ी गई (`member` value का replication metadata)। Linked value replication से पहले जोड़ी गई membership के लिए खाली। |
| `RemovedFrom`, `RemovedFromSID` | वे groups जिनसे principal को हटाया गया और जिनकी हटाई गई values database में अब भी हैं। Deactivated value (`link_deactivetime`), जो किसी भी सार्वजनिक sample में नहीं है, भी यहीं सूचीबद्ध होती है। |
| `RemovedFromAddedTime` | `RemovedFrom` के हर group के लिए, membership पहली बार कब जोड़ी गई। |
| `RemovedFromTime` | `RemovedFrom` के हर group के लिए, membership कब हटाई गई। Deactivated value के लिए खाली। |
| `Members`, `MemberSID` | Group के मौजूदा direct members, नाम और SID से। दूसरे domain का member या कोई well-known identity foreign security principal के रूप में संग्रहित होता है: Juntei उसे उसी SID वाले account के नाम से दिखाता है, यदि database में ऐसा account हो (global catalog की आंशिक copy में), नहीं तो उसके well-known नाम से, और वह भी न हो तो उसके SID से। |
| `PartialReplica` | Global catalog में किसी दूसरे domain की read-only आंशिक copy से आए principal के लिए `true`। |
| `SourceDC` | वह domain controller जिसका यह database है। |
| `SourceFile` | Database, input directory के सापेक्ष। |
| `Problems` | ऐसी value जिसे पढ़ा नहीं जा सका, जैसे क्षतिग्रस्त delegation security descriptor या replication metadata। इसे suppress न करें। |

JSON और JSONL वही fields रखते हैं: `RID`, `UserAccountControl`, `AdminCount` और `PrimaryGroupID`
संख्याएँ हैं, `Deleted`, `Enabled` और `PartialReplica` Booleans हैं, lists arrays हैं, और खाली values
`null` होती हैं।

## Secrets { #secrets }

Juntei इन attributes के columns को अपनी पढ़ी हर table से बाहर रखता है और हर row में उन्हें खाली कर देता है,
किसी भी value को decode करने से पहले: `unicodePwd`, `dBCSPwd`, `ntPwdHistory`, `lmPwdHistory`,
`supplementalCredentials`, `currentValue`, `priorValue`, `trustAuthIncoming`,
`trustAuthOutgoing`, `initialAuthIncoming`, `initialAuthOutgoing`, `pekList`,
`msDS-ExecuteScriptPassword`, `msDS-ManagedPassword`, `msFVE-RecoveryPassword`,
`msFVE-KeyPackage`, `msTPM-OwnerInformation`, `msTPM-OwnerInformationTemp`,
`msPKIDPAPIMasterKeys`, `msPKIAccountCredentials`, `userPassword`, `unixUserPassword` और LAPS
passwords (`ms-Mcs-AdmPwd`, `msLAPS-Password`, `msLAPS-EncryptedPassword`,
`msLAPS-EncryptedPasswordHistory`, `msLAPS-EncryptedDSRMPassword` और
`msLAPS-EncryptedDSRMPasswordHistory`)। Tests जाँचते हैं कि इनकी कोई भी value CSV, JSON या JSONL output
या सारांश तक नहीं पहुँचती।

## स्वचालित विश्लेषण { #automatic-parsing }

`auto-parse` हर उस संग्रहित computer पर `parse-ese ntds` चलाता है जिसमें `ntds.dit` हो, और records को
`LateralMovement/NTDS.csv` (या `.json`/`.jsonl`) के रूप में सहेजता है,
[`gpo-analysis`](../commands/gpo-analysis.md) की `GPO-<Table>` tables के पास। जब computer का `SYSTEM`
hive collection के किसी दूसरे volume पर database बताता है, तो वही database पढ़ा जाता है। VHDX और E01
images से database और उसके logs stage किए जाते हैं।

## Timeline व्यवहार { #timeline-behavior }

`super-timeline` हर principal के लिए ये events बनाता है। User के रूप में उसका account name होता है (accounts
के लिए), path के रूप में उसका DN, और details में उसका प्रकार, domain, SID, flags और delegation:

| Event | स्रोत |
|---|---|
| `<kind> created (whenCreated)` | `Created` |
| `Password last set (pwdLastSet)` | `PasswordLastSet` |
| `Last logon on this domain controller (lastLogon)` | `LastLogon` |
| `Last logon, replicated (lastLogonTimestamp, up to 14 days behind)` | `LastLogonTimestamp` |
| `Account expires (accountExpires)` | `AccountExpiration`, केवल तब जब वह एक तारीख हो |
| `<kind> deleted (isDeleted replication metadata)` | `DeletionTime` |
| `Added to group <group> (member value metadata)` | `MemberOfAddedTime` |
| `First added to group <group> (member value metadata)` | `RemovedFromAddedTime` |
| `Removed from group <group> (member value metadata)` | `RemovedFromTime` |

`Changed` और `BadPasswordTime` records में बने रहते हैं। Expiry date एक तय की गई समय-सीमा है, कोई घटित
हुई घटना नहीं।

## जाँच की रणनीति { #investigation-strategy }

1. घटना के आसपास `Created` और `DeletionTime` के अनुसार sort करें: intruder द्वारा बनाए और हटाए गए
   accounts, और अप्रत्याशित computer accounts देखें (default रूप से कोई भी domain user दस computer
   accounts जोड़ सकता है)।
2. Privileged groups (Domain Admins, Enterprise Admins, Administrators, Backup Operators, DnsAdmins आदि)
   की memberships के समय पढ़ें, `MemberOfAddedTime` और `RemovedFrom` columns दोनों: थोड़े समय की
   membership केवल एक हटाई गई value छोड़ती है।
3. Delegation जाँचें: domain controllers के अलावा कहीं भी `unconstrained`, `protocol_transition`, और
   computers पर `AllowedToActOnBehalfOf`, जिसे set करके intruder किसी computer पर कब्ज़ा कर सकता है।
4. `ServicePrincipalNames` वाले user accounts (Kerberoasting के targets), `dont_require_preauth`
   (AS-REP roasting), `password_not_required` और `dont_expire_password` जाँचें।
5. अलग-अलग domain controllers के databases में `LastLogon` की तुलना करें, और logons की पुष्टि उनके
   Security event logs (4624, 4768 और 4769) से करें।
6. Account में हुए बदलावों को domain controllers पर events 4720, 4726, 4728, 4732, 4756 और 4738 से
   मिलाएँ, और उसी समय किए गए policy बदलावों के लिए [Active Directory में समूह नीति](group-policy-ad.md) से।

## परीक्षित संस्करण { #tested-versions }

Tests में दो सार्वजनिक databases हैं: DFIR Artifact Museum का Windows Server 2012 R2 domain controller
(dirty, अपने transaction log के साथ) और dissect.database के tests का GOAD lab domain controller (Windows
Server 2019, एक child domain की आंशिक copy वाला global catalog, तीन trusts, हटाए गए objects और एक हटाई गई
group membership)। इन दोनों में, और dissect.database के `large` और `fve` samples (41,439 और principals)
में, हर principal का हर column dissect.database से की गई स्वतंत्र reading से मेल खाता है, और impacket का
ESE reader `link_table` की rows की अलग से जाँच करता है। AD LDS database और क्षतिग्रस्त copies भी test की
जाती हैं। [पार्सर सत्यापन](../resources/validation.md#active-directory-accounts) देखें।

किसी भी सार्वजनिक database में constrained या resource-based delegation, group managed service account या
expiry date वाला account नहीं है। Unit tests इन्हें synthetic values से जाँचते हैं।

## अधिक जानकारी { #further-details }

- [Active Directory में समूह नीति](group-policy-ad.md): उसी database के GPOs
- [ESE लॉग रीप्ले](../commands/ese-recover.md): transaction logs कैसे खोजे और replay किए जाते हैं
- [SAM स्थानीय खाते](sam.md): member servers और workstations के स्थानीय accounts
- [Microsoft: User-Account-Control attribute](https://learn.microsoft.com/en-us/windows/win32/adschema/a-useraccountcontrol)
- [Microsoft: \[MS-ADTS\] Active Directory Technical Specification](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-adts/d2435927-0999-4c62-8c6d-13ba31a52e1a)
- [Microsoft: \[MS-DRSR\] VALUE_META_DATA_EXT_V1](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-drsr/5c5dbe7f-a9d6-4f8b-ac41-5cfb5b0bb2a5)
- [Microsoft: Active Directory Recycle Bin](https://learn.microsoft.com/en-us/windows-server/identity/ad-ds/get-started/adac/active-directory-recycle-bin)
- [dissect.database](https://github.com/fox-it/dissect.database)
