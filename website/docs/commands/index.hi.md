# कमांड सूची { #command-list }

अलग-अलग parsers को उनके स्रोत type के अनुसार समूहित किया गया है। उन्हें explore करने के लिए `juntei --help`,
`juntei <SOURCE> --help`, या `juntei <SOURCE> <ARTIFACT> --help` चलाएँ:

```bash
juntei parse-ntfs --help
juntei parse-registry amcache --help
juntei parse-file prefetch -d evidence/ -o prefetch.csv
```

कई computers वाले Windows साक्ष्य संग्रह के लिए,
[`juntei auto-parse -d <EVIDENCE> -o <OUTPUT>`](auto-parse.md) का उपयोग करें। यह वही समूहित commands चलाता है
और परिणामों तथा logs को computer और जाँच की category के अनुसार व्यवस्थित करता है।

पार्स किए गए सभी आर्टिफ़ैक्ट को समेटने वाली टाइमलाइन के लिए [`juntei super-timeline -d <PARSED> -o SuperTimeline.csv`](super-timeline.md) का उपयोग करें। यह टाइमस्टैम्प का विस्तार करता है और उनके अर्थ लेबल करता है। आउटपुट डिफ़ॉल्ट रूप से सॉर्ट नहीं होता; कालानुक्रमिक क्रम और डुप्लिकेट समेकन के लिए `--sort` जोड़ें। `auto-parse -j` पहले की तरह नेटिव रिकॉर्ड बनाए रखता है।

## [डिस्क इमेज](mount.md) { #disk-images }

| Command | Input | विस्तृत मार्गदर्शिका |
|---|---|---|
| `mount` | VHDX / E01 / Ex01 disk image | [डिस्क इमेज माउंट करना](mount.md) |

## [ESE कमांड](user-activity.md) { #ese-commands }

| Command | Input आर्टिफ़ैक्ट | विस्तृत मार्गदर्शिका |
|---|---|---|
| `parse-ese bits` | ESE `qmgr.db` (Windows 10 और बाद के versions) | [BITS जॉब्स](../artifacts/bits.md) |
| `parse-ese certlog` | `Windows\System32\CertLog` में ESE `<CA name>.edb` | [AD CS प्रमाणन प्राधिकरण डेटाबेस](../artifacts/certlog.md) |
| `parse-ese ntds` | ESE `ntds.dit` (किसी domain controller का Active Directory database) | [Active Directory खाते](../artifacts/ntds.md) |
| `parse-ese srum` | ESE `SRUDB.dat` | [SRUM](../artifacts/srum.md) |
| `parse-ese ual` | ESE `Current.mdb`, `{GUID}.mdb`, `SystemIdentity.mdb` | [उपयोगकर्ता एक्सेस लॉगिंग (UAL)](../artifacts/ual.md) |
| `parse-ese webcache` | ESE `WebCacheV01.dat` | [Internet Explorer और लेगेसी Edge](../artifacts/webcache.md) |
| `parse-ese windows-search` | ESE `Windows.edb` (Windows 7 से Windows 11 21H2 तक) | [Windows Search इंडेक्स](../artifacts/windows-search.md) |

`parse-ese` commands dirty database के पास मौजूद transaction logs को मेमोरी में replay करते हैं।
`juntei ese-recover -f <FILE> -o <FILE>` अन्य tools के लिए dirty database की recover की गई copy लिखता है।
[ESE लॉग रीप्ले](ese-recover.md) देखें।

## [फ़ाइल कमांड](execution.md) { #file-commands }

