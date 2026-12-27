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
client authentication की अनुमति देता है या नहीं। ESC1 की जाँच में किसी उपयोगकर्ता को डोमेन एडमिन के नाम का प्रमाणपत्र मिला हो सकता है। डोमेन नियंत्रक की प्रमाणपत्र मैपिंग नीति और प्रमाणीकरण के अन्य रिकॉर्ड जाँचें।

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

`-d`, `CertLog` में `.edb` फ़ाइलें जाँचता है और `Requests` तालिका से अन्य CA डेटाबेस पहचानता है। स्थान बदलने पर पूरे होस्ट का संग्रह दें, जिसमें `SYSTEM` हाइव भी हो। `auto-parse` उसी होस्ट की एकत्रित ड्राइव पर `DBDirectory`, `DBLogDirectory` और `DBSystemDirectory` से डेटाबेस, लॉग और चेकपॉइंट खोजता है। एक ड्राइव चुनने पर खोज उसी तक सीमित रहती है। इमेज में अपंजीकृत बैकअप के लिए ESE फ़ाइल के पहले 4 MiB जाँचे जाते हैं। छूटी हुई ज्ञात फ़ाइल के लिए `-f` दें।

## विश्लेषक के लिए सावधानियाँ { #analyst-cautions }

- **Note एक lead है, निर्णय नहीं।** Web server certificates में host names होते हैं, enrollment agents दूसरे
  users के लिए certificates request करते हैं, और rename किया गया account अपने certificates रखता है। निर्णय
  लेने से पहले template, caller और request attributes पढ़ें।
- **Requester और caller।** `Requester` वह account है जिसके लिए certificate है; `Caller` ने request submit
  किया। ये तब अलग होते हैं जब कोई enrollment agent किसी दूसरे user की ओर से enroll करता है (ESC3 इसी का
  दुरुपयोग करता है)।
