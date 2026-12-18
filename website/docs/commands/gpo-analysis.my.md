# Group Policy ခွဲခြမ်းစိတ်ဖြာခြင်း { #group-policy-analysis }

Domain တစ်ခုကို ထိန်းချုပ်ထားသော တိုက်ခိုက်သူများသည် ကွန်ပျူတာတိုင်းထံ တစ်ပြိုင်နက် ရောက်ရှိရန် Group Policy ကို
မကြာခဏ အသုံးပြုကြသည်- GPO တစ်ခုထဲရှိ immediate scheduled task၊ startup script သို့မဟုတ် local administrator
အသစ်သည် ထို GPO သက်ရောက်သော ကွန်ပျူတာတိုင်းပေါ်တွင် နောက်တစ်ကြိမ် policy refresh ပြုလုပ်ချိန်၌ run သည်။
`juntei gpo-analysis` သည် domain controller ၏ `ntds.dit` မှ Group Policy ကို offline ပြန်လည်တည်ဆောက်ပြီး SYSVOL
နှင့် စုဆောင်းထားသော ကွန်ပျူတာများ ရှိပါက ၎င်းတို့ကိုပါ အသုံးပြု၍ အောက်ပါ မေးခွန်းများကို ဖြေဆိုသည်-

- မည်သည့် GPO များ ရှိသနည်း၊ မည်သည်တို့ ပြောင်းလဲခဲ့သနည်း၊ setting တစ်ခုစီကို မည်သည့်အချိန်တွင် မည်သည့် domain
  controller ပေါ်၌ ပြောင်းလဲခဲ့သနည်း၊
- ၎င်းတို့က မည်သည်ကို ပြုလုပ်သနည်း (scheduled task များ၊ script များ၊ local group များ၊ service များ၊ registry
  value များ၊ user right များ)၊
- ၎င်းတို့ကို မည်သည့်နေရာတွင် link လုပ်ထားသနည်း၊ မည်သူက edit လုပ်နိုင်သနည်း၊
- ၎င်းတို့ မည်သူ့အပေါ် သက်ရောက်သနည်း၊ စုဆောင်းထားသော ကွန်ပျူတာတစ်လုံးစီက မည်သည်ကို apply လုပ်ခဲ့သည်ဟု
  ဖော်ပြသနည်း၊
- source တစ်ခုတွင် ရှိပြီး အခြား source တွင် မရှိသည့်အရာ (SYSVOL တွင်သာ ရှိသော GPO၊ မရှိသော GPO သို့ ညွှန်သော
  link၊ dirty database ၏ transaction log များတွင်သာ ရှိသော GPO)။

[Group Policy လမ်းညွှန်](../artifacts/group-policy-ad.md) တွင် အထောက်အထား၊ table တိုင်းနှင့် တန်ဖိုးတစ်ခုစီကို မည်မျှ
ယုံကြည်နိုင်သည်ကို ရှင်းပြထားသည်။

## အသုံးပြုပုံ { #usage }

```text
Version: 1.3.1 (IIS Armageddon Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei gpo-analysis -f <NTDS.DIT> -o <DIR> [OPTIONS]

Input:
  -d, --directory <DIR>  Evidence directory: its ntds.dit databases, SYSVOL and collected computers are used
  -f, --file <FILE>      File path to one ntds.dit (the transaction logs beside it are searched as well)
      --sysvol <DIR>     SYSVOL: a Policies folder, the SYSVOL folder or a collection holding it
      --hosts <DIR>      Collected computers whose registry and Group Policy cache confirm what applied
      --no-log-replay    Read ntds.dit without replaying logs. Still search the logs for GPO GUIDs

Output:
  -o, --output <DIR>        Directory to save the tables in
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl
  -C, --clobber             Overwrite files when saving
      --affected-limit <N>  Save at most this many Affected rows per GPO (the counts in GPOs stay complete)
      --no-affected         Leave out the Affected table (the counts in GPOs stay complete)

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

## ဥပမာများ { #examples }

```bash
# A domain controller's database alone
juntei gpo-analysis -f DC01/C/Windows/NTDS/ntds.dit -o gpo

# With SYSVOL and the collected computers
juntei gpo-analysis -f DC01/C/Windows/NTDS/ntds.dit --sysvol DC01/C/Windows/SYSVOL --hosts collection/ -o gpo