| Command | Input आर्टिफ़ैक्ट | विस्तृत मार्गदर्शिका |
|---|---|---|
| `parse-file clr-usage-logs` | `CLR_v4.0*\UsageLogs\<program>.log` | [.NET CLR उपयोग लॉग](../artifacts/clr-usage-logs.md) |
| `parse-file cryptnet-url-cache` | `CryptnetUrlCache\MetaData` और `Content` | [CryptnetUrlCache](../artifacts/cryptnet-url-cache.md) |
| `parse-file defender-history` | `DetectionHistory\<nn>\<GUID>` | [Defender पहचान इतिहास](../artifacts/defender-history.md) |
| `parse-file defender-logs` | `MPLog-*.log`, `MPDetection-*.log` | [Defender सुरक्षा लॉग](../artifacts/defender-logs.md) |
| `parse-file defender-quarantine` | Defender क्वारंटीन tree या entry | [Defender क्वारंटीन](../artifacts/defender-quarantine.md) |
| `parse-file firewall` | `pfirewall.log`, `pfirewall.log.old` और दूसरे paths पर रखे logs | [Windows फ़ायरवॉल लॉग](../artifacts/firewall.md) |
| `parse-file group-policy` | `Registry.pol`, `GPT.ini`, `GptTmpl.inf`, `scripts.ini`, `psscripts.ini`, XML | [समूह नीति की फ़ाइलें](../artifacts/group-policy.md#files) |
| `parse-file iis` | IIS W3C / HTTPERR | [IIS W3C और HTTPERR लॉग](execution.md#parse-file-iis) |
| `parse-file jump-lists` | `*.automaticDestinations-ms`, `*.customDestinations-ms` | [Jump Lists](../artifacts/jump-lists.md) |
| `parse-file lnk` | `*.lnk` | [LNK शॉर्टकट](../artifacts/lnk.md) |
| `parse-file notepad-tabs` | Notepad की `TabState` और `WindowState` files | [Notepad टैब](../artifacts/notepad-tabs.md) |
| `parse-file outlook` | `*.pst`, `*.ost`, `*.msg`, `*.oft` | [Outlook](../artifacts/outlook.md) |
| `parse-file powershell-history` | `PSReadLine\*_history.txt` | [PowerShell इतिहास](../artifacts/powershell-history.md) |
| `parse-file powershell-transcript` | `PowerShell_transcript.*.txt` | [PowerShell ट्रांसक्रिप्ट](../artifacts/powershell-transcripts.md) |
| `parse-file pca` | `PcaAppLaunchDic.txt`, `PcaGeneralDb*.txt` | [प्रोग्राम संगतता सहायक लॉग](../artifacts/pca.md) |
| `parse-file prefetch` | `*.pf` | [Prefetch](../artifacts/prefetch.md) |
| `parse-file rdp-cache` | `Cache????.bin`, `bcache*.bmc` | [RDP बिटमैप कैश](../artifacts/rdp-cache.md) |
| `parse-file recycle-bin` | `$Recycle.Bin\<SID>\$I*` | [रीसायकल बिन](../artifacts/recycle-bin.md) |
| `parse-file remote-access` | `connection_trace.txt`, `file_transfer_trace.txt`, `*.trace`, `Connections_incoming.txt`, `Connections.txt`, `TeamViewer*_Logfile.log`, `SPLog.txt`, `FTCLog.txt`, RustDesk के logs, Atera का `log.txt`, ScreenConnect का `user.config` | [रिमोट एक्सेस टूल लॉग](../artifacts/remote-access-logs.md) |
| `parse-file scheduled-tasks` | `Windows\System32\Tasks\...`, `Windows\Tasks\*.job`, export किया गया task XML | [शेड्यूल्ड टास्क फ़ाइलें](../artifacts/scheduled-tasks.md) |
| `parse-file shell-history` | `.bash_history`, `.sh_history`, `.zsh_history`, `.zhistory`, `fish_history`, `.python_history`, `.node_repl_history` | [Unix शेल और REPL इतिहास](../artifacts/shell-history.md) |
| `parse-file thumbcache` | `thumbcache_*.db`, `thumbcache_idx.db` | [थंबनेल कैश](../artifacts/thumbcache.md) |
| `parse-file web-access-logs` | `access.log`, `access_log`, `localhost_access_log.*.txt` और उनकी rotated या gzip copies | [वेब एक्सेस लॉग](../artifacts/web-access-logs.md) |
| `parse-file wmi-repository` | `OBJECTS.DATA`, `INDEX.BTR`, `MAPPING*.MAP` | [WMI रिपॉज़िटरी](../artifacts/wmi-repository.md) |

## [NTFS कमांड](filesystem.md) { #ntfs-commands }

| Command | Input आर्टिफ़ैक्ट | विस्तृत मार्गदर्शिका |
|---|---|---|
| `parse-ntfs boot` | `$Boot`, या NTFS volume image | [बूट सेक्टर ($Boot)](../artifacts/boot.md) |
| `parse-ntfs i30` | `$I30` (`$INDEX_ALLOCATION`), या disk image | [डायरेक्टरी इंडेक्स ($I30)](../artifacts/i30.md) |
| `parse-ntfs logfile` | NTFS `$LogFile` | [NTFS ट्रांज़ैक्शन लॉग](../artifacts/logfile.md) |
| `parse-ntfs mft` | NTFS `$MFT` | [मास्टर फ़ाइल टेबल](../artifacts/mft.md) |
| `parse-ntfs secure-sds` | `$Secure:$SDS` (`$Secure_$SDS`) | [सुरक्षा विवरणक ($Secure:$SDS)](../artifacts/secure-sds.md) |
| `parse-ntfs usn-journal` | `$UsnJrnl:$J` | [USN जर्नल](../artifacts/usn-journal.md) |

## [रेजिस्ट्री कमांड](security-registry.md) { #registry-commands }

| Command | Input आर्टिफ़ैक्ट | विस्तृत मार्गदर्शिका |
|---|---|---|
| `parse-registry amcache` | `Amcache.hve` | [Amcache](../artifacts/amcache.md) |
| `parse-registry networks` | `SOFTWARE`, `SYSTEM` | [नेटवर्क](../artifacts/networks.md) |
| `parse-registry lsa-secrets` | `SECURITY` | [LSA सीक्रेट](../artifacts/lsa-secrets.md) |
| `parse-registry bcd` | `BCD` (और `BCD-Template`) | [बूट कॉन्फ़िगरेशन डेटा (BCD)](../artifacts/bcd.md) |
| `parse-registry app-compat` | `SOFTWARE`, `NTUSER.DAT` | [ऐप्लिकेशन संगतता](../artifacts/appcompat.md) |
| `parse-registry auditpol` | `SECURITY` | [ऑडिट नीति](../artifacts/auditpol.md) |
| `parse-registry office` | `NTUSER.DAT` | [Microsoft Office](../artifacts/office.md) |
| `parse-registry feature-usage` | `NTUSER.DAT` | [FeatureUsage, RecentApps और Taskbar पिन](../artifacts/featureusage.md) |
| `parse-registry group-policy` | `SOFTWARE`, `NTUSER.DAT` | [रजिस्ट्री में समूह नीति की स्थिति](../artifacts/group-policy.md#registry) |
| `parse-registry app-history` | `NTUSER.DAT` | [ऐप्लिकेशन इतिहास](../artifacts/app-history.md) |
| `parse-registry mru` | `NTUSER.DAT` | [हाल में उपयोग की गई (MRU) सूचियाँ](../artifacts/mru.md) |
| `parse-registry bam` | `SYSTEM` (उपयोगकर्ता नामों के लिए `SAM`, `SOFTWARE` के साथ) | [BAM / DAM](../artifacts/bam.md) |
| `parse-registry muicache` | `UsrClass.dat` | [MuiCache](../artifacts/muicache.md) |
| `parse-registry installed-programs` | `SOFTWARE`, `NTUSER.DAT` | [इंस्टॉल किए गए प्रोग्राम](../artifacts/installed-programs.md) |
| `parse-registry open-save-mru` | `NTUSER.DAT` | [खोलें और इस रूप में सहेजें संवाद](../artifacts/opensavemru.md) |
| `parse-registry persistence` | `SOFTWARE`, `SYSTEM`, `NTUSER.DAT`, `UsrClass.dat` | [रेजिस्ट्री ऑटोस्टार्ट](../artifacts/persistence.md) |
| `parse-registry read` | कोई भी primary registry hive | [रेजिस्ट्री हाइव](../artifacts/registry.md) |
| `parse-registry recent-docs` | `NTUSER.DAT` | [RecentDocs](../artifacts/recentdocs.md) |
| `parse-registry remote-access` | `NTUSER.DAT` (उपयोगकर्ता SIDs के लिए `SOFTWARE` के साथ) | [रिमोट एक्सेस (उपयोगकर्ता पक्ष)](../artifacts/remote-access.md) |
| `parse-registry sam` | `SAM` | [SAM स्थानीय खाते](../artifacts/sam.md) |
| `parse-registry security-settings` | `SOFTWARE`, `SYSTEM`, `NTUSER.DAT` | [सुरक्षा सेटिंग](../artifacts/security-settings.md) |
| `parse-registry services` | `SYSTEM` | [Windows सेवाएँ](../artifacts/services.md) |
| `parse-registry shimcache` | `SYSTEM` या export की गई AppCompatCache value | [ShimCache](../artifacts/shimcache.md) |
| `parse-registry system-info` | एक सिस्टम के `SYSTEM`, `SOFTWARE`, `SAM`, `SECURITY` | [सिस्टम जानकारी](../artifacts/system-info.md) |
| `parse-registry taskcache` | `SOFTWARE` | [टास्क शेड्यूलर कैश](../artifacts/taskcache.md) |
| `parse-registry usb` | `SYSTEM`, `SOFTWARE` और `NTUSER.DAT` के साथ | [USB डिवाइस](../artifacts/usb.md) |
| `parse-registry user-assist` | `NTUSER.DAT` | [UserAssist](../artifacts/userassist.md) |
| `parse-registry shell-bags` | `UsrClass.dat`, `NTUSER.DAT` | [ShellBags](../artifacts/shellbags.md) |

## [SQLite कमांड](sqlite.md) { #sqlite-commands }

| Command | Input आर्टिफ़ैक्ट | विस्तृत मार्गदर्शिका |
|---|---|---|
| `parse-sqlite activities-cache` | `ActivitiesCache.db` (उसकी `-wal` file के साथ) | [Windows टाइमलाइन](../artifacts/activities-cache.md) |
| `parse-sqlite notifications` | `wpndatabase.db` (उसकी `-wal` file के साथ) | [Windows सूचनाएँ](../artifacts/notifications.md) |
| `parse-sqlite browser` | `History`, `Cookies`, `Web Data`, `places.sqlite`, `cookies.sqlite`, `formhistory.sqlite` | [वेब ब्राउज़र](../artifacts/browser.md) |
| `parse-sqlite capability-access` | `CapabilityAccessManager.db`, `CapabilityConsentStorage.db` (उनकी `-wal` files के साथ) | [Capability Access Manager](../artifacts/capability-access.md) |
| `parse-sqlite event-transcript` | `EventTranscript.db` (उसकी `-wal` file के साथ) | [डायग्नोस्टिक डेटा](../artifacts/event-transcript.md) |
| `parse-sqlite windows-search` | `Windows.db`, `Windows-gather.db` (Windows 11 22H2 और बाद के संस्करण) | [Windows Search इंडेक्स](../artifacts/windows-search.md) |

## स्रोत types और format में बदलाव { #source-types-and-format-changes }

समूह उन formats का वर्णन करते हैं जिनका Juntei वर्तमान में समर्थन करता है। `parse-registry amcache`
`Amcache.hve` पढ़ता है; इसका अर्थ SQLite Amcache inventory databases का समर्थन नहीं है। आर्टिफ़ैक्ट parser
crates अलग रहते हैं ताकि किसी अन्य storage format का समर्थन स्वतंत्र रूप से जोड़ा जा सके।

पुराने flat parser नामों को ऊपर दिए गए source-and-artifact paths से बदल दिया गया है। मौजूदा
parser options को आर्टिफ़ैक्ट नाम के बाद रखें। `auto-parse` और मौजूदा registry subcommands
अपने नाम बनाए रखते हैं।

## [Persistence Hunter](persistence-hunter.md) { #persistence-hunter }

`juntei persistence-hunter` कई स्रोत formats में hunting करता है, इसलिए यह एक top-level विश्लेषण
command है। यह `parse-registry persistence` की पूर्ण configuration inventory को
131 checks, allow/block वर्गीकरण, payload metadata, coverage और timestamp correlation के साथ पूरक बनाता है।

## [समूह नीति विश्लेषण](gpo-analysis.md) { #group-policy-analysis }

`juntei gpo-analysis -f <NTDS.DIT> -o <DIR>` किसी domain controller के database से समूह नीति को offline दोबारा बनाता है, और उपलब्ध होने पर SYSVOL और संग्रहित computers का भी उपयोग करता है: GPOs और उनके बदलाव, links, permissions और WMI filters, हर GPO किन पर लागू होता है, उसके SYSVOL folder की settings, और हर computer के अनुसार उसने क्या लागू किया।

## [DPAPI](../artifacts/dpapi.md) { #dpapi }

`juntei parse-dpapi -d <DIR>` DPAPI master keys, CREDHIST, Credential Manager files, vaults, Wi-Fi profiles और Chromium browsers की `Local State` files में रखी keys को एक साथ, एक ही command के रूप में पढ़ता है, क्योंकि हर protected item को उसकी master key चाहिए। Key material के बिना यह बताता है कि clear में क्या संग्रहित है और collected `DPAPI_SYSTEM` क्या खोलता है; बाकी को `--password`, `--ntlm-hash`, `--pvk`, `--master-key` और `--dpapi-system` खोलते हैं। Secrets केवल `--reveal` के साथ लिखे जाते हैं।

## [इवेंट लॉग कार्विंग](carve-evtx.md) { #event-log-carving }

`juntei carve-evtx -f <FILE> -o <RESULTS>` किसी लॉग को क्लियर या डिलीट किए जाने के बाद बचे इवेंट लॉग चंक को डिस्क इमेज, खाली स्थान, पेजफ़ाइल या मेमोरी इमेज से पुनर्प्राप्त करता है, और Hayabusa के लिए हर चैनल का एक `.evtx` लॉग लिखता है। NTFS डिस्क इमेज पर यह लाइव लॉग के चंक छोड़ देता है और डिलीट किए गए लॉग को `$MFT` से दोबारा बनाता है।

## [YARA स्कैन](yara-scan.md) { #yara-scan }

`juntei yara-scan -d <EVIDENCE> -o <RESULTS>` एकत्र की गई फ़ाइलों को, जिनमें पुनर्प्राप्त क्वारंटाइन पेलोड और `$MFT` का रेज़िडेंट डेटा शामिल है, YARA नियमों से स्कैन करता है। डिफ़ॉल्ट रूप से यह YARA Forge Core पैकेज डाउनलोड करता है; `--ruleset extended` या `--ruleset full` व्यापक पैकेज चुनते हैं, और `--rules <FILE_OR_DIRECTORY>` स्थानीय नियमों से ऑफ़लाइन स्कैन करता है। यह स्कैन वैकल्पिक है और `auto-parse` से अलग है।

## Top-level उपयोग { #top-level-usage }

```text
Usage: juntei <COMMAND>

Commands:
  auto-parse          Discover and parse Windows evidence
  carve-evtx          Carve event-log chunks from disk images and memory
  ese-recover         Write a recovered copy of a dirty ESE database (its transaction logs replayed)
  gpo-analysis        Reconstruct Group Policy from ntds.dit, SYSVOL and collected computers
  help                Print this message or the help of the given subcommand(s)
  mount               Mount a VHDX or E01 disk image read-only (FUSE)
  parse-dpapi         Parse and decrypt DPAPI master keys, credentials, vaults, Wi-Fi profiles and browser keys
  parse-ese           Parse ESE databases
  parse-file          Parse file artifacts
  parse-ntfs          Parse NTFS artifacts
  parse-registry      Parse registry hives
  parse-sqlite        Parse SQLite databases
  persistence-hunter  Hunt offline Windows persistence
  super-timeline      Build a forensic timeline (optionally sorted)
  yara-scan           Scan collected files with local or YARA Forge rules

Options:
  -h, --help     Print help
  -V, --version  Print version
```

स्रोत pages command का उपयोग दोहराते हैं और छोटे उदाहरण देते हैं। आर्टिफ़ैक्ट मार्गदर्शिकाएँ
साक्ष्य, आउटपुट fields, सीमाएँ और जाँच की रणनीति समझाती हैं।
