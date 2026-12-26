# BITS job များ { #bits-jobs }

## Queue တွင် မှတ်တမ်းတင်သည့်အရာ { #what-the-queue-records }

Background Intelligent Transfer Service (BITS) သည် program များအတွက် ဖိုင်များကို နောက်ခံတွင် download နှင့် upload
လုပ်ပေးသည်- Windows Update၊ Microsoft Edge၊ Defender နှင့် အခြား program များစွာက ၎င်းကို အသုံးပြုကြပြီး
`bitsadmin` နှင့် PowerShell ၏ `Start-BitsTransfer` တို့လည်း အသုံးပြုသည်။ transfer တစ်ခုစီသည် **ဖိုင်** တစ်ခု သို့မဟုတ်
တစ်ခုထက်ပို ပါဝင်သော **job** တစ်ခု ဖြစ်သည်။ BITS သည် ၎င်း၏ queue ကို ESE database ဖြစ်သော `qmgr.db` တွင် ထားသည်-
`Jobs` table တွင် job တစ်ခုလျှင် row တစ်ခုနှင့် `Files` table တွင် ဖိုင်တစ်ခုလျှင် row တစ်ခု ရှိပြီး row တစ်ခုစီတွင် GUID
တစ်ခုနှင့် binary record တစ်ခု ပါသည်။

job တစ်ခုတွင် ၎င်း၏ အမည်၊ description၊ type (download၊ upload သို့မဟုတ် upload-reply)၊ state၊ priority၊ ၎င်း၏
ပိုင်ရှင်၏ SID၊ ၎င်းကို ဖန်တီးခဲ့သော program၊ job ပြီးဆုံးသည့်အခါ သို့မဟုတ် မအောင်မြင်သည့်အခါ BITS က ပိုင်ရှင်အဖြစ်
run သော ရွေးချယ်နိုင်သည့် notification command line၊ proxy setting များ၊ error များ၊ retry setting များနှင့် အချိန်သုံးခု
ပါသည်- job ကို ဖန်တီးခဲ့သည့်အချိန်၊ နောက်ဆုံး ပြောင်းလဲခဲ့သည့်အချိန်နှင့် transfer ပြီးဆုံးခဲ့သည့်အချိန်။ ဖိုင်တစ်ခုတွင်
၎င်း၏ URL၊ local path၊ ယာယီဖိုင်အမည်၊ အရွယ်အစားများ၊ byte range များနှင့် source ရှိ ဖိုင်၏ အချိန် ပါသည်။

