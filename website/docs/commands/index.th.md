# รายการคำสั่ง { #command-list }

พาร์เซอร์แต่ละตัวถูกจัดกลุ่มตามชนิดของแหล่งข้อมูล เรียกใช้ `juntei --help`,
`juntei <SOURCE> --help` หรือ `juntei <SOURCE> <ARTIFACT> --help` เพื่อสำรวจคำสั่งเหล่านี้

```bash
juntei parse-ntfs --help
juntei parse-registry amcache --help
juntei parse-file prefetch -d evidence/ -o prefetch.csv
```

สำหรับการเก็บรวบรวมหลักฐาน Windows จากคอมพิวเตอร์หลายเครื่อง ให้ใช้
[`juntei auto-parse -d <EVIDENCE> -o <OUTPUT>`](auto-parse.md) คำสั่งนี้เรียกใช้คำสั่งที่จัดกลุ่มเดียวกัน
และจัดระเบียบผลลัพธ์และ log ตามคอมพิวเตอร์และหมวดหมู่การตรวจสอบ

สำหรับไทม์ไลน์ที่ครอบคลุมอาร์ติแฟกต์ที่พาร์สแล้ว ให้ใช้
[`juntei super-timeline -d <PARSED> -o SuperTimeline.csv`](super-timeline.md)
คำสั่งนี้ขยาย timestamp และติดป้ายกำกับความหมายของแต่ละค่า เอาต์พุตไม่ถูกเรียงลำดับโดยค่าเริ่มต้น
เพิ่ม `--sort` เพื่อเรียงตามลำดับเวลาและรวมรายการที่ซ้ำกัน ส่วน `auto-parse -j` ยังคงเก็บเรคคอร์ดเนทีฟไว้ตามเดิม

## [อิมเมจดิสก์](mount.md) { #disk-images }

| คำสั่ง | อินพุต | คู่มือโดยละเอียด |
|---|---|---|
| `mount` | อิมเมจดิสก์ VHDX / E01 / Ex01 | [การเมานต์อิมเมจดิสก์](mount.md) |

## [คำสั่ง ESE](user-activity.md) { #ese-commands }

| คำสั่ง | อาร์ติแฟกต์อินพุต | คู่มือโดยละเอียด |
|---|---|---|
| `parse-ese bits` | ESE `qmgr.db` (Windows 10 ขึ้นไป) | [งาน BITS](../artifacts/bits.md) |
| `parse-ese certlog` | ESE `<CA name>.edb` ใน `Windows\System32\CertLog` | [ฐานข้อมูลผู้ออกใบรับรองของ AD CS](../artifacts/certlog.md) |
| `parse-ese ntds` | ESE `ntds.dit` (ฐานข้อมูล Active Directory ของ domain controller) | [บัญชี Active Directory](../artifacts/ntds.md) |
| `parse-ese srum` | ESE `SRUDB.dat` | [SRUM](../artifacts/srum.md) |
| `parse-ese ual` | ESE `Current.mdb`, `{GUID}.mdb`, `SystemIdentity.mdb` | [การบันทึกการเข้าถึงของผู้ใช้ (UAL)](../artifacts/ual.md) |
| `parse-ese webcache` | ESE `WebCacheV01.dat` | [Internet Explorer และ Edge รุ่นเก่า](../artifacts/webcache.md) |
| `parse-ese windows-search` | ESE `Windows.edb` (Windows 7 ถึง Windows 11 21H2) | [ดัชนี Windows Search](../artifacts/windows-search.md) |

คำสั่ง `parse-ese` จะเล่นซ้ำบันทึกธุรกรรมที่อยู่ข้างฐานข้อมูลที่อยู่ในสถานะ dirty ในหน่วยความจำ
`juntei ese-recover -f <FILE> -o <FILE>` จะเขียนสำเนาที่กู้คืนแล้วของฐานข้อมูลที่อยู่ในสถานะ dirty
สำหรับเครื่องมืออื่น ดู [การเล่นซ้ำล็อก ESE](ese-recover.md)

## [คำสั่งสำหรับไฟล์](execution.md) { #file-commands }

