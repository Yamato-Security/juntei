# AD CS Certification Authority ဒေတာဘေ့စ် { #ad-cs-certification-authority-database }

## Database တွင် မှတ်တမ်းတင်သည့်အရာ { #what-the-database-records }

Active Directory Certificate Services (AD CS) certification authority (CA) တစ်ခုသည် ၎င်းလက်ခံရရှိသော certificate
request တိုင်းကို CA ၏ အမည်ဖြင့် အမည်ပေးထားသော ESE database တစ်ခုတွင် သိမ်းထားသည်။ ၎င်း၏ table လေးခုက မည်သူက
မည်သည့် certificate ကို တောင်းခဲ့သည်နှင့် request မည်သို့ ဖြစ်သွားသည်ကို ပြသည်-

- `Requests`: request တစ်ခုလျှင် row တစ်ခု- request ရည်ရွယ်ထားသော account (`$RequesterName`)၊ request ကို
  တင်သွင်းခဲ့သော account (`$CallerName`)၊ CA က ၎င်းကို လက်ခံခဲ့သည့်အချိန်နှင့် ဖြေရှင်းခဲ့သည့်အချိန်၊ ၎င်း၏
  disposition (issued၊ pending၊ denied၊ failed သို့မဟုတ် revoked)၊ status code နှင့် message၊ revocation
  အချိန်နှင့် အကြောင်းရင်း။
- `Certificates`: ထုတ်ပေးခဲ့သော certificate နှင့် ၎င်း၏ field များကို CA က သိမ်းထားသော မိတ္တူ (serial number၊
  validity၊ subject၊ template၊ key length၊ SHA-1 hash)။
- `RequestAttributes`: request နှင့်အတူ ပါလာသော name-value အတွဲများ၊ ဥပမာ template၊ request ပြုလုပ်သော
  ကွန်ပျူတာနှင့် `SAN` attribute။
- `CertificateExtensions`: certificate ၏ extension များ သို့မဟုတ် ထုတ်မပေးခဲ့သော request ၏ extension များနှင့်
  extension တစ်ခုစီကို ထည့်ခဲ့သူ (request၊ policy module၊ administrator)။

Juntei သည် request တစ်ခုလျှင် record တစ်ခုကို ကျန် table သုံးခုနှင့် ချိတ်ဆက်၍ ရေးသည်။ ၎င်းသည် ထုတ်ပေးခဲ့သော
certificate ကို decode လုပ်၍ ၎င်း၏ serial number၊ validity၊ subject နှင့် issuer၊ subject alternative name များ
(UPN၊ DNS name၊ e-mail address၊ URL နှင့် အခြား)၊ enhanced key usage များနှင့် application policy များ၊ template
နှင့် SID extension (`szOID_NTDS_CA_SECURITY_EXT`, 1.3.6.1.4.1.311.25.2) တို့ကို ဖတ်သည်။ request သို့မဟုတ် ၎င်း၏
certificate က requester မဟုတ်သော အခြား identity တစ်ခုကို အမည်တပ်ထားသည့်နေရာတွင် မှတ်ချက်ရေးပြီး certificate က
client authentication ကို ခွင့်ပြုမပြုကိုလည်း ဖော်ပြသည်။ ESC1 ကဲ့သို့ certificate template အလွဲသုံးစားမှုကို
ဤနည်းဖြင့် တွေ့ရသည်- အသုံးပြုသူတစ်ဦးက domain administrator ၏ အမည်ဖြင့် certificate တောင်းပြီး ထို certificate
ဖြင့် ထို administrator အဖြစ် logon ဝင်နိုင်သည်။

<span class="evidence-strength">အကောင်းဆုံး ကောက်ချက်:</span> CA သည် မှတ်တမ်းတင်ထားသော အချိန်တွင် request
ပြုလုပ်သော account ထံမှ request ကို လက်ခံခဲ့ပြီး မှတ်တမ်းအတိုင်း issue၊ deny သို့မဟုတ် fail လုပ်ခဲ့သည်။
ထုတ်ပေးခဲ့သော certificate သည် မှတ်တမ်းတင်ထားသော identity များကို အမည်တပ်ထားပြီး မှတ်တမ်းတင်ထားသော ရည်ရွယ်ချက်များကို
ခွင့်ပြုသည်။

