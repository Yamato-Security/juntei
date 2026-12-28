# DPAPI credential များနှင့် key များ { #dpapi-credentials-and-keys }

## DPAPI က ကာကွယ်သည့်အရာ { #what-dpapi-protects }

Data Protection API (DPAPI) သည် Windows နှင့် ပရိုဂရမ်များစွာက secret များကို disk ပေါ်တွင် သိမ်းဆည်းသည့် နည်းလမ်း ဖြစ်သည်- Credential Manager နှင့် vault ထဲတွင် သိမ်းထားသော password များ၊ Wi-Fi key များ၊ scheduled task password များနှင့် Chromium ဘရောက်ဇာက ၎င်း၏ သိမ်းထားသော password များနှင့် cookie များကို encrypt လုပ်ရာတွင် သုံးသော key။ Secret တစ်ခုစီသည် master key တစ်ခုဖြင့် encrypt လုပ်ထားသော DPAPI "blob" တစ်ခု ဖြစ်ပြီး master key တစ်ခုစီကို ၎င်း၏ ပိုင်ရှင်တွင်သာ ရှိသည့် အရာဖြင့် encrypt လုပ်၍ သိမ်းထားသည်- အသုံးပြုသူ၏ password၊ သို့မဟုတ် ကွန်ပျူတာ၏ ကိုယ်ပိုင် secret များအတွက် `DPAPI_SYSTEM` LSA secret။

`juntei parse-dpapi` သည် ဤဖိုင်များကို အတူတကွ ဖတ်သည်။ Blob တစ်ခုသည် ၎င်းက အမည်ဖော်ပြထားသော master key မပါလျှင် အဓိပ္ပာယ် သိပ်မရှိသောကြောင့် ဖြစ်သည်-

