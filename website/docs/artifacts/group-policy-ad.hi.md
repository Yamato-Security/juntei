# Active Directory में समूह नीति { #group-policy-in-active-directory }

## समूह नीति कैसे संग्रहित होती है { #how-group-policy-is-stored }

एक समूह नीति object (GPO) के दो भाग होते हैं:

- **समूह नीति container** (GPC), Active Directory के domain partition में
  `CN=Policies,CN=System,<domain>` के अंतर्गत एक `groupPolicyContainer` object। इसमें GPO का नाम (उसका GUID),
  उसका display name, उसकी status (`flags`: 1 user settings को disable करता है, 2 computer settings को), उसका
  version (`versionNumber`: ऊपरी 16 bits में user version, निचले 16 bits में computer version), हर भाग के लिए
  आवश्यक client-side extensions (`gPCMachineExtensionNames`, `gPCUserExtensionNames`), उसका WMI filter
  (`gPCWQLFilter`) और उसकी permissions होती हैं;
- **समूह नीति template** (GPT), SYSVOL में एक folder `Policies\{GUID}\`, जो हर domain controller पर replicate
  होता है। इसमें `GPT.INI` (वही version) और settings होती हैं: `Registry.pol`, scripts, security template
  `GptTmpl.inf`, समूह नीति वरीयताओं (Group Policy Preferences) की XML files और software installation packages।

GPO तब तक कुछ नहीं करता जब तक उसे link न किया जाए। किसी domain, OU या site का `gPLink` attribute उसके GPOs को
`[LDAP://<GPO DN>;<options>]` entries के रूप में सूचीबद्ध करता है: option 1 link को disable करता है, option 2 उसे
enforce करता है। अंतिम entry का link order 1 होता है, जो सबसे ऊँची precedence है। किसी container पर `gPOptions` 1
inheritance को block करता है: उसके ऊपर के containers के links अब लागू नहीं होते, enforced links को छोड़कर। कोई
computer या उपयोगकर्ता अपने domain के links और अपने ऊपर के हर OU के links के scope में होता है; समूह नीति client
`CN=Users` और `CN=Computers` जैसे `CN=` containers पर मौजूद links नहीं पढ़ता।

Scope में आने वाला GPO किसी account पर तभी लागू होता है जब उसकी permissions उस account को **Read** और
**Apply Group Policy** extended right दोनों देती हों (security filtering), और, यदि उसमें WMI filter है, तो जब filter
की हर query उस computer पर कुछ लौटाती हो। Default रूप से Authenticated Users के पास दोनों अधिकार होते हैं, और
Domain Admins, Enterprise Admins और SYSTEM GPO को edit कर सकते हैं।

<span class="evidence-strength">सर्वोत्तम निष्कर्ष:</span> database बताता है कि copy के समय कौन-से GPOs मौजूद
थे, वे कैसे linked थे, उन्हें कौन लागू और edit कर सकता था, और हर attribute आखिरी बार कब बदला। यह दिखाता है कि इन
नियमों के अनुसार कौन-से accounts scope में थे; कोई GPO किसी computer पर वास्तव में चला, यह उस computer का अपना
साक्ष्य दिखाता है।

## Computers क्या दर्ज करते हैं { #what-the-computers-record }

हर computer अपनी अंतिम समूह नीति processing का परिणाम अपने `SOFTWARE` hive में,
`Microsoft\Windows\CurrentVersion\Group Policy` के अंतर्गत दर्ज करता है:

| Key | इसमें क्या होता है |
|---|---|
| `State\Machine` और `State\<user SID>` | अंतिम processing के समय account का DN और site, और उस processing की शुरुआत और अंत (`Extension-List\{00000000-…}`) |
| `State\…\GPO-List\<n>` | Process किया गया हर GPO: उसका GUID, display name, version, link, और क्या उसे security filtering (`AccessDenied`) ने या उसके WMI filter (`WQLFilterPass`) ने deny किया |
| `History\{CSE}\<n>` और `Shadow\{CSE}\<n>` | वे GPOs जिन्हें हर client-side extension ने computer पर लागू किया |
| `NTUSER.DAT`: `Software\Microsoft\Windows\CurrentVersion\Group Policy\History\{CSE}\<n>` | किसी उपयोगकर्ता के लिए वही जानकारी |

समूह नीति cache (`C:\Windows\System32\GroupPolicy\DataStore\<n>\sysvol\<domain>\Policies\{GUID}\`)
उन GPO folders की copies रखता है जिन्हें किसी computer ने लागू किया, और `C:\Windows\System32\GroupPolicy\` में
स्थानीय नीति होती है। Juntei इन्हें SYSVOL की तरह पढ़ता है।
[समूह नीति की फ़ाइलों और रजिस्ट्री में उसकी स्थिति की guide](group-policy.md) इन keys और files का वर्णन करती है;
`gpo-analysis` इन्हें उन्हीं parsers से पढ़ता है। Event log में इसका समकक्ष
`Microsoft-Windows-GroupPolicy/Operational` log है: events 5312 और 5313 लागू किए गए GPOs और filter करके बाहर किए
गए GPOs को कारण सहित सूचीबद्ध करते हैं, जैसे `Denied (WMI Filter)` या `Denied (Security)`। इसका विश्लेषण
[Hayabusa](https://github.com/Yamato-Security/hayabusa) से करें; `gpo-analysis` event logs नहीं पढ़ता।

## स्थान और संग्रह { #location-and-collection }

```text
C:\Windows\NTDS\ntds.dit, edb.log, edbNNNNN.log, edb.chk
C:\Windows\Logs\edb*.log
C:\Windows\SYSVOL\domain\Policies\{GUID}\
C:\Windows\SYSVOL_DFSR\domain\Policies\{GUID}\
C:\Windows\System32\config\SOFTWARE
C:\Users\<user>\NTUSER.DAT
C:\Windows\System32\GroupPolicy\
```

Database का folder अलग हो सकता है (उसका path domain controller के `SYSTEM` hive में,
`Services\NTDS\Parameters` में होता है)। पूरा folder संग्रहित करें: domain controller के चलते समय database खुला
रहता है, और उसके सबसे नए बदलाव database में लिखे जाने तक केवल transaction logs में होते हैं। SYSVOL उसी domain
controller से संग्रहित करें, और अन्य computers से उनके `SOFTWARE` और `NTUSER.DAT` hives उनके transaction logs
सहित, और उनका `System32\GroupPolicy` folder भी। जिस copy के logs replay नहीं किए गए, उसके लिए
[Dirty database](../commands/gpo-analysis.md#a-dirty-database) देखें।

यही key ट्रांज़ैक्शन लॉग (`Database log files path`) और checkpoint (`DSA Working Directory`) के फ़ोल्डर भी बताती है, जो किसी दूसरे volume पर हो सकते हैं। इन्हें भी संग्रहित करें। collection में `SYSTEM` hive होने पर Juntei लॉग वहीं से ढूँढ लेता है।

## Tables पढ़ना { #reading-the-tables }

### GPOs { #gpos }

- `Domain` GPO का domain है। `PartialReplica` किसी global catalog में किसी अन्य domain के GPO की read-only copy को
  चिह्नित करता है: वह सूचीबद्ध होता है, लेकिन उसकी counts और उसके SYSVOL और host columns खाली रहते हैं
  ([gpo-analysis](../commands/gpo-analysis.md) की व्याख्या की सीमाएँ देखें)।
- `Status`, `Flags`, `VersionNumber`, `UserVersion` और `ComputerVersion` वैसे ही हैं जैसे AD उन्हें रखता है। जिस
  भाग का version 0 है, उसमें client के लिए कोई settings नहीं हैं (`HalfEmpty` उन accounts को गिनता है जो इस कारण
  बाहर रह जाते हैं)।
- `MachineExtensions` और `UserExtensions` उन client-side extensions के नाम बताते हैं जिनकी दोनों भागों को आवश्यकता
  है। Client सामान्यतः केवल इन्हीं को चलाता है।
- `Created` और `Changed` `whenCreated` और `whenChanged` हैं। `VersionChanged`, `FlagsChanged`,
  `PermissionsChanged`, `MachineExtensionsChanged`, `UserExtensionsChanged`,
  `WMI-FilterLinkChanged`, `FileSysPathChanged` और `NameChanged` replication metadata से हर attribute का अंतिम
  बदलाव हैं; इनमें से सबसे नया बदलाव `LastChangeDC` ने किया।
- `Links` enabled links गिनता है और `LinkedTo` हर link सूचीबद्ध करता है। `InScopeUsers` और
  `InScopeComputers` links के अंतर्गत आने वाले accounts गिनते हैं; `AffectedUsers` और `AffectedComputers` वे accounts
  जिन पर GPO लागू होता है। `DeniedBySecurityFiltering`, `NotGranted`, `HalfDisabled` और
  `HalfEmpty` बाकी accounts गिनते हैं; `WMI-FilterPass`, `WMI-FilterFail` और `WMI-FilterUnknown` WMI filter के
  अनुमान।
- SYSVOL के साथ: `SysvolFolder`, `SysvolVersion` (उसके भागों सहित) और `VersionMismatch`; AD से अलग
  `GPT.INI` version का अर्थ हो सकता है कि SYSVOL को समूह नीति tools के बिना edit किया गया।
  `UnregisteredExtensions` उन extensions को सूचीबद्ध करता है जिनकी SYSVOL content को आवश्यकता है लेकिन जिन्हें AD
  सूचीबद्ध नहीं करता।
- संग्रहित computers के साथ: `CacheVersions` (हर computer के cache में मौजूद version),
  `HostsApplied`, `HostsDenied`, `HostsNotListed` और `HostVersions`; `HostVersionDiffers` उन computers को गिनता है
  जिन्होंने AD के version के अलावा कोई अन्य version लागू किया, जो किसी बदलाव का समय तय करने में मदद करता है।
- `Tags`: `VersionMismatch`, `NoSysvolFolder`, `Unlinked`, `UnexpectedEditor`, `Deleted`,
  `HostVersionDiffers`, `InTransactionLog`, `UnregisteredExtension`, `VersionZeroWithSettings`,
  `PartialReplica`।

### Links { #links }

हर `gPLink` entry के लिए एक row, संग्रहित क्रम में (`Position`)। `LinkOrder` वह क्रम है जो GPMC दिखाता है (1 =
सबसे ऊँची precedence, अंतिम entry)। `LinkEnabled`, `Enforced`, `BlockInheritance` (container का
`gPOptions`) और `Applies`, जो बताता है कि client link का उपयोग करता है या नहीं: deleted containers पर links,
`CN=` containers पर links, disabled links और अनुपस्थित या deleted GPOs के links लागू नहीं होते, और site links का
निर्णय offline नहीं किया जा सकता। `DuplicateLink` उसी `gPLink` में दोबारा सूचीबद्ध GPO को चिह्नित करता है (केवल
उसकी पहली entry मानी जाती है)। `PartialReplica` किसी global catalog में किसी अन्य domain की copy के container पर
link को, या ऐसी copy के GPO के link को, चिह्नित करता है, जिसका विश्लेषण नहीं किया जाता; जिस domain को database नहीं
रखता, उसके GPO के link का target `GPO of another domain` होता है।
`LinksChanged`, `LinksChangedOn` और `LinksVersion` container के `gPLink` का अंतिम
बदलाव हैं; `BlockInheritanceChanged` उसके `gPOptions` का।

### Permissions { #permissions }

हर DACL entry के लिए एक row, क्रम में, और owner के लिए एक row। `ApplyGroupPolicy` और `Read` बताते हैं कि entry वे
अधिकार देती है या नहीं जिनकी security filtering को आवश्यकता है; `CanEdit` और `EditRights` बताते हैं कि क्या वह
trustee को GPO बदलने देती है (write, create, delete, permissions या owner बदलना)। `UnexpectedEditor` Domain Admins,
Enterprise Admins, SYSTEM और CREATOR OWNER के अलावा किसी editor को चिह्नित करता है, या ऐसे owner को जो न इनमें से कोई है,
न Administrators group, न Group Policy Creator Owners और न उसके members। `Inherit only`
चिह्नित entries GPO पर स्वयं लागू नहीं होतीं। किसी GPO की settings edit करने के लिए उसके SYSVOL folder पर write
access भी चाहिए, जिसे database दर्ज नहीं करता।

### Affected { #affected }

हर GPO भाग और account के लिए एक row: computers के लिए computer settings, उपयोगकर्ताओं के लिए user settings।
`Status` `Applies` होता है, या `Denied (Apply Group Policy)` या `Denied (Read)` जब कोई deny entry account को
बाहर रखती है (जिन accounts को केवल अनुमति नहीं दी गई, उन्हें सिर्फ गिना जाता है)। `Precedence` account पर लागू होने
वाले GPOs को rank करता है (टकराव में 1 जीतता है)। `Link`, `LinkOrder`, `LinkEnforced`, `Inheritance` और `AllLinks`
बताते हैं कि GPO account तक कैसे पहुँचता है; `AllowedBy` और `AllowedChain` बताते हैं कि कौन-सा trustee Apply Group
Policy देता है और किन groups के माध्यम से, जैसे `alice -> CORP\Helpdesk -> CORP\IT`। `WMI-FilterResult`
`Pass (estimated from AD)`, `Fail (estimated from AD)`, `Unknown: <reason>` या `No WMI filter` होता है, और
`WMI-FilterBasis` तुलना किए गए मान सूचीबद्ध करता है। `HostEvidence` `Confirmed applied`,
`Denied on host (security filtering)`, `Denied on host (WMI filter)`, `Disabled on host`,
`Applied earlier (extension history only)`, `Not in the host's applied list` या `No host evidence` होता है, साथ
में `AD-Version` के मुकाबले `HostVersion` और `HostVersionStatus`।

### Changes { #changes }

किसी GPO, किसी linking container (केवल `gPLink`, `gPOptions`) या किसी WMI filter के हर attribute के लिए एक row।
`Version` attribute के बदलावों को गिनता है (1: set होने के बाद कभी नहीं बदला)। `Changed` और `OriginatingDC` बताते
हैं कि अंतिम बदलाव कब और कहाँ किया गया। `InvocationState` `retired` होता है जब domain controller को बाद में नया
invocation ID दिया गया हो (restore या revert किए गए virtual machine snapshot के बाद), साथ में
`InvocationRetiredTime`।

### Settings और Files { #settings-and-files }

`Settings` में हर GPO folder के लिए `parse-file group-policy` के records उन्हीं columns के साथ होते हैं (देखें
[समूह नीति की फ़ाइलें](group-policy.md#files)), `Host` (cache या स्थानीय नीति का computer) और `GPO` (AD में GPO
का नाम) के बाद और `Tags` से पहले। `RecordType` बताता है कि क्या पढ़ा गया: `Preference` (`Section` में item और
task के `Command` और `Parameters` के साथ), `Script`, `RegistryPolicy`, `SecurityTemplate`, `PolicyMetadata`
आदि। `Changed` वह समय है जब किसी preference item को आखिरी बार बदला गया, MS-GPPREF के अनुसार UTC में। `Tags`
बताते हैं कि कोई setting क्या है (`ImmediateTask`, `ScheduledTask`, `Script`, `LocalAdminChange`,
`LocalAccount`, `LocalGroup`, `cpassword`, `UserRight`, `GroupMembership`, `Service`, `FileCopy`, `Autostart`,
`DefenderPolicy`, `FirewallPolicy`, `CredentialSetting`, `RemoteDesktop`, `Loopback`, `Shortcut`, `DriveMap`);
वे इरादे के बारे में कुछ नहीं कहते। `Files` उन folders की हर file को `Source` (`SYSVOL`,
`SYSVOL (DfsrPrivate copy)`, `GP cache on <computer>` या `Local policy on <computer>`), उसके SHA-256, संग्रहित
copy के समयों और `ExecutableOrScript` व `SoftwareInstallation` tags के साथ सूचीबद्ध करता है; files के अपने NTFS
समयों के लिए volume के `$MFT` का उपयोग करें।

### AppliedOnHosts, Orphans और transaction logs { #appliedonhosts-orphans-and-the-transaction-logs }

`AppliedOnHosts` में `parse-registry group-policy` के records से, किसी computer की lists (`List`: `State`,
`History`, `Shadow`, `DataStore`, `User History`) के हर GPO के लिए एक row होती है, साथ में GPO का `Domain`, AD के
मुकाबले लागू किया गया version, link, computer की site, key का last write time और अंतिम processing के समय। `InAD`
`Yes`, `Deleted`, `No` होता है, या ऐसे domain के GPO के लिए जिसे database पूरी तरह नहीं रखता,
`Other domain (not analyzed)`। `Orphans` GPO के `Domain` के साथ ये सूचीबद्ध करता है:
`SYSVOL folder without a GPO in ntds.dit`,
`SYSVOL folder of a deleted GPO`, `GPO without a SYSVOL folder`, `Link to a GPO that isn't in ntds.dit`,
`Link to a deleted GPO`, `Applied on a host but not in ntds.dit` और
`In a host's Group Policy cache but not in ntds.dit`। किसी malicious GPO के लिए ऐसी row एकमात्र साक्ष्य हो सकती
है। `TransactionLogHits` हर transaction log में हर GPO GUID को UTF-16 और ASCII में गिनता है; जो GUID `ntds.dit`
में नहीं है, उसके GPO का object केवल replay न किए गए log में मौजूद हो सकता है।

## विश्लेषक के लिए सावधानियाँ { #analyst-cautions }

- Tables database copy को दर्शाती हैं। हटाई गई group memberships, पहले के links और पहले के मान खो चुके हैं;
  replication metadata हर attribute का केवल अंतिम बदलाव रखता है।
- Domain controller की घड़ी और replication delay हर directory समय को प्रभावित करते हैं। `OriginatingDC` उस domain
  controller का नाम बताता है जहाँ बदलाव किया गया, उस account का नहीं जिसने बदलाव किया; Security event log
  (directory changes की auditing के साथ event 5136) यह बता सकता है।
- `Affected` scope का offline अनुमान लगाता है। Sites, loopback processing, item-level targeting और अधिकांश WMI
  filters का निर्णय नहीं किया जा सकता, और जो computer बंद या offline था उसने कुछ भी लागू नहीं किया।
- GPP `cpassword` मान एक ऐसी key से encrypted होते हैं जिसे Microsoft ने प्रकाशित किया है (MS14-025): किसी भी
  `cpassword` row को exposed credential मानें, तारीख चाहे जो हो।
- Deleted GPOs purge होने तक कुछ ही attributes के साथ `CN=Deleted Objects` में बने रहते हैं; उनका SYSVOL folder
  आमतौर पर उनके साथ ही delete हो जाता है।
