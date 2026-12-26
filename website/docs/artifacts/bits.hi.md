# BITS जॉब्स { #bits-jobs }

## Queue क्या दर्ज करती है { #what-the-queue-records }

Background Intelligent Transfer Service (BITS) programs के लिए background में files download और upload
करती है: Windows Update, Microsoft Edge, Defender और कई दूसरे programs इसका उपयोग करते हैं, और
`bitsadmin` तथा PowerShell का `Start-BitsTransfer` भी। हर transfer एक **job** होता है, जिसमें एक या अधिक
**files** होती हैं। BITS अपनी queue एक ESE database, `qmgr.db`, में रखती है: `Jobs` table में हर job की
एक row और `Files` table में हर file की एक row, और हर row में एक GUID और एक binary record होता है।

Job में उसका नाम, description, type (download, upload या upload-reply), state, priority, उसके owner का SID,
उसे बनाने वाला program, एक वैकल्पिक notification command line जिसे BITS job के पूरा होने या विफल होने पर
owner के रूप में चलाती है, proxy settings, errors, retry settings और तीन times होते हैं: job कब बना, आख़िरी
बार कब बदला और उसका transfer कब पूरा हुआ। File में उसका URL, local path, temporary file name, sizes, byte
ranges और source पर file का time होता है।