## တည်နေရာနှင့် စုဆောင်းခြင်း { #location-and-collection }

```text
C:\Windows\System32\CertLog\<CA name>.edb
C:\Windows\System32\CertLog\edb.chk, edb*.log, edbres*.jrs   (transaction logs)
```

`HKLM\SYSTEM\CurrentControlSet\Services\CertSvc\Configuration` အောက်ရှိ registry value `DBDirectory` နှင့်
`DBLogDirectory` တို့က database နှင့် ၎င်း၏ log များကို အခြားဖိုင်တွဲသို့ ရွှေ့ထားနိုင်သည်။ Certificate Services
service သည် run နေစဉ် database ကို ဖွင့်ထားသောကြောင့် `CertLog` ဖိုင်တွဲတစ်ခုလုံးကို forensic collector ဖြင့်
သို့မဟုတ် volume shadow copy မှ စုဆောင်းပါ၊ သို့မဟုတ် database နှင့် ၎င်း၏ log များ ပါဝင်သော
`certutil -backupDB` ဖြင့် ပြုလုပ်ထားသည့် backup ကို အသုံးပြုပါ။

!!! warning "Dirty database များ"
    run နေသော CA မှ ကူးယူထားသော database သည် များသောအားဖြင့် dirty ဖြစ်သည်- နောက်ဆုံး request များနှင့်
    ပြောင်းလဲမှုများသည် ၎င်း၏ transaction log များတွင်သာ ရှိနေသေးနိုင်သည်။ Juntei သည် database ဘေးရှိ log များကို
    memory ထဲတွင် မည်သည့်ဖိုင်ကိုမျှ မပြောင်းလဲဘဲ replay လုပ်ပြီး ထိုသို့ လုပ်ကြောင်း ဖော်ပြသည်။
    `--no-log-replay` သည် database ကို စုဆောင်းထားသည့်အတိုင်း ဖတ်သည်။
    [ESE မှတ်တမ်း ပြန်လည်ဖွင့်ခြင်း](../commands/ese-recover.md) ကို ကြည့်ပါ။

`-d` ပါလျှင် Juntei သည် `CertLog` ဟု အမည်ရှိသော ဖိုင်တွဲထဲရှိ `.edb` ဖိုင်တိုင်းကိုလည်းကောင်း၊ catalog တွင် CA ၏
`Requests` table ပါသော အခြား `.edb` ဖိုင်တိုင်း (ရွှေ့ထားသော database သို့မဟုတ် backup) ကိုလည်းကောင်း ဖတ်သည်။
`auto-parse` နှင့် disk image staging သည် `CertLog` ဖိုင်တွဲများထဲတွင်သာ ရှာပြီး log များသည် database ဘေးတွင်
ရှိရမည်။

## စိစစ်သူများ သတိပြုရန် { #analyst-cautions }

- **မှတ်ချက်သည် သဲလွန်စသာ ဖြစ်ပြီး စီရင်ချက် မဟုတ်ပါ။** Web server certificate များတွင် host name များ ပါသည်၊
  enrollment agent များသည် အခြားအသုံးပြုသူများအတွက် certificate request လုပ်သည်၊ အမည်ပြောင်းထားသော account သည်
  ၎င်း၏ certificate များကို ဆက်လက်ထိန်းထားသည်။ မဆုံးဖြတ်မီ template၊ caller နှင့် request attribute များကို
  ဖတ်ပါ။
- **Requester နှင့် caller။** `Requester` သည် certificate ရရှိမည့် account ဖြစ်ပြီး `Caller` သည် request ကို
  တင်သွင်းခဲ့သော account ဖြစ်သည်။ enrollment agent တစ်ခုက အခြားအသုံးပြုသူကိုယ်စား enroll လုပ်သည့်အခါ ၎င်းတို့
  ကွဲပြားသည် (ESC3 သည် ဤအချက်ကို အလွဲသုံးစားလုပ်သည်)။