| คำสั่ง | อาร์ติแฟกต์อินพุต | คู่มือโดยละเอียด |
|---|---|---|
| `parse-file clr-usage-logs` | `CLR_v4.0*\UsageLogs\<program>.log` | [บันทึกการใช้งาน .NET CLR](../artifacts/clr-usage-logs.md) |
| `parse-file cryptnet-url-cache` | `CryptnetUrlCache\MetaData` และ `Content` | [CryptnetUrlCache](../artifacts/cryptnet-url-cache.md) |
| `parse-file defender-history` | `DetectionHistory\<nn>\<GUID>` | [ประวัติการตรวจจับของ Defender](../artifacts/defender-history.md) |
| `parse-file defender-logs` | `MPLog-*.log`, `MPDetection-*.log` | [บันทึกการป้องกันของ Defender](../artifacts/defender-logs.md) |
| `parse-file defender-quarantine` | ทรีหรือรายการกักกันของ Defender | [ข้อมูลที่ Defender กักกัน](../artifacts/defender-quarantine.md) |
| `parse-file firewall` | `pfirewall.log`, `pfirewall.log.old` และล็อกในพาธอื่น | [บันทึกของไฟร์วอลล์ Windows](../artifacts/firewall.md) |
| `parse-file group-policy` | `Registry.pol`, `GPT.ini`, `GptTmpl.inf`, `scripts.ini`, `psscripts.ini`, XML | [ไฟล์นโยบายกลุ่ม](../artifacts/group-policy.md#files) |
| `parse-file iis` | IIS W3C / HTTPERR | [ล็อก IIS W3C และ HTTPERR](execution.md#parse-file-iis) |
| `parse-file jump-lists` | `*.automaticDestinations-ms`, `*.customDestinations-ms` | [Jump Lists](../artifacts/jump-lists.md) |
| `parse-file lnk` | `*.lnk` | [ทางลัด LNK](../artifacts/lnk.md) |
| `parse-file notepad-tabs` | ไฟล์ `TabState` และ `WindowState` ของ Notepad | [แท็บของ Notepad](../artifacts/notepad-tabs.md) |
| `parse-file outlook` | `*.pst`, `*.ost`, `*.msg`, `*.oft` | [Outlook](../artifacts/outlook.md) |
| `parse-file powershell-history` | `PSReadLine\*_history.txt` | [ประวัติ PowerShell](../artifacts/powershell-history.md) |
| `parse-file powershell-transcript` | `PowerShell_transcript.*.txt` | [ทรานสคริปต์ PowerShell](../artifacts/powershell-transcripts.md) |
| `parse-file pca` | `PcaAppLaunchDic.txt`, `PcaGeneralDb*.txt` | [บันทึกของตัวช่วยความเข้ากันได้ของโปรแกรม](../artifacts/pca.md) |
| `parse-file prefetch` | `*.pf` | [Prefetch](../artifacts/prefetch.md) |
| `parse-file rdp-cache` | `Cache????.bin`, `bcache*.bmc` | [แคชบิตแมปของ RDP](../artifacts/rdp-cache.md) |
| `parse-file recycle-bin` | `$Recycle.Bin\<SID>\$I*` | [ถังรีไซเคิล](../artifacts/recycle-bin.md) |
| `parse-file remote-access` | `connection_trace.txt`, `file_transfer_trace.txt`, `*.trace`, `Connections_incoming.txt`, `Connections.txt`, `TeamViewer*_Logfile.log`, `SPLog.txt`, `FTCLog.txt`, ล็อกของ RustDesk, `log.txt` ของ Atera, `user.config` ของ ScreenConnect | [บันทึกของเครื่องมือเข้าถึงระยะไกล](../artifacts/remote-access-logs.md) |
| `parse-file scheduled-tasks` | `Windows\System32\Tasks\...`, `Windows\Tasks\*.job`, XML ของงานที่ส่งออกมา | [ไฟล์งานตามกำหนดเวลา](../artifacts/scheduled-tasks.md) |
| `parse-file shell-history` | `.bash_history`, `.sh_history`, `.zsh_history`, `.zhistory`, `fish_history`, `.python_history`, `.node_repl_history` | [ประวัติเชลล์ Unix และ REPL](../artifacts/shell-history.md) |
| `parse-file thumbcache` | `thumbcache_*.db`, `thumbcache_idx.db` | [แคชรูปขนาดย่อ](../artifacts/thumbcache.md) |
| `parse-file web-access-logs` | `access.log`, `access_log`, `localhost_access_log.*.txt` และสำเนาที่ถูกหมุนเวียนหรือบีบอัดด้วย gzip | [บันทึกการเข้าถึงเว็บ](../artifacts/web-access-logs.md) |
| `parse-file wmi-repository` | `OBJECTS.DATA`, `INDEX.BTR`, `MAPPING*.MAP` | [คลังข้อมูล WMI](../artifacts/wmi-repository.md) |

## [คำสั่ง NTFS](filesystem.md) { #ntfs-commands }

| คำสั่ง | อาร์ติแฟกต์อินพุต | คู่มือโดยละเอียด |
|---|---|---|
| `parse-ntfs boot` | `$Boot` หรืออิมเมจวอลุ่ม NTFS | [บูตเซกเตอร์ ($Boot)](../artifacts/boot.md) |
| `parse-ntfs i30` | `$I30` (`$INDEX_ALLOCATION`) หรืออิมเมจดิสก์ | [ดัชนีไดเรกทอรี ($I30)](../artifacts/i30.md) |
| `parse-ntfs logfile` | NTFS `$LogFile` | [บันทึกธุรกรรม NTFS](../artifacts/logfile.md) |
| `parse-ntfs mft` | NTFS `$MFT` | [ตารางไฟล์หลัก](../artifacts/mft.md) |
| `parse-ntfs secure-sds` | `$Secure:$SDS` (`$Secure_$SDS`) | [ตัวบอกความปลอดภัย ($Secure:$SDS)](../artifacts/secure-sds.md) |
| `parse-ntfs usn-journal` | `$UsnJrnl:$J` | [บันทึก USN](../artifacts/usn-journal.md) |

## [คำสั่งรีจิสทรี](security-registry.md) { #registry-commands }

| คำสั่ง | อาร์ติแฟกต์อินพุต | คู่มือโดยละเอียด |
|---|---|---|
| `parse-registry amcache` | `Amcache.hve` | [Amcache](../artifacts/amcache.md) |
| `parse-registry networks` | `SOFTWARE`, `SYSTEM` | [เครือข่าย](../artifacts/networks.md) |
| `parse-registry lsa-secrets` | `SECURITY` | [ความลับ LSA](../artifacts/lsa-secrets.md) |
| `parse-registry bcd` | `BCD` (และ `BCD-Template`) | [การกำหนดค่าบูต (BCD)](../artifacts/bcd.md) |
| `parse-registry app-compat` | `SOFTWARE`, `NTUSER.DAT` | [ความเข้ากันได้ของแอปพลิเคชัน](../artifacts/appcompat.md) |
| `parse-registry auditpol` | `SECURITY` | [นโยบายการตรวจสอบ](../artifacts/auditpol.md) |
| `parse-registry office` | `NTUSER.DAT` | [Microsoft Office](../artifacts/office.md) |
| `parse-registry feature-usage` | `NTUSER.DAT` | [FeatureUsage, RecentApps และรายการที่ปักหมุดบนแถบงาน](../artifacts/featureusage.md) |
| `parse-registry group-policy` | `SOFTWARE`, `NTUSER.DAT` | [สถานะนโยบายกลุ่มในรีจิสทรี](../artifacts/group-policy.md#registry) |
| `parse-registry app-history` | `NTUSER.DAT` | [ประวัติแอปพลิเคชัน](../artifacts/app-history.md) |
| `parse-registry mru` | `NTUSER.DAT` | [รายการ MRU](../artifacts/mru.md) |
| `parse-registry bam` | `SYSTEM` (พร้อม `SAM`, `SOFTWARE` สำหรับชื่อผู้ใช้) | [BAM / DAM](../artifacts/bam.md) |
| `parse-registry muicache` | `UsrClass.dat` | [MuiCache](../artifacts/muicache.md) |
| `parse-registry installed-programs` | `SOFTWARE`, `NTUSER.DAT` | [โปรแกรมที่ติดตั้ง](../artifacts/installed-programs.md) |
| `parse-registry open-save-mru` | `NTUSER.DAT` | [กล่องโต้ตอบเปิดและบันทึกเป็น](../artifacts/opensavemru.md) |
| `parse-registry persistence` | `SOFTWARE`, `SYSTEM`, `NTUSER.DAT`, `UsrClass.dat` | [การเริ่มอัตโนมัติผ่านรีจิสทรี](../artifacts/persistence.md) |
| `parse-registry read` | ไฮฟ์รีจิสทรีหลักใดก็ได้ | [ไฮฟ์รีจิสทรี](../artifacts/registry.md) |
| `parse-registry recent-docs` | `NTUSER.DAT` | [RecentDocs](../artifacts/recentdocs.md) |
| `parse-registry remote-access` | `NTUSER.DAT` (พร้อม `SOFTWARE` สำหรับ SID ของผู้ใช้) | [การเข้าถึงระยะไกล (ฝั่งผู้ใช้)](../artifacts/remote-access.md) |
| `parse-registry sam` | `SAM` | [บัญชีภายในเครื่อง SAM](../artifacts/sam.md) |
| `parse-registry security-settings` | `SOFTWARE`, `SYSTEM`, `NTUSER.DAT` | [การตั้งค่าความปลอดภัย](../artifacts/security-settings.md) |
| `parse-registry services` | `SYSTEM` | [บริการ Windows](../artifacts/services.md) |
| `parse-registry shimcache` | `SYSTEM` หรือค่า AppCompatCache ที่ส่งออกมา | [ShimCache](../artifacts/shimcache.md) |
| `parse-registry system-info` | `SYSTEM`, `SOFTWARE`, `SAM`, `SECURITY` ของระบบเดียว | [ข้อมูลระบบ](../artifacts/system-info.md) |
| `parse-registry taskcache` | `SOFTWARE` | [แคช Task Scheduler](../artifacts/taskcache.md) |
| `parse-registry usb` | `SYSTEM` พร้อม `SOFTWARE` และ `NTUSER.DAT` | [อุปกรณ์ USB](../artifacts/usb.md) |
| `parse-registry user-assist` | `NTUSER.DAT` | [UserAssist](../artifacts/userassist.md) |
| `parse-registry shell-bags` | `UsrClass.dat`, `NTUSER.DAT` | [ShellBags](../artifacts/shellbags.md) |

## [คำสั่ง SQLite](sqlite.md) { #sqlite-commands }

| คำสั่ง | อาร์ติแฟกต์อินพุต | คู่มือโดยละเอียด |
|---|---|---|
| `parse-sqlite activities-cache` | `ActivitiesCache.db` (พร้อมไฟล์ `-wal`) | [ไทม์ไลน์ของ Windows](../artifacts/activities-cache.md) |
| `parse-sqlite notifications` | `wpndatabase.db` (พร้อมไฟล์ `-wal`) | [การแจ้งเตือนของ Windows](../artifacts/notifications.md) |
| `parse-sqlite browser` | `History`, `Cookies`, `Web Data`, `places.sqlite`, `cookies.sqlite`, `formhistory.sqlite` | [เว็บเบราว์เซอร์](../artifacts/browser.md) |
| `parse-sqlite capability-access` | `CapabilityAccessManager.db`, `CapabilityConsentStorage.db` (พร้อมไฟล์ `-wal` ของแต่ละฐานข้อมูล) | [Capability Access Manager](../artifacts/capability-access.md) |
| `parse-sqlite event-transcript` | `EventTranscript.db` (พร้อมไฟล์ `-wal`) | [ข้อมูลการวินิจฉัย](../artifacts/event-transcript.md) |
| `parse-sqlite windows-search` | `Windows.db`, `Windows-gather.db` (Windows 11 22H2 ขึ้นไป) | [ดัชนี Windows Search](../artifacts/windows-search.md) |

## ชนิดของแหล่งข้อมูลและการเปลี่ยนแปลงรูปแบบ { #source-types-and-format-changes }

กลุ่มต่าง ๆ อธิบายรูปแบบที่ Juntei รองรับในปัจจุบัน `parse-registry amcache` อ่าน
`Amcache.hve` ซึ่งไม่ได้หมายความว่ารองรับฐานข้อมูล inventory ของ Amcache แบบ SQLite crate ของพาร์เซอร์อาร์ติแฟกต์
ยังคงแยกจากกัน เพื่อให้สามารถเพิ่มการรองรับรูปแบบการจัดเก็บอื่นได้อย่างอิสระ

ชื่อพาร์เซอร์แบบแบนเดิมถูกแทนที่ด้วยพาธแบบแหล่งข้อมูลและอาร์ติแฟกต์ข้างต้นแล้ว ให้ใส่ตัวเลือกของพาร์เซอร์
ที่มีอยู่เดิมไว้หลังชื่ออาร์ติแฟกต์ `auto-parse` และคำสั่งย่อยรีจิสทรีที่มีอยู่เดิม
ยังคงใช้ชื่อเดิม

## [Persistence Hunter](persistence-hunter.md) { #persistence-hunter }

`juntei persistence-hunter` ล่าหาร่องรอยข้ามรูปแบบแหล่งข้อมูลหลายแบบ จึงเป็นคำสั่งวิเคราะห์ระดับบนสุด
คำสั่งนี้เสริม inventory การกำหนดค่าแบบครบถ้วนจาก `parse-registry persistence` ด้วย
การตรวจสอบ 131 รายการ การจำแนกแบบ allow/block เมทาดาทาของ payload ความครอบคลุม (coverage) และการเชื่อมโยง timestamp

## [การวิเคราะห์นโยบายกลุ่ม](gpo-analysis.md) { #group-policy-analysis }

`juntei gpo-analysis -f <NTDS.DIT> -o <DIR>` สร้างนโยบายกลุ่มขึ้นใหม่แบบออฟไลน์จากฐานข้อมูลของ domain controller พร้อม SYSVOL และคอมพิวเตอร์ที่เก็บรวบรวมมาเมื่อมีอยู่ ได้แก่ GPO พร้อมการเปลี่ยนแปลง ลิงก์ สิทธิ์ และตัวกรอง WMI ของ GPO เหล่านั้น GPO แต่ละรายการมีผลกับใคร การตั้งค่าในโฟลเดอร์ SYSVOL ของ GPO และสิ่งที่คอมพิวเตอร์แต่ละเครื่องระบุว่าได้นำไปใช้แล้ว

## [DPAPI](../artifacts/dpapi.md) { #dpapi }

`juntei parse-dpapi -d <DIR>` อ่านมาสเตอร์คีย์ของ DPAPI, CREDHIST, ไฟล์ของ Credential Manager, vault, โปรไฟล์ Wi-Fi และคีย์ในไฟล์ `Local State` ของเบราว์เซอร์ Chromium ไปพร้อมกันด้วยคำสั่งเดียว เพราะรายการที่ได้รับการป้องกันแต่ละรายการต้องใช้มาสเตอร์คีย์ของตน หากไม่มีข้อมูลคีย์ คำสั่งนี้จะรายงานสิ่งที่เก็บไว้โดยไม่ได้เข้ารหัส และสิ่งที่ `DPAPI_SYSTEM` ที่เก็บรวบรวมมาเปิดได้ ส่วน `--password`, `--ntlm-hash`, `--pvk`, `--master-key` และ `--dpapi-system` ใช้เปิดส่วนที่เหลือ ความลับจะถูกเขียนลงเอาต์พุตเฉพาะเมื่อใช้ `--reveal` เท่านั้น

## [การกู้คืนล็อกเหตุการณ์แบบ carving](carve-evtx.md) { #event-log-carving }

`juntei carve-evtx -f <FILE> -o <RESULTS>` กู้คืนชังก์ของล็อกเหตุการณ์ที่ยังหลงเหลืออยู่หลังจากล็อกถูกล้างหรือถูกลบ จากอิมเมจดิสก์ พื้นที่ว่าง ไฟล์เพจ หรืออิมเมจหน่วยความจำ แล้วเขียนล็อก `.evtx` หนึ่งไฟล์ต่อหนึ่งแชนเนลสำหรับ Hayabusa บนอิมเมจดิสก์ NTFS คำสั่งนี้จะตัดชังก์ของล็อกที่ใช้งานอยู่ออก และสร้างล็อกที่ถูกลบขึ้นใหม่จาก `$MFT`

## [การสแกน YARA](yara-scan.md) { #yara-scan }

`juntei yara-scan -d <EVIDENCE> -o <RESULTS>` สแกนไฟล์ที่เก็บรวบรวมมา รวมถึงเพย์โหลดกักกันที่กู้คืนแล้วและข้อมูล resident ของ `$MFT` ด้วยกฎ YARA โดยค่าเริ่มต้นจะดาวน์โหลดแพ็กเกจ YARA Forge Core ส่วน `--ruleset extended` หรือ `--ruleset full` จะเลือกแพ็กเกจที่ครอบคลุมกว้างขึ้น และ `--rules <FILE_OR_DIRECTORY>` จะสแกนแบบออฟไลน์ด้วยกฎในเครื่อง การสแกนนี้เป็นตัวเลือกเสริมและแยกจาก `auto-parse`

## การใช้งานระดับบนสุด { #top-level-usage }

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

หน้าแหล่งข้อมูลแสดงวิธีใช้คำสั่งและให้ตัวอย่างสั้น ๆ ส่วนคู่มืออาร์ติแฟกต์อธิบาย
หลักฐาน ฟิลด์เอาต์พุต ข้อจำกัด และกลยุทธ์การตรวจสอบ
