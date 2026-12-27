# Active Directory အကောင့်များ { #active-directory-accounts }

## Database တွင် မှတ်တမ်းတင်သည့်အရာ { #what-the-database-records }

Domain controller သည် Active Directory ၏ ၎င်းပိုင် မိတ္တူကို ESE database တစ်ခုဖြစ်သော `ntds.dit` တွင် ထိန်းသိမ်းထားသည်။
Domain ၏ object တိုင်းသည် ၎င်း၏ `datatable` ရှိ row တစ်ခု ဖြစ်သည်- user များ၊ ကွန်ပျူတာများ၊ group များ၊ managed
service account များ၊ trust account များနှင့် foreign security principal များ (အခြား domain များ၏ account များနှင့်
well-known identity များကို ကိုယ်စားပြုသည်)။ Global catalog တွင် forest ၏ အခြား domain များ၏ read-only
တစ်စိတ်တစ်ပိုင်း မိတ္တူလည်း ရှိသည်။ Group membership များသည် `link_table` ၏ row များ ဖြစ်ပြီး group တစ်ခုစီ၏
`member` attribute ၏ value တစ်ခုလျှင် row တစ်ခု ရှိသည်။

`parse-ese ntds` သည် database ထဲရှိ security principal တိုင်းကို ဖျက်ထားသည်များ အပါအဝင် အောက်ပါတို့နှင့်အတူ
စာရင်းပြုစုသည်-

- ၎င်း၏ identity- account အမည်၊ UPN၊ SID၊ RID၊ distinguished name နှင့် object GUID
- ၎င်း၏ account အခြေအနေ- အမည်ဖြင့် `userAccountControl` flag များ၊ `adminCount`၊ primary group၊ group ၏ scope
  နှင့် အမျိုးအစား၊ SPN များနှင့် delegation
- ၎င်း၏ description၊ host အမည်နှင့် operating system
- ၎င်း၏ အချိန်များ- ဖန်တီးချိန်၊ ပြောင်းလဲချိန်၊ password သတ်မှတ်ချိန်၊ last logon နှစ်မျိုးစလုံး၊ နောက်ဆုံး password
  မှားချိန်၊ သက်တမ်းကုန်ချိန်နှင့် ဖျက်ချိန်
- ၎င်း၏ တိုက်ရိုက် group membership များကို အမည်နှင့် SID ဖြင့် တစ်ခုစီ ထည့်ခဲ့သည့်အချိန်နှင့်အတူ၊ ထို့ပြင် နောက်ပိုင်းတွင်
  ဖယ်ရှားခဲ့သော membership များကို ဖယ်ရှားချိန်နှင့်အတူ

၎င်းသည် ဤကဲ့သို့သော မေးခွန်းများကို ဖြေပေးသည်- ကျူးကျော်ဝင်ရောက်မှု ဖြစ်ချိန်ဝန်းကျင်တွင် မည်သည့် account များကို
ဖန်တီးခဲ့သနည်း သို့မဟုတ် ဖျက်ခဲ့သနည်း၊ မည်သည့် account များက delegate လုပ်နိုင်သနည်း၊ မည်သည့် account များကို
`adminCount` က protected အဖြစ် အမှတ်အသားပြုထားသနည်း၊ မည်သည့် account များက ဤ domain controller သို့ မည်သည့်အချိန်တွင်
logon ဝင်ခဲ့သနည်း၊ မည်သူ့ကို privileged group တစ်ခုထဲသို့ မည်သည့်အချိန်တွင် ထည့်ခဲ့သနည်း။