- **`UPN` သည် CA ၏ မှတ်တမ်း ဖြစ်ပြီး certificate ၏ မှတ်တမ်း မဟုတ်ပါ။** စမ်းသပ်ခဲ့သော database များတွင် template
  က subject ကို Active Directory မှ တည်ဆောက်သည့်အခါ `$UPN` တွင် Active Directory ရှိ requester ၏ UPN ပါပြီး
  enrollee ကိုယ်တိုင် subject ကို ပေးသည့်အခါ ဗလာ ဖြစ်သည်။ Microsoft ၏ MS-CSRA က ၎င်းကို subject alternative
  name ၏ UPN ဟု ဖော်ပြသည်။ Juntei သည် ၎င်းနှင့် တူညီသော SAN UPN ကို requester ကိုယ်ပိုင် UPN အဖြစ် သတ်မှတ်သောကြောင့်
  enroll မလုပ်မီ Active Directory တွင် UPN ပြောင်းလဲခံထားရသော account (ESC9 နှင့် ESC10) သည် မှတ်ချက် မရပါ။
- **SID များကို database အတွင်း၌သာ နှိုင်းယှဉ်သည်။** SID တစ်ခုကို account တစ်ခုနှင့် တူညီသော database ရှိ ထို
  account ၏ ကိုယ်ပိုင် certificate များမှတစ်ဆင့်သာ ကိုက်ညီစေသည်။ ၎င်းတို့ မရှိလျှင် domain တစ်ခု၏ built-in
  Administrator account (RID 500) ကိုသာ မှတ်မိသည်။
- **Denied သို့မဟုတ် failed ဖြစ်သော request သည် တောင်းခဲ့သည့်အရာကို ပြသည်။** ၎င်း၏ အမည်များနှင့် ရည်ရွယ်ချက်များသည်
  certificate မှ မဟုတ်ဘဲ `CertificateExtensions` ရှိ ၎င်း၏ row များမှ လာသည် (`ExtensionSource` သည်
  `CertificateExtensions` ဖြစ်သည်)။
- **CA ၏ နာရီ။** `SubmittedTime`၊ `ResolvedTime` နှင့် `RevokedTime` တို့သည် UTC ဖြင့် CA ၏ အချိန်များ ဖြစ်သည်။
  နာရီကွာဟမှုကို ထည့်တွက်ရန် `NotBefore` သည် များသောအားဖြင့် တင်သွင်းချိန်ထက် 10 မိနစ် စောသည်။
  `RevocationEffectiveTime` ကို certificate ကို revoke လုပ်ခဲ့သော administrator က ရွေးချယ်ပြီး အတိတ်အချိန်သို့
  သတ်မှတ်ထားနိုင်သည်။
- **Revoke လုပ်ထားခြင်းသည် အသုံးမပြုနိုင်ခြင်း မဟုတ်ပါ။** Revoke လုပ်ထားသော certificate သည် ၎င်းကို
  စာရင်းသွင်းထားသော CRL ကို domain controller များ မြင်သည်အထိ ဆက်လက် အလုပ်လုပ်သည်။
- **ကွက်လပ်များသည် ဖျက်ခဲ့ခြင်း၏ သက်သေ မဟုတ်ပါ။** Administrator များသည် row များကို ဖျက်နိုင်သော်လည်း
  (`certutil -deleterow`) CA ပြန်စတင်ပြီးနောက် ESE ကလည်း `RequestID` တစ်ခုကို ကျော်သွားနိုင်သည်- Windows ကိုယ်ပိုင်
  ESE ဖြင့် ရေးထားသော Juntei ၏ synthetic test database တွင် ထိုကဲ့သို့ ကွက်လပ်တစ်ခု ရှိသည်။

