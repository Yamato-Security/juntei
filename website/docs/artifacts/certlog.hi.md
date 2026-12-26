# AD CS प्रमाणन प्राधिकरण डेटाबेस { #ad-cs-certification-authority-database }

## Database क्या दर्ज करता है { #what-the-database-records }

Active Directory Certificate Services (AD CS) की certification authority (CA) अपने पास आने वाले हर certificate
request को CA के नाम वाले एक ESE database में रखती है। इसकी चार tables बताती हैं कि किसने कौन-सा certificate
माँगा और request का क्या हुआ:

- `Requests`: हर request के लिए एक row, जिसमें वह account होता है जिसके लिए request है (`$RequesterName`), वह
  account जिसने उसे submit किया (`$CallerName`), CA को request कब मिला और उसने उसे कब निपटाया, उसकी disposition
  (issued, pending, denied, failed या revoked), status code और message, और revocation का समय और कारण।
- `Certificates`: जारी किया गया certificate और उसके fields की CA की अपनी copy (serial number, validity,
  subject, template, key length, SHA-1 hash)।
- `RequestAttributes`: request के साथ आए name-value जोड़े, जैसे template, request करने वाला computer और एक
  `SAN` attribute।
- `CertificateExtensions`: certificate के extensions, या जारी न किए गए request के extensions, साथ में यह कि हर
  extension किसने जोड़ा (request, policy module, कोई administrator)।

Juntei हर request के लिए एक record लिखता है, जिसमें बाकी तीन tables जुड़ी होती हैं। यह जारी किए गए certificate
को decode करके उसका serial number, validity, subject और issuer, उसके subject alternative names (UPN, DNS name,
e-mail address, URL और अन्य), उसके enhanced key usages और application policies, उसका template और SID
extension (`szOID_NTDS_CA_SECURITY_EXT`, 1.3.6.1.4.1.311.25.2) पढ़ता है। जहाँ request या उसका certificate
requester के अलावा किसी दूसरी identity का नाम देता है, वहाँ यह note जोड़ता है, और यह भी बताता है कि certificate
client authentication की अनुमति देता है या नहीं। ESC1 जैसा certificate template abuse इसी तरह दिखता है: कोई
user किसी domain administrator के नाम पर certificate माँगता है और फिर उस certificate से उस administrator के रूप
में log on कर सकता है।

<span class="evidence-strength">सर्वोत्तम निष्कर्ष:</span> CA को दर्ज समय पर request करने वाले account से
request मिला, और उसने उसे दर्ज किए अनुसार issue, deny या fail किया; जारी किया गया certificate दर्ज identities
के नाम देता है और दर्ज purposes की अनुमति देता है।

## स्थान और संग्रह { #location-and-collection }

```text
C:\Windows\System32\CertLog\<CA name>.edb
C:\Windows\System32\CertLog\edb.chk, edb*.log, edbres*.jrs   (transaction logs)
```

`HKLM\SYSTEM\CurrentControlSet\Services\CertSvc\Configuration` के अंतर्गत registry values `DBDirectory` और
`DBLogDirectory` database और उसके logs को किसी दूसरे folder में ले जा सकती हैं। Certificate Services service
चलते समय database को खुला रखती है: पूरे `CertLog` folder को forensic collector से या volume shadow copy से
संग्रहित करें, या `certutil -backupDB` से बना backup उपयोग करें, जिसमें database और उसके logs दोनों होते हैं।

!!! warning "Dirty databases"
    चल रहे CA से copy किया गया database आमतौर पर dirty होता है: सबसे नए requests और बदलाव अब भी केवल उसके
    transaction logs में हो सकते हैं। Juntei database के पास मौजूद logs को किसी भी file को बदले बिना मेमोरी में
    replay करता है, और यह बताता है। `--no-log-replay` database को जैसा संग्रहित किया गया वैसा पढ़ता है।
    [ESE लॉग रीप्ले](../commands/ese-recover.md) देखें।

`-d` के साथ, Juntei `CertLog` नाम वाले folder की हर `.edb` file पढ़ता है, और हर ऐसी दूसरी `.edb` file भी जिसके
catalog में CA की `Requests` table है (कोई दूसरी जगह ले जाया गया database या backup)। `auto-parse` और
disk-image staging केवल `CertLog` folders में देखते हैं, और logs का database के बगल में होना ज़रूरी है।

