# Active Directory ရှိ Group Policy { #group-policy-in-active-directory }

## Group Policy ကို သိမ်းဆည်းပုံ { #how-group-policy-is-stored }

Group Policy object (GPO) တစ်ခုတွင် အပိုင်းနှစ်ပိုင်း ရှိသည်-

- **Group Policy container** (GPC)- Active Directory ၏ domain partition အတွင်း
  `CN=Policies,CN=System,<domain>` အောက်ရှိ `groupPolicyContainer` object တစ်ခု ဖြစ်သည်။ ၎င်းတွင် GPO ၏ အမည်
  (၎င်း၏ GUID)၊ ၎င်း၏ display name၊ ၎င်း၏ status (`flags`: 1 သည် user setting များကို disable လုပ်ပြီး 2 သည်
  computer setting များကို disable လုပ်သည်)၊ ၎င်း၏ version (`versionNumber`: အပေါ် 16 bit တွင် user version၊
  အောက် 16 bit တွင် computer version)၊ အပိုင်းတစ်ခုစီ လိုအပ်သော client-side extension များ
  (`gPCMachineExtensionNames`၊ `gPCUserExtensionNames`)၊ ၎င်း၏ WMI filter (`gPCWQLFilter`) နှင့် ၎င်း၏ permission
  များ ပါဝင်သည်။