## Juntei ဖြင့် ခွဲခြမ်းစိတ်ဖြာခြင်း { #parse-with-juntei }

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

မူလဖိုင်ပုံစံမှာ CSV ဖြစ်သည်။ `-t json` သို့မဟုတ် `-t jsonl` ပါပြီး `-o` မပါလျှင် record များကို stdout သို့
ရေးသည်။ ထိုသို့မဟုတ်ဘဲ `-o` မပါလျှင် အနှစ်ချုပ်သာ ပြသည်- disposition အလိုက် request များ၊ decode လုပ်ခဲ့သော
certificate များ၊ identity မှတ်ချက်ပါသော request များနှင့် certificate က အခြား identity အတွက် client
authentication ကို ခွင့်ပြုသော request များ။ ရှိပြီးသား output ကို ထပ်ရေးရန် `-C` ထည့်ပါ။ `-C` ပါသော်လည်း
output ကို input ဖိုင်တစ်ခုခုပေါ်သို့ ဘယ်တော့မှ ထပ်မရေးပါ။

Record များသည် database အလိုက် path အစီအစဉ်အတိုင်း၊ ထို့နောက် `RequestID` အလိုက် ထွက်လာသည်။ request row မရှိသော
certificate row သည် `Problems` တွင် မှတ်ချက်ပါသော သီးခြား record တစ်ခု ဖြစ်လာသည်။ ပျက်စီးမှုက run ကို
မရပ်တန့်စေပါ- ဖတ်မရသော page၊ ပျောက်နေသော table သို့မဟုတ် decode မလုပ်နိုင်သော certificate တို့သည် ဖတ်နိုင်သမျှကို
ထိန်းထားပြီး `Problems` သို့မဟုတ် message များက ဘာမှားနေသည်ကို ဖော်ပြသည်။ `CRLs` table ကို မဖတ်ပါ။

## ထုတ်ယူမှု field များ { #output-fields }