# A collection: the databases, SYSVOL and the computers are found in it
juntei gpo-analysis -d collection/ -o gpo -t jsonl

# A large domain: keep every count, save at most 1,000 Affected rows per GPO
juntei gpo-analysis -f ntds.dit -o gpo --affected-limit 1000
```

## Input များ { #inputs }

- `-f` သည် `ntds.dit` ဖိုင်တစ်ခုကို ဖတ်ပြီး သက်ဆိုင်ရာ လုပ်ဆောင်ချက်မှတ်တမ်းများနှင့် စစ်ဆေးမှတ်ကို ရှာသည်။
- `-d` သည် directory အောက်ရှိ `ntds.dit` တိုင်း (database များစွာ ရှိပါက database တစ်ခုလျှင် output subfolder
  တစ်ခုစီ)၊ SYSVOL ၏ GPO ဖိုင်တွဲများ (`Policies\{GUID}`၊ `SYSVOL_DFSR` အောက်တွင်လည်း) နှင့် စုဆောင်းထားသော
  ကွန်ပျူတာတိုင်းကို ဖတ်သည်။ ၎င်းတို့ကို `auto-parse` ရှာဖွေသည့်နည်းအတိုင်း ရှာဖွေသည်။
- `--sysvol` သည် SYSVOL အခြားနေရာတွင် ရှိသည့်အခါ ၎င်းကို သတ်မှတ်ပေးသည်- `Policies` ဖိုင်တွဲ၊ `SYSVOL` ဖိုင်တွဲ
  သို့မဟုတ် ၎င်းပါဝင်သော collection တစ်ခု။ DFS Replication ၏ private ဖိုင်တွဲများ (`DfsrPrivate`) ရှိ
  မိတ္တူများကိုလည်း ဖတ်ပြီး ထိုသို့ label တပ်ထားသည်။
- `--hosts` သည် ကွန်ပျူတာများ၏ collection ကို သတ်မှတ်ပေးသည်။ Juntei သည် ကွန်ပျူတာတစ်လုံးစီ၏ `SOFTWARE` hive၊
  ၎င်း၏ အသုံးပြုသူများ၏ `NTUSER.DAT`၊ ၎င်း၏ Group Policy cache နှင့် ၎င်း၏ local policy (`System32\GroupPolicy`)
  တို့ကို ဖတ်ပြီး hive များ၏ transaction log များကို replay လုပ်သည်။

`ntds.dit` နှင့် SYSVOL သည် မတူညီသော drive များပေါ်တွင် ရှိနေလျှင်လည်း `auto-parse` သည် `Netlogon\Parameters\SysVol` တွင် မှတ်တမ်းတင်ထားသော SYSVOL လမ်းကြောင်းကို အသုံးပြုသည်။ Domain controller ၏ volume များ ပါဝင်သော ဖိုင်တွဲကို ရွေးပါ။ `gpo-analysis -d` သည် အခြားမိတ္တူများကို `Files` နှင့် `Settings` တွင် ဖော်ပြပြီး နှိုင်းယှဉ်မှုမှ ဖယ်ထားသည့် အကြောင်းရင်းကို `Problems` တွင် ရှင်းပြသည်။ သတ်မှတ်ထားသော အတွဲကို နှိုင်းယှဉ်ရန် `-f` နှင့် `--sysvol` ကို တွဲသုံးပါ။

မူဝါဒဖိုင်များနှင့် ကွန်ပျူတာများ၏ Group Policy အခြေအနေကို `parse-file group-policy` နှင့်
`parse-registry group-policy` ၏ parser များဖြင့် ဖတ်သည်-
[အုပ်စုမူဝါဒဖိုင်များနှင့် Registry ရှိ အုပ်စုမူဝါဒ အခြေအနေ လမ်းညွှန်](../artifacts/group-policy.md) ကို ကြည့်ပါ။

မည်သည့်အရာကိုမျှ decrypt မလုပ်ပါ- password hash များနှင့် database ၏ encryption key ကို ဘယ်တော့မျှ မဖတ်ဘဲ
Group Policy Preferences ၏ `cpassword` ကို ၎င်း၏ တန်ဖိုး မပါဘဲ ရှိနေကြောင်းသာ အစီရင်ခံသည်။ Input များကို
ဖတ်ရုံသာ ဖတ်ပြီး output directory သည် ၎င်းတို့၏ အပြင်ဘက်တွင် ရှိရမည်။

## Output table များ { #output-tables }

Run တိုင်းသည် table တစ်ခု ဗလာ ဖြစ်နေသည့်တိုင် တူညီသော table 13 ခုကို `GPO-<Table>.csv` (သို့မဟုတ် `.json`
သို့မဟုတ် `.jsonl`) အဖြစ် ရေးသည် (တောင်းဆိုပါက Affected table ကိုသာ ချန်လှပ်နိုင်သည်)-

| Table | Row တစ်ခုလျှင် |
|---|---|
| `GPOs` | GPO: status၊ version များ၊ extension များ၊ WMI filter၊ owner၊ အရေးကြီးသော attribute တစ်ခုစီ၏ နောက်ဆုံး ပြောင်းလဲချိန်များ၊ link များ၊ ၎င်း သက်ရောက်သော account အရေအတွက်များ၊ SYSVOL နှင့် host နှိုင်းယှဉ်ချက်များ၊ tag များ |
| `Links` | domain၊ OU သို့မဟုတ် site ပေါ်ရှိ `gPLink` entry: link order၊ enabled၊ enforced၊ block inheritance၊ client က ၎င်းကို apply လုပ်သလားနှင့် container ၏ link များ နောက်ဆုံး ပြောင်းလဲခဲ့သည့်အချိန် |
| `Permissions` | GPO ၏ DACL entry နှင့် ၎င်း၏ owner: Apply Group Policy၊ Read၊ GPO ကို edit လုပ်နိုင်သော right များနှင့် default မဟုတ်သော editor များ |
| `WMIFilters` | WMI filter: အမည်၊ author၊ query များ၊ အချိန်များ၊ ၎င်းကို အသုံးပြုသော GPO များ |
| `Affected` | GPO ၏ အပိုင်း (computer သို့မဟုတ် user) နှင့် ၎င်း သက်ရောက်သော (သို့မဟုတ် deny entry က ဖယ်ထုတ်ထားသော) user သို့မဟုတ် computer၊ link၊ ၎င်းကို ခွင့်ပြုပေးသော group chain၊ WMI filter ခန့်မှန်းချက်နှင့် host ၏ အတည်ပြုချက်တို့နှင့်အတူ |
| `Changes` | replication metadata မှ GPO၊ link လုပ်ထားသော container (`gPLink`၊ `gPOptions`) သို့မဟုတ် WMI filter ၏ attribute: ၎င်း နောက်ဆုံး ပြောင်းလဲခဲ့သည့်အချိန်၊ ၎င်း၏ version နှင့် originating domain controller |
| `Settings` | SYSVOL ၏ GPO ဖိုင်တွဲ၊ ကွန်ပျူတာ၏ Group Policy cache သို့မဟုတ် local policy အတွက် `parse-file group-policy` ၏ record၊ GPO ၏ အမည်နှင့် tag များနှင့်အတူ |
| `Files` | ထိုဖိုင်တွဲများရှိ ဖိုင်၊ ၎င်း၏ size၊ တွေ့ရှိသည့်အတိုင်း အချိန်များနှင့် SHA-256 တို့နှင့်အတူ |
| `AppliedOnHosts` | စုဆောင်းထားသော ကွန်ပျူတာက ကွန်ပျူတာအတွက် သို့မဟုတ် user အတွက် applied သို့မဟုတ် denied ဟု စာရင်းပြုစုထားသော GPO |
| `Orphans` | source တစ်ခုတွင် တွေ့ရှိပြီး အခြား source တွင် မရှိသော GPO GUID |
| `TransactionLogs` | database ဘေးရှိ transaction log set ၏ ဖိုင် |
| `TransactionLogHits` | transaction log တစ်ခုတွင် တွေ့ရှိသော GPO GUID |
| `Problems` | ကြုံတွေ့ခဲ့သော ပြဿနာ: database ၏ state၊ ပျောက်နေသော log များ၊ ပျက်စီးနေသော record များ၊ ဖတ်၍မရသော ဖိုင်များ |

## စုံစမ်းစစ်ဆေးမှု လုပ်ငန်းစဉ် { #investigation-workflow }

1. `GPO-Problems` ကို ဦးစွာ ဖတ်ပါ။ Dirty shutdown state ရှိ database တွင် ၎င်း၏ နောက်ဆုံး ပြောင်းလဲမှုများ
   မပါဝင်နိုင်ပါ- [Dirty database](#a-dirty-database) ကို ကြည့်ပါ။
2. `GPOs` တွင် GPO အသစ်များနှင့် မကြာသေးမီက ပြောင်းလဲခဲ့သော GPO များကို ရှာရန် `Created`၊ `Changed` နှင့်
   `*Changed` column များအလိုက် sort လုပ်ပါ။ `Tags` ကို ဖတ်ပါ- `VersionMismatch`၊ `UnexpectedEditor`၊
   `UnregisteredExtension`၊ `VersionZeroWithSettings`၊ `InTransactionLog` နှင့် `NoSysvolFolder` တို့ကို
   စစ်ဆေးသင့်သည်။
3. `Changes` တွင် အရေးကြီးသော attribute များ (container ၏ `gPLink`၊ `versionNumber`၊
   `nTSecurityDescriptor`၊ `gPCMachineExtensionNames`) ကို ပြောင်းလဲမှုတစ်ခုစီ ပြုလုပ်ခဲ့သော domain controller
   နှင့်အတူ လိုက်ကြည့်ပါ။
4. `Permissions` တွင် `UnexpectedEditor` row များကို ရှာပါ- GPO ကို edit လုပ်နိုင်သော်လည်း default editor
   မဟုတ်သော account များ။
5. `Settings` တွင် `ImmediateTask`၊ `ScheduledTask`၊ `Script`၊
   `LocalAdminChange`၊ `cpassword`၊ `UserRight`၊ `Autostart` နှင့် `DefenderPolicy` tag များဖြင့် filter လုပ်ပြီး
   `Changed` ကို `Changes` ရှိ အချိန်များနှင့် နှိုင်းယှဉ်ပါ။
6. `Orphans` နှင့် `TransactionLogHits` တွင် SYSVOL၊ ကွန်ပျူတာတစ်လုံး သို့မဟုတ် transaction log များကသာ သိသော
   GPO များကို ရှာပါ။
7. `Affected` တွင် GPO တစ်ခု မည်သူ့အပေါ် သက်ရောက်သည်ကို ကြည့်ပြီး `HostEvidence` နှင့်
   `AppliedOnHosts` ဖြင့်လည်းကောင်း၊ ကွန်ပျူတာများ၏ Group Policy event log များဖြင့်လည်းကောင်း
   ([Hayabusa](https://github.com/Yamato-Security/hayabusa) ဖြင့် ခွဲခြမ်းစိတ်ဖြာ၍) အတည်ပြုပါ။
8. GPO ဖန်တီးခြင်း၊ link ပြောင်းလဲမှုများနှင့် preference ပြောင်းလဲမှုများကို အခြား အထောက်အထားများကြားတွင်
   နေရာချရန် [စူပါအချိန်လိုင်း](super-timeline.md) တစ်ခု တည်ဆောက်ပါ။

## အဓိပ္ပာယ်ဖွင့်ဆိုမှု ကန့်သတ်ချက်များ { #interpretation-limits }

- Group membership၊ account state နှင့် link များသည် GPO ကို apply လုပ်ခဲ့သည့်အချိန်က အခြေအနေ မဟုတ်ဘဲ database
  မိတ္တူ ကူးယူခဲ့သည့်အချိန်က အခြေအနေ ဖြစ်သည်။
- Replication metadata သည် attribute တစ်ခုစီ၏ နောက်ဆုံး ပြောင်းလဲမှုကိုသာ ၎င်း၏ version (ပြောင်းလဲခဲ့သည့်
  အကြိမ်အရေအတွက်) နှင့်အတူ ပေးသည်။
- ကွန်ပျူတာများ၏ site များကို domain partition တွင် မှတ်တမ်းမတင်ထားပါ- site link များကို စာရင်းပြုစုသော်လည်း
  resolve မလုပ်သဖြင့် site သို့ link လုပ်ထားသော GPO တွင် `Affected` row များ မရှိပါ။
- Loopback processing ကို resolve မလုပ်ပါ။ Loopback setting ကို `Settings` တွင် `Loopback` tag တပ်ထားသည်။
- WMI filter များကို `Win32_OperatingSystem` နှင့် `Win32_ComputerSystem` ပေါ်ရှိ ရိုးရှင်းသော query များအတွက်သာ
  computer object မှ ခန့်မှန်းသည်။ ရလဒ်က ထိုသို့ ဖော်ပြပြီး user များသည် `Unknown` ကို ရရှိသည်။ `Fail`
  ခန့်မှန်းချက်ရှိသော row ကို ဆက်ထားသည်။
- Security filtering သည် account၊ ၎င်း၏ group များ (nested၊ primary group)၊ Everyone၊ Authenticated Users နှင့်
  domain controller များအတွက် ENTERPRISE DOMAIN CONTROLLERS နှင့် domain ၏ BUILTIN group များကို model လုပ်သည်။
  Logon-session SID များ (INTERACTIVE၊ NETWORK၊ This Organization) ကို model မလုပ်ပါ။
- Client များသည် ပုံမှန်အားဖြင့် GPO ၏ AD extension list များတွင် အမည်ပါသော client-side extension များကိုသာ
  process လုပ်သည်။ SYSVOL တွင် စာရင်းမဝင်သော extension အတွက် setting များ ပါဝင်သော GPO သည် ဘယ်တော့မျှ run
  ခဲ့ခြင်း မရှိနိုင်ပါ။ Host အထောက်အထားနှင့် Group Policy event log များက ဆုံးဖြတ်သည်။
- Global catalog ဖြစ်သော domain controller သည် forest ၏ အခြား domain များ၏ read-only မိတ္တူများကိုလည်း partial
  attribute set ၏ attribute များဖြင့်သာ သိမ်းထားသည်။ ၎င်းတို့၏ GPO များ၊ container များနှင့် link များကို
  `PartialReplica` သတ်မှတ်၍ စာရင်းပြုစုသော်လည်း SYSVOL သို့မဟုတ် ကွန်ပျူတာများနှင့် နှိုင်းယှဉ်ခြင်း မပြုပါ။
  ၎င်းတို့၏ user များနှင့် ကွန်ပျူတာများကိုလည်း resolve မလုပ်ပါ။ Domain တစ်ခုစီကို ၎င်း၏ ကိုယ်ပိုင် domain
  controller တစ်ခု၏ database ဖြင့် ခွဲခြမ်းစိတ်ဖြာပါ။
- Domain တိုင်းတွင် ကိုယ်ပိုင် Default Domain Policy နှင့် Default Domain Controllers Policy ရှိပြီး ၎င်းတို့၏ GUID
  များသည် domain တိုင်းတွင် တူညီသဖြင့် GPO folder များနှင့် ကွန်ပျူတာများ၏ entry များကို domain နှင့် GUID
  ဖြင့် ကိုက်ညီမှု စစ်ဆေးသည်။ `SYSVOL\domain\Policies` ကို domain controller ၏ ကိုယ်ပိုင် domain အဖြစ် ယူဆသည်။
  `SYSVOL\<domain>\Policies` နှင့် cache ၏ `sysvol\<domain>\Policies` တို့သည် domain ကို အမည်ဖော်ပြသည်။
  ကွန်ပျူတာ၏ entry သည် ၎င်း၏ domain ကို GPO ၏ `DSPath`၊ ၎င်း၏ SYSVOL path သို့မဟုတ် ၎င်း၏ link မှ ယူပြီး
  မရှိပါက ကွန်ပျူတာ၏ ကိုယ်ပိုင် DN မှ ယူသည်။ Database က အပြည့်အစုံ မသိမ်းထားသော domain များအတွက် entry များကို
  `AppliedOnHosts` တွင် `Other domain (not analyzed)` အဖြစ် စာရင်းပြုစုသည်။ ၎င်းတို့ကို ရေတွက်ခြင်း မပြုဘဲ
  orphan များလည်း မဟုတ်ပါ။

## Dirty database { #a-dirty-database }

နောက်ဆုံး Group Policy ပြောင်းလဲမှုများသည် မှတ်တမ်းများတွင်သာ ရှိနိုင်သည်။ Juntei သည် domain controller ၏ registry (`NTDS\Parameters`) တွင် ဖော်ပြထားသော ဖိုင်တွဲများကို အရင်စစ်ပြီးနောက် `ntds.dit` ရှိသည့် ဖိုင်တွဲ (အများအားဖြင့် `Windows\NTDS`) ကို စစ်သည်။ သက်ဆိုင်ရာ registry ဆက်တင် မတွေ့ပါက `Windows\Logs` ကိုလည်း စစ်နိုင်သည်။ မူရင်းသက်သေကို မပြောင်းလဲဘဲ မမ်မိုရီထဲတွင် ပြန်လည်လုပ်ဆောင်သည်။ ဘေးကင်းစွာ ပြန်လည်လုပ်ဆောင်နိုင်ခြင်းမရှိလျှင် သို့မဟုတ် `--no-log-replay` ကိုသုံးလျှင် မူရင်းစာမျက်နှာများကို ဖတ်သည်။ မှတ်တမ်းများတွင် GPO ၏ GUID များကိုလည်း ဆက်ရှာသည်။ GUID တစ်ခုတွေ့ရုံဖြင့် လုပ်ဆောင်ချက်ကို အတည်ပြုခဲ့ကြောင်း မသက်သေပြနိုင်ပါ။

Consistent ဖြစ်သော မိတ္တူကို ရရှိရန် ဖိုင်တွဲတစ်ခုလုံး၏ မိတ္တူကို Windows ကွန်ပျူတာတစ်လုံးပေါ်တွင် recover
လုပ်ပါ။ ၎င်းကို မူရင်း အထောက်အထားပေါ်တွင် ဘယ်တော့မျှ မ run ပါနှင့်-

```bat
:: a copy of the NTDS folder: ntds.dit, every edb*.log and edb.chk
esentutl /mh C:\Case\NTDS\ntds.dit
esentutl /r edb /l C:\Case\NTDS /s C:\Case\NTDS /d C:\Case\NTDS
esentutl /mh C:\Case\NTDS\ntds.dit
```

ဒုတိယ header dump တွင် `State: Clean Shutdown` ဟု ဖော်ပြရမည်။ ထို့နောက် recover လုပ်ထားသော မိတ္တူပေါ်တွင်
`gpo-analysis` ကို run ပါ။ Log များကို မစုဆောင်းခဲ့ပါက ၎င်းတို့တွင်သာ ရှိခဲ့သော ပြောင်းလဲမှုများကို ဤနည်းလမ်းဖြင့်
ပြန်မရနိုင်တော့ပါ။

## auto-parse နှင့် super-timeline တွင် { #in-auto-parse-and-super-timeline }

[`auto-parse`](auto-parse.md) သည် `ntds.dit` ပါဝင်သော စုဆောင်းထားသည့် ကွန်ပျူတာတိုင်းပေါ်တွင် `--hosts` ကို
အထောက်အထား တစ်ခုလုံးသို့ သတ်မှတ်၍ `gpo-analysis` ကို run သဖြင့် စုဆောင်းထားသော ကွန်ပျူတာတိုင်းက မည်သည်ကို
apply လုပ်ခဲ့သည်ကို အတည်ပြုသည်။ Table များသည် `LateralMovement` တွင် `GPO-<Table>.csv` အဖြစ် (JSON ကို
`LateralMovement/GPO/` တွင်) `GPO-logs.txt` နှင့်အတူ ရှိသည်။ [`super-timeline`](super-timeline.md) သည် GPO နှင့်
WMI filter ဖန်တီးခြင်းနှင့် ပြောင်းလဲခြင်းနှင့် attribute တစ်ခုစီ၏ နောက်ဆုံး ပြောင်းလဲမှုတို့ကို label တပ်သည်။
Preference ပြင်ဆင်မှုများနှင့် ကွန်ပျူတာတစ်လုံးစီ၏ Group Policy processing တို့သည် `auto-parse` က ကွန်ပျူတာတိုင်းအတွက်
ထပ်မံ parse လုပ်သော အုပ်စုမူဝါဒဖိုင်များနှင့် Registry ရှိ အုပ်စုမူဝါဒ အခြေအနေမှ လာသည်။