- **Group Policy template** (GPT)- SYSVOL အတွင်းရှိ `Policies\{GUID}\` ဖိုင်တွဲတစ်ခု ဖြစ်ပြီး domain controller
  တိုင်းသို့ replicate လုပ်သည်။ ၎င်းတွင် `GPT.INI` (တူညီသော version) နှင့် setting များ ပါဝင်သည်- `Registry.pol`၊
  script များ၊ security template `GptTmpl.inf`၊ Group Policy Preferences XML ဖိုင်များနှင့် software
  installation package များ။

GPO သည် link မလုပ်မချင်း ဘာမျှ မလုပ်ပါ။ Domain၊ OU သို့မဟုတ် site ၏ `gPLink` attribute သည် ၎င်း၏ GPO များကို
`[LDAP://<GPO DN>;<options>]` entry များအဖြစ် စာရင်းပြုစုထားသည်- option 1 သည် link ကို disable လုပ်ပြီး
option 2 သည် ၎င်းကို enforce လုပ်သည်။ နောက်ဆုံး entry တွင် link order 1 ရှိပြီး ၎င်းသည် အမြင့်ဆုံး precedence
ဖြစ်သည်။ Container ပေါ်ရှိ `gPOptions` 1 သည် inheritance ကို block လုပ်သည်- enforced link များမှလွဲ၍ ၎င်းအထက်ရှိ
container များ၏ link များ မသက်ရောက်တော့ပါ။ ကွန်ပျူတာ သို့မဟုတ် user တစ်ခုသည် ၎င်း၏ domain ပေါ်ရှိ link များနှင့်
၎င်းအထက်ရှိ OU တစ်ခုစီပေါ်ရှိ link များ၏ scope အတွင်း ရှိသည်။ Group Policy client သည် `CN=Users` နှင့်
`CN=Computers` ကဲ့သို့သော `CN=` container များပေါ်ရှိ link များကို မဖတ်ပါ။

Scope အတွင်းရှိ GPO သည် ၎င်း၏ permission များက account ကို **Read** နှင့် **Apply Group Policy** extended right
နှစ်ခုစလုံး ပေးထားမှသာ (security filtering) ထို account အပေါ် သက်ရောက်ပြီး WMI filter ရှိပါက filter ၏ query
တိုင်းသည် ကွန်ပျူတာပေါ်တွင် တစ်ခုခု ပြန်ပေးမှသာ သက်ရောက်သည်။ မူလအတိုင်း Authenticated Users တွင် right
နှစ်ခုစလုံး ရှိပြီး Domain Admins၊ Enterprise Admins နှင့် SYSTEM တို့သည် GPO ကို edit လုပ်နိုင်သည်။

<span class="evidence-strength">အကောင်းဆုံး ကောက်ချက်:</span> database သည် မိတ္တူ ကူးယူချိန်က မည်သည့် GPO များ
ရှိခဲ့သည်၊ ၎င်းတို့ကို မည်သို့ link လုပ်ထားသည်၊ မည်သူက apply နှင့် edit လုပ်နိုင်သည်နှင့် attribute တစ်ခုစီ
နောက်ဆုံး ပြောင်းလဲခဲ့သည့်အချိန်ကို ပြသည်။ ၎င်းသည် ဤစည်းမျဉ်းများအရ မည်သည့် account များ scope အတွင်း ရှိခဲ့သည်ကို
ပြသည်။ GPO တစ်ခုသည် ကွန်ပျူတာတစ်လုံးပေါ်တွင် အမှန်တကယ် run ခဲ့ကြောင်းကိုမူ ထိုကွန်ပျူတာ၏ ကိုယ်ပိုင် အထောက်အထားက
ပြသည်။

## ကွန်ပျူတာများ မှတ်တမ်းတင်သည့်အရာ { #what-the-computers-record }

ကွန်ပျူတာတစ်လုံးစီသည် ၎င်း၏ နောက်ဆုံး Group Policy processing ၏ ရလဒ်ကို ၎င်း၏ `SOFTWARE` hive ရှိ
`Microsoft\Windows\CurrentVersion\Group Policy` အောက်တွင် မှတ်တမ်းတင်သည်-

| Key | ၎င်းတွင် ပါဝင်သည့်အရာ |
|---|---|
| `State\Machine` နှင့် `State\<user SID>` | နောက်ဆုံး processing အချိန်က account ၏ DN နှင့် site၊ ထို processing ၏ စတင်ချိန်နှင့် ပြီးဆုံးချိန် (`Extension-List\{00000000-…}`) |
| `State\…\GPO-List\<n>` | process လုပ်ခဲ့သော GPO တိုင်း: ၎င်း၏ GUID၊ display name၊ version နှင့် link၊ ၎င်းကို security filtering (`AccessDenied`) သို့မဟုတ် ၎င်း၏ WMI filter (`WQLFilterPass`) က deny လုပ်ခဲ့သလား |
| `History\{CSE}\<n>` နှင့် `Shadow\{CSE}\<n>` | client-side extension တစ်ခုစီက ကွန်ပျူတာပေါ်တွင် apply လုပ်ခဲ့သော GPO များ |
| `NTUSER.DAT`: `Software\Microsoft\Windows\CurrentVersion\Group Policy\History\{CSE}\<n>` | user တစ်ဦးအတွက် ထိုအချက်အလက်များ |

Group Policy cache (`C:\Windows\System32\GroupPolicy\DataStore\<n>\sysvol\<domain>\Policies\{GUID}\`)
သည် ကွန်ပျူတာတစ်လုံး apply လုပ်ခဲ့သော GPO ဖိုင်တွဲများ၏ မိတ္တူများကို ထိန်းသိမ်းထားပြီး
`C:\Windows\System32\GroupPolicy\` တွင် local policy ရှိသည်။ Juntei သည် ၎င်းတို့ကို SYSVOL ကဲ့သို့ ဖတ်သည်။
[အုပ်စုမူဝါဒဖိုင်များနှင့် Registry ရှိ အုပ်စုမူဝါဒ အခြေအနေ လမ်းညွှန်](group-policy.md) သည် ဤ key များနှင့် ဖိုင်များကို
ဖော်ပြပြီး `gpo-analysis` သည် ၎င်းတို့ကို တူညီသော parser များဖြင့် ဖတ်သည်။ Event log ဘက်တွင် ၎င်းနှင့် သက်ဆိုင်သည့်အရာမှာ
`Microsoft-Windows-GroupPolicy/Operational` log ဖြစ်သည်- event 5312
နှင့် 5313 တို့သည် apply လုပ်ခဲ့သော GPO များနှင့် filter ဖြင့် ဖယ်ထုတ်ခံရသော GPO များကို `Denied (WMI Filter)`
သို့မဟုတ် `Denied (Security)` ကဲ့သို့သော အကြောင်းရင်းနှင့်အတူ စာရင်းပြုစုသည်။ ၎င်းကို
[Hayabusa](https://github.com/Yamato-Security/hayabusa) ဖြင့် ခွဲခြမ်းစိတ်ဖြာပါ။ `gpo-analysis` သည် event log
များကို မဖတ်ပါ။

## တည်နေရာနှင့် စုဆောင်းခြင်း { #location-and-collection }

```text
C:\Windows\NTDS\ntds.dit, edb.log, edbNNNNN.log, edb.chk
C:\Windows\Logs\edb*.log
C:\Windows\SYSVOL\domain\Policies\{GUID}\
C:\Windows\SYSVOL_DFSR\domain\Policies\{GUID}\
C:\Windows\System32\config\SOFTWARE
C:\Users\<user>\NTUSER.DAT
C:\Windows\System32\GroupPolicy\
```

Database ၏ ဖိုင်တွဲသည် ကွဲပြားနိုင်သည် (၎င်း၏ path သည် domain controller ၏ `SYSTEM` hive ရှိ
`Services\NTDS\Parameters` တွင် ရှိသည်)။ ဖိုင်တွဲတစ်ခုလုံးကို စုဆောင်းပါ- domain controller လည်ပတ်နေစဉ် database
ကို ဖွင့်ထားပြီး ၎င်း၏ နောက်ဆုံး ပြောင်းလဲမှုများသည် database ထဲသို့ မရေးမချင်း transaction log များတွင်သာ ရှိသည်။
SYSVOL ကို တူညီသော domain controller မှ စုဆောင်းပြီး အခြား ကွန်ပျူတာများမှ ၎င်းတို့၏ `SOFTWARE` နှင့်
`NTUSER.DAT` hive များကို ၎င်းတို့၏ transaction log များနှင့်အတူ၊ ၎င်းတို့၏ `System32\GroupPolicy` ဖိုင်တွဲနှင့်အတူ
စုဆောင်းပါ။ Log များကို replay မလုပ်ရသေးသော မိတ္တူအတွက်
[Dirty database](../commands/gpo-analysis.md#a-dirty-database) ကို ကြည့်ပါ။

ထို key တည်းကပင် transaction မှတ်တမ်းများ (`Database log files path`) နှင့် checkpoint (`DSA Working Directory`) ၏ ဖိုင်တွဲများကိုလည်း ဖော်ပြပြီး ၎င်းတို့သည် အခြား volume တွင် ရှိနိုင်သည်။ ၎င်းတို့ကိုလည်း စုဆောင်းပါ။ စုဆောင်းထားသော အချက်အလက်တွင် `SYSTEM` hive ပါဝင်လျှင် Juntei သည် မှတ်တမ်းများကို ထိုနေရာမှ ရှာတွေ့သည်။

## Table များကို ဖတ်ရှုခြင်း { #reading-the-tables }

### GPOs { #gpos }

- `Domain` သည် GPO ၏ domain ဖြစ်သည်။ `PartialReplica` သည် global catalog တွင်ရှိသော အခြား domain ၏ GPO ၏
  read-only မိတ္တူကို အမှတ်အသားပြုသည်- ၎င်းကို စာရင်းပြုစုသော်လည်း ၎င်း၏ အရေအတွက်များနှင့် ၎င်း၏ SYSVOL နှင့်
  host column များသည် ဗလာ ဖြစ်နေသည် ([gpo-analysis](../commands/gpo-analysis.md) ၏ အဓိပ္ပာယ်ဖွင့်ဆိုမှု
  ကန့်သတ်ချက်များကို ကြည့်ပါ)။
- `Status`၊ `Flags`၊ `VersionNumber`၊ `UserVersion` နှင့် `ComputerVersion` တို့ကို AD သိမ်းထားသည့်အတိုင်း
  ပြသည်။ Version 0 ဖြစ်သော အပိုင်းတွင် client အတွက် setting မရှိပါ (`HalfEmpty` သည် ဤအကြောင်းကြောင့်
  ချန်လှပ်ခံရသော account များကို ရေတွက်သည်)။
- `MachineExtensions` နှင့် `UserExtensions` တို့သည် အပိုင်းများ လိုအပ်သော client-side extension များကို
  အမည်ဖော်ပြသည်။ Client သည် ပုံမှန်အားဖြင့် ၎င်းတို့ကိုသာ run သည်။
- `Created` နှင့် `Changed` တို့သည် `whenCreated` နှင့် `whenChanged` ဖြစ်သည်။ `VersionChanged`၊ `FlagsChanged`၊
  `PermissionsChanged`၊ `MachineExtensionsChanged`၊ `UserExtensionsChanged`၊
  `WMI-FilterLinkChanged`၊ `FileSysPathChanged` နှင့် `NameChanged` တို့သည် replication metadata မှ attribute
  တစ်ခုစီ၏ နောက်ဆုံး ပြောင်းလဲမှု ဖြစ်သည်။ `LastChangeDC` သည် ၎င်းတို့အနက် နောက်ဆုံး ပြောင်းလဲမှုကို ပြုလုပ်ခဲ့သော
  domain controller ဖြစ်သည်။
- `Links` သည် enabled link များကို ရေတွက်ပြီး `LinkedTo` သည် link တိုင်းကို စာရင်းပြုစုသည်။ `InScopeUsers` နှင့်
  `InScopeComputers` တို့သည် link များအောက်ရှိ account များကို ရေတွက်ပြီး `AffectedUsers` နှင့် `AffectedComputers`
  တို့သည် GPO သက်ရောက်သော account များကို ရေတွက်သည်။ `DeniedBySecurityFiltering`၊ `NotGranted`၊ `HalfDisabled` နှင့်
  `HalfEmpty` တို့သည် ကျန် account များကို ရေတွက်ပြီး `WMI-FilterPass`၊ `WMI-FilterFail` နှင့် `WMI-FilterUnknown`
  တို့သည် WMI filter ခန့်မှန်းချက်များကို ရေတွက်သည်။
- SYSVOL ရှိပါက: `SysvolFolder`၊ `SysvolVersion` (၎င်း၏ အပိုင်းများနှင့်အတူ) နှင့် `VersionMismatch`။ AD ၏
  version နှင့် မတူသော `GPT.INI` version သည် SYSVOL ကို Group Policy tool များ မသုံးဘဲ edit လုပ်ခဲ့ကြောင်း
  ဆိုလိုနိုင်သည်။ `UnregisteredExtensions` သည် SYSVOL content က လိုအပ်သော်လည်း AD က စာရင်းမပြုစုထားသော extension
  များကို စာရင်းပြုစုသည်။
- စုဆောင်းထားသော ကွန်ပျူတာများ ရှိပါက: `CacheVersions` (ကွန်ပျူတာတစ်လုံးစီ၏ cache ရှိ version)၊
  `HostsApplied`၊ `HostsDenied`၊ `HostsNotListed` နှင့် `HostVersions`။ `HostVersionDiffers` သည် AD ၏ version
  မှလွဲ၍ အခြား version ကို apply လုပ်ခဲ့သော ကွန်ပျူတာများကို ရေတွက်ပြီး ၎င်းသည် ပြောင်းလဲမှုတစ်ခု၏ အချိန်ကို
  ခန့်မှန်းရာတွင် အထောက်အကူ ဖြစ်သည်။
- `Tags`: `VersionMismatch`၊ `NoSysvolFolder`၊ `Unlinked`၊ `UnexpectedEditor`၊ `Deleted`၊
  `HostVersionDiffers`၊ `InTransactionLog`၊ `UnregisteredExtension`၊ `VersionZeroWithSettings`၊
  `PartialReplica`။

### Links { #links }

`gPLink` entry တစ်ခုလျှင် row တစ်ခု ရှိပြီး သိမ်းဆည်းထားသည့် အစီအစဉ်အတိုင်း (`Position`) စီထားသည်။ `LinkOrder` သည်
GPMC ပြသသည့် အစီအစဉ် ဖြစ်သည် (1 = အမြင့်ဆုံး precedence၊ နောက်ဆုံး entry)။ `LinkEnabled`၊ `Enforced`၊
`BlockInheritance` (container ၏ `gPOptions`) နှင့် client က link ကို အသုံးပြုသလားကို ဖော်ပြသော `Applies` တို့
ပါဝင်သည်- ဖျက်ထားသော container များပေါ်ရှိ link များ၊ `CN=` container များပေါ်ရှိ link များ၊ disable လုပ်ထားသော
link များနှင့် မရှိသော သို့မဟုတ် ဖျက်ထားသော GPO များသို့ ညွှန်သော link များ မသက်ရောက်ပါ။ site link များကို offline
ဆုံးဖြတ်၍ မရပါ။ `DuplicateLink` သည် တူညီသော `gPLink` တွင် ထပ်မံ စာရင်းဝင်နေသော GPO ကို အမှတ်အသားပြုသည် (၎င်း၏
ပထမ entry ကိုသာ ထည့်တွက်သည်)။ `PartialReplica` သည် global catalog တွင်ရှိသော အခြား domain ၏ မိတ္တူရှိ container
ပေါ်ရှိ link သို့မဟုတ် ထိုမိတ္တူ၏ GPO သို့ ညွှန်သော link ကို အမှတ်အသားပြုပြီး ၎င်းကို ခွဲခြမ်းစိတ်ဖြာခြင်း မပြုပါ။
Database တွင် မရှိသော domain ၏ GPO သို့ ညွှန်သော link ၏ target သည် `GPO of another domain` ဖြစ်သည်။ `LinksChanged`၊ `LinksChangedOn` နှင့် `LinksVersion` တို့သည် container ၏ `gPLink`
၏ နောက်ဆုံး ပြောင်းလဲမှု ဖြစ်ပြီး `BlockInheritanceChanged` သည် ၎င်း၏ `gPOptions` ၏ နောက်ဆုံး ပြောင်းလဲမှု ဖြစ်သည်။

### Permissions { #permissions }

DACL entry တစ်ခုလျှင် row တစ်ခု အစီအစဉ်အတိုင်း ရှိပြီး owner အတွက် row တစ်ခု ရှိသည်။ `ApplyGroupPolicy` နှင့်
`Read` တို့သည် security filtering လိုအပ်သော right များကို entry က ပေးသလားကို ဖော်ပြသည်။ `CanEdit` နှင့်
`EditRights` တို့သည် entry က trustee ကို GPO ပြောင်းလဲခွင့် (write၊ create၊ delete၊ permission သို့မဟုတ် owner
ပြောင်းလဲခြင်း) ပေးသလားကို ဖော်ပြသည်။ `UnexpectedEditor` သည် Domain Admins၊ Enterprise Admins၊ SYSTEM နှင့်
CREATOR OWNER မှလွဲ၍ အခြား editor ကို သို့မဟုတ် ၎င်းတို့၊ Administrators group၊ Group Policy Creator Owners နှင့်
၎င်း၏ member များမှလွဲ၍ အခြား owner ကို အမှတ်အသားပြုသည်။ `Inherit only` အမှတ်အသားပါသော entry များသည် GPO
ကိုယ်တိုင်အပေါ် မသက်ရောက်ပါ။ GPO ၏ setting များကို edit လုပ်ရန် ၎င်း၏ SYSVOL ဖိုင်တွဲသို့ write access လည်း
လိုအပ်ပြီး database က ၎င်းကို မှတ်တမ်းမတင်ပါ။

### Affected { #affected }

GPO အပိုင်းနှင့် account တစ်ခုလျှင် row တစ်ခု ရှိသည်- ကွန်ပျူတာများအတွက် computer setting များ၊ user များအတွက်
user setting များ။ `Status` သည် `Applies` ဖြစ်သည်၊ သို့မဟုတ် deny entry က account ကို ဖယ်ထုတ်သည့်အခါ
`Denied (Apply Group Policy)` သို့မဟုတ် `Denied (Read)` ဖြစ်သည် (ခွင့်ပြုချက် မပေးထားရုံသာ ဖြစ်သော account များကို
ရေတွက်ရုံသာ ရေတွက်သည်)။ `Precedence` သည် account အပေါ် သက်ရောက်သော GPO များကို အဆင့်သတ်မှတ်သည် (ပဋိပက္ခ
ဖြစ်ပါက 1 က အနိုင်ရသည်)။ `Link`၊ `LinkOrder`၊ `LinkEnforced`၊ `Inheritance` နှင့် `AllLinks` တို့သည် GPO က account
ထံ မည်သို့ ရောက်ရှိသည်ကို ဖော်ပြသည်။ `AllowedBy` နှင့် `AllowedChain` တို့သည် မည်သည့် trustee က Apply Group
Policy ကို ပေးပြီး မည်သည့် group များမှတစ်ဆင့် ပေးသည်ကို ဖော်ပြသည်၊ ဥပမာ `alice -> CORP\Helpdesk -> CORP\IT`။
`WMI-FilterResult` သည် `Pass (estimated from AD)`၊ `Fail (estimated from AD)`၊ `Unknown: <reason>` သို့မဟုတ်
`No WMI filter` ဖြစ်ပြီး `WMI-FilterBasis` သည် နှိုင်းယှဉ်ခဲ့သော တန်ဖိုးများကို စာရင်းပြုစုသည်။ `HostEvidence` သည်
`Confirmed applied`၊ `Denied on host (security filtering)`၊ `Denied on host (WMI filter)`၊ `Disabled on host`၊
`Applied earlier (extension history only)`၊ `Not in the host's applied list` သို့မဟုတ် `No host evidence`
ဖြစ်ပြီး `AD-Version` နှင့် နှိုင်းယှဉ်ထားသော `HostVersion` နှင့် `HostVersionStatus` တို့ ပါဝင်သည်။

### Changes { #changes }

GPO၊ link လုပ်ထားသော container (`gPLink`၊ `gPOptions` သာ) သို့မဟုတ် WMI filter ၏ attribute တစ်ခုလျှင် row
တစ်ခု ရှိသည်။ `Version` သည် attribute ၏ ပြောင်းလဲမှုများကို ရေတွက်သည် (1: သတ်မှတ်ပြီးကတည်းက ဘယ်တော့မျှ
မပြောင်းလဲခဲ့ပါ)။ `Changed` နှင့် `OriginatingDC` တို့သည် နောက်ဆုံး ပြောင်းလဲမှုကို မည်သည့်အချိန်၊ မည်သည့်နေရာတွင်
ပြုလုပ်ခဲ့သည်ကို ဖော်ပြသည်။ Domain controller ကို နောက်ပိုင်းတွင် invocation ID အသစ် ပေးခဲ့ပါက (restore
သို့မဟုတ် revert လုပ်ထားသော virtual machine snapshot ပြီးနောက်) `InvocationState` သည် `retired` ဖြစ်ပြီး
`InvocationRetiredTime` ပါဝင်သည်။

### Settings နှင့် Files { #settings-and-files }

`Settings` တွင် GPO ဖိုင်တွဲတိုင်းအတွက် `parse-file group-policy` ၏ record များကို တူညီသော column များဖြင့်
([အုပ်စုမူဝါဒဖိုင်များ](group-policy.md#files) ကို ကြည့်ပါ) ထားရှိသည်။ ထို column များ၏ ရှေ့တွင် `Host` (cache သို့မဟုတ်
local policy ၏ ကွန်ပျူတာ) နှင့် `GPO` (AD ရှိ GPO ၏ အမည်) ရှိပြီး နောက်တွင် `Tags` ရှိသည်။ `RecordType` သည်
ဖတ်ခဲ့သည့်အရာကို ဖော်ပြသည်- `Preference` (item ကို `Section` တွင်၊ task ၏ `Command` နှင့် `Parameters` တို့နှင့်အတူ)၊
`Script`၊ `RegistryPolicy`၊ `SecurityTemplate`၊ `PolicyMetadata` စသည်တို့။ `Changed` သည် preference item ကို
နောက်ဆုံး ပြောင်းလဲခဲ့သည့်အချိန် ဖြစ်ပြီး MS-GPPREF အရ UTC ဖြစ်သည်။ `Tags` တို့သည် setting တစ်ခု၏ အမျိုးအစားကို
အမည်ဖော်ပြသည် (`ImmediateTask`၊ `ScheduledTask`၊ `Script`၊ `LocalAdminChange`၊ `LocalAccount`၊ `LocalGroup`၊
`cpassword`၊ `UserRight`၊ `GroupMembership`၊ `Service`၊ `FileCopy`၊ `Autostart`၊ `DefenderPolicy`၊
`FirewallPolicy`၊ `CredentialSetting`၊ `RemoteDesktop`၊ `Loopback`၊ `Shortcut`၊ `DriveMap`)။ ၎င်းတို့သည်
ရည်ရွယ်ချက်အကြောင်း ဘာမျှ မဖော်ပြပါ။ `Files` သည် ဖိုင်တွဲများရှိ ဖိုင်တိုင်းကို `Source` (`SYSVOL`၊
`SYSVOL (DfsrPrivate copy)`၊ `GP cache on <computer>` သို့မဟုတ် `Local policy on <computer>`)၊ ၎င်း၏ SHA-256၊
စုဆောင်းထားသော မိတ္တူ၏ အချိန်များနှင့် `ExecutableOrScript` နှင့် `SoftwareInstallation` tag များနှင့်အတူ
စာရင်းပြုစုသည်။ ဖိုင်များ၏ ကိုယ်ပိုင် NTFS အချိန်များအတွက် volume ၏ `$MFT` ကို အသုံးပြုပါ။

### AppliedOnHosts၊ Orphans နှင့် transaction log များ { #appliedonhosts-orphans-and-the-transaction-logs }

`AppliedOnHosts` တွင် `parse-registry group-policy` ၏ record များမှ ကွန်ပျူတာ၏ list များ (`List`: `State`၊
`History`၊ `Shadow`၊ `DataStore`၊ `User History`) ရှိ GPO တစ်ခုလျှင် row တစ်ခု ရှိပြီး GPO ၏ `Domain`၊ AD ၏
version နှင့် နှိုင်းယှဉ်ထားသော apply လုပ်ခဲ့သည့် version၊ link၊ ကွန်ပျူတာ၏ site၊ key ၏ last write time နှင့်
နောက်ဆုံး processing အချိန်များ ပါဝင်သည်။ `InAD` သည် `Yes`၊ `Deleted`၊ `No` သို့မဟုတ် database က အပြည့်အစုံ
မသိမ်းထားသော domain ၏ GPO အတွက် `Other domain (not analyzed)` ဖြစ်သည်။ `Orphans` သည် GPO ၏ `Domain` နှင့်အတူ
`SYSVOL folder without a GPO in ntds.dit`၊ `SYSVOL folder of a deleted GPO`၊ `GPO without a SYSVOL folder`၊
`Link to a GPO that isn't in ntds.dit`၊ `Link to a deleted GPO`၊ `Applied on a host but not in ntds.dit` နှင့်
`In a host's Group Policy cache but not in ntds.dit` တို့ကို စာရင်းပြုစုသည်။ အန္တရာယ်ရှိသော GPO အတွက် ထိုကဲ့သို့သော
row သည် တစ်ခုတည်းသော အထောက်အထား ဖြစ်နိုင်သည်။ `TransactionLogHits` သည် transaction log တစ်ခုစီရှိ GPO GUID
တစ်ခုစီကို UTF-16 နှင့် ASCII ဖြင့် ရေတွက်သည်။ `ntds.dit` တွင် မရှိသော GUID အတွက် GPO ၏ object သည် replay
မလုပ်ရသေးသော log တွင်သာ ရှိနိုင်သည်။

## စိစစ်သူများ သတိပြုရန် { #analyst-cautions }

- Table များသည် database မိတ္တူကို ထင်ဟပ်သည်။ ဖယ်ရှားခဲ့သော group membership များ၊ ယခင် link များနှင့် ယခင်
  တန်ဖိုးများ ပျောက်သွားပြီ ဖြစ်သည်။ Replication metadata သည် attribute တစ်ခုစီ၏ နောက်ဆုံး ပြောင်းလဲမှုကိုသာ
  ထိန်းသိမ်းထားသည်။
- Domain controller ၏ နာရီနှင့် replication နှောင့်နှေးမှုသည် directory အချိန်တိုင်းကို သက်ရောက်စေသည်။
  `OriginatingDC` သည် ပြောင်းလဲမှု ပြုလုပ်ခဲ့သည့် domain controller ကို အမည်ဖော်ပြပြီး ပြောင်းလဲမှု ပြုလုပ်ခဲ့သော
  account ကို မဖော်ပြပါ။ Security event log (directory ပြောင်းလဲမှုများကို audit လုပ်ထားလျှင် event 5136) က ၎င်းကို
  ဖော်ပြနိုင်သည်။
- `Affected` သည် scope ကို offline ခန့်မှန်းသည်။ Site များ၊ loopback processing၊ item-level targeting နှင့် WMI
  filter အများစုကို ဆုံးဖြတ်၍ မရဘဲ ပိတ်ထားသော သို့မဟုတ် offline ဖြစ်နေသော ကွန်ပျူတာသည် ဘာမျှ apply မလုပ်ခဲ့ပါ။
- GPP `cpassword` တန်ဖိုးများကို Microsoft ထုတ်ပြန်ထားသော key (MS14-025) ဖြင့် encrypt လုပ်ထားသည်- ရက်စွဲ
  မည်သို့ပင် ဖြစ်စေ `cpassword` row မှန်သမျှကို ပေါက်ကြားထားသော credential အဖြစ် သဘောထားပါ။
- ဖျက်ထားသော GPO များသည် purge မလုပ်မချင်း attribute အနည်းငယ်ဖြင့် `CN=Deleted Objects` တွင် ကျန်ရှိနေသည်။
  ၎င်းတို့၏ SYSVOL ဖိုင်တွဲကို များသောအားဖြင့် ၎င်းတို့နှင့်အတူ ဖျက်လိုက်သည်။