## विश्लेषक के लिए सावधानियाँ { #analyst-cautions }

- **Note एक lead है, निर्णय नहीं।** Web server certificates में host names होते हैं, enrollment agents दूसरे
  users के लिए certificates request करते हैं, और rename किया गया account अपने certificates रखता है। निर्णय
  लेने से पहले template, caller और request attributes पढ़ें।
- **Requester और caller।** `Requester` वह account है जिसके लिए certificate है; `Caller` ने request submit
  किया। ये तब अलग होते हैं जब कोई enrollment agent किसी दूसरे user की ओर से enroll करता है (ESC3 इसी का
  दुरुपयोग करता है)।
- **`UPN` CA का record है, certificate का नहीं।** जाँचे गए databases में, जब template subject को Active
  Directory से बनाता है, तब `$UPN` में Active Directory में दर्ज requester का UPN होता है, और जब enrollee
  स्वयं subject देता है, तब यह खाली होता है। Microsoft का MS-CSRA इसे subject alternative name का UPN बताता है।
  Juntei इसके बराबर SAN UPN को requester का अपना UPN मानता है, इसलिए जिस account का UPN enroll करने से पहले
  Active Directory में बदला गया था (ESC9 और ESC10), उसे कोई note नहीं मिलता।
- **SIDs की तुलना database के भीतर ही होती है।** किसी SID का किसी account से मिलान केवल उसी database में उस
  account के अपने certificates के ज़रिए होता है। उनके बिना, केवल किसी domain के built-in Administrator account
  (RID 500) को पहचाना जाता है।
- **Denied या failed request दिखाता है कि क्या माँगा गया था।** उसके names और purposes `CertificateExtensions`
  में उसकी rows से आते हैं (`ExtensionSource` का मान `CertificateExtensions` होता है), किसी certificate से नहीं।
- **CA की घड़ी।** `SubmittedTime`, `ResolvedTime` और `RevokedTime` CA के समय हैं, UTC में। `NotBefore`
  आमतौर पर submission से 10 मिनट पहले होता है, ताकि clocks के अंतर की गुंजाइश रहे।
  `RevocationEffectiveTime` वह administrator चुनता है जिसने certificate revoke किया, और इसे अतीत की तारीख पर भी
  set किया जा सकता है।
- **Revoked का मतलब बेकार नहीं।** Revoked certificate तब तक काम करता रहता है जब तक domain controllers को ऐसी
  CRL नहीं दिखती जिसमें वह सूचीबद्ध हो।
- **अंतराल deletion का प्रमाण नहीं हैं।** Administrators rows delete कर सकते हैं (`certutil -deleterow`),
  लेकिन CA के restart होने के बाद ESE भी कोई `RequestID` छोड़ सकता है: Windows के अपने ESE से लिखे गए Juntei के
  synthetic test database में ऐसा एक अंतराल है।

## Juntei से parse करें { #parse-with-juntei }

```text
Usage: juntei parse-ese certlog <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find CA databases (.edb in CertLog folders, or with the CA tables)
  -f, --file <FILE>      Parse one CA database, whatever its name
      --no-log-replay    Read a dirty database as it is

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json, or jsonl
  -C, --clobber             Overwrite an existing output
```

```bash
juntei parse-ese certlog -d CertLog -o certlog.csv
juntei parse-ese certlog -f EXAMPLE-CA.edb -t jsonl | jq 'select(.IdentityNotes | length > 0)'
juntei parse-ese certlog -f EXAMPLE-CA.edb -t jsonl \
  | jq 'select(.ClientAuthentication | length > 0) | {RequestID, Requester, SanUPN, Template}'
```

CSV डिफ़ॉल्ट फ़ाइल format है। `-t json` या `-t jsonl` के साथ `-o` न देने पर records stdout पर लिखे जाते हैं।
अन्यथा, `-o` के बिना केवल सारांश दिखता है: disposition के अनुसार requests, decode किए गए certificates, identity
notes वाले requests, और वे requests जिनका certificate किसी दूसरी identity के लिए client authentication की
अनुमति देता है। मौजूदा output को overwrite करने के लिए `-C` जोड़ें। Output कभी भी किसी input फ़ाइल के ऊपर नहीं
लिखा जाता, `-C` के साथ भी नहीं।