Attackers BITS का उपयोग tools download करने और किसी program को बाद में फिर से चलाने के लिए करते हैं:
notification command line हर बार चलती है जब job पूरा होता है या विफल होता है, और कोई job कई दिनों तक इंतज़ार
कर सकता है (MITRE ATT&CK [T1197](https://attack.mitre.org/techniques/T1197/))।

<span class="evidence-strength">सर्वोत्तम निष्कर्ष:</span> owner के रूप में चल रहे किसी program ने creation time
पर उस file का transfer queue किया, और आख़िरी save के समय BITS के पास वही state, sizes और error थे जो दिखाए गए
हैं। किसी current job की notification command line job के ख़त्म होने पर चलेगी। Queue यह दर्ज नहीं करती कि
notification program चल चुका है या नहीं।

## स्थान और संग्रह { #location-and-collection }

```text
C:\ProgramData\Microsoft\Network\Downloader\qmgr.db
C:\ProgramData\Microsoft\Network\Downloader\edb.log, edb00001.log, ..., edb.chk, edbres*.jrs
```

पूरा `Downloader` folder एकत्र करें। BITS database को खुला रखती है, इसलिए चल रहे computer से ली गई copy
आमतौर पर dirty होती है: उसके सबसे नए बदलाव केवल उसके बगल में मौजूद transaction logs (`edb*.log`) और
checkpoint (`edb.chk`) में होते हैं। `parse-ese bits` उन्हें मेमोरी में replay करता है, जैसा हर `parse-ese`
command करता है; [ESE लॉग रीप्ले](../commands/ese-recover.md) देखें। Directory input और `auto-parse` हर
`qmgr.db` खोजते हैं, और disk-image staging logs को भी उसके साथ copy करता है।

Windows Vista से 8.1 (और Server 2008 से 2012 R2) तक queue `qmgr0.dat` और `qmgr1.dat` में रखी जाती थी, जो
एक अलग format है। `parse-ese bits` इन्हें अभी नहीं पढ़ता: directory search इन्हें न पढ़ी गई files के रूप में सूचीबद्ध करता है और आगे
बढ़ जाता है।

## विश्लेषक के लिए सावधानियाँ { #analyst-cautions }

- **पूरे हो चुके jobs queue से हट जाते हैं।** Job को बनाने वाला program जब उसे complete या cancel करता है, तो
  job हटा दिया जाता है, इसलिए current jobs वे हैं जो अब भी इंतज़ार कर रहे हैं, विफल हो रहे हैं, suspended हैं,
  या transfer हो चुके हैं लेकिन अभी acknowledge नहीं हुए। Jobs के पुराने versions और हटाए गए jobs के records
  database file में बने रह सकते हैं: Juntei उन्हें carve करता है और `Carved` records के रूप में लिखता है।
- **State आख़िरी save के समय की है।** BITS job को तब लिखती है जब उसकी state बदलती है, हर property के बदलने
  पर नहीं: नया description किसी बाद के save तक गायब हो सकता है। Tests में transient error वाला job `Queued` के
  रूप में save हुआ था, इसलिए हो सकता है कि transient error state कभी दिखाई ही न दे।
- **ज़्यादातर jobs वैध होते हैं।** Windows Update, Edge और दूसरे updaters हर दिन BITS का उपयोग करते हैं।
  Notification command lines, `bitsadmin.exe` या `powershell.exe` द्वारा बनाए गए jobs, IP addresses या
  अपरिचित hosts वाले URLs, और user, `Temp` या `ProgramData` folders में local paths देखें।
- **Owner एक SID है।** Juntei `User` में well-known accounts (SYSTEM, LOCAL SERVICE, NETWORK SERVICE) के नाम
  देता है। दूसरे SIDs को SAM, `ProfileList` key या Active Directory में देखें। Notification command line
  owner के रूप में चलती है।
- **Creator पहला program है।** `CreatorProgram` वह program है जिसने job बनाया; बाद में उसे बदलने वाला program
  दर्ज नहीं होता।
- **Carved record एक version है, job नहीं।** Carved job उस version के fields और times दिखाता है, और उस समय
  की अपनी files के GUIDs सूचीबद्ध करता है। Juntei उसे कभी GUID के आधार पर files से नहीं जोड़ता: `FileID`
  values को हाथ से मिलाएँ, और उसी `JobID` वाले current job से तुलना करें।
- **Free space में दूसरे programs के records होते हैं।** बिना job वाले carved file records, जैसे पुराने Edge
  updates, आम हैं। वे बताते हैं कि कोई file transfer हुई थी, यह नहीं कि कब।
- **Custom headers encrypted होते हैं।** BITS किसी job के custom HTTP headers को DPAPI से सुरक्षित रखती है;
  `CustomHeaders` केवल यह बताता है कि job में वे हैं या नहीं।
- **Source time server का होता है।** `SourceFileTime` वह time है जो server ने download की गई file के लिए दिया,
  या upload के लिए local file का last write time। यह इस computer पर हुई activity नहीं है।
- **समय UTC में हैं।** सभी times UTC में FILETIMEs हैं।
- **Windows 11 पर परीक्षित।** Record layout document नहीं किया गया है। इसे Windows 11 (build 26300) पर समझा
  और जाँचा गया। किसी दूसरे version पर अलग layout वाला field उस record को पढ़ना रोक देता है; जितना पढ़ा गया
  वह रखा जाता है और `Problems` बताता है कि पढ़ना कहाँ रुका।

## Juntei से parse करें { #parse-with-juntei }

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

डिफ़ॉल्ट CSV रूप में फ़ाइल सहेजने के लिए `-o` दें। आउटपुट फ़ाइल के बिना `-t json` या `-t jsonl`
रिकॉर्ड को मानक आउटपुट पर भेजता है। अन्य स्थितियों में टर्मिनल वर्तमान और पुनर्प्राप्त जॉब और
फ़ाइलों का सारांश, स्थिति और स्वामी के अनुसार वर्तमान जॉब की गिनती और पहले 20 अलग-अलग सूचना कमांड
दिखाता है। पुरानी रिपोर्ट बदलने के लिए `-C` दें। Juntei इनपुट डेटाबेस, उनके ट्रांज़ैक्शन लॉग और
डायरेक्टरी की खोज में मिली पुरानी क्यू को सुरक्षित रखता है। कोई रिकॉर्ड न पढ़ पाने पर पुरानी रिपोर्ट
बनी रहती है।

Juntei हर job की हर file के लिए एक record लिखता है, जिसमें job के fields दोहराए जाते हैं, और बिना files वाले
job के लिए एक record। पहले current jobs आते हैं, table के क्रम में, और उनकी files उसी क्रम में जिसमें job उन्हें
सूचीबद्ध करता है; फिर carved jobs उसी क्रम में जिसमें वे database file में आते हैं, वे current files जिन्हें कोई
job सूचीबद्ध नहीं करता, और carved files, वे भी उसी क्रम में जिसमें वे database file में आते हैं।
हर अलग carved record एक बार लिखा जाता है, और किसी current record की copies छोड़ दी जाती हैं। क्षति run को
नहीं रोकती: जो record अंत तक नहीं पढ़ा जा सकता, वह जितना पढ़ा गया उतना रखता है, और `Problems` बताता है कि
पढ़ना कहाँ रुका।

## आउटपुट fields { #output-fields }

| Field | व्याख्या |
|---|---|
| `CreationTime` | Job कब बनाया गया (UTC, RFC 3339)। |
| `ModificationTime` | Job आख़िरी बार कब बदला गया (UTC)। |
| `TransferCompletionTime` | Job की सभी files का transfer कब पूरा हुआ (UTC)। तब तक खाली। |
| `JobName` | Job का display name, जैसा program ने set किया। |
| `Description` | Job का description। |
| `JobID` | Job का GUID, जैसा `bitsadmin` उसे दिखाता है। |
| `JobType` | `Download`, `Upload` या `UploadReply`। |
| `State` | `Queued`, `Connecting`, `Transferring`, `Suspended`, `Error`, `TransientError`, `Transferred`, `Acknowledged` या `Cancelled`। |
| `Priority` | `Foreground`, `High`, `Normal` या `Low`। |
| `OwnerSID` | Job के owner का SID। |
| `User` | किसी well-known SID के लिए owner का नाम। |
| `OwnerIntegrity` | Owner के token के लिए BITS द्वारा दर्ज integrity level: `Low`, `Medium`, `High`, `System` और अन्य, या hex में RID। |
| `OwnerElevated` | क्या owner का token elevated था। |
| `CreatorProgram` | वह program जिसने job बनाया। |
| `NotifyCommandLine` | वह command जिसे BITS job के पूरा होने या विफल होने पर चलाती है। BITS अक्सर parameters की शुरुआत में program को दोबारा संग्रहीत करती है: तब यह केवल parameters होता है, अन्यथा program और उसके बाद parameters। |
| `NotifyProgram`, `NotifyParameters` | Notification program और उसके parameters, जैसे संग्रहीत हैं। |
| `NotifyFlags` | Job कब notify करता है: `JobTransferred`, `JobError`, `Disable`, `JobModification`, `FileTransferred`, `FileRangesTransferred`, या `None`। |
| `FileCount` | Job कितनी files सूचीबद्ध करता है। |
| `FileIndex` | Job की सूची में file का स्थान, 1 से शुरू। |
| `FileID` | File का GUID। Carved file के लिए, केवल तब जब उसके आसपास की database row अब भी मौजूद हो। |
| `RemoteName` | Remote file का URL या UNC path (upload का destination)। |
| `LocalName` | Local file। |
| `TempName` | वह temporary file (`BIT*.tmp`) जिसमें BITS rename करने से पहले download करती है। |
| `BytesTotal` | File का size। जब तक BITS को यह पता न हो, खाली। |
| `BytesTransferred` | कितने bytes transfer हो चुके हैं। |
| `Ranges` | Download की जाने वाली byte ranges, `offset:length` के रूप में (अंत तक के लिए `eof`)। पूरी file के लिए खाली। |
| `SourceFileTime` | Download के लिए remote file का last write time, upload के लिए local file का (UTC)। |
| `VolumePath` | Local file का volume, volume GUID path के रूप में। |
| `ReplyFile` | Upload-reply job की reply file। |
| `HttpMethod` | `GET`, या uploads के लिए `BITS_POST`। |
| `ProxyUsage` | `Preconfig` (system की settings), `NoProxy`, `Override` या `AutoDetect`। |
| `ProxyList`, `ProxyBypassList` | `Override` के लिए proxies और वे hosts जो उन्हें bypass करते हैं। |
| `CustomHeaders` | क्या job में custom HTTP headers हैं (encrypted रूप में संग्रहीत, दिखाए नहीं जाते)। |
| `ACL-Flags` | BITS files के security descriptors के कौन-से हिस्से copy करती है: `Owner`, `Group`, `Dacl`, `Sacl`, या `None`। |
| `ErrorCode` | Job की आख़िरी error, एक HRESULT, जैसे `0x80072EE2` (timed out)। |
| `ErrorContext` | Error कहाँ हुई: `LocalFile`, `RemoteFile`, `GeneralTransport`, `RemoteApplication` और अन्य। |
| `TransientErrorCount` | Job में अब तक कितनी transient errors हुई हैं। |
| `RetryDelay` | Transient error के बाद retry करने से पहले BITS कितने seconds इंतज़ार करती है। |
| `NoProgressTimeout` | बिना progress के कितने seconds बाद transient error एक error बन जाती है। |
| `MaxDownloadTime` | Job transfer करने में कितने seconds लगा सकता है। |
| `TransferPolicy` | वे network costs जिन पर job transfer कर सकता है, hex में `BITS_COST_STATE` flags के रूप में (`0x800000FF`: हमेशा)। |
| `Record` | `Jobs` या `Files` table की row के लिए `Current`, file के bytes में मिले record के लिए `Carved`। |
| `Page` | Row या carved record का database page। |
| `Offset` | File में carved record कहाँ से शुरू होता है। |
| `SourceFile` | Database, input directory के सापेक्ष। |
| `Problems` | ऐसा record जिसे अंत तक नहीं पढ़ा जा सका, ऐसी row जिसका GUID उसके record के GUID से अलग है, ऐसी file जिसे कोई job सूचीबद्ध नहीं करता, या बिना row वाली job file। इसे suppress न करें। |

JSON और JSONL वही fields रखते हैं: sizes, counts, seconds, `Page` और `Offset` संख्याएँ हैं, `OwnerElevated` और
`CustomHeaders` Booleans हैं, `Ranges` एक सूची है, और खाली values `null` होती हैं।

## Timeline व्यवहार { #timeline-behavior }

`auto-parse` records को `NetworkActivity/BitsJobs.csv` (या `.json`/`.jsonl`) के रूप में सहेजता है और उन्हें
संयुक्त `-j` timeline में जोड़ता है। `super-timeline` हर record के लिए अधिकतम तीन events बनाता है: job के
`CreationTime` (`BITS job created`), `ModificationTime` (`BITS job last modified`) और
`TransferCompletionTime` (`BITS job transfer completed`) पर, जिनमें URL path के रूप में और owner user के रूप
में होता है। `SourceFileTime` details में रहता है। Carved record अपना offset event ID में रखता है, इसलिए उसके
events कभी current job के events के साथ merge नहीं होते।

## जाँच की रणनीति { #investigation-strategy }

1. सारांश में current और carved, दोनों तरह की notification command lines पढ़ें, और पता करें कि वे कौन-से
   programs चलाती हैं।
2. `bitsadmin.exe`, `powershell.exe` या ऐसे दूसरे programs द्वारा बनाए गए jobs filter करें जो updaters नहीं हैं,
   और IP addresses या असामान्य hosts वाले URLs भी।
3. `$MFT`, USN Journal और Defender के history में देखें कि files कहाँ गईं (`LocalName`, `TempName`), और जो अब
   भी मौजूद है उसका hash निकालें।
4. Carved records की तुलना current jobs से करें: उनमें कोई हटाया गया job, या कोई पुराना URL या command line
   मिल सकता है।
5. Times को `Microsoft-Windows-Bits-Client/Operational` event log (events 3, 59 और 60: job created, transfer
   started और stopped) से और `bitsadmin.exe` के process creation events से correlate करें।

## परीक्षित संस्करण { #tested-versions }

Tests Windows 11 (build 26300) की एक वास्तविक queue का उपयोग करते हैं, जिसमें इसी उद्देश्य से बनाए गए 16 jobs
हैं: SYSTEM और NETWORK SERVICE jobs, uploads और upload-replies, एक notification command line, proxy के ज़रिए
कई files, transfer हो चुके, विफल और suspended jobs और non-ASCII नाम, साथ ही free space में jobs के पुराने
versions और पुराने Edge downloads। 568 values उससे बराबर मेल खाईं जो `Get-BitsTransfer` और `bitsadmin` ने
उन्हीं jobs के लिए रिपोर्ट किया, और एक स्वतंत्र reading ने वही records दिए। Windows के अपने ESE से बनाई गई एक
synthetic dirty queue उसी तरह पढ़ी जाती है जैसे Windows की recovery उसे पढ़ती है। Mandiant का BitsParser, जहाँ
तक उसका layout पहुँचता है, वही values पढ़ता है। Windows 10 queues का परीक्षण नहीं किया गया।
[पार्सर सत्यापन](../resources/validation.md#bits-jobs) देखें।

## अधिक जानकारी { #further-details }

- [CryptnetUrlCache](cryptnet-url-cache.md): CryptoAPI और `certutil` ने क्या download किया
- [Persistence Hunter](../commands/persistence-hunter.md): BITS notification command lines carve करता है
- [Microsoft: Background Intelligent Transfer Service](https://learn.microsoft.com/en-us/windows/win32/bits/background-intelligent-transfer-service-portal)
- [Microsoft: BG_JOB_STATE](https://learn.microsoft.com/en-us/windows/win32/api/bits/ne-bits-bg_job_state)
- [Microsoft: IBackgroundCopyJob2::SetNotifyCmdLine](https://learn.microsoft.com/en-us/windows/win32/api/bits1_5/nf-bits1_5-ibackgroundcopyjob2-setnotifycmdline)
- [Microsoft: bitsadmin](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/bitsadmin)
- [MITRE ATT&CK: BITS Jobs (T1197)](https://attack.mitre.org/techniques/T1197/)
- [BitsParser](https://github.com/fireeye/BitsParser)