Password hash များ၊ password history များ၊ Kerberos key များ၊ trust password များနှင့် အခြား လျှို့ဝှက်ဒေတာများကို
ဘယ်တော့မှ မဖတ်ပါ။ [လျှို့ဝှက်ဒေတာများ](#secrets) ကို ကြည့်ပါ။

## တည်နေရာနှင့် စုဆောင်းခြင်း { #location-and-collection }

```text
C:\Windows\NTDS\ntds.dit, edb.log, edbNNNNN.log, edb.chk
C:\Windows\Logs\edb*.log
C:\Windows\System32\config\SYSTEM
```

Database ၏ ဖိုင်တွဲသည် ကွဲပြားနိုင်သည်- domain controller ၏ `SYSTEM` hive သည် ၎င်းကို
`Services\NTDS\Parameters` တွင် ၎င်း၏ transaction log များနှင့် checkpoint ၏ ဖိုင်တွဲများနှင့်အတူ ဖော်ပြထားပြီး
ထိုဖိုင်တွဲများသည် အခြား volume တွင် ရှိနိုင်သည်။ ဖိုင်တွဲတစ်ခုလုံးကို log များနှင့်အတူ စုဆောင်းပါ။ Domain controller
လည်ပတ်နေစဉ် database ကို ဖွင့်ထားသောကြောင့် volume shadow copy မှ ယူထားသော မိတ္တူသည် များသောအားဖြင့် dirty
ဖြစ်နေသည်- ၎င်း၏ နောက်ဆုံး ပြောင်းလဲမှုများသည် log များတွင်သာ ရှိသည်။ Juntei သည် ၎င်းတို့ကို
[ESE မှတ်တမ်း ပြန်လည်ဖွင့်ခြင်း](../commands/ese-recover.md) တွင် ဖော်ပြထားသည့်အတိုင်း memory ထဲတွင် replay
လုပ်သည်။ Install-from-media မိတ္တူ (`ntdsutil ifm`) သည် consistent ဖြစ်ပြီးသား ဖြစ်သည်။

Database တွင် domain ၏ password hash တိုင်း ပါဝင်ပြီး ၎င်းတို့ကို `SYSTEM` hive တွင် သိမ်းထားသော key ဖြင့် encrypt
လုပ်ထားသည်။ Juntei သည် ၎င်းတို့ကို ဘယ်တော့မှ မဖတ်သော်လည်း ဖိုင်ထဲတွင် ရှိနေဆဲ ဖြစ်သည်- ဖိုင်ကို အထောက်အထား၏
အထိခိုက်မခံဆုံး အစိတ်အပိုင်းအဖြစ် သိမ်းဆည်းပြီး မျှဝေပါ။

Domain controller တစ်ခုစီတွင် ကိုယ်ပိုင် မိတ္တူ ရှိသည်။ Replication ပြီးဆုံးသွားသည်နှင့် replicate လုပ်သော attribute
များသည် ၎င်းတို့အကြား တူညီသည်။ `lastLogon` နှင့် `badPasswordTime` ကဲ့သို့ replicate မလုပ်သော attribute များသည်
ကွဲပြားသောကြောင့် logon များ အရေးပါလျှင် domain controller တိုင်းကို စုဆောင်းပါ။

AD LDS (ADAM) instance သည် ၎င်း၏ directory ကို `adamntds.dit` တွင် ထိန်းသိမ်းသည်။ ၎င်း၏ schema တွင် account
attribute များ မရှိသောကြောင့် `parse-ese ntds` သည် ၎င်း၏ object များကို စာရင်းပြုစုမည့်အစား ၎င်းကို မဖတ်ခဲ့ကြောင်း
ဖော်ပြသည်။

## စိစစ်သူများ သတိပြုရန် { #analyst-cautions }

- **အချိန်များ၏ အဓိပ္ပာယ် မတူပါ။** `Created`၊ `PasswordLastSet`၊ `LastLogonTimestamp`၊
  `AccountExpiration` နှင့် `DeletionTime` တို့ကို replicate လုပ်သည်- domain controller တိုင်းတွင် တူညီသော value
  ရှိသည်။ `LastLogon` နှင့် `BadPasswordTime` တို့သည် ဤ domain controller ၏ value သာ ဖြစ်ပြီး `Changed` သည်
  ဤ domain controller က object ကို နောက်ဆုံး ရေးခဲ့သည့်အချိန် ဖြစ်သည်။ replicate လုပ်လာသော ပြောင်းလဲမှုအတွက်လည်း
  ထိုနည်းတူ ဖြစ်သည်။
- **`LastLogonTimestamp` သည် နောက်ကျသည်။** Windows သည် သိမ်းထားသော value က
  `msDS-LogonTimeSyncInterval` (မူလအားဖြင့် 14 ရက်၊ 5 ရက်အထိရှိသော ကျပန်းအပိုင်းကို နုတ်ထားသည်) ထက် ဟောင်းမှသာ
  ၎င်းကို update လုပ်သောကြောင့် နောက်ဆုံး logon ထက် 14 ရက်အထိ နောက်ကျနိုင်သည်။ ၎င်းသည် အသုံးမပြုတော့သော
  account များကို ရှာရန် ဖြစ်ပြီး logon တစ်ခု၏ ရက်စွဲကို သတ်မှတ်ရန် မဟုတ်ပါ။
- **ဗလာ အချိန်သည် 0 ကို ဆိုလိုနိုင်သည်။** Windows သည် ဘယ်တော့မှ မဖြစ်ခဲ့သော logon သို့မဟုတ် password မှားမှုအတွက်နှင့်
  ဘယ်တော့မှ မရောက်လာမည့် `accountExpires` အတွက် 0 ကို ရေးပြီး 0x7FFFFFFFFFFFFFFF သည်လည်း ထိုအဓိပ္ပာယ်ပင်
  ဖြစ်သည်။ Juntei သည် 1601 သို့မဟုတ် 30828 ဟု ရေးမည့်အစား ၎င်းတို့ကို ဗလာထားသည်။ `PasswordLastSet` 0 သည်
  password ကို ဘယ်တော့မှ မသတ်မှတ်ခဲ့ခြင်း သို့မဟုတ် နောက် logon တွင် ပြောင်းရမည်ဖြစ်ခြင်းကို ဆိုလိုသည်။
- **ဖျက်ထားသော object များသည် attribute များ ဆုံးရှုံးသည်။** AD Recycle Bin မရှိလျှင် ဖျက်ထားသော object သည်
  attribute အချို့ (၎င်းတို့အနက် ၎င်း၏ SID၊ account အမည်နှင့် နောက်ဆုံး parent) ကိုသာ ထိန်းထားသော tombstone
  ဖြစ်လာပြီး ၎င်း၏ group membership များကို ဆုံးရှုံးသည်။ Recycle Bin ရှိလျှင် ဖျက်ထားသော object သည် deleted object
  lifetime (မူလအားဖြင့် 180 ရက်) အတွင်း ၎င်း၏ attribute များကို ထိန်းထားပြီး ထို့နောက် tombstone ဖြစ်လာသည်။
  Tombstone များကို tombstone lifetime (မူလအားဖြင့် 180 ရက်) ကျော်လွန်ပြီးနောက် ဖယ်ရှားသည်။ နှစ်မျိုးစလုံးအတွက်
  `Deleted` သည် `true` ဖြစ်သည်။
- **တစ်စိတ်တစ်ပိုင်း မိတ္တူသည် မပြည့်စုံပါ။** Global catalog ရှိ အခြား domain ၏ မိတ္တူတွင် partial attribute set ၏
  attribute များသာ ပါဝင်သည်။ မူလအားဖြင့် ၎င်းတွင် `PasswordLastSet`၊ `LastLogon`၊ `BadPasswordTime`၊
  `AdminCount` နှင့် operating system မပါဝင်ဘဲ universal group များသာ ၎င်းတို့၏ member များကို ထိန်းထားသည်။
  `PartialReplica` သည် ဤ principal များကို အမှတ်အသားပြုသည်- ကျန်အချက်အလက်များအတွက် အခြား domain ၏ ကိုယ်ပိုင်
  domain controller ကို ဖတ်ပါ။
- **Membership အချိန်များအတွက် linked value replication လိုအပ်သည်။** Forest က linked value replication
  (Windows Server 2003 forest functional level) ကို မသုံးမီ ထည့်ခဲ့သော membership များတွင် အချိန် မရှိပါ။
  ဖယ်ရှားထားသော membership သည် tombstone lifetime ကျော်လွန်သည်အထိ database ထဲတွင် ကျန်ရှိနေသည်။
- **`adminCount` သည် ပြန်မရှင်းဘဲ ကျန်နေတတ်သည်။** Account တစ်ခုသည် protected group တစ်ခုတွင် ရှိခဲ့လျှင် ၎င်းကို 1
  သတ်မှတ်ပြီး account က group မှ ထွက်သွားသည့်အခါ Windows က ၎င်းကို မရှင်းပါ။ ၎င်းသည် စုံစမ်းရန် ညွှန်ပြချက်
  ဖြစ်ပြီး လက်ရှိ membership မဟုတ်ပါ။
- **Delegation setting သည် ပြင်ဆင်သတ်မှတ်ချက် ဖြစ်သည်။** ၎င်းသည် account အတွက် Kerberos က ခွင့်ပြုသည့်အရာကို
  ဖော်ပြပြီး delegation ကို အသုံးပြုခဲ့ကြောင်း မဖော်ပြပါ။ ၎င်း၏ အသုံးပြုမှုအတွက် domain controller များ၏ Security
  event log များ (event 4769 နှင့် 4624) ကို စစ်ဆေးပါ။
- **Group membership များသည် တိုက်ရိုက် membership များ ဖြစ်သည်။** Nested group များမှတစ်ဆင့် membership နှင့်
  primary group ကို ချဲ့ထွင်မပြပါ- `MemberOf` မှ group များ၏ record များသို့ လိုက်ကြည့်ပြီး `PrimaryGroup` ကို ဖတ်ပါ။

## Juntei ဖြင့် ခွဲခြမ်းစိတ်ဖြာခြင်း { #parse-with-juntei }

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

မူလဖိုင်ပုံစံမှာ CSV ဖြစ်သည်။ `-t json` သို့မဟုတ် `-t jsonl` ပါပြီး `-o` မပါလျှင် record များကို stdout သို့
ရေးသည်။ ရွေးချယ်စရာနှစ်ခုလုံး မပါလျှင် အနှစ်ချုပ်သာ ပြသည်-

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

အနှစ်ချုပ်တွင် log များကို replay လုပ်ခဲ့/မလုပ်ခဲ့ကိုလည်း ဖော်ပြပြီး AD LDS database များ၊ Active Directory database
မဟုတ်သော ဖိုင်များနှင့် ပြဿနာများကို စာရင်းပြုစုသည်။ ရှိပြီးသား output ကို ထပ်ရေးရန် `-C` ထည့်ပါ။ `-C`
ပါသော်လည်း output ကို input ဖိုင်တစ်ခုခုပေါ်သို့ ဘယ်တော့မှ ထပ်မရေးပါ။

Juntei သည် security principal တစ်ခုလျှင် record တစ်ခုကို database ၏ အစီအစဉ်အတိုင်း database တစ်ခုပြီးတစ်ခု
ရေးသည်။ အမျိုးအစားကို object ၏ class များမှလည်းကောင်း၊ account များအတွက် `userAccountControl` မှလည်းကောင်း
ဆုံးဖြတ်သည်- `server_trust_account` ပါသော ကွန်ပျူတာသည် domain controller ဖြစ်ပြီး
`partial_secrets_account` ပါသော ကွန်ပျူတာသည် read-only domain controller ဖြစ်သည်။
`interdomain_trust_account` ပါသော user သည် trust account ဖြစ်သည်။ Contact များနှင့် `trustedDomain` object
များကဲ့သို့ အခြား class များ၏ object များသည် security principal မဟုတ်သောကြောင့် ချန်လှပ်ထားသည်။

အပြည့်အဝ မဖတ်နိုင်သော database သည် ဖတ်ခဲ့သမျှကို ထိန်းထားသည်- ဖြတ်တောက်ခံထားရသော သို့မဟုတ် ပျက်စီးနေသော
ဖိုင်သည် ဖတ်နိုင်ခဲ့သော page များပေါ်ရှိ principal များကို ပေးသည်၊ သို့မဟုတ် ၎င်းသည် Active Directory database
မဟုတ်ရသည့် အကြောင်းရင်းကို ဖော်ပြသော message ကို ပေးသည်။ Juntei သည် ပျက်စီးမှုကြောင့် ဘယ်တော့မှ မရပ်ပါ။

## ထုတ်ယူမှု field များ { #output-fields }

စာရင်းများကို CSV တွင် `|` ဖြင့် ဆက်ထားပြီး JSON နှင့် JSONL တွင် array များ ဖြစ်သည်။ အချိန်များသည် RFC 3339 ဖြင့်
UTC ဖြစ်သည်။

| Field | အဓိပ္ပာယ်ဖော်ပုံ |
|---|---|
| `Domain` | Principal ပိုင်သော domain ၏ DNS အမည်။ Configuration partition ၏ well-known security principal များအတွက် ဗလာ။ |
| `AccountName` | `sAMAccountName`။ ကွန်ပျူတာ၊ managed service နှင့် trust account များသည် `$` ဖြင့် ဆုံးသည်။ Foreign security principal များအတွက် ဗလာ။ |
| `UserPrincipalName` | သတ်မှတ်ထားလျှင် `userPrincipalName`။ |
| `ObjectType` | `User`၊ `Computer`၊ `Domain controller`၊ `Read-only domain controller`၊ `Managed service account`၊ `Group managed service account`၊ `Delegated managed service account`၊ `Trust account`၊ `Group` သို့မဟုတ် `Foreign security principal`။ |
| `ObjectClass` | Object ၏ အတိကျဆုံး class၊ ဥပမာ `user`၊ `inetOrgPerson`၊ `computer` သို့မဟုတ် `msDS-GroupManagedServiceAccount`။ |
| `SID` | `objectSid`။ |
| `RID` | Subauthority နှစ်ခု သို့မဟုတ် ထို့ထက်ပိုရှိသော SID များအတွက် SID ၏ relative identifier။ |
| `DistinguishedName` | Database ၏ tree မှ တည်ဆောက်ထားသော object ၏ DN၊ comma များနှင့် အခြား အထူးစာလုံးများကို escape လုပ်ထားသည်။ ဖျက်ထားသော object ၏ DN သည် `CN=Deleted Objects` အောက်တွင် ရှိပြီး ၎င်း၏ အမည်တွင် `\0ADEL:<GUID>` ပါသည်။ |
| `ObjectGUID` | `objectGUID`။ |
| `Deleted` | ဖျက်ထားသော object (`isDeleted`) အတွက် `true`၊ tombstone ဖြစ်စေ Recycle Bin ထဲရှိ object ဖြစ်စေ။ |
| `Enabled` | `userAccountControl` တွင် `disabled` ပါလျှင် `false`။ Group များနှင့် foreign security principal များအတွက် ဗလာ။ |
| `UserAccountControlFlags` | အမည်ဖြင့် `userAccountControl` flag များ- `script`၊ `disabled`၊ `home_directory_required`၊ `locked_out`၊ `password_not_required`၊ `password_cant_change`၊ `encrypted_text_password_allowed`၊ `temporary_duplicate_account`၊ `normal_account`၊ `interdomain_trust_account`၊ `workstation_trust_account`၊ `server_trust_account`၊ `dont_expire_password`၊ `mns_logon_account`၊ `smartcard_required`၊ `trusted_for_delegation`၊ `not_delegated`၊ `use_des_key_only`၊ `dont_require_preauth`၊ `password_expired`၊ `trusted_to_auth_for_delegation`၊ `no_auth_data_required`၊ `partial_secrets_account` နှင့် `use_aes_keys`။ အခြား bit များကို hex ဖြင့် ရေးသည်။ Windows သည် `locked_out` နှင့် `password_expired` ကို မေးမြန်းသည့်အခါမှ တွက်ချက်ပြီး သိမ်းထားသော value တွင် နောက်ဆုံးအခြေအနေအတိုင်း မထိန်းထားပါ။ |
| `UserAccountControl` | သိမ်းထားသော value ကို နံပါတ်အဖြစ်။ |
| `AdminCount` | `adminCount`- account သည် protected group တစ်ခုတွင် ရှိနေလျှင် သို့မဟုတ် ရှိခဲ့လျှင် 1။ |
| `PrimaryGroupID` | `primaryGroupID`- account ၏ primary group ၏ RID (513 Domain Users၊ 515 Domain Computers၊ 516 Domain Controllers)။ |
| `PrimaryGroup` | Database တွင် ရှိလျှင် primary group ၏ အမည်။ |
| `GroupType` | Group ၏ scope နှင့် အမျိုးအစား- `builtin`၊ `global`၊ `domain_local` သို့မဟုတ် `universal` (နှင့် `app_basic` သို့မဟုတ် `app_query`)၊ ထို့နောက် `security` သို့မဟုတ် `distribution`။ |
| `ServicePrincipalNames` | `servicePrincipalName`။ SPN ရှိသော user account အတွက် မည်သည့် domain user မဆို service ticket တောင်းနိုင်သည်။ |
| `Delegation` | `unconstrained` (`trusted_for_delegation`)၊ `protocol_transition` (`trusted_to_auth_for_delegation`)၊ `constrained` (`msDS-AllowedToDelegateTo` ကို သတ်မှတ်ထားသည်) နှင့် `resource_based` (`msDS-AllowedToActOnBehalfOfOtherIdentity` ကို သတ်မှတ်ထားသည်)။ |
| `AllowedToDelegateTo` | `msDS-AllowedToDelegateTo` မှ constrained delegation ၏ service များ။ |
| `AllowedToActOnBehalfOf` | `msDS-AllowedToActOnBehalfOfOtherIdentity` တွင် ရင်းမြစ်အခြေပြု ကိုယ်စားဆောင်ရွက်ခွင့် တိုက်ရိုက်ရနိုင်သူများကို `name (SID)` သို့မဟုတ် SID ဖြင့် ပြသည်။ Juntei က ထိန်းချုပ်ဝင်ရောက်ခွင့်နှင့် သက်ဆိုင်သော တိုက်ရိုက်ငြင်းပယ်ချက်များကို စစ်ဆေးသည်။ အုပ်စုဝင်ဖြစ်မှုနှင့် အခြေအနေအလိုက် ခွင့်ပြုချက်များကြောင့် အမှန်တကယ် ရရှိသည့်အခွင့်အရေး ကွာခြားနိုင်သည်။ |
| `Description` | `description`။ |
| `HostName` | ကွန်ပျူတာ၏ `dNSHostName`။ |
| `OperatingSystem`, `OperatingSystemVersion` | ကွန်ပျူတာ၏ `operatingSystem` နှင့် `operatingSystemVersion`၊ ကွန်ပျူတာက နောက်ဆုံး ရေးခဲ့သည့်အတိုင်း။ |
| `Created` | `whenCreated`- object ကို ဖန်တီးခဲ့သော domain controller ပေါ်တွင် ဖန်တီးခဲ့သည့်အချိန် (စက္ကန့်ပြည့်)။ |
| `Changed` | `whenChanged`- ဤ domain controller က object ကို နောက်ဆုံး ရေးခဲ့သည့်အချိန် (စက္ကန့်ပြည့်)။ |
| `PasswordLastSet` | `pwdLastSet`။ 0 အတွက် ဗလာ- ဘယ်တော့မှ မသတ်မှတ်ခဲ့ပါ၊ သို့မဟုတ် နောက် logon တွင် ပြောင်းရမည်။ |
| `LastLogon` | `lastLogon`- ဤ domain controller က ကိုင်တွယ်ခဲ့သော နောက်ဆုံး logon။ Replicate မလုပ်ပါ။ |
| `LastLogonTimestamp` | `lastLogonTimestamp`- replicate လုပ်သော last logon၊ 14 ရက်အထိ နောက်ကျနိုင်သည်။ |
| `BadPasswordTime` | `badPasswordTime`- ဤ domain controller တွင် မှားယွင်းသော password ကို နောက်ဆုံး စမ်းခဲ့သည့်အချိန်။ Replicate မလုပ်ပါ။ |
| `AccountExpiration` | ရက်စွဲ ဖြစ်လျှင် `accountExpires`။ 0 အတွက်နှင့် "never" (0x7FFFFFFFFFFFFFFF) အတွက် ဗလာ။ |
| `DeletionTime` | Object ကို ဖျက်ခဲ့သည့်အချိန်- ၎င်း၏ `isDeleted` attribute ၏ replication metadata ရှိ အချိန်၊ ဖျက်ခဲ့သော domain controller မှ (စက္ကန့်ပြည့်)။ |
| `LastKnownParent` | ဖျက်ထားသော object ၏ မဖျက်မီက container။ |
| `MemberOf`, `MemberOfSID` | Principal သည် ယခု တိုက်ရိုက် member ဖြစ်နေသော group များ၊ အမည်နှင့် SID ဖြင့်။ အမည်များသည် domain principal များအတွက် `DOMAIN\name`၊ built-in group များအတွက် `BUILTIN\name` ဖြစ်ပြီး well-known identity များအတွက် Windows ပြသည့်အတိုင်း ဖြစ်သည်။ |
| `MemberOfAddedTime` | `MemberOf` ရှိ group တစ်ခုစီအတွက် membership ကို နောက်ဆုံး ထည့်ခဲ့သည့်အချိန် (`member` value ၏ replication metadata)။ Linked value replication မတိုင်မီ ထည့်ခဲ့သော membership အတွက် ဗလာ။ |
| `RemovedFrom`, `RemovedFromSID` | Principal ကို ဖယ်ရှားခဲ့ပြီး ဖယ်ရှားထားသော value များကို database က ထိန်းထားဆဲ ဖြစ်သော group များ။ မည်သည့် အများသုံး နမူနာတွင်မျှ မပါသော deactivate လုပ်ထားသည့် value (`link_deactivetime`) ကိုလည်း ဤနေရာတွင် စာရင်းပြုစုသည်။ |
| `RemovedFromAddedTime` | `RemovedFrom` ရှိ group တစ်ခုစီအတွက် membership ကို ပထမဆုံး ထည့်ခဲ့သည့်အချိန်။ |
| `RemovedFromTime` | `RemovedFrom` ရှိ group တစ်ခုစီအတွက် membership ကို ဖယ်ရှားခဲ့သည့်အချိန်။ Deactivate လုပ်ထားသော value အတွက် ဗလာ။ |
| `Members`, `MemberSID` | Group ၏ ယခု တိုက်ရိုက် member များ၊ အမည်နှင့် SID ဖြင့်။ အခြား domain မှ member သို့မဟုတ် well-known identity ကို foreign security principal အဖြစ် သိမ်းထားသည်- Juntei သည် ၎င်းကို SID တူသော account ကို database တွင် ထိန်းထားလျှင် (global catalog ၏ တစ်စိတ်တစ်ပိုင်း မိတ္တူတွင်) ထို account ၏ အမည်ဖြင့်၊ ၎င်း၏ well-known အမည်ဖြင့်၊ သို့မဟုတ် ထိုသို့မဟုတ်ပါက ၎င်း၏ SID ဖြင့် အမည်ပေးသည်။ |
| `PartialReplica` | Global catalog ရှိ အခြား domain ၏ read-only တစ်စိတ်တစ်ပိုင်း မိတ္တူမှ principal အတွက် `true`။ |
| `SourceDC` | ဤ database ကို ပိုင်ဆိုင်သော domain controller။ |
| `SourceFile` | Database၊ input directory မှ စတင်သော relative path။ |
| `Problems` | ပျက်စီးနေသော delegation security descriptor သို့မဟုတ် replication metadata ကဲ့သို့ မဖတ်နိုင်ခဲ့သော value။ မဖျောက်ပါနှင့်။ |

JSON နှင့် JSONL သည် တူညီသော field များကို ထိန်းထားသည်- `RID`၊ `UserAccountControl`၊ `AdminCount` နှင့်
`PrimaryGroupID` တို့သည် နံပါတ်များ၊ `Deleted`၊ `Enabled` နှင့် `PartialReplica` တို့သည် Boolean များ၊ စာရင်းများသည်
array များ ဖြစ်ပြီး ဗလာ value များသည် `null` ဖြစ်သည်။

## လျှို့ဝှက်ဒေတာများ { #secrets }

Juntei သည် ဤ attribute များ၏ column များကို ၎င်းဖတ်သော table တိုင်းမှ ချန်လှပ်ပြီး value တစ်ခုခုကို decode မလုပ်မီ
row တိုင်းတွင် ၎င်းတို့ကို ဗလာပြုလုပ်သည်- `unicodePwd`၊ `dBCSPwd`၊ `ntPwdHistory`၊ `lmPwdHistory`၊
`supplementalCredentials`၊ `currentValue`၊ `priorValue`၊ `trustAuthIncoming`၊
`trustAuthOutgoing`၊ `initialAuthIncoming`၊ `initialAuthOutgoing`၊ `pekList`၊
`msDS-ExecuteScriptPassword`၊ `msDS-ManagedPassword`၊ `msFVE-RecoveryPassword`၊
`msFVE-KeyPackage`၊ `msTPM-OwnerInformation`၊ `msTPM-OwnerInformationTemp`၊
`msPKIDPAPIMasterKeys`၊ `msPKIAccountCredentials`၊ `userPassword`၊ `unixUserPassword` နှင့် LAPS
password များ (`ms-Mcs-AdmPwd`၊ `msLAPS-Password`၊ `msLAPS-EncryptedPassword`၊
`msLAPS-EncryptedPasswordHistory`၊ `msLAPS-EncryptedDSRMPassword` နှင့်
`msLAPS-EncryptedDSRMPasswordHistory`)။ ၎င်းတို့၏ value တစ်ခုမျှ CSV၊ JSON သို့မဟုတ် JSONL output သို့မဟုတ်
အနှစ်ချုပ်ထဲသို့ မရောက်ကြောင်း test များက စစ်ဆေးသည်။

## အလိုအလျောက် ခွဲခြမ်းစိတ်ဖြာခြင်း { #automatic-parsing }

`auto-parse` သည် `ntds.dit` ရှိသော စုဆောင်းထားသည့် ကွန်ပျူတာတိုင်းပေါ်တွင် `parse-ese ntds` ကို run ပြီး record
များကို [`gpo-analysis`](../commands/gpo-analysis.md) ၏ `GPO-<Table>` table များဘေးတွင်
`LateralMovement/NTDS.csv` (သို့မဟုတ် `.json`/`.jsonl`) အဖြစ် သိမ်းဆည်းသည်။ ကွန်ပျူတာ၏ `SYSTEM` hive က
collection ၏ အခြား volume ပေါ်ရှိ database ကို ဖော်ပြထားလျှင် ထို database ကို ဖတ်သည်။ VHDX နှင့် E01 image
များမှဆိုလျှင် database နှင့် ၎င်း၏ log များကို ကူးယူ၍ ဖတ်သည်။

## Timeline အပြုအမူ { #timeline-behavior }

`super-timeline` သည် principal တစ်ခုစီအတွက် အောက်ပါ event များကို ဖန်တီးပြီး ၎င်း၏ account အမည်ကို user အဖြစ်
(account များအတွက်)၊ ၎င်း၏ DN ကို path အဖြစ် ထားကာ ၎င်း၏ အမျိုးအစား၊ domain၊ SID၊ flag များနှင့် delegation ကို
details ထဲတွင် ထည့်သည်-

| Event | ရင်းမြစ် |
|---|---|
| `<kind> created (whenCreated)` | `Created` |
| `Password last set (pwdLastSet)` | `PasswordLastSet` |
| `Last logon on this domain controller (lastLogon)` | `LastLogon` |
| `Last logon, replicated (lastLogonTimestamp, up to 14 days behind)` | `LastLogonTimestamp` |
| `Account expires (accountExpires)` | `AccountExpiration`၊ ရက်စွဲ ဖြစ်မှသာ |
| `<kind> deleted (isDeleted replication metadata)` | `DeletionTime` |
| `Added to group <group> (member value metadata)` | `MemberOfAddedTime` |
| `First added to group <group> (member value metadata)` | `RemovedFromAddedTime` |
| `Removed from group <group> (member value metadata)` | `RemovedFromTime` |

`Changed` နှင့် `BadPasswordTime` တို့သည် record များထဲတွင် ကျန်ရှိသည်။ သက်တမ်းကုန်ရက်သည် သတ်မှတ်ထားသော
နောက်ဆုံးရက် ဖြစ်ပြီး ဖြစ်ပွားခဲ့သော event မဟုတ်ပါ။

## စုံစမ်းစစ်ဆေးမှု ဗျူဟာ { #investigation-strategy }

1. ဖြစ်ရပ်ဝန်းကျင်တွင် `Created` နှင့် `DeletionTime` အလိုက် စီပါ- ကျူးကျော်သူက ဖန်တီးပြီး ဖယ်ရှားခဲ့သော account များနှင့်
   မမျှော်လင့်ထားသော ကွန်ပျူတာ account များ (မူလအားဖြင့် domain user မည်သူမဆို ဆယ်ခုအထိ ထည့်နိုင်သည်)။
2. Privileged group များ (Domain Admins၊ Enterprise Admins၊ Administrators၊ Backup Operators၊ DnsAdmins နှင့်
   ထိုကဲ့သို့သော group များ) ၏ membership အချိန်များကို `MemberOfAddedTime` နှင့် `RemovedFrom` column များ
   နှစ်မျိုးစလုံးတွင် ဖတ်ပါ- ခဏတာသာ ရှိခဲ့သော membership သည် ဖယ်ရှားထားသော value တစ်ခုကိုသာ ချန်ထားခဲ့သည်။
3. Delegation ကို စစ်ဆေးပါ- domain controller များ မဟုတ်သည့် account များပေါ်ရှိ `unconstrained`၊
   `protocol_transition` နှင့် ကွန်ပျူတာများပေါ်ရှိ `AllowedToActOnBehalfOf` (ကျူးကျော်သူသည် ကွန်ပျူတာကို
   ထိန်းချုပ်ရယူရန် ၎င်းကို သတ်မှတ်နိုင်သည်)။
4. `ServicePrincipalNames` ပါသော user account များ (Kerberoasting ပစ်မှတ်များ)၊ `dont_require_preauth`
   (AS-REP roasting)၊ `password_not_required` နှင့် `dont_expire_password` တို့ကို စစ်ဆေးပါ။
5. Domain controller များ၏ database များအကြား `LastLogon` ကို နှိုင်းယှဉ်ပြီး logon များကို ၎င်းတို့၏ Security
   event log များ (4624၊ 4768 နှင့် 4769) ဖြင့် အတည်ပြုပါ။
6. Account ပြောင်းလဲမှုများကို domain controller များပေါ်ရှိ event 4720၊ 4726၊ 4728၊ 4732၊ 4756 နှင့် 4738 တို့နှင့်
   လည်းကောင်း၊ တစ်ချိန်တည်းတွင် ပြုလုပ်ခဲ့သော မူဝါဒ ပြောင်းလဲမှုများအတွက်
   [Active Directory ရှိ Group Policy](group-policy-ad.md) နှင့်လည်းကောင်း ဆက်စပ်စစ်ဆေးပါ။

## စမ်းသပ်ထားသော ဗားရှင်းများ { #tested-versions }

စမ်းသပ်မှုများတွင် အများသုံး database နှစ်ခု ပါဝင်သည်- DFIR Artifact Museum ၏ Windows Server 2012 R2 domain
controller (dirty ဖြစ်ပြီး ၎င်း၏ transaction log ပါသည်) နှင့် dissect.database ၏ test များမှ GOAD lab domain
controller (Windows Server 2019၊ child domain ၏ တစ်စိတ်တစ်ပိုင်း မိတ္တူပါသော global catalog၊ trust သုံးခု၊
ဖျက်ထားသော object များနှင့် ဖယ်ရှားထားသော group membership တစ်ခု)။ ၎င်းတို့နှစ်ခုလုံးနှင့် dissect.database ၏
`large` နှင့် `fve` နမူနာများ (နောက်ထပ် principal 41,439 ခု) ရှိ principal တိုင်း၏ column တိုင်းသည်
dissect.database ဖြင့် သီးခြားလွတ်လပ်စွာ ဖတ်ရှုမှုနှင့် ကိုက်ညီပြီး impacket ၏ ESE reader က `link_table` ၏ row
များကို ထပ်မံ တိုက်စစ်သည်။ AD LDS database တစ်ခုနှင့် ပျက်စီးနေသော မိတ္တူများကိုလည်း စမ်းသပ်ထားသည်။
[Parser မှန်ကန်မှု စစ်ဆေးခြင်း](../resources/validation.md#active-directory-accounts) ကို ကြည့်ပါ။

Constrained သို့မဟုတ် resource-based delegation၊ group managed service account သို့မဟုတ် သက်တမ်းကုန်ရက် ပါသော
account ပါဝင်သည့် အများသုံး database မရှိပါ။ Unit test များက ၎င်းတို့ကို synthetic value များဖြင့် စစ်ဆေးသည်။

## နောက်ထပ် အသေးစိတ်များ { #further-details }

- [Active Directory ရှိ Group Policy](group-policy-ad.md)- တူညီသော database ထဲရှိ GPO များ
- [ESE မှတ်တမ်း ပြန်လည်ဖွင့်ခြင်း](../commands/ese-recover.md)- transaction log များကို ရှာဖွေပြီး replay လုပ်ပုံ
- [SAM စက်တွင်းအကောင့်များ](sam.md)- member server များနှင့် workstation များ၏ စက်တွင်း account များ
- [Microsoft: User-Account-Control attribute](https://learn.microsoft.com/en-us/windows/win32/adschema/a-useraccountcontrol)
- [Microsoft: \[MS-ADTS\] Active Directory Technical Specification](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-adts/d2435927-0999-4c62-8c6d-13ba31a52e1a)
- [Microsoft: \[MS-DRSR\] VALUE_META_DATA_EXT_V1](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-drsr/5c5dbe7f-a9d6-4f8b-ac41-5cfb5b0bb2a5)
- [Microsoft: Active Directory Recycle Bin](https://learn.microsoft.com/en-us/windows-server/identity/ad-ds/get-started/adac/active-directory-recycle-bin)
- [dissect.database](https://github.com/fox-it/dissect.database)