တိုက်ခိုက်သူများသည် tool များကို download လုပ်ရန်နှင့် program တစ်ခုကို နောက်မှ ထပ်မံ run ရန် BITS ကို အသုံးပြုကြသည်-
notification command line သည် job ပြီးဆုံးသည့်အခါ သို့မဟုတ် မအောင်မြင်သည့်အခါတိုင်း run ပြီး job တစ်ခုသည် ရက်ပေါင်းများစွာ
စောင့်နေနိုင်သည် (MITRE ATT&CK [T1197](https://attack.mitre.org/techniques/T1197/))။

<span class="evidence-strength">အကောင်းဆုံး ကောက်ချက်:</span> ပိုင်ရှင်အဖြစ် run နေသော program တစ်ခုသည် ဖန်တီးချိန်တွင်
ဖိုင်၏ transfer ကို queue ထဲသို့ ထည့်ခဲ့ပြီး နောက်ဆုံး save လုပ်ချိန်တွင် BITS ၌ ပြထားသော state၊ အရွယ်အစားများနှင့်
error ရှိခဲ့သည်။ လက်ရှိ job တစ်ခုရှိ notification command line သည် job ပြီးဆုံးသည့်အခါ run မည်။ notification program
run ပြီးပြီ ဟုတ်မဟုတ်ကို queue က မှတ်တမ်းမတင်ပါ။

## တည်နေရာနှင့် စုဆောင်းခြင်း { #location-and-collection }

```text
C:\ProgramData\Microsoft\Network\Downloader\qmgr.db
C:\ProgramData\Microsoft\Network\Downloader\edb.log, edb00001.log, ..., edb.chk, edbres*.jrs
```

`Downloader` ဖိုင်တွဲတစ်ခုလုံးကို စုဆောင်းပါ။ BITS သည် database ကို ဖွင့်ထားသောကြောင့် run နေသော ကွန်ပျူတာမှ ကူးယူထားသော
မိတ္တူသည် များသောအားဖြင့် dirty ဖြစ်သည်- ၎င်း၏ နောက်ဆုံး ပြောင်းလဲမှုများသည် ၎င်းဘေးရှိ transaction log များ (`edb*.log`)
နှင့် checkpoint (`edb.chk`) တွင်သာ ရှိသည်။ `parse-ese bits` သည် `parse-ese` ညွှန်ကြားချက်တိုင်းကဲ့သို့ ၎င်းတို့ကို memory
ထဲတွင် replay လုပ်သည်။ [ESE မှတ်တမ်း ပြန်လည်ဖွင့်ခြင်း](../commands/ese-recover.md) ကို ကြည့်ပါ။ Directory input နှင့်
`auto-parse` သည် `qmgr.db` တိုင်းကို ရှာဖွေပြီး disk image staging သည် log များကို ၎င်းနှင့်အတူ ကူးယူသည်။

Windows Vista မှ 8.1 အထိ (နှင့် Server 2008 မှ 2012 R2 အထိ) သည် queue ကို အခြား format တစ်ခုဖြစ်သော `qmgr0.dat` နှင့်
`qmgr1.dat` တွင် ထားခဲ့သည်။ `parse-ese bits` သည် ၎င်းတို့ကို မဖတ်သေးပါ- directory ရှာဖွေမှုက ၎င်းတို့ကို
မဖတ်ရသေးသော ဖိုင်များအဖြစ် စာရင်းပြုစုပြီး ဆက်လုပ်သည်။

## စိစစ်သူများ သတိပြုရန် { #analyst-cautions }

- **ပြီးဆုံးသွားသော job များသည် queue မှ ထွက်သွားသည်။** job ကို ဖန်တီးခဲ့သော program က ၎င်းကို complete သို့မဟုတ်
  cancel လုပ်သည့်အခါ job ကို ဖယ်ရှားသည်။ ထို့ကြောင့် လက်ရှိ job များသည် စောင့်ဆိုင်းနေဆဲ၊ မအောင်မြင်ဖြစ်နေဆဲ၊ suspend
  လုပ်ထားသော သို့မဟုတ် transfer ပြီးသော်လည်း acknowledge မလုပ်ရသေးသော job များ ဖြစ်သည်။ job များ၏ ယခင် version
  များနှင့် ဖယ်ရှားထားသော job များ၏ record များသည် database ဖိုင်ထဲတွင် ကျန်ရှိနေနိုင်သည်- Juntei သည် ၎င်းတို့ကို carve
  လုပ်ပြီး `Carved` record များအဖြစ် ရေးသည်။
- **state သည် နောက်ဆုံး save လုပ်ချိန်က အခြေအနေ ဖြစ်သည်။** BITS သည် property တစ်ခု ပြောင်းတိုင်း မဟုတ်ဘဲ job ၏ state
  ပြောင်းလဲသည့်အခါ job ကို ရေးသည်- description အသစ်သည် နောက်ထပ် save တစ်ခု မတိုင်မီအထိ မပါနိုင်ပါ။ စမ်းသပ်မှုများတွင်
  transient error ဖြစ်နေသော job ကို `Queued` အဖြစ် save လုပ်ခဲ့သောကြောင့် transient error state ကို လုံးဝ
  မတွေ့ရခြင်း ဖြစ်နိုင်သည်။
- **job အများစုသည် တရားဝင်သည်။** Windows Update၊ Edge နှင့် အခြား updater များသည် BITS ကို နေ့စဉ် အသုံးပြုသည်။
  notification command line များ၊ `bitsadmin.exe` သို့မဟုတ် `powershell.exe` က ဖန်တီးခဲ့သော job များ၊ IP လိပ်စာများ
  သို့မဟုတ် မရင်းနှီးသော host များသို့ URL များနှင့် user၊ `Temp` သို့မဟုတ် `ProgramData` ဖိုင်တွဲများရှိ local path
  များကို ရှာပါ။
- **ပိုင်ရှင်သည် SID တစ်ခု ဖြစ်သည်။** Juntei သည် well-known account များ (SYSTEM၊ LOCAL SERVICE၊ NETWORK SERVICE) ၏
  အမည်ကို `User` တွင် ဖော်ပြသည်။ အခြား SID များကို SAM၊ `ProfileList` key သို့မဟုတ် Active Directory တွင် ရှာပါ။
  notification command line သည် ပိုင်ရှင်အဖြစ် run သည်။
- **ဖန်တီးသူသည် ပထမ program ဖြစ်သည်။** `CreatorProgram` သည် job ကို ဖန်တီးခဲ့သော program ဖြစ်သည်။ နောက်ပိုင်းတွင်
  ၎င်းကို ပြောင်းလဲခဲ့သော program ကို မှတ်တမ်းမတင်ပါ။
- **carve လုပ်ထားသော record သည် job ကိုယ်တိုင် မဟုတ်ဘဲ version တစ်ခု ဖြစ်သည်။** carve လုပ်ထားသော job သည် ထို version
  ၏ field များနှင့် အချိန်များကို ပြပြီး ထိုအချိန်က ၎င်း၏ ဖိုင်များ၏ GUID များကို စာရင်းပြုစုသည်။ Juntei သည် ၎င်းကို GUID
  ဖြင့် ဖိုင်များနှင့် ဘယ်တော့မှ မချိတ်ဆက်ပါ- `FileID` value များကို ကိုယ်တိုင် တိုက်ဆိုင်ပြီး `JobID` တူသော လက်ရှိ job
  နှင့် နှိုင်းယှဉ်ပါ။
- **free space တွင် အခြား program များ၏ record များ ရှိသည်။** Edge update ဟောင်းများကဲ့သို့ job မပါသော carve
  လုပ်ထားသည့် ဖိုင် record များကို မကြာခဏ တွေ့ရသည်။ ၎င်းတို့က ဖိုင်တစ်ခု transfer ဖြစ်ခဲ့ကြောင်းကို ဖော်ပြသော်လည်း
  မည်သည့်အချိန်တွင် ဖြစ်ခဲ့သည်ကို မဖော်ပြပါ။
- **custom header များကို encrypt လုပ်ထားသည်။** BITS သည် job တစ်ခု၏ custom HTTP header များကို DPAPI ဖြင့်
  ကာကွယ်ထားသည်။ `CustomHeaders` သည် job တွင် ၎င်းတို့ ရှိ/မရှိကိုသာ ဖော်ပြသည်။
- **source အချိန်သည် server ၏ အချိန် ဖြစ်သည်။** `SourceFileTime` သည် download လုပ်ထားသော ဖိုင်အတွက် server က
  ပေးသော အချိန်၊ သို့မဟုတ် upload အတွက် local ဖိုင်၏ last write time ဖြစ်သည်။ ၎င်းသည် ဤကွန်ပျူတာပေါ်ရှိ လှုပ်ရှားမှု
  မဟုတ်ပါ။
- **အချိန်များသည် UTC ဖြစ်သည်။** အချိန်အားလုံးသည် UTC ဖြင့် FILETIME များ ဖြစ်သည်။
- **Windows 11 တွင် စမ်းသပ်ထားသည်။** record layout ကို မှတ်တမ်းပြုထားခြင်း မရှိပါ။ ၎င်းကို Windows 11 (build 26300)
  တွင် လေ့လာဖော်ထုတ်ပြီး စစ်ဆေးထားသည်။ အခြား version တွင် layout ကွဲပြားသော field တစ်ခုသည် ထို record ကို ဖတ်ခြင်းကို
  ရပ်တန့်စေသည်။ ဖတ်ပြီးသမျှကို ထိန်းထားပြီး ဖတ်ခြင်း ရပ်သွားသည့်နေရာကို `Problems` တွင် ဖော်ပြသည်။

## Juntei ဖြင့် ခွဲခြမ်းစိတ်ဖြာခြင်း { #parse-with-juntei }

```text
Usage: juntei parse-ese bits <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find qmgr.db files
  -f, --file <FILE>      Parse one qmgr.db
      --no-log-replay    Read a dirty qmgr.db as it is

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json, or jsonl
  -C, --clobber             Overwrite an existing output
```

```bash
juntei parse-ese bits -d evidence/ -o bits.csv
juntei parse-ese bits -f qmgr.db -t jsonl | jq 'select(.NotifyCommandLine != null)'
juntei parse-ese bits -f qmgr.db -t jsonl | jq 'select(.Record == "Current") | {JobName, State, RemoteName, LocalName}'
```

မူလ CSV ဖိုင်အဖြစ် သိမ်းရန် `-o` ကို သုံးပါ။ အထွက်ဖိုင် မသတ်မှတ်လျှင် `-t json` သို့မဟုတ် `-t jsonl` က မှတ်တမ်းများကို stdout သို့ ပို့သည်။ အခြားအခြေအနေများတွင် လက်ရှိနှင့် ပြန်လည်ရယူထားသော အလုပ်နှင့်ဖိုင်များ၊ အခြေအနေနှင့် ပိုင်ရှင်အလိုက် လက်ရှိအလုပ်အရေအတွက်၊ မထပ်သော ပထမဆုံး အသိပေးအမိန့် ၂၀ ကို အကျဉ်းချုပ်ပြသည်။ ရှိပြီးသား အစီရင်ခံစာကို အစားထိုးရန် `-C` သုံးပါ။ Juntei သည် မူရင်းဒေတာဘေ့စ်၊ ၎င်း၏ transaction log များနှင့် ဖိုင်တွဲရှာဖွေစဉ် တွေ့သည့် queue အဟောင်းများကို ကာကွယ်သည်။ မှတ်တမ်းတစ်ခုမျှ မဖတ်နိုင်လျှင် အစီရင်ခံစာအဟောင်းကို ဆက်ထားသည်။

Juntei သည် job တစ်ခုစီ၏ ဖိုင်တစ်ခုလျှင် record တစ်ခုကို job ၏ field များ ထပ်ပါလျက် ရေးပြီး ဖိုင်မပါသော job အတွက်
record တစ်ခု ရေးသည်။ လက်ရှိ job များသည် table အစီအစဉ်အတိုင်း ပထမဆုံး လာပြီး ၎င်းတို့၏ ဖိုင်များသည် job က
စာရင်းပြုစုထားသည့် အစီအစဉ်အတိုင်း လာသည်။ ထို့နောက် database ဖိုင်ထဲတွင် ပေါ်လာသည့် အစီအစဉ်အတိုင်း carve
လုပ်ထားသော job များ၊ မည်သည့် job ကမျှ စာရင်းမပြုစုထားသော လက်ရှိ ဖိုင်များနှင့် database ဖိုင်ထဲတွင် ပေါ်လာသည့်
အစီအစဉ်အတိုင်း carve လုပ်ထားသော ဖိုင်များ လာသည်။
carve လုပ်ထားသော မတူညီသည့် record တစ်ခုစီကို တစ်ကြိမ်သာ ရေးပြီး လက်ရှိ record တစ်ခု၏ မိတ္တူများကို ချန်ထားသည်။
ပျက်စီးမှုက run ကို မရပ်တန့်စေပါ- အဆုံးအထိ မဖတ်နိုင်သော record သည် ဖတ်ပြီးသမျှကို ထိန်းထားပြီး ဖတ်ခြင်း
ရပ်သွားသည့်နေရာကို `Problems` က ဖော်ပြသည်။

## ထုတ်ယူမှု field များ { #output-fields }

| Field | အဓိပ္ပာယ်ဖော်ပုံ |
|---|---|
| `CreationTime` | job ကို ဖန်တီးခဲ့သည့်အချိန် (UTC၊ RFC 3339)။ |
| `ModificationTime` | job ကို နောက်ဆုံး ပြောင်းလဲခဲ့သည့်အချိန် (UTC)။ |
| `TransferCompletionTime` | job ၏ ဖိုင်အားလုံး transfer ပြီးဆုံးခဲ့သည့်အချိန် (UTC)။ ထိုအချိန်အထိ ဗလာ။ |
| `JobName` | program က သတ်မှတ်ထားသည့်အတိုင်း job ၏ display name။ |
| `Description` | job ၏ description။ |
| `JobID` | `bitsadmin` ပြသည့်အတိုင်း job ၏ GUID။ |
| `JobType` | `Download`၊ `Upload` သို့မဟုတ် `UploadReply`။ |
| `State` | `Queued`၊ `Connecting`၊ `Transferring`၊ `Suspended`၊ `Error`၊ `TransientError`၊ `Transferred`၊ `Acknowledged` သို့မဟုတ် `Cancelled`။ |
| `Priority` | `Foreground`၊ `High`၊ `Normal` သို့မဟုတ် `Low`။ |
| `OwnerSID` | job ပိုင်ရှင်၏ SID။ |
| `User` | well-known SID အတွက် ပိုင်ရှင်၏ အမည်။ |
| `OwnerIntegrity` | ပိုင်ရှင်၏ token အတွက် BITS က မှတ်တမ်းတင်ထားသော integrity level- `Low`၊ `Medium`၊ `High`၊ `System` နှင့် အခြားများ၊ သို့မဟုတ် hex ဖြင့် RID။ |
| `OwnerElevated` | ပိုင်ရှင်၏ token သည် elevated ဖြစ်/မဖြစ်။ |
| `CreatorProgram` | job ကို ဖန်တီးခဲ့သော program။ |
| `NotifyCommandLine` | job ပြီးဆုံးသည့်အခါ သို့မဟုတ် မအောင်မြင်သည့်အခါ BITS က run သော command။ BITS သည် parameter များ၏ အစတွင် program ကို ထပ်မံ သိမ်းဆည်းလေ့ရှိသည်- ထိုသို့ဆိုလျှင် ဤ field သည် parameter များသာ ဖြစ်ပြီး မဟုတ်လျှင် program နှင့် ၎င်းနောက်မှ parameter များ ဖြစ်သည်။ |
| `NotifyProgram`, `NotifyParameters` | သိမ်းဆည်းထားသည့်အတိုင်း notification program နှင့် ၎င်း၏ parameter များ။ |
| `NotifyFlags` | job က notify လုပ်သည့်အချိန်- `JobTransferred`၊ `JobError`၊ `Disable`၊ `JobModification`၊ `FileTransferred`၊ `FileRangesTransferred` သို့မဟုတ် `None`။ |
| `FileCount` | job က စာရင်းပြုစုထားသော ဖိုင် အရေအတွက်။ |
| `FileIndex` | job ၏ စာရင်းထဲရှိ ဖိုင်၏ နေရာ၊ 1 မှ စသည်။ |
| `FileID` | ဖိုင်၏ GUID။ carve လုပ်ထားသော ဖိုင်အတွက် ၎င်းပတ်လည်ရှိ database row ကျန်ရှိနေသေးမှသာ။ |
| `RemoteName` | အဝေးရှိ ဖိုင်၏ URL သို့မဟုတ် UNC path (upload ၏ ဦးတည်ရာ)။ |
| `LocalName` | local ဖိုင်။ |
| `TempName` | BITS က အမည်မပြောင်းမီ download လုပ်ထည့်သော ယာယီဖိုင် (`BIT*.tmp`)။ |
| `BytesTotal` | ဖိုင်၏ အရွယ်အစား။ BITS မသိသေးသရွေ့ ဗလာ။ |
| `BytesTransferred` | transfer ပြီးသော byte အရေအတွက်။ |
| `Ranges` | download လုပ်ရမည့် byte range များ၊ `offset:length` အဖြစ် (အဆုံးအထိဆိုလျှင် `eof`)။ ဖိုင်တစ်ခုလုံးအတွက် ဗလာ။ |
| `SourceFileTime` | download အတွက် အဝေးရှိ ဖိုင်၏ last write time၊ upload အတွက် local ဖိုင်၏ last write time (UTC)။ |
| `VolumePath` | local ဖိုင်၏ volume၊ volume GUID path အဖြစ်။ |
| `ReplyFile` | upload-reply job ၏ reply ဖိုင်။ |
| `HttpMethod` | `GET`၊ သို့မဟုတ် upload များအတွက် `BITS_POST`။ |
| `ProxyUsage` | `Preconfig` (စနစ်၏ setting များ)၊ `NoProxy`၊ `Override` သို့မဟုတ် `AutoDetect`။ |
| `ProxyList`, `ProxyBypassList` | `Override` အတွက် proxy များနှင့် ၎င်းတို့ကို ကျော်သွားသော host များ။ |
| `CustomHeaders` | job တွင် custom HTTP header များ ရှိ/မရှိ (encrypt လုပ်၍ သိမ်းထားပြီး မပြပါ)။ |
| `ACL-Flags` | BITS က ကူးယူသော ဖိုင်များ၏ security descriptor အစိတ်အပိုင်းများ- `Owner`၊ `Group`၊ `Dacl`၊ `Sacl` သို့မဟုတ် `None`။ |
| `ErrorCode` | job ၏ နောက်ဆုံး error၊ `0x80072EE2` (timed out) ကဲ့သို့သော HRESULT။ |
| `ErrorContext` | error ဖြစ်ခဲ့သည့်နေရာ- `LocalFile`၊ `RemoteFile`၊ `GeneralTransport`၊ `RemoteApplication` နှင့် အခြားများ။ |
| `TransientErrorCount` | job တွင် ဖြစ်ခဲ့သော transient error အရေအတွက်။ |
| `RetryDelay` | transient error ဖြစ်ပြီးနောက် ထပ်ကြိုးစားမီ BITS စောင့်သော စက္ကန့်များ။ |
| `NoProgressTimeout` | transient error တစ်ခု error ဖြစ်မလာမီ တိုးတက်မှုမရှိဘဲ ကြာနိုင်သော စက္ကန့်များ။ |
| `MaxDownloadTime` | job က transfer လုပ်ရာတွင် အသုံးပြုနိုင်သော စက္ကန့်များ။ |
| `TransferPolicy` | job က transfer လုပ်ခွင့်ရှိသော network cost များ၊ hex ဖြင့် `BITS_COST_STATE` flag များအဖြစ် (`0x800000FF`- အမြဲ)။ |
| `Record` | `Jobs` သို့မဟုတ် `Files` table ၏ row အတွက် `Current`၊ ဖိုင်၏ byte များထဲတွင် တွေ့ရှိသော record အတွက် `Carved`။ |
| `Page` | row သို့မဟုတ် carve လုပ်ထားသော record ရှိသည့် database page။ |
| `Offset` | carve လုပ်ထားသော record သည် ဖိုင်ထဲတွင် စတင်သည့်နေရာ။ |
| `SourceFile` | database၊ input directory မှ စတင်သော relative path။ |
| `Problems` | အဆုံးအထိ မဖတ်နိုင်ခဲ့သော record၊ ၎င်း၏ record ၏ GUID နှင့် မတူသော GUID ရှိသည့် row၊ မည်သည့် job ကမျှ စာရင်းမပြုစုထားသော ဖိုင် သို့မဟုတ် row မရှိသော job ဖိုင်။ မဖျောက်ပါနှင့်။ |

JSON နှင့် JSONL သည် တူညီသော field များကို ထိန်းထားသည်- အရွယ်အစားများ၊ အရေအတွက်များ၊ စက္ကန့်များ၊ `Page` နှင့် `Offset`
သည် နံပါတ်များ၊ `OwnerElevated` နှင့် `CustomHeaders` သည် Boolean များ၊ `Ranges` သည် စာရင်း ဖြစ်ပြီး ဗလာ value များသည်
`null` ဖြစ်သည်။

## Timeline အပြုအမူ { #timeline-behavior }

`auto-parse` သည် record များကို `NetworkActivity/BitsJobs.csv` (သို့မဟုတ် `.json`/`.jsonl`) အဖြစ် သိမ်းဆည်းပြီး
ပေါင်းစပ်ထားသော `-j` timeline ထဲသို့ ထည့်သည်။ `super-timeline` သည် record တစ်ခုလျှင် event အများဆုံး သုံးခုကို job ၏
`CreationTime` (`BITS job created`)၊ `ModificationTime` (`BITS job last modified`) နှင့်
`TransferCompletionTime` (`BITS job transfer completed`) တို့တွင် ဖန်တီးပြီး URL ကို path အဖြစ်၊ ပိုင်ရှင်ကို user
အဖြစ် ထားသည်။ `SourceFileTime` သည် details ထဲတွင် ကျန်ရှိသည်။ carve လုပ်ထားသော record သည် ၎င်း၏ offset ကို event ID
ထဲတွင် ထိန်းထားသောကြောင့် ၎င်း၏ event များသည် လက်ရှိ job ၏ event များနှင့် ဘယ်တော့မှ ပေါင်းမသွားပါ။

## စုံစမ်းစစ်ဆေးမှု ဗျူဟာ { #investigation-strategy }

1. အနှစ်ချုပ်ရှိ လက်ရှိနှင့် carve လုပ်ထားသော notification command line များကို ဖတ်ပြီး ၎င်းတို့ run သော program များကို
   ရှာဖွေပါ။
2. `bitsadmin.exe`၊ `powershell.exe` သို့မဟုတ် updater မဟုတ်သော အခြား program များက ဖန်တီးခဲ့သော job များနှင့် IP
   လိပ်စာများ သို့မဟုတ် ပုံမှန်မဟုတ်သော host များသို့ URL များကို filter လုပ်ပါ။
3. ဖိုင်များ ရောက်သွားရာနေရာ (`LocalName`၊ `TempName`) ကို `$MFT`၊ USN Journal နှင့် Defender ၏ history တွင် စစ်ဆေးပြီး
   ကျန်ရှိနေသေးသည့် ဖိုင်များကို hash တွက်ပါ။
4. carve လုပ်ထားသော record များကို လက်ရှိ job များနှင့် နှိုင်းယှဉ်ပါ- ဖယ်ရှားထားသော job တစ်ခု သို့မဟုတ် ယခင် URL
   သို့မဟုတ် command line တစ်ခု ထိုနေရာတွင် ရှိနိုင်သည်။
5. အချိန်များကို `Microsoft-Windows-Bits-Client/Operational` event log (event 3၊ 59 နှင့် 60- job ဖန်တီးခြင်း၊ transfer
   စတင်ခြင်းနှင့် ရပ်တန့်ခြင်း) နှင့်လည်းကောင်း၊ `bitsadmin.exe` အတွက် process ဖန်တီးမှု event များနှင့်လည်းကောင်း
   ချိတ်ဆက်နှိုင်းယှဉ်ပါ။

## စမ်းသပ်ထားသော ဗားရှင်းများ { #tested-versions }

စမ်းသပ်မှုများတွင် ဤရည်ရွယ်ချက်အတွက် ပြုလုပ်ထားသော job 16 ခုပါသည့် Windows 11 (build 26300) ၏ တကယ့် queue တစ်ခုကို
အသုံးပြုသည်- SYSTEM နှင့် NETWORK SERVICE job များ၊ upload များနှင့် upload-reply များ၊ notification command line
တစ်ခု၊ proxy မှတစ်ဆင့် ဖိုင်အများအပြား၊ transfer ပြီးသော၊ မအောင်မြင်သော နှင့် suspend လုပ်ထားသော job များနှင့် ASCII
မဟုတ်သော အမည်များ ပါဝင်ပြီး free space ထဲတွင် job များ၏ ယခင် version များနှင့် Edge download ဟောင်းများလည်း ရှိသည်။
value 568 ခုသည် တူညီသော job များအတွက် `Get-BitsTransfer` နှင့် `bitsadmin` က အစီရင်ခံသည့်အရာနှင့် တူညီခဲ့ပြီး
လွတ်လပ်သော ဖတ်ရှုမှုတစ်ခုက တူညီသော record များကို ထုတ်ပေးခဲ့သည်။ Windows ကိုယ်တိုင်၏ ESE ဖြင့် ပြုလုပ်ထားသော synthetic
dirty queue တစ်ခုကို Windows ၏ recovery က ဖတ်သည့်အတိုင်း ဖတ်သည်။ Mandiant ၏ BitsParser သည် ၎င်း၏ layout
ရောက်နိုင်သမျှ နေရာများတွင် တူညီသော value များကို ဖတ်သည်။ Windows 10 queue များကို မစမ်းသပ်ရသေးပါ။
[Parser မှန်ကန်မှု စစ်ဆေးခြင်း](../resources/validation.md#bits-jobs) ကို ကြည့်ပါ။

## နောက်ထပ် အသေးစိတ်များ { #further-details }

- [CryptnetUrlCache](cryptnet-url-cache.md)- CryptoAPI နှင့် `certutil` က download လုပ်ခဲ့သည့်အရာ
- [Persistence Hunter](../commands/persistence-hunter.md)- BITS notification command line များကို carve လုပ်သည်
- [Microsoft: Background Intelligent Transfer Service](https://learn.microsoft.com/en-us/windows/win32/bits/background-intelligent-transfer-service-portal)
- [Microsoft: BG_JOB_STATE](https://learn.microsoft.com/en-us/windows/win32/api/bits/ne-bits-bg_job_state)
- [Microsoft: IBackgroundCopyJob2::SetNotifyCmdLine](https://learn.microsoft.com/en-us/windows/win32/api/bits1_5/nf-bits1_5-ibackgroundcopyjob2-setnotifycmdline)
- [Microsoft: bitsadmin](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/bitsadmin)
- [MITRE ATT&CK: BITS Jobs (T1197)](https://attack.mitre.org/techniques/T1197/)
- [BitsParser](https://github.com/fireeye/BitsParser)