| Field | အဓိပ္ပာယ်ဖော်ပုံ |
|---|---|
| `SubmittedTime` | CA က request ကို လက်ခံရရှိခဲ့သည့် အချိန် (`SubmittedWhen`၊ UTC)။ |
| `ResolvedTime` | CA က ၎င်းကို issue၊ deny သို့မဟုတ် fail လုပ်ခဲ့သည့် အချိန် (`ResolvedWhen`၊ UTC)။ pending queue မှ issue လုပ်ခဲ့သော request အတွက် issue လုပ်ခဲ့သည့် အချိန်။ |
| `RevokedTime` | revocation ကို မှတ်တမ်းတင်ခဲ့သည့် အချိန် (`RevokedWhen`၊ UTC)။ |
| `RevocationEffectiveTime` | administrator သတ်မှတ်ထားသည့်အတိုင်း revocation စတင်အကျုံးဝင်သည့် အချိန် (`RevokedEffectiveWhen`၊ UTC)။ |
| `RequestID` | database ရှိ request ၏ နံပါတ်။ |
| `Disposition`, `DispositionValue` | request မည်သို့ ဖြစ်သွားသည်နှင့် သိမ်းဆည်းထားသော နံပါတ် ([Disposition များ](#dispositions) ကို ကြည့်ပါ)။ |
| `Requester` | request ရည်ရွယ်ထားသော account (`DOMAIN\user`၊ computer account များသည် `$` ဖြင့် အဆုံးသတ်သည်)။ |
| `Caller` | request ကို တင်သွင်းခဲ့သော account။ |
| `RequestMachine` | `rmd` attribute မှ request ပြုလုပ်သော ကွန်ပျူတာ၏ DNS name သို့မဟုတ် `ccm` မှ ၎င်း၏ အမည်။ |
| `Template` | template ၏ အမည်- `CertificateTemplate` attribute၊ certificate ၏ template name extension သို့မဟုတ် အမည်ဖြစ်သည့်အခါ CA ၏ `$CertificateTemplate`။ |
| `TemplateOID` | version 2 နှင့် နောက်ပိုင်း template များအတွက် template ၏ object identifier။ |
| `SubjectDN` | CA မှတ်တမ်းတင်ထားသည့်အတိုင်း သို့မဟုတ် certificate တွင် ပါသည့်အတိုင်း certificate ၏ subject။ |
| `RequestSubjectDN` | request က တောင်းခဲ့သော subject။ |
| `UPN` | CA ၏ `$UPN` (အထက်ပါ သတိပြုရန်အချက်များကို ကြည့်ပါ)။ |
| `SanUPN`, `SanDNS`, `SanEmail`, `SanURL` | ဤအမျိုးအစားများ၏ subject alternative name များ။ |
| `SanSID` | strong mapping ပုံစံ `tag:microsoft.com,2022-09-14:sid:<SID>` ရှိ SAN URL များထဲက SID များ။ |
| `SanOther` | အခြား subject alternative name များ- `GUID={…}` (ကွန်ပျူတာ၏ directory object GUID)၊ `IP=`၊ `DirName=`၊ `RID=` နှင့် အခြားအမည်များအတွက် `<OID>=#<hex>`။ |
| `ExtensionSID` | Windows က strong certificate mapping အတွက် အသုံးပြုသော SID extension ထဲရှိ SID။ |
| `ExtensionSource` | အမည်များ၊ ရည်ရွယ်ချက်များနှင့် SID ကို ဖတ်ခဲ့သည့်နေရာ- `Certificate` သို့မဟုတ် certificate မရှိသော request အတွက် `CertificateExtensions`။ |
| `RequestedSAN` | requester ပို့ခဲ့သည့်အတိုင်း `SAN` request attribute (`upn=…&dns=…`)။ CA သည် `EDITF_ATTRIBUTESUBJECTALTNAME2` ကို သတ်မှတ်ထားမှသာ ၎င်းကို အသုံးပြုသည် (ESC6)။ |
| `EnhancedKeyUsage`, `ApplicationPolicies` | extension နှစ်ခုရှိ ရည်ရွယ်ချက်များကို အမည်ဖြင့် (အမည်မရှိသော object identifier များကို ရှိသည့်အတိုင်း ထားသည်)။ |
| `ClientAuthentication` | certificate ဖြင့် client ကို authenticate လုပ်နိုင်စေသော ရည်ရွယ်ချက်များ- `Client Authentication`၊ `Smart Card Logon`၊ `PKINIT Client Authentication` သို့မဟုတ် `Any Purpose`၊ သို့မဟုတ် extension နှစ်ခုစလုံး မပါသော certificate အတွက် `No EKU (any purpose)`။ certificate တစ်ခုမျှ decode မလုပ်ခဲ့လျှင် ဗလာ။ |
| `IdentityNotes` | request သို့မဟုတ် ၎င်း၏ certificate က အခြား identity ကို အမည်တပ်ထားသည့်နေရာများ ([Identity မှတ်ချက်များ](#identity-notes) ကို ကြည့်ပါ)။ |
| `SerialNumber` | certificate ၏ serial number၊ စာလုံးအသေး hexadecimal ဖြင့်။ |
| `NotBefore`, `NotAfter` | certificate ၏ validity (UTC၊ စက္ကန့်အပြည့်)။ |
| `CertificateHash` | certificate ၏ SHA-1 hash (thumbprint)။ |
| `KeyAlgorithm`, `KeyLength` | public key ၏ algorithm နှင့် bit ဖြင့် အရှည်။ |
| `IssuerDN` | certificate ၏ issuer။ |
| `RequestType`, `RequestTypeValue` | request ပုံစံနှင့် ၎င်းရောက်လာပုံ (`PKCS10, Full Response`)၊ သိမ်းဆည်းထားသော နံပါတ်။ |
| `RequestFlags`, `RequestFlagsValue` | အမည်ဖြင့် request flag များ (`Force UTF-8`၊ `Enroll on behalf of`၊ `Renewal`၊ `Publish error` နှင့် အခြား)၊ သိမ်းဆည်းထားသော နံပါတ်။ |
| `StatusCode`, `Status` | HRESULT အဖြစ် ရလဒ်နှင့် ၎င်း၏ အမည် (`CERTSRV_E_TEMPLATE_DENIED`)။ |
| `DispositionMessage` | CA ၏ message၊ ဥပမာ အကြောင်းရင်းပါသော `Denied by Policy Module` သို့မဟုတ် `Resubmitted by DOMAIN\admin`။ |
| `RevocationReason`, `RevocationReasonValue` | certificate ကို revoke လုပ်ခဲ့သည့် အကြောင်းရင်း (`Key compromise`၊ `Superseded`၊ `Certificate hold` နှင့် အခြား)၊ သိမ်းဆည်းထားသော နံပါတ်။ certificate ကို revoke မလုပ်ခဲ့လျှင် ဗလာ။ |
| `RequestAttributes` | request attribute တိုင်းကို `name=value` အဖြစ်။ |
| `Extensions` | request အတွက် `CertificateExtensions` ၏ row တိုင်း- object identifier၊ အမည်၊ ၎င်းကို ထည့်ခဲ့သူနှင့် critical သို့မဟုတ် disabled ဖြစ်မဖြစ်။ |
| `SourceFile` | database၊ input directory မှ စတင်သော relative path။ |
| `Problems` | ဖတ်မရခဲ့သည့်အရာများနှင့် certificate နှင့် မကိုက်ညီသော CA ၏ column များ။ မဖျောက်ပါနှင့်။ |

JSON နှင့် JSONL သည် တူညီသော field များကို တူညီသော အစီအစဉ်ဖြင့် ထိန်းထားသည်- နံပါတ်များသည် နံပါတ်များအဖြစ်
ကျန်ရှိပြီး စာရင်းများသည် array များ ဖြစ်ကာ ဗလာ value များသည် `null` ဖြစ်သည်။ CSV တွင် စာရင်းအချက်များကို `|` ဖြင့်
ခွဲထားသည်။

## Disposition များ { #dispositions }

| Value | `Disposition` | အဓိပ္ပာယ် |
|---:|---|---|
| 8 | `Active` | လုပ်ဆောင်နေဆဲ |
| 9 | `Pending` | certificate manager က issue သို့မဟုတ် deny လုပ်ရန် စောင့်ဆိုင်းနေသည် |
| 12 | `Foreign certificate` | အခြား CA မှ import လုပ်ထားသော certificate |
| 15 | `CA certificate` | CA ၏ ကိုယ်ပိုင် certificate |
| 16 | `CA certificate chain` | CA ၏ chain ထဲရှိ certificate |
| 17 | `KRA certificate` | key recovery agent certificate |
| 20 | `Issued` | ထုတ်ပေးခဲ့သည် |
| 21 | `Revoked` | ထုတ်ပေးခဲ့ပြီးနောက် revoke လုပ်ခဲ့သည် |
| 30 | `Failed` | CA က လုပ်ဆောင်၍ မရခဲ့ပါ၊ ဥပမာ template အမည် တစ်ခုမျှ မပါသော request |
| 31 | `Denied` | policy module သို့မဟုတ် certificate manager က ငြင်းပယ်ခဲ့သည် |

## Identity မှတ်ချက်များ { #identity-notes }

မှတ်ချက်တစ်ခုစီသည် တွေ့ရှိခဲ့သည့်အရာကို ဤအစီအစဉ်အတိုင်း ဖော်ပြသည်-

| မှတ်ချက် | မည်သည့်အခါ |
|---|---|
| `Allows client authentication for an identity other than the requester: …` | ၎င်းအောက်ရှိ RID 500 မှတ်ချက်အထိ မှတ်ချက်ခြောက်ခုအနက် တစ်ခု ပါရှိပြီး certificate က client authentication ကို ခွင့်ပြုသည် (ရည်ရွယ်ချက်များကို စာရင်းပြသည်)။ |
| `SAN UPN … does not match the requester …` | UPN ၏ user အပိုင်းသည် request ပြုလုပ်သော account ၏ အမည် မဟုတ်ဘဲ UPN သည်လည်း CA ၏ `$UPN` မဟုတ်ပါ။ |
| `SAN DNS name … does not match the requesting computer …` | ကွန်ပျူတာတစ်လုံးက ၎င်း၏ ကိုယ်ပိုင်မဟုတ်သော host name အတွက် certificate request လုပ်ခဲ့သည် (၎င်း၏ ကိုယ်ပိုင်အမည်၏ parent domain များကို မှတ်ချက်မပြုပါ)။ |
| `SAN DNS name … is in a client authentication certificate requested by a user account` | အသုံးပြုသူတစ်ဦးက host တစ်ခုကို အမည်တပ်ထားသော client authentication certificate ကို request လုပ်ခဲ့သည်။ |
| `SID … is in the SID extension of the certificate that … requested (request …)` | SID extension သို့မဟုတ် SAN URL ထဲရှိ SID သည် database ရှိ အခြား account ၏ ကိုယ်ပိုင် certificate အရ ထို account ၏ SID ဖြစ်သည်။ |
| `SID … differs from SID … in the SID extension of the requester's certificate of request …` | requester ၏ ကိုယ်ပိုင် certificate များတွင် အခြား SID ပါသည်။ |
| `SID … is a domain's built-in Administrator account (RID 500)` | SID သည် `-500` ဖြင့် အဆုံးသတ်ပြီး requester သည် `Administrator` ဟု အမည်ရှိသော account မဟုတ်ကာ database ရှိ မည်သည့် certificate ကမျှ ၎င်းသည် မည်သူ၏ SID ဖြစ်ကြောင်း မဖော်ပြပါ။ |
| `SAN URL SID … differs from the SID extension …` | certificate က မတူညီသော SID နှစ်ခုကို အမည်တပ်ထားသည်။ |
| `The SAN request attribute asked for … (…)` | `SAN` attribute က requester ၏ မဟုတ်သော UPN၊ DNS name သို့မဟုတ် SID URL ကို တောင်းခဲ့ပြီး ထုတ်ပေးခဲ့သော certificate တွင် ၎င်း ပါမပါကိုလည်း ဖော်ပြသည်။ |
| `Submitted by … on behalf of …` | caller သည် requester မဟုတ်ပါ။ |

## Timeline အပြုအမူ { #timeline-behavior }

`auto-parse` သည် record များကို `Accounts/CertLog.csv` (သို့မဟုတ် `.json`/`.jsonl`) အဖြစ် သိမ်းဆည်းပြီး
ပေါင်းစပ်ထားသော `-j` timeline ထဲသို့ ထည့်သည်။ `-Z` သည် `NotBefore` နှင့် `NotAfter` အပါအဝင် အချိန် field
တိုင်းကို ပြောင်းသည်။ `super-timeline` သည် request တစ်ခုလျှင် event အများဆုံး သုံးခု ဖန်တီးပြီး requester ကို user
အဖြစ်လည်းကောင်း၊ ပထမ SAN UPN ကို (မရှိလျှင် ပထမ SAN DNS name ကို၊ ၎င်းလည်း မရှိလျှင် subject ကို) path
အဖြစ်လည်းကောင်း ထားသည်-

| Field | Event |
|---|---|
| `SubmittedTime` | `AD CS certificate request submitted` |
| `ResolvedTime` | `AD CS certificate issued`၊ `AD CS certificate request denied`၊ `AD CS certificate request failed` သို့မဟုတ် အခြား disposition များအတွက် `AD CS certificate request resolved` |
| `RevokedTime` | `AD CS certificate revoked` |

validity၊ revocation ၏ အကျုံးဝင်ချိန်နှင့် identity မှတ်ချက်များသည် details ထဲတွင် ကျန်ရှိသည်။

## စုံစမ်းစစ်ဆေးမှု ဗျူဟာ { #investigation-strategy }

1. အနှစ်ချုပ်ရှိ အခြား identity အတွက် client authentication certificate အရေအတွက်မှ စတင်ပြီး ထို record များ၏
   `IdentityNotes`၊ `Template` နှင့် `RequestAttributes` ကို ဖတ်ပါ။
2. သံသယဖြစ်ဖွယ် certificate အတွက် domain controller များ၏ Security log များတွင် ထို certificate ဖြင့် Kerberos
   authentication (certificate field များပါသော event 4768) နှင့် Schannel logon များကို ရှာပြီး serial number နှင့်
   thumbprint ကို အခြား အထောက်အထားများတွင် ရှာပါ။
3. `SAN` attribute သို့မဟုတ် enrollee ပေးသော subject ဖြင့် မည်သည့် template များကို အသုံးပြုခဲ့ပြီး မည်သည့် account
   များက ၎င်းတို့ကို request လုပ်ခဲ့သည်ကို စစ်ဆေးပါ။ Active Directory ရှိ template များ၏ setting များနှင့်
   နှိုင်းယှဉ်ပါ။
4. enrollment agent လှုပ်ရှားမှုအတွက် `Caller` နှင့် `Requester` ကို နှိုင်းယှဉ်ပြီး certificate manager က
   ပြန်လည်တင်သွင်းခဲ့သော request များအတွက် `DispositionMessage` ကို ကြည့်ပါ။
5. သံသယဖြစ်ဖွယ် certificate များကို revoke လုပ်ခဲ့သလား (`RevokedTime`) နှင့် ထိုအချိန်မှစ၍ ၎င်းတို့ကို
   စာရင်းသွင်းထားသော CRL ကို ထုတ်ဝေခဲ့သလား စစ်ဆေးပါ။

## စမ်းသပ်ထားသော ဗားရှင်းများ { #tested-versions }

စမ်းသပ်မှုများတွင် fox-it/dissect.database ၏ test များမှ ESC1 request သုံးခုပါသော Windows Server 2019 CA ၏
အများသုံး database တစ်ခုနှင့် Windows 11 ကိုယ်ပိုင် ESE ဖြင့် တူညီသော layout အတိုင်း ရေးထားပြီး ၎င်း၏ transaction
log များနှင့်အတူ dirty အဖြစ် ချန်ထားသော synthetic database တစ်ခုကို အသုံးပြုသည်။ request တိုင်း၏ field တိုင်းကို
dissect.database နှင့် Python ၏ `cryptography` package တို့ဖြင့် ဖတ်ရှုမှုနှင့် နှိုင်းယှဉ်ခဲ့သည်။
[Parser မှန်ကန်မှု စစ်ဆေးခြင်း](../resources/validation.md#ad-cs-certification-authority-database) ကို ကြည့်ပါ။

## နောက်ထပ် အသေးစိတ်များ { #further-details }

- [Microsoft: MS-CSRA, Certificate Services Remote Administration Protocol](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-csra/)
- [Microsoft: KB5014754၊ Windows domain controller များရှိ certificate-based authentication ပြောင်းလဲမှုများ](https://support.microsoft.com/en-us/topic/kb5014754-certificate-based-authentication-changes-on-windows-domain-controllers-ad2c23b0-15d8-4340-a468-4d4f3b188f16)
- [Microsoft: certutil](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/certutil)
- [SpecterOps: Certified Pre-Owned](https://specterops.io/wp-content/uploads/sites/3/2022/06/Certified_Pre-Owned.pdf)
- [fox-it/dissect.database](https://github.com/fox-it/dissect.database)
- [Velociraptor: Windows.ADCS.CertificateAuthority.EDB](https://docs.velociraptor.app/exchange/artifacts/pages/windows.adcs.certificateauthority.edb/)
- [အသုံးပြုသူ ဝင်ရောက်မှု မှတ်တမ်း (UAL)](ual.md)- CA ၏ role ကို အသုံးပြုသော client များ၊ နေ့အလိုက်