Records एक-एक database करके path के क्रम में, और फिर `RequestID` के क्रम में आते हैं। जिस certificate row की
कोई request row नहीं है, वह अपना अलग record बनती है, और `Problems` में इसका note होता है। क्षति run को नहीं
रोकती: न पढ़ा जा सकने वाला page, गायब table या decode न हो सकने वाला certificate, जितना पढ़ा जा सका उतना
रखते हैं, और `Problems` या messages बताते हैं कि क्या गलत था। `CRLs` table नहीं पढ़ी जाती।

## आउटपुट fields { #output-fields }

| Field | व्याख्या |
|---|---|
| `SubmittedTime` | CA को request कब मिला (`SubmittedWhen`, UTC)। |
| `ResolvedTime` | CA ने उसे कब issue, deny या fail किया (`ResolvedWhen`, UTC); pending queue से issue किए गए request के लिए, वह कब issue हुआ। |
| `RevokedTime` | Revocation कब दर्ज हुआ (`RevokedWhen`, UTC)। |
| `RevocationEffectiveTime` | Revocation कब से लागू होता है (`RevokedEffectiveWhen`, UTC), जैसा administrator ने set किया। |
| `RequestID` | Database में request की संख्या। |
| `Disposition`, `DispositionValue` | Request का क्या हुआ, और stored संख्या ([Dispositions](#dispositions) देखें)। |
| `Requester` | वह account जिसके लिए request है (`DOMAIN\user`; computer accounts के अंत में `$` होता है)। |
| `Caller` | वह account जिसने request submit किया। |
| `RequestMachine` | `rmd` attribute से request करने वाले computer का DNS name, या `ccm` से उसका नाम। |
| `Template` | Template का नाम: `CertificateTemplate` attribute, certificate का template name extension, या CA का `$CertificateTemplate` जब वह कोई नाम हो। |
| `TemplateOID` | Template का object identifier, version 2 और बाद के templates के लिए। |
| `SubjectDN` | Certificate का subject, जैसा CA ने दर्ज किया या जैसा certificate में है। |
| `RequestSubjectDN` | वह subject जो request ने माँगा। |
| `UPN` | CA का `$UPN` (ऊपर की सावधानियाँ देखें)। |
| `SanUPN`, `SanDNS`, `SanEmail`, `SanURL` | इन प्रकारों के subject alternative names। |
| `SanSID` | Strong mapping रूप `tag:microsoft.com,2022-09-14:sid:<SID>` वाले SAN URLs में मौजूद SIDs। |
| `SanOther` | अन्य subject alternative names: `GUID={…}` (किसी computer के directory object का GUID), `IP=`, `DirName=`, `RID=`, और अन्य names के लिए `<OID>=#<hex>`। |
| `ExtensionSID` | SID extension में मौजूद SID, जिसका उपयोग Windows strong certificate mapping के लिए करता है। |
| `ExtensionSource` | Names, purposes और SID कहाँ से पढ़े गए: `Certificate`, या certificate के बिना वाले request के लिए `CertificateExtensions`। |
| `RequestedSAN` | `SAN` request attribute, जैसा requester ने भेजा (`upn=…&dns=…`)। CA इसका उपयोग केवल तब करता है जब `EDITF_ATTRIBUTESUBJECTALTNAME2` set हो (ESC6)। |
| `EnhancedKeyUsage`, `ApplicationPolicies` | दोनों extensions के purposes, नाम से (जिन object identifiers का कोई नाम नहीं है, वे वैसे ही रहते हैं)। |
| `ClientAuthentication` | वे purposes जिनसे certificate किसी client को authenticate कर सकता है: `Client Authentication`, `Smart Card Logon`, `PKINIT Client Authentication` या `Any Purpose`, या जिस certificate में इन दोनों में से कोई extension नहीं है उसके लिए `No EKU (any purpose)`। कोई certificate decode न होने पर खाली। |
| `IdentityNotes` | जहाँ request या उसका certificate किसी दूसरी identity का नाम देता है ([Identity notes](#identity-notes) देखें)। |
| `SerialNumber` | Certificate का serial number, lowercase hexadecimal में। |
| `NotBefore`, `NotAfter` | Certificate की validity (UTC, पूरे seconds)। |
| `CertificateHash` | Certificate का SHA-1 hash (thumbprint)। |
| `KeyAlgorithm`, `KeyLength` | Public key का algorithm और bits में उसकी length। |
| `IssuerDN` | Certificate का issuer। |
| `RequestType`, `RequestTypeValue` | Request का format और वह कैसे आया (`PKCS10, Full Response`), और stored संख्या। |
| `RequestFlags`, `RequestFlagsValue` | नाम से request flags (`Force UTF-8`, `Enroll on behalf of`, `Renewal`, `Publish error` और अन्य), और stored संख्या। |
| `StatusCode`, `Status` | परिणाम HRESULT के रूप में, और उसका नाम (`CERTSRV_E_TEMPLATE_DENIED`)। |
| `DispositionMessage` | CA का message, जैसे कारण के साथ `Denied by Policy Module`, या `Resubmitted by DOMAIN\admin`। |
| `RevocationReason`, `RevocationReasonValue` | Certificate क्यों revoke किया गया (`Key compromise`, `Superseded`, `Certificate hold` और अन्य), और stored संख्या। Certificate revoke न होने पर खाली। |
| `RequestAttributes` | हर request attribute, `name=value` के रूप में। |
| `Extensions` | Request के लिए `CertificateExtensions` की हर row: object identifier, नाम, उसे किसने जोड़ा, और वह critical या disabled है या नहीं। |
| `SourceFile` | Database, input directory के सापेक्ष। |
| `Problems` | क्या पढ़ा नहीं जा सका, और CA के वे columns जो certificate से मेल नहीं खाते। इसे suppress न करें। |

JSON और JSONL वही fields उसी क्रम में रखते हैं: संख्याएँ संख्याएँ ही रहती हैं, lists arrays होती हैं और खाली
values `null` होती हैं। CSV में list items `|` से अलग किए जाते हैं।

## Dispositions { #dispositions }

| मान | `Disposition` | अर्थ |
|---:|---|---|
| 8 | `Active` | Process हो रहा है |
| 9 | `Pending` | किसी certificate manager के issue या deny करने की प्रतीक्षा में |
| 12 | `Foreign certificate` | किसी दूसरे CA से import किया गया certificate |
| 15 | `CA certificate` | CA का अपना certificate |
| 16 | `CA certificate chain` | CA की chain का कोई certificate |
| 17 | `KRA certificate` | Key recovery agent certificate |
| 20 | `Issued` | Issue किया गया |
| 21 | `Revoked` | Issue किया गया, फिर revoke किया गया |
| 30 | `Failed` | CA इसे process नहीं कर सका, उदाहरण के लिए ऐसा request जिसमें किसी template का नाम नहीं है |
| 31 | `Denied` | Policy module या किसी certificate manager ने deny किया |

## Identity notes { #identity-notes }

हर note बताता है कि क्या मिला, इस क्रम में:

| Note | कब |
|---|---|
| `Allows client authentication for an identity other than the requester: …` | इसके नीचे के छह notes में से कोई एक (RID 500 वाले note तक) मौजूद है और certificate client authentication की अनुमति देता है (purposes सूचीबद्ध होते हैं)। |
| `SAN UPN … does not match the requester …` | UPN का user वाला भाग request करने वाले account का नाम नहीं है, और UPN CA का `$UPN` भी नहीं है। |
| `SAN DNS name … does not match the requesting computer …` | किसी computer ने ऐसे host name के लिए certificate request किया जो उसका अपना नहीं है (उसके अपने नाम के parent domains पर note नहीं बनता)। |
| `SAN DNS name … is in a client authentication certificate requested by a user account` | किसी user ने ऐसा client authentication certificate request किया जिसमें किसी host का नाम है। |
| `SID … is in the SID extension of the certificate that … requested (request …)` | SID extension या किसी SAN URL में मौजूद SID किसी दूसरे account का है, database में उस account के अपने certificate के अनुसार। |
| `SID … differs from SID … in the SID extension of the requester's certificate of request …` | Requester के अपने certificates में कोई दूसरा SID है। |
| `SID … is a domain's built-in Administrator account (RID 500)` | SID `-500` पर समाप्त होता है, requester `Administrator` नाम वाला account नहीं है, और database का कोई certificate यह नहीं बताता कि वह SID किसका है। |
| `SAN URL SID … differs from the SID extension …` | Certificate में दो अलग-अलग SIDs हैं। |
| `The SAN request attribute asked for … (…)` | `SAN` attribute ने ऐसा UPN, DNS name या SID URL माँगा जो requester का नहीं है, और note यह भी बताता है कि जारी किए गए certificate में वह है या नहीं। |
| `Submitted by … on behalf of …` | Caller और requester अलग accounts हैं। |

## Timeline व्यवहार { #timeline-behavior }

`auto-parse` records को `Accounts/CertLog.csv` (या `.json`/`.jsonl`) के रूप में सहेजता है और उन्हें संयुक्त
`-j` timeline में जोड़ता है; `-Z` हर time field को convert करता है, `NotBefore` और `NotAfter` सहित।
`super-timeline` हर request के लिए अधिकतम तीन events बनाता है, जिनमें requester user के रूप में होता है, और
path के रूप में पहला SAN UPN, वह न हो तो पहला SAN DNS name, और वह भी न हो तो subject होता है:

| Field | Event |
|---|---|
| `SubmittedTime` | `AD CS certificate request submitted` |
| `ResolvedTime` | `AD CS certificate issued`, `AD CS certificate request denied`, `AD CS certificate request failed`, या अन्य dispositions के लिए `AD CS certificate request resolved` |
| `RevokedTime` | `AD CS certificate revoked` |

Validity, effective revocation time और identity notes details में रहते हैं।

## जाँच की रणनीति { #investigation-strategy }

1. सारांश में दी गई, किसी दूसरी identity के लिए client authentication certificates की गिनती से शुरू करें, और
   उन records के `IdentityNotes`, `Template` और `RequestAttributes` पढ़ें।
2. किसी संदिग्ध certificate के लिए, domain controllers के Security logs में उस certificate से हुए Kerberos
   authentication (certificate fields वाला event 4768) और Schannel logons खोजें, और दूसरे साक्ष्य में उसका
   serial number और thumbprint ढूँढें।
3. जाँचें कि कौन-से templates `SAN` attribute या enrollee द्वारा दिए गए subject के साथ उपयोग हुए, और किन accounts
   ने उन्हें request किया; इसकी तुलना Active Directory में उन templates की settings से करें।
4. Enrollment agent की गतिविधि के लिए `Caller` और `Requester` की तुलना करें, और certificate manager द्वारा फिर
   से submit किए गए requests के लिए `DispositionMessage` देखें।
5. जाँचें कि संदिग्ध certificates revoke किए गए थे या नहीं (`RevokedTime`), और क्या उसके बाद उन्हें सूचीबद्ध
   करने वाली कोई CRL publish हुई।

## परीक्षित संस्करण { #tested-versions }

Tests में fox-it/dissect.database के tests से लिया गया Windows Server 2019 CA का एक सार्वजनिक database उपयोग
होता है, जिसमें तीन ESC1 requests हैं, और साथ में Windows 11 के अपने ESE से उसी layout में लिखा गया एक synthetic
database, जिसे उसके transaction logs के साथ dirty छोड़ा गया। हर request के हर field की तुलना dissect.database
और Python के `cryptography` package की reading से की गई;
[पार्सर सत्यापन](../resources/validation.md#ad-cs-certification-authority-database) देखें।

## अधिक जानकारी { #further-details }

- [Microsoft: MS-CSRA, Certificate Services Remote Administration Protocol](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-csra/)
- [Microsoft: KB5014754, Windows domain controllers पर certificate-based authentication में बदलाव](https://support.microsoft.com/en-us/topic/kb5014754-certificate-based-authentication-changes-on-windows-domain-controllers-ad2c23b0-15d8-4340-a468-4d4f3b188f16)
- [Microsoft: certutil](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/certutil)
- [SpecterOps: Certified Pre-Owned](https://specterops.io/wp-content/uploads/sites/3/2022/06/Certified_Pre-Owned.pdf)
- [fox-it/dissect.database](https://github.com/fox-it/dissect.database)
- [Velociraptor: Windows.ADCS.CertificateAuthority.EDB](https://docs.velociraptor.app/exchange/artifacts/pages/windows.adcs.certificateauthority.edb/)
- [उपयोगकर्ता एक्सेस लॉगिंग (UAL)](ual.md): CA की role के clients, दिन के अनुसार