- **မည်သည့် key မျှ မပါလျှင်** စာသားအတိုင်း (encrypt မလုပ်ဘဲ) သိမ်းထားသည့်အရာများကို ဖော်ပြသည်- master key တစ်ခုစီ၏ version၊ algorithm များ၊ round များနှင့် section များ၊ ၎င်းသည် preferred key ဟုတ်/မဟုတ် (၎င်း၏ သက်တမ်းကုန်ချိန်နှင့်အတူ)၊ CREDHIST entry တစ်ခုစီ၏ algorithm များ၊ vault credential တစ်ခုစီ၏ schema၊ friendly name နှင့် နောက်ဆုံးရေးသားချိန်၊ Wi-Fi profile တစ်ခုစီ၏ ကွန်ရက်အမည်နှင့် လုံခြုံရေး၊ ဘရောက်ဇာတစ်ခုစီ၏ key အမျိုးအစားနှင့် ကာကွယ်ထားသော item တိုင်းအတွက် ၎င်းလိုအပ်သော master key နှင့် ထို key ၏ ပိုင်ရှင်။
- **Password၊ NT hash၊ domain backup key၊ master key သို့မဟုတ် `DPAPI_SYSTEM` ပါလျှင်** master key များကို ဖွင့်ပြီး password အဟောင်းများအောက်တွင် ပြုလုပ်ခဲ့သော key များဆီသို့ CREDHIST chain အတိုင်း လိုက်သွားကာ ကာကွယ်ထားသော item များကို ဖတ်သည်- credential တစ်ခုစီ၏ ပစ်မှတ်၊ အသုံးပြုသူအမည်၊ အမျိုးအစား၊ persistence နှင့် နောက်ဆုံးရေးသားချိန်၊ vault credential တစ်ခုစီ၏ ပစ်မှတ်နှင့် အသုံးပြုသူအမည်။
- **Secret များကိုယ်တိုင်** (password များ၊ Wi-Fi key များ၊ ဘရောက်ဇာ key များ၊ master key များ) ကို `--reveal` ပါမှသာ ရေးသည်။ ထိုသို့မဟုတ်လျှင် output တွင် secret တစ်ခုစီ၏ အရှည်ကိုသာ ပြသည်။ [Secret များနှင့် `--reveal`](#reveal) ကို ကြည့်ပါ။

<span class="evidence-strength">အကောင်းဆုံး ကောက်ချက်:</span> ဤအကောင့်သည် ဤပစ်မှတ်အတွက် ဤအသုံးပြုသူအမည်ဖြင့် credential တစ်ခုကို သိမ်းခဲ့ပြီး နောက်ဆုံး ဤအချိန်တွင် ရေးသားခဲ့သည်။ သို့မဟုတ် ကွန်ပျူတာသည် ဤ Wi-Fi ကွန်ရက်အတွက် key တစ်ခုကို သိမ်းခဲ့သည်။ သိမ်းထားသော credential သည် ထို profile တွင် တစ်စုံတစ်ယောက်က ၎င်းကို သိမ်းခဲ့ကြောင်းကိုသာ ပြသည်။ ၎င်းကို အသုံးပြုခဲ့ကြောင်း သို့မဟုတ် မည်သည့်အချိန်တွင် အသုံးပြုခဲ့ကြောင်းကို မပြပါ။

## ဖိုင်များနှင့် တစ်ခုစီက သက်သေပြသည့်အရာ { #files-and-what-each-proves }

| Record | ဖိုင် | သက်သေပြသည့်အရာ |
|---|---|---|
| `MasterKey` | `Protect\<SID>\<GUID>` | အကောင့်တွင် DPAPI key များ ရှိခဲ့ပြီး မည်သည့် key သည် မည်သည့်အချိန်အထိ preferred key ဖြစ်ခဲ့သည်။ Key ၏ algorithm များက ၎င်းကို ပြုလုပ်ခဲ့သော Windows မျိုးဆက်ကို ပြသည် (Windows 7 မှစ၍ SHA-512 နှင့် AES-256၊ ယင်းမတိုင်မီ SHA-1 HMAC နှင့် 3DES)။ `DomainKey` section ပါလျှင် domain အကောင့် ဖြစ်သည်။ `Preferred` ၏ သက်တမ်းကုန်ချိန်မှ ရက် 90 နုတ်လျှင် လက်ရှိ key ကို ပြုလုပ်ခဲ့သည့် ခန့်မှန်းအချိန် ဖြစ်သည်။ |
| `MasterKey` | `Preferred` | မည်သည့် master key သည် လက်ရှိ key ဖြစ်ပြီး Windows က key အသစ်ကို မည်သည့်အချိန်တွင် ပြုလုပ်မည်ကို ပြသည်။ ၎င်း၏ သက်တမ်းကုန်ချိန်ကို ထို key ၏ row တွင် ဖော်ပြသည်။ `-f` ဖြင့် ပေးလျှင် ၎င်းက အမည်ဖော်ပြသော key ကို တူညီသော ဖိုင်တွဲမှ ဖတ်သည်။ |
| `CredHist` | `Protect\CREDHIST` | အကောင့်၏ password ကို ပြောင်းလဲခဲ့သည်- ယခင် password တစ်ခုလျှင် entry တစ်ခု။ ဖွင့်လိုက်လျှင် entry တစ်ခုစီက ထို ယခင် password ၏ hash များကို ပေးပြီး ၎င်းတို့က ထို password ဖြင့် encrypt လုပ်ထားဆဲ master key များကို ဖွင့်ပေးသည်။ |
| `Credential` | `Microsoft\Credentials\<32 hex digits>` | Credential Manager entry တစ်ခု- သိမ်းထားသော Remote Desktop၊ network share နှင့် အခြား Windows credential များ (`cmdkey`၊ "Remember my credentials")၊ SYSTEM ၏ profile တွင်မူ အခြားအကောင့်အဖြစ် run ရန် သတ်မှတ်ထားသော scheduled task များ၏ password များ။ Key များ မပါလျှင် ၎င်း၏ master key နှင့် description ကိုသာ ဖတ်နိုင်သည်။ |
| `VaultPolicy` | `Vault\<GUID>\Policy.vpol` | Vault (`Web Credentials` သို့မဟုတ် `Windows Credentials`) နှင့် ၎င်း၏ key နှစ်ခုကို ဖွင့်ပေးသော master key။ |
| `VaultCredential` | `Vault\<GUID>\<GUID>.vcrd` | Vault entry တစ်ခု- Internet Explorer နှင့် legacy Edge ၏ web password များနှင့် app များက Windows `PasswordVault` ဖြင့် သိမ်းထားသော password များ။ ၎င်း၏ schema၊ friendly name နှင့် နောက်ဆုံးရေးသားချိန်ကို စာသားအတိုင်း သိမ်းထားသည်။ ပစ်မှတ်၊ အသုံးပြုသူအမည်နှင့် secret အတွက် vault ၏ key များ လိုအပ်သည်။ |
| `WifiProfile` | `Wlansvc\Profiles\Interfaces\<interface>\<profile>.xml` | ကွန်ပျူတာသည် ဤ wireless ကွန်ရက်ကို သိခဲ့သည်- ၎င်း၏ အမည်၊ authentication နှင့် encryption။ ၎င်း၏ key ကို SYSTEM ၏ machine key ဖြင့် ကာကွယ်ထားသည်။ |
| `BrowserKey` | `User Data\Local State` | Chromium ဘရောက်ဇာ (Chrome၊ Edge၊ Brave၊ Opera၊ Vivaldi နှင့် အခြား) တွင် ဤအသုံးပြုသူအတွက် profile တစ်ခု ရှိခဲ့ပြီး ဘရောက်ဇာက သိမ်းထားသော password များနှင့် cookie များကို encrypt လုပ်ရာတွင် သုံးသော key (`encrypted_key` နှင့် Chrome 127 မှစ၍ app-bound `app_bound_encrypted_key`)။ |

`parse-dpapi` သည် ဘရောက်ဇာများ၏ key များကိုသာ ဖတ်သည်။ ၎င်းသည် `Login Data` သို့မဟုတ် `Cookies` ကို decrypt မလုပ်ပါ။ [ဝဘ် ဘရောက်ဇာများ](browser.md) စာမျက်နှာက ၎င်းတို့၏ encrypt မလုပ်ထားသော field များကို ဖတ်သည်။

## တည်နေရာနှင့် စုဆောင်းခြင်း { #location-and-collection }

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

အသုံးပြုသူတစ်ဦး၏ `Protect` ဖိုင်တွဲတစ်ခုလုံးကို credential များနှင့် vault များနှင့်အတူ စုဆောင်းပါ- blob တစ်ခုကို ၎င်း၏ master key မပါဘဲ ဖွင့်၍မရဘဲ password အဟောင်းအောက်တွင် ပြုလုပ်ခဲ့သော master key အတွက် `CREDHIST` လိုအပ်သည်။ `Protect` ဖိုင်တွဲများကို ဝှက်ထားပြီး machine key များကို SYSTEM သာ ဖတ်နိုင်သည်။ Directory input သည် ဤဖိုင်များကို Windows က ထားသည့်နေရာအလိုက် မည်သည့်အဆင့်တွင်မဆို ရှာဖွေသောကြောင့် collection သို့မဟုတ် mount လုပ်ထားသော image ၏ ဖိုင်တွဲများကို ရှိသည့်အတိုင်း ပေးနိုင်သည်။ `DPAPI_SYSTEM` ကို ဖိုင်တွဲတစ်ခုတည်းရှိ `SYSTEM` hive နှင့် `SECURITY` hive မှ ဖတ်သည်၊ သို့မဟုတ် တွေ့ရှိသော တစ်ခုတည်းသော `SYSTEM` hive နှင့် တစ်ခုတည်းသော `SECURITY` hive မှ ဖတ်သည်။ ထို hive များ၏ transaction log များကို replay လုပ်သည်။ `-f` သည် မည်သည့်အမည်ရှိ ဖိုင်တစ်ခုကိုမဆို ၎င်း၏ အမည် သို့မဟုတ် အကြောင်းအရာဖြင့် မှတ်မိ၍ ဖတ်ပြီး `--master-keys <DIR>` သည် အခြားနေရာတွင် စုဆောင်းထားသော master key ဖိုင်တွဲတစ်ခုကို ထပ်ထည့်သည်။

## Key material { #key-material }

မည်သည့် key က မည်သည့်အရာကို ဖွင့်ပေးသနည်း-

| Key material | ဖွင့်ပေးသည့်အရာ |
|---|---|
| `--password [USER=]PASSWORD` | ထိုအသုံးပြုသူ၏ master key များ။ Local အကောင့်များသည် ၎င်းတို့ကို password ၏ SHA-1 ဖြင့် ကာကွယ်သည်။ Domain အကောင့်များသည် NT hash ဖြင့်၊ Windows 10 version 1607 မှစ၍ ၎င်းမှ ဆင်းသက်လာသော PBKDF2 key ဖြင့်လည်း ကာကွယ်သည်။ Juntei သည် ပုံစံ သုံးမျိုးလုံးကို စမ်းကြည့်သည်။ |
| `--ntlm-hash [USER=]HASH` | Domain အကောင့်တစ်ခု၏ master key များကို NT hash ပုံစံ နှစ်မျိုးလုံးဖြင့် ဖွင့်ပေးသည်။ Local အကောင့်၏ key များကို မဖွင့်ပေးပါ- ၎င်းတို့အတွက် password ကိုယ်တိုင် လိုအပ်သည်။ |
| `--pvk FILE` | Domain အသုံးပြုသူတိုင်း၏ master key များကို ၎င်းတို့၏ password များ မည်သို့ပင်ဖြစ်စေ master key ၏ `DomainKey` section မှတစ်ဆင့် ဖွင့်ပေးသည်။ ဖိုင်သည် domain ၏ DPAPI backup key ကို encrypt မလုပ်ထားသော `.pvk` ဖိုင် (RSA private key) အဖြစ် သိမ်းထားခြင်း ဖြစ်ပြီး အသုံးများသော tool များက ၎င်းကို export လုပ်သည့် format ဖြစ်သည်။ |
| `--dpapi-system HEX` | SYSTEM ၏ machine key နှင့် user key များနှင့် LOCAL SERVICE နှင့် NETWORK SERVICE ၏ key များ- Wi-Fi key များ၊ SYSTEM ၏ credential များ (scheduled task password များ) နှင့် app-bound ဘရောက်ဇာ key များ၏ SYSTEM အလွှာ။ ၎င်းကို SYSTEM ၏ `Protect` ဖိုင်တွဲ (`Windows\System32\Microsoft\Protect\S-1-5-18` နှင့် ၎င်း၏ `User` ဖိုင်တွဲ) နှင့် LOCAL SERVICE နှင့် NETWORK SERVICE profile များရှိ master key များ (collection ၏ မည်သည့် `Users` ဖိုင်တွဲ၏ ပြင်ပတွင်မဆို) နှင့် SID မသိရသော သို့မဟုတ် service တစ်ခု၏ SID ဖြစ်သော `-f` ဖြင့် ပေးထားသည့် master key တို့တွင်သာ စမ်းသည်။ Machine key ကို ဦးစွာ၊ ထို့နောက် user key ကို ပေးပါ (နှစ်ခုပေါင်း 40 byte၊ hexadecimal ဖြင့်။ `0x`၊ `:` နှင့် space များကို လျစ်လျူရှုပြီး version ပါသော 44 byte secret ကိုလည်း လက်ခံသည်)။ ဤ option မပါလျှင် `-d` တွေ့ရှိသော `SYSTEM` နှင့် `SECURITY` hive များမှ လက်ရှိနှင့် ယခင် value ကို ဖတ်သည်။ |
| `--master-key GUID:HEX` | ထို master key ဖြင့် ကာကွယ်ထားသော item များ။ 64 byte key သို့မဟုတ် ၎င်း၏ 20 byte SHA-1 အဖြစ် ပေးရသည် (ဥပမာ memory image မှ)။ Item တစ်ခုစီကို key ၏ signature နှင့် စစ်ဆေးသောကြောင့် မှားသော key သည် `Wrong password or key` ကို ပေးသည်။ Master key ၏ ကိုယ်ပိုင် row တွင် `GivenKey` ဟု ဖော်ပြပြီး key ကို ထပ်မဖော်ပြပါ။ |
| `CREDHIST` (`-d` ဖြင့် တွေ့ရှိသော) | လက်ရှိ password သို့မဟုတ် hash ဖြင့် ဖွင့်လိုက်လျှင် ၎င်း၏ နောက်ဆုံး entry က ယခင် password ၏ hash များကို ပေးသည်၊ ၎င်းတို့က နောက် entry ကို ဖွင့်ပေးသည်၊ စသည်ဖြင့် ဆက်သွားသည်။ ထို password များထဲမှ တစ်ခုခုဖြင့် encrypt လုပ်ထားဆဲ master key များလည်း ထို့နောက် ပွင့်သွားသည် (`KeySource` `CredHist`)။ |

Password သို့မဟုတ် hash ကို `USER=` ဖြင့် အသုံးပြုသူတစ်ဦးနှင့် ချိတ်သည်။ `USER` သည် profile ဖိုင်တွဲအမည် (ဥပမာ `--password analyst=...`) သို့မဟုတ် SID (ဥပမာ `--ntlm-hash S-1-5-21-...-1105=...`) ဖြစ်သည်။ `USER=` မပါသော value ကို အသုံးပြုသူတိုင်းအတွက် စမ်းကြည့်သည်။ Windows အသုံးပြုသူအမည်များတွင် `=` မပါနိုင်သောကြောင့် ပထမ `=` က အသုံးပြုသူအမည်ကို အဆုံးသတ်သည်။ `=` ပါသော password ကို အသုံးပြုသူတိုင်းအတွက် စမ်းရန် `*=PASSWORD` အဖြစ် ပေးပါ။ Option တစ်ခုစီကို ထပ်ခါ ပေးနိုင်သည်။ `Protect\<SID>` ဖိုင်တွဲ၏ ပြင်ပရှိ master key ကို SID အတွက် ပေးထားသော value များဖြင့်သာ စမ်းသည်- SID သည် key ၏ အစိတ်အပိုင်း ဖြစ်သောကြောင့် ဖြစ်သည်။

Windows သည် ရက် 90 တိုင်း master key အသစ်တစ်ခု ပြုလုပ်ပြီး အဟောင်းများကို ဆက်ထားသောကြောင့် blob အဟောင်းများကို ဆက်ဖွင့်နိုင်သည်။ အသုံးပြုသူက ၎င်း၏ password ကို ပြောင်းလဲသည့်အခါ Windows သည် ရှိပြီးသား master key များကို password အသစ်ဖြင့် ထပ်မံ encrypt လုပ်ပြီး password အဟောင်းကို CREDHIST သို့ ထည့်သည်။ ပြောင်းလဲမှု မတိုင်မီက master key ဖိုင် (ဥပမာ shadow copy သို့မဟုတ် ယခင် collection ထဲရှိ ဖိုင်) သည် password အဟောင်းအောက်တွင် ရှိနေဆဲဖြစ်ပြီး CREDHIST က ၎င်းကို ဖွင့်ပေးသည်။ Administrator က password ကို reset လုပ်သည့်အခါ password အဟောင်းကို CREDHIST သို့ မထည့်ပါ- Windows သည် ၎င်းကို မသိသောကြောင့် ဖြစ်သည်။ ၎င်းအောက်ရှိ key များကို password အဟောင်းကိုယ်တိုင် သို့မဟုတ် domain backup key ဖြင့်သာ ဖွင့်နိုင်သည်။

## Secret များနှင့် `--reveal` { #reveal }

`-o` အတွက် သက်သေဖိုင်များ သိမ်းထားသည့် ဖိုင်တွဲအပြင်ဘက်ရှိ ဝင်ရောက်ခွင့်ကန့်သတ်ထားသော ဖိုင်တွဲကို ရွေးပါ။ Juntei သည် အစီရင်ခံစာ သိမ်းမည့်နေရာအဖြစ် symbolic link ကို လက်မခံပါ။ `-C` ဖြင့် ဖိုင်အသစ်ကို အောင်မြင်စွာ ရေးပြီးမှသာ မူလအစီရင်ခံစာကို အစားထိုးပါသည်။ Linux နှင့် macOS တွင် မူလသတ်မှတ်ချက်အရ ပိုင်ရှင်သာ ဝင်ရောက်ခွင့်ရှိသည်။ Windows တွင် ဖိုင်တွဲ၏ ခွင့်ပြုချက်များကို စစ်ဆေးပါ။ စံအထွက်ကို လမ်းကြောင်းပြောင်းပါက ဖိုင်ဖန်တီးမှုကို shell က ထိန်းချုပ်ပါသည်။

`--reveal` မပါလျှင် output တွင် column များ တူညီသော်လည်း `Secret` နှင့် `SecretFormat` သည် ဗလာ ဖြစ်ပြီး `SecretLength` က secret ၏ အရှည်ကို byte ဖြင့် ပေးသည်။ Secret မှ ဆင်းသက်လာသော hash သို့မဟုတ် အခြား value တစ်ခုမျှ မရေးပါ။ `--reveal` ပါလျှင် Juntei သည် output တွင် decrypt လုပ်ထားသော password များနှင့် key များ ပါဝင်ကြောင်း တစ်ကြောင်းတည်းသော သတိပေးချက်ကို stderr တွင် ရိုက်ပြပြီး `Secret` တွင် အောက်ပါတို့ ပါဝင်သည်-

- credential သို့မဟုတ် vault credential ၏ secret- control character မပါသော မှန်ကန်သည့် စာသား ဖြစ်လျှင် စာသားအဖြစ်၊ မဟုတ်လျှင် hexadecimal ဖြင့် (`Hex`)။ Domain password များ (`CredentialType` `Domain password` နှင့် `Domain visible password`) နှင့် vault credential များကို UTF-16LE အဖြစ် ဖတ်သည် (`SecretFormat` `UTF-16LE`)။ အခြား credential များတွင် ၎င်းတို့ကို သိမ်းခဲ့သော ပရိုဂရမ် ရေးခဲ့သည့်အတိုင်း ပါဝင်သည်- Windows ၏ ကိုယ်ပိုင် tool များမှ UTF-16LE၊ Git credential helper များကဲ့သို့ အခြား ပရိုဂရမ်များမှ များသောအားဖြင့် UTF-8။ Juntei သည် ၎င်းတို့ကို မှန်ကန်သော UTF-8 စာသား ဖြစ်လျှင် UTF-8 အဖြစ်၊ မဟုတ်လျှင် UTF-16LE အဖြစ် ပြသည်။ Byte အချို့ကို နှစ်မျိုးလုံးဖြင့် စာသားအဖြစ် ဖတ်နိုင်သည် (UTF-16LE စာသား `東山` သည် UTF-8 စာသား `qgq\` ဖြစ်သည်)- ထိုအခါ secret ကို UTF-16LE စာသားအဖြစ်လည်း ဖတ်နိုင်ကြောင်း `Problems` က ဖော်ပြသည်။
- Wi-Fi key ကို profile တွင် ရေးထားသည့်အတိုင်း (passphrase ကို စာသားအဖြစ်၊ raw key ကို hexadecimal ဖြင့်)။
- hexadecimal ဖြင့်- master key များ (64 byte)၊ vault policy ၏ key နှစ်ခုကို တစ်ခုပြီးတစ်ခု၊ ဘရောက်ဇာ key များ (32 byte) နှင့် CREDHIST entry တစ်ခု၏ ယခင် password ၏ SHA-1 နှင့် ၎င်းနောက်မှ NT hash (36 byte)။

Command line တွင် ပေးထားသော password များ၊ hash များနှင့် key များကို output၊ log၊ `Problems` သို့မဟုတ် error message များတွင် ဘယ်တော့မှ မရေးပါ။ Value ပုံစံမမှန်သော option အတွက် value ကို မဟုတ်ဘဲ option ကိုသာ အမည်ဖော်ပြသည်။ သို့သော် ၎င်းတို့သည် shell ၏ history နှင့် ခွဲခြမ်းစိတ်ဖြာရာ ကွန်ပျူတာ၏ process log များတွင် ကျန်ရှိနေနိုင်သေးသည်။ Reveal လုပ်ထားသော output ကို ၎င်းထွက်လာသည့် အထောက်အထားကဲ့သို့ပင် ဂရုတစိုက် ထိန်းသိမ်းပါ။ `auto-parse` သည် ဘယ်တော့မှ reveal မလုပ်ဘဲ password များကိုလည်း လက်မခံပါ။

## ဥပဒေနှင့် ကျင့်ဝတ်နှင့်အညီ အသုံးပြုခြင်း { #legal-and-ethical-use }

Credential တစ်ခုကို decrypt လုပ်ရန် သင့်လက်ထဲတွင် အထောက်အထား ရှိနေသည့်တိုင် ဝရမ်း (warrant)၊ ပိုင်ရှင်၏ သဘောတူညီချက် သို့မဟုတ် သင့်အဖွဲ့အစည်း၏ မူဝါဒကဲ့သို့သော ဥပဒေဆိုင်ရာ လုပ်ပိုင်ခွင့် လိုအပ်နိုင်သည်။ သင့်အား အသုံးပြုခွင့် ပေးထားသော password များ၊ hash များနှင့် key များကိုသာ အသုံးပြုပါ၊ စုံစမ်းစစ်ဆေးမှုအတွက် လိုအပ်သည့်အရာကိုသာ ဖွင့်ပါ၊ reveal လုပ်လိုက်သည့်အရာကို အထောက်အထားအဖြစ် ကိုင်တွယ်ပါ။ ပြန်လည်ရရှိသော credential ကို system သို့မဟုတ် service တစ်ခုသို့ logon ဝင်ရန် ထင်ရှားစွာ ခွင့်ပြုထားခြင်း မရှိလျှင် မသုံးပါနှင့်။

## စိစစ်သူများ သတိပြုရန် { #analyst-cautions }

- **အချိန်များသည် ဖိုင်များ၏ အကြောင်းအရာမှသာ လာသည်။** Master key များနှင့် CREDHIST entry များတွင် အချိန် မပါဘဲ Credential Manager ဖိုင်၏ နောက်ဆုံးရေးသားချိန်သည် encrypt လုပ်ထားသော အပိုင်းထဲတွင် ရှိသောကြောင့် ဖိုင်ကို ဖွင့်မှသာ ပြသည်။ Vault credential ၏ နောက်ဆုံးရေးသားချိန်ကို စာသားအတိုင်း သိမ်းထားသည်။ File system အချိန်များကို ဘယ်တော့မှ မသုံးပါ။
- **Credential သည် logon မဟုတ်ပါ။** သိမ်းထားသော credential က profile တွင် ၎င်းကို သိမ်းခဲ့ကြောင်းကို သက်သေပြသည်။ ၎င်းကို အသုံးပြုခဲ့သည်ဟု မပြောမီ နှစ်ဘက်စလုံးရှိ logon event များ၊ RDP နှင့် SMB log များကို စစ်ဆေးပါ။
- **`Wrong password or key` တွင် အကြောင်းရင်း အမျိုးမျိုး ပါဝင်သည်-** မှားသော password၊ အခြားအကောင့်၏ password၊ NT hash ပေးထားသော local အကောင့်၊ ၎င်း၏ CREDHIST မပါဘဲ password အဟောင်းအောက်တွင် ပြုလုပ်ခဲ့သော key သို့မဟုတ် အခြားကွန်ပျူတာမှ master key။ `Master key missing` ဆိုသည်မှာ item က အမည်ဖော်ပြထားသော master key ကို မတွေ့ခဲ့ခြင်း ဖြစ်သည်- ပိုင်ရှင်၏ `Protect` ဖိုင်တွဲကို စုဆောင်းပါ သို့မဟုတ် ၎င်းကို `--master-keys` ဖြင့် ပေးပါ။
- **အသုံးပြုသူ** ကို profile ဖိုင်တွဲနှင့် တူညီသော profile ထဲရှိ `Protect\<SID>` ဖိုင်တွဲမှ ရယူသည် (`UserSource`)။ Master key ကို တွေ့ရှိခဲ့သော item သည် profile က အသုံးပြုသူကို မဖော်ပြလျှင် သို့မဟုတ် အခြားအသုံးပြုသူကို ဖော်ပြလျှင် ထို key ၏ ပိုင်ရှင်ကို ယူသည် (`Master key`)- SYSTEM ၏ key များဖြင့် ဖွင့်သော Wi-Fi key များ၊ သို့မဟုတ် SID နှစ်ခုအတွက် key များ ပါဝင်သော profile ဖိုင်တွဲထဲရှိ item များ။ CREDHIST entry တစ်ခုသည် ၎င်းပိုင်ဆိုင်သော SID ကို အမည်ဖော်ပြသည်။
- **App-bound ဘရောက်ဇာ key များ။** Chrome 127 နှင့် နောက်ပိုင်းသည် key ကို အလွှာသုံးထပ်ဖြင့် encrypt လုပ်သည်- flag တစ်ခုဖြင့် အမှတ်အသားပြုထားသော Chrome ၏ elevation service ၏ အဆင့်တစ်ခု၊ ထို့နောက် အသုံးပြုသူ၏ DPAPI key၊ ထို့နောက် SYSTEM ၏ user key။ Juntei သည် ၎င်းတို့ကို ပြောင်းပြန် အစီအစဉ်ဖြင့် ဖွင့်သည်။ flag `1` (AES-256-GCM) နှင့် `2` (ChaCha20-Poly1305) ကို ဖွင့်နိုင်သည်။ flag `3` သည် key ကို Windows ၏ CNG key storage မှ key တစ်ခုဖြင့် encrypt လုပ်ထားပြီး ထို storage ကို Juntei မဖတ်သောကြောင့် `Not supported` အဖြစ် အစီရင်ခံကာ flag ကို `Flags` တွင် ထည့်သည်။ flag အဆင့် မပါဘဲ သိမ်းထားသော key (32 byte) ကို ရှိသည့်အတိုင်း ဖတ်သည်။
- **ပျက်စီးမှု** ကို အစီရင်ခံသော်လည်း run ကို မရပ်ပါ- အဆုံးထိ မပါသော သို့မဟုတ် ပျက်စီးနေသော ဖိုင်သည် ဖတ်နိုင်ခဲ့သည့် အရာကို ထိန်းထားပြီး `Problems` က မည်သည့်အရာ မှားနေသည်ကို ဖော်ပြသည်။ ပျက်စီးနေသော CREDHIST entry သည် chain ကို ထို entry တွင် ရပ်စေသောကြောင့် ပိုဟောင်းသော password များဆီ မရောက်နိုင်ပါ။ PBKDF2 round 100,000 ထက် ပိုသော master key များနှင့် CREDHIST entry များကို မစမ်းပါ (Windows 10 နှင့် 11 သည် 8,000 ရေးသည်)။ ထို့ပြင် ထည့်သွင်းထားသော ဖိုင်များက run ကို မရပ်တန့်စေနိုင်ရန် PBKDF2 round 100,000,000 (တစ်မိနစ်ခန့်) ပြည့်ပြီးနောက် run သည် key များကို ဆက်မစမ်းတော့ပါ- နှစ်မျိုးလုံးကို `Not tried` အဖြစ် အစီရင်ခံသည်။ Run တစ်ခု ထိုကန့်သတ်ချက်သို့ ရောက်လျှင် password သို့မဟုတ် hash တစ်ခုစီကို ၎င်း၏ အသုံးပြုသူအတွက်သာ ပေးပါ (`USER=`) သို့မဟုတ် ဖိုင် နည်းနည်းကိုသာ parse လုပ်ပါ။

## Juntei ဖြင့် ခွဲခြမ်းစိတ်ဖြာခြင်း { #parse-with-juntei }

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

`-o` သို့မဟုတ် `-t` မပါလျှင် အနှစ်ချုပ်ကိုသာ ပြသည်- တွေ့ရှိခဲ့သော ဖိုင်များ၊ master key များ၊ hive များက ပေးခဲ့သော `DPAPI_SYSTEM` value အရေအတွက်နှင့် အမျိုးအစားတစ်ခုစီ၏ record များကို decrypt လုပ်နိုင်ခဲ့သော အရေအတွက်နှင့်အတူ။ `-t csv`၊ `-t json` သို့မဟုတ် `-t jsonl` ပါပြီး `-o` မပါလျှင် record များကို stdout သို့ ရေးသည်။ ရှိပြီးသား output ကို ထပ်ရေးရန် `-C` ထည့်ပါ။ ဖိုင် တစ်ခုမျှ မတွေ့လျှင် Juntei သည် `No DPAPI files (...) were found in <DIR>` ကို ရိုက်ပြသည်။ 16 MiB ထက် ကြီးသော ဖိုင်များ (`Local State` အတွက် 64 MiB) ကို အစီရင်ခံပြီး မဖတ်ပါ။

## ထုတ်ယူမှု field များ { #output-fields }

| Field | အဓိပ္ပာယ်ဖော်ပုံ |
|---|---|
| `RecordType` | `MasterKey`၊ `CredHist`၊ `Credential`၊ `VaultPolicy`၊ `VaultCredential`၊ `WifiProfile` သို့မဟုတ် `BrowserKey`။ |
| `Decrypted` | ကာကွယ်ထားသော အပိုင်းကို ဖွင့်နိုင်ခဲ့လျှင် (သို့မဟုတ် Wi-Fi key ကို စာသားအတိုင်း သိမ်းထားလျှင်) `Yes`၊ မဟုတ်လျှင် `No`။ |
| `KeySource` | ၎င်းကို ဖွင့်ပေးခဲ့သည့်အရာ- `Password`၊ `NTLMHash`၊ `CredHist` (CREDHIST မှ ယခင် password)၊ `DomainBackupKey`၊ `DPAPISystem`၊ `GivenKey` သို့မဟုတ် `Unprotected` (စာသားအတိုင်း သိမ်းထားသော Wi-Fi key)။ App-bound ဘရောက်ဇာ key တွင် အလွှာတစ်ခုစီ၏ source ကို စာရင်းပြုစုသည်။ |
| `Reason` | ၎င်းကို မဖွင့်နိုင်ခဲ့သည့် အကြောင်းရင်း- `No key given`၊ `Wrong password or key`၊ `Master key missing`၊ `Master key damaged`၊ `Vault policy missing`၊ `Damaged`၊ `Not supported`၊ `Not tried` သို့မဟုတ် `No secret stored`။ |
| `MasterKeyGUID` | Master key ၏ GUID သို့မဟုတ် item တစ်ခု လိုအပ်သော master key (app-bound key အတွက် နှစ်ခု- SYSTEM ၏ key၊ ထို့နောက် အသုံးပြုသူ၏ key)။ |
| `User`, `UserSID`, `UserSource` | ပိုင်ရှင်နှင့် ထိုသို့ ဖော်ပြသည့် source- `Profile folder`၊ `Protect folder`၊ `System profile`၊ `Master key` သို့မဟုတ် `CREDHIST entry`။ |
| `LastWritten` | Credential (ဖွင့်ပြီးမှသာ) သို့မဟုတ် vault credential ၏ နောက်ဆုံးရေးသားချိန်၊ UTC။ |
| `PreferredExpiryTime`, `Preferred` | Master key အတွက်- `Preferred` ဖိုင်က ၎င်းအတွက် ပေးသော သက်တမ်းကုန်ချိန် (UTC) နှင့် ထိုဖိုင်က ၎င်းကို အမည်ဖော်ပြ/မဖော်ပြ။ |
| `Version`, `Flags` | Master key သို့မဟုတ် CREDHIST entry ၏ version နှင့် master key ၏ flag များ၊ credential ၏ flag များ၊ app-bound key ၏ flag။ |
| `HashAlgorithm`, `CipherAlgorithm`, `Rounds` | Master key သို့မဟုတ် CREDHIST entry ကို ကာကွယ်ထားပုံ၊ ဥပမာ `SHA-512`၊ `AES-256` နှင့် `8000`။ |
| `Sections` | Master key ဖိုင်၏ section များ- `MasterKey`၊ `BackupKey`၊ `CredHist` နှင့် `DomainKey`။ |
| `CredHistGUID`, `DomainKeyGUID` | Master key သို့မဟုတ် entry က ချိတ်ဆက်ထားသော CREDHIST entry နှင့် domain backup key ၏ GUID။ |
| `Description` | Blob ၏ description၊ ဥပမာ `Local Credential Data`၊ `Enterprise Credential Data` သို့မဟုတ် `Google Chrome`။ |
| `Name` | Vault ၏ အမည်၊ vault credential ၏ friendly name သို့မဟုတ် Wi-Fi profile ၏ အမည်။ |
| `Target`, `TargetAlias`, `Identity` | Credential ရည်ရွယ်ထားသည့်အရာ (ဥပမာ `Domain:target=TERMSRV/rdp.example.test` သို့မဟုတ် `LegacyGeneric:target=...`)၊ ၎င်း၏ alias နှင့် ၎င်းနှင့်အတူ သိမ်းထားသော အသုံးပြုသူအမည်။ Vault credential များအတွက် resource နှင့် အသုံးပြုသူအမည်။ |
| `CredentialType`, `Persist` | `Generic`၊ `Domain password`၊ `Domain certificate`၊ `Domain visible password` စသည်ဖြင့်၊ `Session`၊ `Local machine` သို့မဟုတ် `Enterprise` (profile နှင့်အတူ roam လုပ်သည်)။ |
| `Comment`, `CredentialAttributes` | Credential ၏ comment နှင့် ၎င်း၏ attribute များ၏ အမည်များ။ Attribute value များတွင် secret များ ပါနိုင်သောကြောင့် ၎င်းတို့ကို မရေးပါ။ |
| `Schema` | ၎င်း၏ `.vsch` ဖိုင် သို့မဟုတ် Windows ၏ သိရှိပြီးသား schema များမှ vault credential ၏ schema အမည်၊ မရှိလျှင် ၎င်း၏ GUID။ |
| `SSID`, `Authentication`, `Encryption`, `KeyType` | Wi-Fi ကွန်ရက်၏ အမည်နှင့် လုံခြုံရေး၊ key ၏ အမျိုးအစား (`passPhrase` သို့မဟုတ် `networkKey`)၊ ဘရောက်ဇာ key အတွက် `encrypted_key` သို့မဟုတ် `app_bound_encrypted_key`။ |
| `Browser`, `ProfilePath` | `Local State` path မှ သိရသော ဘရောက်ဇာနှင့် ၎င်း၏ `User Data` ဖိုင်တွဲ။ |
| `Secret`, `SecretLength`, `SecretFormat` | [Secret များနှင့် `--reveal`](#reveal) ကို ကြည့်ပါ။ |
| `SourceFile` | ဖိုင်၊ input directory မှ စတင်သော relative path။ |
| `Problems` | အဆုံးထိ မပါသော သို့မဟုတ် ပျက်စီးနေသော ဖိုင်၊ signature က ၎င်း၏ master key နှင့် မကိုက်ညီသော blob၊ မသိသော layout နှင့် ထိုကဲ့သို့သော မှတ်ချက်များ။ မဖျောက်ပါနှင့်။ |

JSON နှင့် JSONL သည် တူညီသော field များကို ထိန်းထားသည်- နံပါတ်များသည် နံပါတ်များအဖြစ် ကျန်ရှိပြီး `Problems` သည် စာရင်း ဖြစ်ကာ ဗလာ value များသည် `null` ဖြစ်သည်။

## အလိုအလျောက် ခွဲခြမ်းစိတ်ဖြာခြင်း { #automatic-parsing }

`auto-parse` သည် စုဆောင်းထားသော ကွန်ပျူတာတစ်လုံးစီတွင် `parse-dpapi -d` ကို run ပြီး record များကို `Accounts/DPAPI.csv` (သို့မဟုတ် `.json`/`.jsonl`) အဖြစ် `DPAPI-logs.txt` နှင့်အတူ သိမ်းသည်။ ၎င်းသည် password တစ်ခုမျှ မပေးဘဲ ဘယ်တော့မှ reveal မလုပ်ပါ- record များတွင် အထက်ပါ metadata နှင့် ကွန်ပျူတာ၏ ကိုယ်ပိုင် `DPAPI_SYSTEM` က ဖွင့်ပေးသည့်အရာများ (Wi-Fi profile များ၊ SYSTEM ၏ credential များနှင့် machine key များ) ကို secret ၏ အရှည်များဖြင့်သာ ထားသည်။ ကျန်အရာများအတွက် key material ဖြင့် `parse-dpapi` ကို ကိုယ်တိုင် run ပါ။ VHDX နှင့် E01 image များမှ DPAPI ဖိုင်များ၊ vault schema များနှင့် `SYSTEM` နှင့် `SECURITY` hive များကို stage လုပ်သည်။

## Timeline အပြုအမူ { #timeline-behavior }

`super-timeline` သည် event သုံးမျိုး ဖန်တီးပြီး details တွင် အသုံးပြုသူ၊ master key၊ key source နှင့် credential ၏ ပစ်မှတ်၊ အသုံးပြုသူအမည်၊ အမျိုးအစားနှင့် comment တို့ကို ထည့်သည်။ `--reveal` ဖြင့် ပြုလုပ်ထားသော output မှပင်ဖြစ်စေ မည်သည့် event တွင်မျှ secret မပါပါ။

| Event | ရင်းမြစ် | Path |
|---|---|---|
| `Credential Manager credential last written` | ဖွင့်ထားသော credential ၏ `LastWritten` | ပစ်မှတ်၊ မရှိလျှင် ဖိုင် |
| `Vault credential last written` | `LastWritten` | ပစ်မှတ်၊ မရှိလျှင် ဖိုင် |
| `DPAPI preferred master key expires` | `PreferredExpiryTime` | Master key ၏ GUID |

သက်တမ်းကုန်ချိန်သည် ဖြစ်ပျက်ခဲ့သည့်အရာ မဟုတ်ဘဲ နောက်ဆုံးသတ်မှတ်ရက် ဖြစ်သော်လည်း လက်ရှိ key ၏ ရက်စွဲကို ခန့်မှန်းစေသည်- Windows က key ကို ပြုလုပ်ပြီး ရက် 90 အကြာသို့ ၎င်းကို သတ်မှတ်ခဲ့သောကြောင့် သက်တမ်းကုန်ချိန်မတိုင်မီ ရက် 90 ခန့်က ထို profile တွင် DPAPI ကို အသုံးပြုနေခဲ့ကြောင်း ပြသည်။

## စုံစမ်းစစ်ဆေးမှု ဗျူဟာ { #investigation-strategy }

1. `parse-dpapi` ကို key မပါဘဲ ဦးစွာ run ပါ သို့မဟုတ် `Accounts/DPAPI.csv` ကို ဖတ်ပါ- မည်သည့် profile များတွင် credential များနှင့် vault များ ရှိသည်၊ ကွန်ပျူတာက မည်သည့် Wi-Fi ကွန်ရက်များကို သိခဲ့သည်နှင့် ကွန်ပျူတာ၏ ကိုယ်ပိုင် key များက မည်သည့်အရာကို ဖွင့်ပေးသည်ကို secret တစ်ခုကိုမျှ မထိဘဲ ပြသည်။
2. ဖွင့်ထားသော SYSTEM credential များကို ဖတ်ပါ- `Domain:batch=TaskScheduler:Task:{GUID}` ပစ်မှတ်များသည် password ဖြင့် သိမ်းထားသော scheduled task များ ဖြစ်ပြီး အသုံးပြုသူအမည်က ၎င်းတို့ run သည့် အကောင့်ကို ပြသည်။ ၎င်းတို့ကို [Scheduled task ဖိုင်များ](scheduled-tasks.md) နှင့် [TaskCache](taskcache.md) တို့နှင့် နှိုင်းယှဉ်ပါ။
3. ခွင့်ပြုချက်နှင့် key material ရှိလျှင် အသုံးပြုသူများ၏ credential များကို ဖွင့်ပါ။ `TERMSRV/<host>` ပစ်မှတ်များသည် သိမ်းထားသော Remote Desktop logon များ ဖြစ်ပြီး `Domain:target=<host>` သည် network share များနှင့် အခြား Windows logon များ ဖြစ်သည်- ၎င်းတို့ကို [အဝေးမှ ဝင်ရောက်မှု (အသုံးပြုသူဘက်)](remote-access.md)၊ [RDP ဘစ်မက် ကက်ရှ်](rdp-cache.md) နှင့် အဝေးရှိ ကွန်ပျူတာများ၏ logon event များနှင့် နှိုင်းယှဉ်ပါ။
4. Credential များ သိမ်းဆည်းခဲ့ချိန်ကို timeline တွင် နေရာချရန် `LastWritten` နှင့် preferred key ၏ သက်တမ်းကုန်ချိန်ကို အသုံးပြုပြီး password ပြောင်းလဲမှုများကို ရေတွက်ရန် CREDHIST entry များကို အသုံးပြုပါ။

## စမ်းသပ်ထားသော ဗားရှင်းများ { #tested-versions }

စမ်းသပ်မှုများတွင် Juntei ၏ ကိုယ်ပိုင် generator က ရေးသော synthetic collection (`test_files/dpapi/`) ကို အသုံးပြုသည်- password သုံးခုရှိခဲ့သော local အကောင့်တစ်ခု၊ Vista ပုံစံ HMAC-SHA-1 နှင့် 3DES master key တစ်ခု၊ CREDHIST chain တစ်ခု၊ Credential Manager ဖိုင် ရှစ်ခု၊ web credential တစ်ခုနှင့် app credential တစ်ခုပါသော vault တစ်ခု၊ app-bound flag 1၊ 2 နှင့် 3 ပါသော Chrome၊ Edge၊ Brave နှင့် Chromium key များ၊ domain backup key ပါသော domain အကောင့် နှစ်ခု၊ `DPAPI_SYSTEM` ပါသော SYSTEM နှင့် SECURITY hive များ၊ machine key နှင့် SYSTEM user key များ၊ scheduled task credential တစ်ခု၊ Wi-Fi profile များနှင့် ပျက်စီးနေသော ဖိုင် 16 ခု။ ယာယီ local အကောင့်တစ်ခုအတွက် Windows 11 version 26H2 (build 26300) က ရေးခဲ့သော ဖိုင်များသည် တကယ့် password ပြောင်းလဲမှုကို လွှမ်းခြုံသည်- ပြောင်းလဲမှု မတိုင်မီနှင့် ပြီးနောက် master key များ၊ CREDHIST၊ credential ခြောက်ခု၊ credential နှစ်ခုပါသော vault တစ်ခုနှင့် Edge 159 နှင့် Brave 1.101 (Chromium 159) ၏ key များ။ Impacket ၏ `dpapi` module နှင့် `secretsdump` သည် ဤ secret အားလုံးကို တူညီစွာ ဖွင့်သည်။ [Parser မှန်ကန်မှု စစ်ဆေးခြင်း](../resources/validation.md#dpapi) ကို ကြည့်ပါ။ Lab ကွန်ပျူတာပေါ်ရှိ Edge နှင့် Brave သည် app-bound key များကို မရေးခဲ့သောကြောင့် flag အဆင့်များကို test များအတွက် ပြုလုပ်ထားသော အကြောင်းအရာများဖြင့် စမ်းသပ်ခဲ့သည်- synthetic ဖိုင်များတွင်လည်းကောင်း၊ lab ကွန်ပျူတာပေါ်တွင် Windows က ရေးခဲ့သော DPAPI အလွှာနှစ်ခုအတွင်း၌လည်းကောင်း။ Chrome ကိုယ်တိုင် ရေးခဲ့သော key တစ်ခုမျှ မရရှိခဲ့ပါ။

## နောက်ထပ် အသေးစိတ်များ { #further-details }

- [LSA လျှို့ဝှက်ဒေတာ](lsa-secrets.md)- ကွန်ပျူတာတွင် `DPAPI_SYSTEM` ရှိ/မရှိနှင့် ၎င်းကို သတ်မှတ်ခဲ့သည့်အချိန်
- [SAM စက်တွင်းအကောင့်များ](sam.md) နှင့် [Active Directory အကောင့်များ](ntds.md)- SID များ၏ နောက်ကွယ်ရှိ အကောင့်များ
- [ဝဘ် ဘရောက်ဇာများ](browser.md)- ဘရောက်ဇာများ၏ history၊ download များနှင့် cookie များ
- [ကွန်ရက်များ](networks.md)- ကွန်ပျူတာသည် Wi-Fi ကွန်ရက်တစ်ခုသို့ ချိတ်ဆက်ခဲ့သည့်အချိန်
- [Microsoft: CryptProtectData](https://learn.microsoft.com/en-us/windows/win32/api/dpapi/nf-dpapi-cryptprotectdata)
- [Microsoft: How to troubleshoot the Data Protection API](https://learn.microsoft.com/en-us/troubleshoot/windows-server/certificates-and-public-key-infrastructure-pki/troubleshoot-dpapi)
- [Microsoft: CREDENTIALW structure](https://learn.microsoft.com/en-us/windows/win32/api/wincred/ns-wincred-credentialw)
- [impacket ၏ DPAPI module](https://github.com/fortra/impacket/blob/master/impacket/dpapi.py)