- CA के `UPN` कॉलम (`$UPN`) की तुलना प्रमाणपत्र के SAN से करें। नामांकन से पहले बदला नाम भी CA में दर्ज हो सकता है। दोनों समान होने पर भी क्लाइंट प्रमाणीकरण प्रमाणपत्र पर टिप्पणी मिलती है यदि उसी खाते के पिछले स्वीकृत अनुरोध का नाम अलग हो। टिप्पणी तब भी मिलती है जब UPN खाते के नाम से अलग हो और उसमें डोमेन भाग न हो, या वह किसी कंप्यूटर खाते, बिल्ट-इन Administrator या इस CA से प्रमाणपत्र माँगने वाले किसी दूसरे खाते को दर्शाए। जो UPN केवल खाते के नाम से अलग है, जैसे ईमेल जैसा UPN, उस पर टिप्पणी नहीं मिलती। डोमेन नियंत्रक के इवेंट [5136](https://learn.microsoft.com/en-us/windows/security/threat-protection/auditing/event-5136) में `userPrincipalName` के बदलाव जाँचें। केवल डेटाबेस से ESC9 या ESC10 की पुष्टि नहीं हो सकती।
- **SIDs की तुलना database के भीतर ही होती है।** किसी SID का किसी account से मिलान केवल उसी database में उस
  account के अपने certificates के ज़रिए होता है। उनके बिना, केवल किसी domain के built-in Administrator account
  (RID 500) को पहचाना जाता है।
- **Denied या failed request दिखाता है कि क्या माँगा गया था।** उसके names और purposes `CertificateExtensions`
  में उसकी rows से आते हैं (`ExtensionSource` का मान `CertificateExtensions` होता है), किसी certificate से नहीं।
- **CA की घड़ी।** `SubmittedTime`, `ResolvedTime` और `RevokedTime` CA के समय हैं, UTC में। `NotBefore`
  आमतौर पर submission से 10 मिनट पहले होता है, ताकि clocks के अंतर की गुंजाइश रहे।
  `RevocationEffectiveTime` वह administrator चुनता है जिसने certificate revoke किया, और इसे अतीत की तारीख पर भी
  set किया जा सकता है।
- प्रकाशन यह प्रमाणित नहीं करता कि डोमेन नियंत्रक ने सूची जाँची या लॉगऑन सफल हुआ।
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

CSV डिफ़ॉल्ट फ़ाइल format है। `-t json` या `-t jsonl` के साथ `-o` न देने पर records stdout पर लिखे जाते हैं।
अन्यथा, `-o` के बिना केवल सारांश दिखता है: disposition के अनुसार requests, decode किए गए certificates, identity
notes वाले requests, और वे requests जिनका certificate किसी दूसरी identity के लिए client authentication की
अनुमति देता है। मौजूदा output को overwrite करने के लिए `-C` जोड़ें। Output कभी भी किसी input फ़ाइल के ऊपर नहीं
लिखा जाता, `-C` के साथ भी नहीं।

अनुरोध डेटाबेस के पथ और `RequestID` के क्रम में आते हैं। अनुरोध के बिना भी प्रमाणपत्र रखे जाते हैं। अधूरे डेटा और डिकोडिंग त्रुटियों के लिए `Problems` और लॉग देखें।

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
| `SAN UPN … matches the CA record …` | SAN और CA में दर्ज UPN समान हैं लेकिन उसी खाते के पिछले अनुरोध से अलग हैं, या खाते के नाम से संदिग्ध रूप से अलग हैं (ऊपर की सावधानियाँ देखें)। नामांकन से पहले UPN में बदलाव जाँचें। |

## प्रमाणपत्र निरस्तीकरण सूचियाँ (CRL) { #crls }

`-o` के साथ `--crl-output` देने पर `CRLs` तालिका उसी फ़ॉर्मैट में अलग सहेजी जाती है। हर सूची की एक पंक्ति होती है, खाली सूची की भी। `auto-parse` इसे `Accounts/CertLog-CRLs.csv` या समकक्ष JSON फ़ाइल में लिखता है। `super-timeline` पहला प्रकाशन और अलग समय पर हुआ अंतिम प्रयास दिखाता है। निर्धारित समय छोड़ दिए जाते हैं।

| Field | व्याख्या |
|---|---|
| `IssuerDN`, `CA-KeyID`, `CRL-RowID`, `PartitionIndex`, `CRL-Number`, `Kind`, `MinBase` | जारीकर्ता और CA कुंजी, पंक्ति, विभाजन, संख्या, प्रकार और न्यूनतम मूल संख्या। |
| `ThisUpdateTime`, `NextUpdateTime`, `EffectiveTime`, `PropagationCompleteTime` | वैधता, प्रभावी समय और प्रसार पूरा होने का अनुमान। |
| `ThisPublishTime`, `LastPublishTime`, `NextPublishTime` | पहला प्रकाशन, अंतिम प्रयास और अगले प्रकाशन का समय। |
| `PublishAttempts`, `PublishFlags`, `PublishFlagsValue`, `PublishStatusCode`, `PublishError` | प्रयास, फ़्लैग, मूल मान, स्थिति और विवरण। शून्य का अर्थ है कि CA ने सफलता दर्ज की। |
| `EntryCount`, `SerialNumbers`, `RemovedSerialNumbers` | दर्ज संख्या, सूचीबद्ध क्रम संख्याएँ और उनमें से हटाई गई संख्याएँ। |
| `SHA256`, `SourceFile`, `Problems` | एन्कोड की गई सूची का हैश, स्रोत डेटाबेस और पठन त्रुटियाँ। |

क्रम संख्या का मिलान मूल सूची और संबंधित डेल्टा सूचियों से करें। सूची से हटाने (कारण 8) का अर्थ रोक हटना हो सकता है। हर सूची के पहले 65,536 नंबर दिखते हैं और कटौती की सूचना मिलती है। Juntei हस्ताक्षर सत्यापित नहीं करता। लंबे मान पढ़ने की सीमा प्रति पंक्ति 16 MiB है। बड़ी सूची से कोई क्रम संख्या गायब हो तो पढ़ने की त्रुटियाँ भी जाँचें।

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
- [Microsoft MS-CSRA §3.1.1.4.1](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-csra/57f94966-f12a-479b-8ba6-f085704f274e)
- [Microsoft MS-CSRA §3.1.1.4.2](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-csra/814bb512-c0be-4812-867c-c2603a12ac8c)
- [RFC 5280 §5.3.1](https://www.rfc-editor.org/rfc/rfc5280.html#section-5.3.1)
- [Microsoft AD CS · DBDirectory](https://learn.microsoft.com/en-us/troubleshoot/windows-server/certificates-and-public-key-infrastructure-pki/move-certificate-server-database-log-files)
