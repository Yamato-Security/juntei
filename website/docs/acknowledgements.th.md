# กิตติกรรมประกาศ { #acknowledgements }

Juntei เกิดขึ้นได้เพราะชุมชน DFIR และชุมชนโอเพนซอร์สได้เผยแพร่พาร์เซอร์ งานวิจัยด้านรูปแบบไฟล์
เอาต์พุตอ้างอิง ข้อกำหนด และหลักฐานสำหรับการทดสอบ โปรเจกต์ด้านล่างมีส่วนช่วยในการพัฒนา การตรวจสอบความถูกต้อง
การตั้งชื่อฟิลด์ หรือการกำหนดเอาต์พุตที่นักวิเคราะห์คาดหวัง การมีชื่ออยู่ในรายการนี้ไม่ได้หมายความว่าโค้ดของโปรเจกต์นั้น
ถูกรวมอยู่ใน Juntei โปรดตรวจสอบสัญญาอนุญาตของแต่ละโปรเจกต์ด้วยตนเอง

## พาร์เซอร์พื้นฐานที่ดูแลโดย Yamato Security { #parser-foundations-maintained-by-yamato-security }

| ส่วนของ Juntei | พาร์เซอร์ที่ดูแล | ต้นทาง/พื้นฐาน |
|---|---|---|
| Amcache | [ys-amcache-parser](https://github.com/Yamato-Security/ys-amcache-parser) | [Security Ronin amcache-forensic](https://github.com/SecurityRonin/amcache-forensic) |
| `$MFT` | [ys-ntfs-parser](https://github.com/Yamato-Security/ys-ntfs-parser) (crate `mft`) | [Omer Ben-Amram mft](https://github.com/omerbenamram/mft) |
| Prefetch | [ys-prefetch-parser](https://github.com/Yamato-Security/ys-prefetch-parser) | [ForensicRS frnsc-prefetch](https://github.com/ForensicRS/frnsc-prefetch) |
| USN Journal | [ys-ntfs-parser](https://github.com/Yamato-Security/ys-ntfs-parser) (crate `usn`) | [Sootmark usn](https://github.com/Sootmark/usn) |
| NTFS `$LogFile` | [ys-ntfs-parser](https://github.com/Yamato-Security/ys-ntfs-parser) (crate `logfile`) | [Sootmark ntfslog](https://github.com/Sootmark/ntfslog) |
| ดัชนีไดเรกทอรี (`$I30`) | [ys-ntfs-parser](https://github.com/Yamato-Security/ys-ntfs-parser) (crate `mft`, โมดูล `i30`) | งานวิจัยด้าน index slack ที่ระบุไว้ด้านล่าง |
| NTFS `$Boot`, `$Secure:$SDS` | [ys-ntfs-parser](https://github.com/Yamato-Security/ys-ntfs-parser) (crate `boot` และ `secure`) | MS-DTYP ของ Microsoft และงานวิจัย NTFS ที่ระบุไว้ด้านล่าง |
| SRUM, UAL / ESE | [ys-srum-parser](https://github.com/Yamato-Security/ys-srum-parser) | [Sootmark srum](https://github.com/Sootmark/srum) และ [ese](https://github.com/Sootmark/ese) |
| เว็บเบราว์เซอร์ / SQLite | [ys-browser-parser](https://github.com/Yamato-Security/ys-browser-parser) | [Sootmark browser](https://github.com/Sootmark/browser), [sqlite](https://github.com/Sootmark/sqlite) และ [plist](https://github.com/Sootmark/plist) |
| LNK | [ys-lnk-parser](https://github.com/Yamato-Security/ys-lnk-parser) | [Sootmark shell](https://github.com/Sootmark/shell) |
| Jump Lists | [ys-jump-lists-parser](https://github.com/Yamato-Security/ys-jump-lists-parser) | งานด้าน compound file และ Jump List ของ Sootmark shell |
| ShimCache | [ys-shimcache-parser](https://github.com/Yamato-Security/ys-shimcache-parser) | [Security Ronin shimcache-forensic](https://github.com/SecurityRonin/shimcache-forensic) |
| Defender | [ys-defender-history-parser](https://github.com/Yamato-Security/ys-defender-history-parser) | [Sootmark defender](https://github.com/Sootmark/defender) |
| Outlook | [ys-outlook-parser](https://github.com/Yamato-Security/ys-outlook-parser) | [Microsoft outlook-pst-rs](https://github.com/microsoft/outlook-pst-rs) |
| อิมเมจดิสก์ VHDX (`mount`, `auto-parse --vhdx`) | [ys-vhdx-parser](https://github.com/Yamato-Security/ys-vhdx-parser) (Security Ronin `vhdx-core`) และ [ntfs-core](https://github.com/SecurityRonin/ntfs-forensic) ให้บริการไฟล์ผ่าน [fuser](https://github.com/cberner/fuser) | MS-VHDX ของ Microsoft |
| E01 / Ex01 (`mount`, `auto-parse --e01`) | [ys-e01-parser](https://github.com/Yamato-Security/ys-e01-parser) | [ewf-image](https://github.com/ebrig/ewf-image) (Apache-2.0); [libewf](https://github.com/libyal/libewf) (EWF1/EWF2) |
| รีจิสทรี | [ys-registry-parser](https://github.com/Yamato-Security/ys-registry-parser) | งานวิจัยด้านรูปแบบรีจิสทรีและการกู้คืนข้อมูลที่ระบุไว้ด้านล่าง |

## เครื่องมืออ้างอิงและการตรวจสอบโดยอิสระ { #reference-tools-and-independent-validation }

- [คลังข้อมูล WMI](artifacts/wmi-repository.md) — ใช้คำอธิบายรูปแบบและผลอ้างอิงอิสระในการพัฒนาและทดสอบตัวอ่านออฟไลน์ [Joachim Metz, dtformats](https://github.com/libyal/dtformats/blob/main/documentation/WMI%20repository%20file%20format.asciidoc) · [Mandiant FLARE, python-cim](https://github.com/mandiant/flare-wmi/tree/master/python-cim) · [Sootmark WMI](https://github.com/Sootmark/wmi/tree/68c85870619a2a081d96857ab4da584858ddf360/tests/oracle)
- [**PyrsistenceSniper**](https://github.com/hexastrike/PyrsistenceSniper) โดย Hexastrike
  เป็นแหล่งที่มาของแคตตาล็อกการตรวจสอบการคงอยู่ (persistence) allowlist เริ่มต้น สแนปช็อต LOLBAS และพฤติกรรมอ้างอิง
  สำหรับคำสั่ง `persistence-hunter` ที่เขียนด้วย Rust แบบเนทีฟ สัญญาอนุญาต MIT และประกาศลิขสิทธิ์ของโปรเจกต์นี้
  ถูกเก็บรักษาไว้ใน `THIRD_PARTY_NOTICES/PyrsistenceSniper-LICENSE.txt` ส่วน
  [PersistenceSniper](https://github.com/last-byte/PersistenceSniper) ต้นฉบับเป็นแรงบันดาลใจให้กับโปรเจกต์ Python ดังกล่าว
  ดูประวัติความเป็นมาทั้งหมดได้ที่[กิตติกรรมประกาศของ Persistence Hunter](persistence-hunter/acknowledgements.md)

- [**Boreal**](https://github.com/vthib/boreal) โดย Vincent Thiberville คือเอนจิน Rust ที่เข้ากันได้กับ YARA ซึ่งคอมไพล์รวมอยู่ในคำสั่ง `yara-scan` (สัญญาอนุญาต MIT หรือ Apache-2.0 โดยมีประกาศอยู่ใน `THIRD_PARTY_NOTICES/crates.txt`)
- [**YARA Forge**](https://github.com/YARAHQ/yara-forge) ซึ่ง Florian Roth ดูแลภายใต้ YARAHQ รวบรวมแพ็กเกจกฎ Core, Extended และ Full ที่ `yara-scan` ดาวน์โหลดเมื่อร้องขอ กฎยังคงเป็นผลงานของผู้เขียนแต่ละรายภายใต้สัญญาอนุญาตของตน และ Juntei จะบันทึกซอร์สที่ดาวน์โหลดไว้พร้อมกับชุดผลลัพธ์แต่ละชุด
- [**Sigma**](https://github.com/SigmaHQ/sigma) ซึ่ง Florian Roth และ Thomas Patzke สร้างขึ้นและชุมชน SigmaHQ ดูแล เป็นรูปแบบกฎของ `parse-file iis --sigma` และ `auto-parse --sigma` [กฎ IIS](https://github.com/Yamato-Security/iis-sigma-rules) ที่มาพร้อมกับ Juntei ใช้ร่วมกับ Kumade และประกอบด้วยกฎเว็บเซิร์ฟเวอร์ของ SigmaHQ รวมถึงงานที่ดัดแปลงจาก BLuef0x27, OffSeq, Lars Ostmann และ Axon Consulting Services โดย [แหล่งที่มาของกฎ IIS](https://github.com/Yamato-Security/juntei/blob/main/THIRD_PARTY_NOTICES/iis/README.md) ระบุเครดิตของแต่ละแหล่ง กฎเหล่านี้ประเมินผลด้วย [fork](https://github.com/Yamato-Security/sigma-rust) ของ [**sigma-rust**](https://github.com/jopohl/sigma-rust) ของ Johannes Pohl ที่ Yamato Security ดูแล ซึ่งรองรับกฎสหสัมพันธ์ (correlation) ด้วย
- [**evtx**](https://github.com/omerbenamram/evtx) ของ Omer Ben-Amram อ่านบันทึกเหตุการณ์ที่เป็นที่มาของเวลาการเปลี่ยนแปลงใน `persistence-hunter` และอ่านเรคคอร์ดในชังก์ที่ `carve-evtx` กู้คืนได้

- **ข้อกำหนด regf** และ **yarp** ของ Maxim Suhanov มีส่วนช่วยในเรื่องโครงสร้างรีจิสทรี การเล่นซ้ำ (replay) บันทึกธุรกรรม
  และการกู้คืนเรคคอร์ดที่ถูกลบ ส่วน **dfir_ntfs** ของเขาเป็นข้อมูลอ้างอิงสำหรับเรคคอร์ด INDX และการกู้คืน (carving) ข้อมูลจาก index slack
- **INDXRipper** ของ Harel Segev เป็นอีกหนึ่งข้อมูลอ้างอิงสำหรับการกู้คืนชื่อไฟล์จาก index slack
- **dfir_ntfs**, **LogFileParser** ของ Joakim Schicht และ **ntfs-linker** ของ Stroz Friedberg มีส่วนช่วยในการตรวจสอบความถูกต้อง
  และการตีความ `$LogFile` ส่วน **go-ntfs** ของ Velocidex เป็นแหล่งหลักฐาน NTFS สาธารณะสำหรับการทดสอบ
- โปรเจกต์ของ Joachim Metz / libyal ได้แก่ **libregf**, **libfsntfs**, **libscca**, **libfwsi**, **libesedb** และ
  **libpff** ให้ข้อมูลวิจัยด้านรูปแบบไฟล์อย่างละเอียดและเป็นข้อมูลอ้างอิงการพาร์สโดยอิสระ
- **dissect.esedb**, **dissect.ntfs** และ **dissect.target** ของ Fox-IT ให้การตีความ SRUM, UAL,
  `$Secure:$SDS`, SAM และ Defender โดยอิสระ ซึ่งใช้ระหว่างการตรวจสอบความถูกต้อง
- **SIDR** ของ Stroz Friedberg และ `esedbexport` ของ libyal เป็นการอ่านดัชนี Windows Search โดยอิสระ
  ร่วมกับบันทึก **esedb-kb** ของ libyal เกี่ยวกับตารางของดัชนี และซอร์สโค้ด **Extensible Storage Engine**
  ที่ Microsoft เผยแพร่สำหรับรูปแบบของเรคคอร์ด ส่วนโมดูล **sqlite3** ของ Python และปลั๊กอิน `search` ของ
  **dissect.target** ของ Fox-IT เป็นการอ่านดัชนีในรูปแบบ SQLite โดยอิสระ
- `fsstat` ของ **The Sleuth Kit** เป็นข้อมูลอ้างอิงสำหรับบูตเซกเตอร์ NTFS ของวอลุ่มที่สร้างด้วย
  `mkntfs`
- เครื่องมือบางส่วนของ Eric Zimmerman เป็นที่มาของชื่อฟิลด์และความคาดหวังของผู้ตรวจพิสูจน์ที่ใช้ในการเปรียบเทียบ
- **regipy**, **python-registry**, **Notatin** และ **artemis** ให้พาร์เซอร์รีจิสทรีที่ใช้เปรียบเทียบ
  ชุดทดสอบ หรือตัวอย่างการตีความ
- **LnkParse3**, **lnk_parser** และ **jumplist_parser** ของ AbdulRhmanAlfaifi และ JLECmd ให้พฤติกรรม
  LNK/Jump List โดยอิสระและกรณีทดสอบสาธารณะ
- **prefetch-forensic** ของ Security Ronin และโปรเจกต์ **forensicnomicon** มีส่วนช่วยในข้อสังเกตที่มีคุณค่าสูง
  ด้าน Prefetch/Amcache/ShimCache ของ Juntei
- **defender-dump** และ dissect.target เป็นโปรแกรมที่เขียนขึ้นแยกต่างหากซึ่งช่วยให้เข้าใจโครงสร้างการกักกัน (quarantine) ของ Defender
  และพฤติกรรมการแยกไฟล์อย่างปลอดภัย
- **wddh-parser** ของ Orange Cyberdefense อธิบายรูปแบบประวัติการตรวจจับของ Defender ไว้อย่างละเอียด และตัวอย่างของโปรเจกต์นี้
  มาพร้อมกับค่าที่ WMI รายงานสำหรับตัวอย่างเหล่านั้น พาร์เซอร์ `windefender_history` ของ Plaso และอาร์ติแฟกต์
  `Windows.Applications.DefenderHistory` ของ Velociraptor เป็นข้อมูลอ้างอิงที่เป็นอิสระต่อกัน
- **mplog_parser** ของ Intrinsec เป็นข้อมูลอ้างอิงสำหรับล็อกการป้องกันของ Defender ร่วมกับคำอธิบายรายการในล็อกของ
  **CrowdStrike** และ **artefacts.help** ส่วน DFIR Artifact Museum ให้ล็อกสาธารณะ
- **Plaso**, **Chainsaw** และ **Velociraptor** ให้การเปรียบเทียบพาร์เซอร์ หลักฐานสำหรับการทดสอบ หรือพฤติกรรมอ้างอิง
  ที่เน้นการเก็บรวบรวมข้อมูลสำหรับอาร์ติแฟกต์หลายประเภท
- **Hindsight** ของ Obsidian Forensics และนิยามของ **SQLiteHunter** ของ Velocidex เป็นข้อมูลอ้างอิงสำหรับ
  ประวัติ การดาวน์โหลด คุกกี้ และประวัติฟอร์มของเบราว์เซอร์
- พาร์เซอร์ `windows_timeline` ของ **Plaso**, นิยาม ActivitiesCache ของ **SQLiteHunter** ของ Velocidex
  และปลั๊กอิน activitiescache ของ **dissect.target** เป็นข้อมูลอ้างอิงสำหรับฐานข้อมูลไทม์ไลน์ของ Windows
  โดยมี Plaso และ dissect.database เป็นการอ่านผลอย่างเป็นอิสระ ส่วน DFIR Artifact Museum
  ให้ฐานข้อมูลทดสอบสาธารณะของตน
- ปลั๊กอิน `cam` ของ **dissect.target** และฐานข้อมูลทดสอบของปลั๊กอินนั้นเป็นข้อมูลอ้างอิงสำหรับฐานข้อมูลของ
  Capability Access Manager
- พาร์เซอร์ EventTranscript ของ **Plaso** และฐานข้อมูลทดสอบของพาร์เซอร์นั้นเป็นข้อมูลอ้างอิงสำหรับข้อมูลการวินิจฉัย
  (`EventTranscript.db`) และฐานข้อมูลทดสอบของ Plaso อยู่ในการทดสอบของ Juntei
- พาร์เซอร์ `windows_push_notification` ของ **Plaso** และนิยามบริการการแจ้งเตือนของ **SQLiteHunter** ของ Velocidex
  ร่วมกับอาร์ติแฟกต์ `Windows.Forensics.NotificationsDatabase` สำหรับ **Velociraptor** ของ Zane Gittins
  เป็นข้อมูลอ้างอิงสำหรับฐานข้อมูลการแจ้งเตือนของ Windows ร่วมกับเอกสารของ Microsoft ที่อธิบายสคีมาของโทสต์
  ไทล์ และแบดจ์ ส่วนฐานข้อมูลทดสอบของ Plaso อยู่ในการทดสอบของ Juntei
- **dissect.database** ของ Fox-IT เป็นการอ่านผลอย่างเป็นอิสระสำหรับบัญชี Active Directory ใน `ntds.dit`
  โดยมีตัวอ่าน ESE ของ **impacket** จาก Fortra เป็นการอ่าน `link_table` อีกชุดหนึ่ง
  ชุดทดสอบของ dissect.database ให้ฐานข้อมูลของ domain controller ในแล็บ GOAD และฐานข้อมูล AD LDS
- **impacket** ของ Fortra (โมดูล `dpapi` และ `secretsdump`) เป็นการอ่านผลอย่างเป็นอิสระสำหรับมาสเตอร์คีย์ของ DPAPI, CREDHIST, ข้อมูลรับรอง, vault, คีย์ Wi-Fi และ `DPAPI_SYSTEM` โดยมีเอกสารของ Microsoft เกี่ยวกับ DPAPI และโครงสร้างของ Credential Manager เป็นข้อมูลอ้างอิงสำหรับรูปแบบไฟล์ ส่วนงานวิจัยที่เผยแพร่เกี่ยวกับการเข้ารหัสแบบ app-bound ของ Chromium เป็นข้อมูลอ้างอิงสำหรับแฟล็กของคีย์แบบ app-bound
- เครื่องมือ `certlog` ของ **dissect.database** จาก Fox-IT และฐานข้อมูล CA สาธารณะของ William Billaud ในชุดทดสอบ
  ของเครื่องมือนั้น
  [MS-CSRA](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-csra/) ของ Microsoft และตัวอ่านฐานข้อมูล CA
  ของ **Velociraptor** และ **artemis** เป็นข้อมูลอ้างอิงสำหรับฐานข้อมูลผู้ออกใบรับรองของ AD CS โดยมี dissect.database
  ร่วมกับแพ็กเกจ **cryptography** ของ Python เป็นการอ่านผลอย่างเป็นอิสระ งานวิจัย *Certified Pre-Owned* ของ SpecterOps
  อธิบายการใช้แม่แบบใบรับรองในทางที่ผิดซึ่งหมายเหตุเกี่ยวกับตัวตนใช้ตรวจหา
- งานวิจัยของ **bohops** เรื่องการปลอมแปลงบันทึกการใช้งาน .NET CLR เป็นข้อมูลอ้างอิงว่า runtime เขียนบันทึกการใช้งาน
  เมื่อใด และเป็นข้อมูลอ้างอิงสำหรับการตั้งค่า `NGenAssemblyUsageLog`
- **CryptnetURLCacheParser** ของ AbdulRhman Alfaifi และเอกสารของ Microsoft ที่อธิบายโครงสร้างแคช URL
  ใน `wincrypt.h` เป็นข้อมูลอ้างอิงสำหรับ CryptnetUrlCache
- บทความของ Andrew Rathbun บน AboutDFIR และ **PCAParser** ของเขา งานวิจัยของ **Sygnia** และพาร์เซอร์ PCA
  ของ **Plaso** เป็นข้อมูลอ้างอิงสำหรับล็อกของตัวช่วยความเข้ากันได้ของโปรแกรม ส่วน DFIR Artifact Museum
  ให้ไฟล์สาธารณะ
- พาร์เซอร์ทรานสคริปต์ PowerShell ของ **Plaso** และทรานสคริปต์ทดสอบภาษาอังกฤษและภาษาเยอรมันของพาร์เซอร์นี้
  เป็นข้อมูลอ้างอิงสำหรับทรานสคริปต์ PowerShell ร่วมกับซอร์สโค้ดของ PowerShell ที่เขียนทรานสคริปต์เหล่านี้
- พาร์เซอร์ประวัติ bash, zsh และ fish ของ **Plaso** และไฟล์ทดสอบของพาร์เซอร์เหล่านี้เป็นข้อมูลอ้างอิงสำหรับประวัติเชลล์
  ร่วมกับซอร์สโค้ดของ bash, zsh, fish, ksh93, CPython, libedit และ Node.js ซึ่งเป็นโปรแกรมที่เขียนและอ่านไฟล์เหล่านี้
- พาร์เซอร์ไฟร์วอลล์ Windows ของ **Plaso** และล็อกทดสอบของพาร์เซอร์นี้เป็นข้อมูลอ้างอิงสำหรับล็อกของไฟร์วอลล์ Windows
  ร่วมกับเอกสารของ Microsoft ที่อธิบายฟิลด์ของล็อก และล็อกทดสอบของ plaso อยู่ในการทดสอบของ Juntei
- **Notepad-State-Library** (MIT) และบล็อกโพสต์ของ ogmini เป็นข้อมูลอ้างอิงสำหรับไฟล์แท็บและไฟล์หน้าต่างของ Notepad ใน Windows 11 ร่วมกับบทความ *Exploring Windows Artifacts: Notepad Files* ของ AbdulRhman Alfaifi, **notepad_parser** (MIT หรือ Apache-2.0) ของเขา และอาร์ติแฟกต์ `Windows.Forensics.NotepadParser` ของ **Velociraptor** ไฟล์ทดสอบสาธารณะของ Notepad-State-Library และ notepad_parser อยู่ในการทดสอบของ Juntei และ notepad_parser เป็นการอ่านไฟล์โดยอิสระ
- สคีมาของ Task Scheduler ของ Microsoft เป็นข้อมูลอ้างอิงสำหรับไฟล์งานตามกำหนดเวลา
  ส่วน DFIR Artifact Museum ให้ไฟล์งานสาธารณะจาก Windows 10 และ Windows Server 2022 รูปแบบไฟล์ .JOB ใน
  [MS-TSCH](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-tsch/96446df7-7683-40e0-a713-b01933b93b18)
  ของ Microsoft เป็นข้อมูลอ้างอิงสำหรับไฟล์ `.job` ของ Task Scheduler 1.0 โดยมีพาร์เซอร์ `winjob` ของ **Plaso**
  เป็นข้อมูลอ้างอิงที่สอง และไฟล์ทดสอบ `wintask.job` ของ Plaso อยู่ในการทดสอบของ Juntei
- เอกสารและซอร์สโค้ดของ **Apache httpd**, **Nginx** และ **Apache Tomcat** เป็นข้อมูลอ้างอิงสำหรับล็อกการเข้าถึง
  ของเว็บเซิร์ฟเวอร์ โดยมีพาร์เซอร์ล็อกการเข้าถึง Apache ของ **Plaso** เป็นการอ่านแยกต่างหาก ไฟล์ทดสอบ
  `apache_access.log` ของ Plaso และล็อก Nginx จาก DFIR Artifact Museum อยู่ในการทดสอบของ Juntei
- **rifiuti2** ของ Abel Cheung เป็นข้อมูลอ้างอิงสำหรับไฟล์ `$I` ของถังรีไซเคิล ร่วมกับเอกสาร
  **dtformats** ของ libyal ที่อธิบายรูปแบบนี้
- **DLEAPP** ของ Alexis Brignoni ให้ล็อกจากแล็บของ AnyDesk พร้อมผลลัพธ์ที่คาดหวัง และข้อมูลการเข้ารหัสอักขระ
  และนาฬิกาที่วัดไว้ พาร์เซอร์ TeamViewer และไฟล์ทดสอบของ **Plaso**, บทความ *Legitimate RATs* ของ Synacktiv
  พร้อมข้อความบางส่วนจากล็อกในแล็บที่อยู่ใน DFIR Artifact Museum และปลั๊กอินการเข้าถึงระยะไกลของ
  **dissect.target** จาก Fox-IT เป็นข้อมูลอ้างอิงสำหรับล็อกของ AnyDesk, TeamViewer, Splashtop และ RustDesk
  การวิเคราะห์ของ JPCERT/CC และ Trend Micro ในงาน JSAC 2023 เกี่ยวกับเครื่องมือที่ถูกต้องตามกฎหมายซึ่งถูกนำไปใช้
  ในการโจมตีด้วยแรนซัมแวร์ แสดงล็อกคำสั่งของ Atera บนคอมพิวเตอร์ภาษาญี่ปุ่น
- **BitsParser** ของ Mandiant (Apache-2.0) และ **bits_parser** ของ ANSSI (MIT) เป็นข้อมูลอ้างอิงสำหรับเรคคอร์ดงานและ
  เรคคอร์ดไฟล์ในคิวของ BITS นอกจากนี้ BitsParser ยังเป็นการอ่าน `qmgr.db` โดยอิสระ และ **dissect.esedb** ของ Fox-IT
  ใช้อ่านแถวสำหรับการถอดรหัสชุดที่สองซึ่งเขียนขึ้นเพื่อการเปรียบเทียบนี้
- **bmc-tools** ของ ANSSI และประกาศของ CERT-FR เกี่ยวกับรูปแบบนี้, **RdpCacheStitcher** ของ BSI,
  อาร์ติแฟกต์ RDPCache ของ **Velociraptor** และปลั๊กอินแคช RDP ของ **dissect.target** เป็นข้อมูลอ้างอิง
  สำหรับแคชบิตแมปของ RDP ร่วมกับแคชบิตแมปแบบถาวรและตัวถอดรหัส interleaved RLE ของ **FreeRDP**
- เอกสารรูปแบบแคชรูปขนาดย่อของ Windows Explorer ใน **libwtcdb** ของ Joachim Metz,
  **Thumbcache Viewer** ของ Eric Kutcher และ **dissect.thumbcache** ของ Fox-IT เป็นข้อมูลอ้างอิงสำหรับ
  แคชรูปขนาดย่อ และ dissect.thumbcache ยังเป็นการอ่านผลอย่างเป็นอิสระด้วย งานวิจัยของ Yogesh Khatri
  ซึ่งเผยแพร่ไว้ในอาร์ติแฟกต์ ThumbCache ของ **Velociraptor** อธิบายตัวระบุของไฟล์ที่อยู่นอกดิสก์ของคอมพิวเตอร์เอง
  DFIR Artifact Museum ให้แคชสาธารณะของ Windows 10 และ 11 ส่วน Greendale specimens ของ dfirlabs ให้แคชของ
  Windows 7 พร้อมดัชนี Windows Search ของเครื่องเดียวกัน

## ข้อกำหนดและงานวิจัย { #specifications-and-research }

เราขอขอบคุณ Microsoft ที่เผยแพร่ Open Specifications สำหรับ Shell Links, Compound Binary Files,
โปรโตคอล NTFS/SAM, โครงสร้างรีจิสทรี/บริการ/งานตามกำหนดเวลา, Remote Desktop Protocol และเอกสาร API นอกจากนี้เรายังขอขอบคุณ
ผู้เขียนงานวิจัยด้านนิติวิทยาศาสตร์ดิจิทัลเกี่ยวกับ AppCompatCache, Amcache, SRUM, Prefetch, รีจิสทรี และ NTFS ที่ทำให้
ผู้ปฏิบัติงานสามารถเข้าใจอาร์ติแฟกต์เหล่านี้ได้

การวิเคราะห์นโยบายกลุ่มเป็นไปตามข้อกำหนดของ Microsoft ได้แก่
[MS-ADTS](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-adts/),
[MS-DRSR](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-drsr/),
[MS-GPOL](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-gpol/),
[MS-GPPREF](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-gppref/) และ
[MS-GPREG](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-gpreg/)

## หลักฐานสำหรับการทดสอบ { #test-evidence }

หลักฐานสาธารณะจาก
[DFIR Artifact Museum](https://github.com/AndrewRathbun/DFIRArtifactMuseum) ของ Andrew Rathbun, NIST CFReDS, Plaso,
rifiuti2, Regipy, Artemis, wddh-parser ของ Orange Cyberdefense, รีโพซิทอรีชุดทดสอบของพาร์เซอร์ต่าง ๆ และคอลเลกชันอื่น ๆ ที่มีสัญญาอนุญาตอย่างถูกต้อง ทำให้สามารถทำ
regression test กับข้อมูล Windows จริงได้ Juntei เก็บหมายเหตุด้านการระบุแหล่งที่มา/สัญญาอนุญาตไว้คู่กับ
ไฟล์ทดสอบที่รวมไว้ ฐานข้อมูลของ domain controller มาจาก
[The Case of the Stolen Szechuan Sauce](https://dfirmadness.com/the-stolen-szechuan-sauce/) ของ James Smith
ซึ่ง DFIR Artifact Museum นำมาเผยแพร่ต่อโดยได้รับอนุญาตจากเขา

## ผู้มีส่วนร่วม { #contributors }

ขอขอบคุณผู้มีส่วนร่วมพัฒนาพาร์เซอร์ของ Juntei และ Yamato Security ผู้รีวิว ผู้รายงานปัญหา และ
ผู้ใช้ทุกคนที่ให้กรณีพิเศษ (edge case) มา รายชื่อผู้มีส่วนร่วมในปัจจุบันแสดงโดย GitHub ที่
[หน้าผู้มีส่วนร่วมของ Juntei](https://github.com/Yamato-Security/juntei/graphs/contributors)

## สัญญาอนุญาต { #license }

Juntei เผยแพร่ภายใต้
[Reciprocal Public License 1.5](https://github.com/Yamato-Security/juntei/blob/main/LICENSE)
(RPL-1.5) และเป็นลิขสิทธิ์ของ Shirofune Security Co., Ltd. ซอร์สโค้ดของ Juntei เคยเผยแพร่ภายใต้
AGPLv3 ก่อนเวอร์ชัน 1.0.0 สัญญาอนุญาตของ crate และโค้ดและข้อมูลของบุคคลที่สามอื่น ๆ ที่ใช้ในการสร้าง Juntei
อยู่ใน
[`THIRD_PARTY_NOTICES`](https://github.com/Yamato-Security/juntei/tree/main/THIRD_PARTY_NOTICES)
