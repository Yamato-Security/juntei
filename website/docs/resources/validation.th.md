# การตรวจสอบความถูกต้องของพาร์เซอร์ { #parser-validation }

crate พาร์เซอร์ที่ Juntei ดูแลได้รับการทดสอบกับหลักฐานสาธารณะและการพัฒนาที่เป็นอิสระ
การเปรียบเทียบเหล่านี้ช่วยตรวจจับ regression และความแตกต่างในการตีความ แต่
ไม่ได้ทำให้พาร์เซอร์ใดไม่มีข้อผิดพลาด ให้เก็บรักษาหลักฐานต้นทาง ตรวจทานฟิลด์ปัญหาหรือ
ความเสียหายของแต่ละเรคคอร์ด และตรวจสอบข้อค้นพบที่มีผลสำคัญด้วยอาร์ติแฟกต์หรือการพัฒนาอื่น

ข้อความด้านล่างเก็บรักษาข้อมูลการตรวจสอบความถูกต้องที่เคยอยู่ใน README หลักของ Juntei
ดูรีโพซิทอรีพาร์เซอร์ที่ลิงก์ไว้สำหรับ test fixture และรายละเอียดการพัฒนาล่าสุด

## Amcache { #amcache }

Juntei ใช้ [ys-amcache-parser](https://github.com/Yamato-Security/ys-amcache-parser) ซึ่งเป็น
fork ภายใต้ Apache-2.0 ของ
[amcache-forensic](https://github.com/SecurityRonin/amcache-forensic) ของ Security Ronin
[เอกสารเอาต์พุต](https://github.com/Yamato-Security/ys-amcache-parser/blob/main/docs/output.md)
ของพาร์เซอร์นี้กำหนดทุกฟิลด์ของไฟล์ปฏิบัติการ อุปกรณ์ ข้อค้นพบ และข้อมูลสรุป

## CryptnetUrlCache { #cryptneturlcache }

`parse-file cryptnet-url-cache` อ่านไฟล์เหล่านี้ด้วยตัวเอง โดยยึดตามโครงสร้างที่ Microsoft
อธิบายไว้ใน `wincrypt.h` ไม่มีชุดข้อมูลสาธารณะใดที่มีไฟล์เหล่านี้ การทดสอบจึงใช้แคชสังเคราะห์
[CryptnetURLCacheParser](https://github.com/AbdulRhmanAlfaifi/CryptnetURLCacheParser) ของ AbdulRhman Alfaifi
อ่าน URL เวลาซิงก์ครั้งล่าสุด เวลา Last-Modified ขนาดเนื้อหา ETag และ MD5 ของ Content ได้ตรงกันในทุกรายการ
ที่อ่านได้ นอกจากนี้ยังได้ตรวจสอบโครงสร้างเทียบกับแคชจริงที่ไม่เปิดเผยต่อสาธารณะด้วย

## ตารางไฟล์หลัก { #master-file-table }

crate mft ของ [ys-ntfs-parser](https://github.com/Yamato-Security/ys-ntfs-parser) เป็น fork ที่ดูแลต่อจาก crate
[mft](https://github.com/omerbenamram/mft) ของ Omer Ben-Amram จากไฟล์ `$MFT` แปดไฟล์ ได้แก่ ตัวอย่างของ
crate, NIST hacking case และไฟล์จาก DFIR Artifact Museum หกไฟล์ แถวและคอลัมน์ CSV จำนวน 1,048,733 แถว
ตรงกับพาร์เซอร์อ้างอิงตามลำดับ การเปรียบเทียบครอบคลุมเอาต์พุตเริ่มต้น `--all-times`,
`--short-names` และ `--cutoff` โดยการแสดงผล timestamp เป็นความแตกต่างที่ตั้งใจไว้

## บันทึกธุรกรรม NTFS ($LogFile) { #ntfs-transaction-log-logfile }

crate logfile ของ [ys-ntfs-parser](https://github.com/Yamato-Security/ys-ntfs-parser) ได้รับการดูแลต่อจาก
[Sootmark ntfslog](https://github.com/Sootmark/ntfslog) การตรวจสอบความถูกต้องครอบคลุมบันทึกที่สมบูรณ์หกชุดจาก DFIR
Artifact Museum, fixture สาธารณะของเวอร์ชัน 1.1 และ 2.0, เมทาดาทา redo/undo ที่ถอดรหัสแล้ว และการเขียน
journal ที่เปรียบเทียบกับข้อมูล NTFS ที่พาร์สโดยอิสระ ดูรีโพซิทอรีของพาร์เซอร์สำหรับรายละเอียด
ความครอบคลุมและความแตกต่างที่ทราบ

Juntei เพิ่มการทดสอบ CLI ที่เปรียบเทียบทุกฟิลด์ CSV กับ JSON และ JSONL บนวอลุ่มทดสอบสาธารณะของ go-ntfs
(2,129 เรคคอร์ด) ตรวจสอบข้อมูล redo/undo ที่แยกกันและความยาวของ payload ดิบ ทดสอบบันทึกที่เสียหาย
ปฏิเสธการเขียนทับหลักฐาน และป้องกันไม่ให้พาธ MFT ปัจจุบันไปตามหมายเลขเรคคอร์ดที่ถูกนำกลับมาใช้ใหม่
กรณี regression แยกแยะเรคคอร์ด MFT ที่ได้รับผลกระทบออกจากแอตทริบิวต์ที่เปิดอยู่ซึ่งใช้เขียนผ่าน
ตรวจสอบเมทาดาทาของ directory entry/data attribute แบบแบน และป้องกันการจับคู่ MFT ข้ามวอลุ่ม
การทดสอบ `auto-parse` แบบหลายวอลุ่มครอบคลุมไฟล์ CSV ที่แยกกันและไฟล์ JSONL ไฟล์เดียวพร้อมแหล่งที่มา

คำสั่งนี้ยังได้รับการตรวจสอบกับบันทึก Windows หกชุดที่เก็บรวบรวมเป็นการส่วนตัว: เรคคอร์ด CSV ที่ส่งออกทั้งหมด 708,465
รายการตรงกับ JSONL ทุกฟิลด์ และการส่งออก `auto-parse` ต่อโฮสต์ยังคงจำนวนเรคคอร์ดเท่าเดิม
หลักฐานต้นทางไม่ได้เผยแพร่ไปพร้อมกับรีโพซิทอรี การตรวจสอบเหล่านี้ยืนยันความสอดคล้องของเอาต์พุต
ไม่ได้ยืนยันว่าทุกธุรกรรมที่บันทึกไว้แสดงถึงการกระทำของผู้ใช้ที่เสร็จสมบูรณ์

## ทรานสคริปต์ PowerShell { #powershell-transcripts }

`parse-file powershell-transcript` อ่านไฟล์เหล่านี้ด้วยตัวเอง
ทรานสคริปต์ Windows PowerShell 5.1 ภาษาอังกฤษและภาษาเยอรมันของ plaso ให้ค่าในส่วนหัว คำสั่ง
และเอาต์พุตตามที่การทดสอบของ plaso คาดหวัง ทรานสคริปต์ที่ PowerShell 7.6.6 เขียน
(เซสชันแบบโต้ตอบที่มีส่วนหัวการเรียกใช้ การรันด้วย `-Command` ส่วนหัวแบบย่อที่มีเซสชันต่อท้าย
เซสชันที่ถูก kill และการทำทรานสคริปต์ผ่านนโยบาย) ถูกอ่านทีละเซสชัน

## ประวัติเชลล์ Unix และ REPL { #unix-shell-and-repl-histories }

`parse-file shell-history` อ่านไฟล์เหล่านี้ด้วยตัวเอง โดยทำตามโค้ดของแต่ละโปรแกรมที่เขียนและอ่านไฟล์
ได้แก่ bash 5.3, zsh, fish, ksh93, CPython 3.14, libedit และ Node.js 22 และ 24 ตัวอย่าง bash, zsh และ fish
ของ plaso ให้รายการและเวลาตามที่การทดสอบของ plaso คาดหวัง bash, zsh, fish, ksh93, Python, libedit และ
Node.js เขียนประวัติสำหรับการทดสอบ และแต่ละโปรแกรมอ่านไฟล์ของตนกลับได้คำสั่งและเวลาเดียวกับ Juntei ได้แก่
`history -r` (bash เมื่อใช้ `HISTTIMEFORMAT`), `fc -R` (zsh), `history` (fish), `hist -l` (ksh93),
`read_history_file` (REPL ใหม่ของ Python), `read_history()` (libedit) และ `setupHistory()` (Node.js 24)
การอ่านไฟล์ทดสอบทุกไฟล์แยกต่างหากด้วย Python ให้แถวเดียวกัน ทั้งใน CSV และ JSON

## Prefetch { #prefetch }

[ys-prefetch-parser](https://github.com/Yamato-Security/ys-prefetch-parser) เป็น fork ที่ดูแลต่อจาก
[frnsc-prefetch](https://github.com/ForensicRS/frnsc-prefetch) ของ ForensicRS เอาต์พุตที่ถอดรหัสแล้วได้รับการ
เปรียบเทียบกับ [libscca](https://github.com/libyal/libscca) ซึ่งเป็นการพัฒนา Prefetch
โดยอิสระของ libyal

## บันทึกของตัวช่วยความเข้ากันได้ของโปรแกรม { #program-compatibility-assistant-logs }

`parse-file pca` อ่านไฟล์เหล่านี้ด้วยตัวเอง บนไฟล์ Windows 11 22H2 ของ DFIRArtifactMuseum ผลลัพธ์ตรงกับ
[PCAParser](https://github.com/AndrewRathbun/PCAParser) ของ Andrew Rathbun ครบทั้ง 231 แถวทุกฟิลด์ และไฟล์ทดสอบของ
plaso ให้ค่าที่พาร์เซอร์ PCA ของ plaso คาดหวัง

## USN Journal { #usn-journal }

crate usn ของ [ys-ntfs-parser](https://github.com/Yamato-Security/ys-ntfs-parser) เป็น fork ที่ดูแลต่อจาก
[Sootmark usn](https://github.com/Sootmark/usn) บน journal จริงหกชุด พาธของไดเรกทอรีแม่แบบคำนึงถึงเวลาของ Juntei
ตรงกับพาร์เซอร์อิสระในทุกกรณีที่พาร์เซอร์นั้น resolve พาธได้ นอกจากนี้ Juntei
ยัง resolve เรคคอร์ดได้อีก 4,321 รายการที่การเปรียบเทียบไม่สามารถ resolve ได้ ตัว carver ไม่สร้าง
เรคคอร์ดเท็จใด ๆ เมื่อทดสอบกับข้อมูล `$MFT` ขนาด 880 MB

## ดัชนีไดเรกทอรี ($I30) { #directory-indexes-i30 }

โมดูล `i30` ของ crate mft ใน [ys-ntfs-parser](https://github.com/Yamato-Security/ys-ntfs-parser) อ่านเรคคอร์ด INDX
และ slack ของเรคคอร์ด บนสตรีม `$I30` สองชุดของวอลุ่มที่สร้างด้วย ntfs-3g (`test_files/i30/` ของ
Juntei) และบนตัวอย่าง `$I30` สาธารณะที่ Windows เขียนสามชุด รายการที่ใช้งานอยู่และรายการใน
slack ตรงกับของ [dfir_ntfs](https://github.com/msuhanov/dfir_ntfs) ของ Maxim Suhanov โดยมี
ชื่อและเวลาเหมือนกัน ในกรณีที่ dfir_ntfs รายงาน parent reference ที่เกิน 32 บิต (ไบต์ที่เขียนทับ
parent) Juntei จะปล่อย parent ว่างไว้

## บูตเซกเตอร์ ($Boot) { #boot-sector-boot }

crate boot ของ [ys-ntfs-parser](https://github.com/Yamato-Security/ys-ntfs-parser) เป็นของ Yamato
Security เอง บนไฟล์ `$Boot` สาธารณะห้าไฟล์ของ DFIR Artifact Museum (Windows 10, 11 และ
Server 2012 R2) ทุกฟิลด์ตรงกับพาร์เซอร์อ้างอิง บนวอลุ่มที่สร้างด้วย `mkntfs` ที่มีเซกเตอร์ขนาด 512,
1,024 และ 4,096 ไบต์ และคลัสเตอร์ขนาด 4 KiB ถึง 64 KiB ขนาด คลัสเตอร์ของ `$MFT` และ `$MFTMirr`
และหมายเลขซีเรียลตรงกับ `fsstat` ของ The Sleuth Kit `$Boot` ของ Windows 11 จาก Museum
มีหมายเลขซีเรียลของวอลุ่มตรงกับที่ไฟล์ LNK ของโฮสต์เดียวกันบันทึกไว้ และไฟล์ทั้งห้ามี
boot code เหมือนกัน

## ตัวบอกความปลอดภัย ($Secure:$SDS) { #security-descriptors-securesds }

crate secure ของ [ys-ntfs-parser](https://github.com/Yamato-Security/ys-ntfs-parser) เป็นของ Yamato
Security เอง จากสตรีม `$SDS` ห้าชุดของ Museum (ตัวบอก 7,808 รายการ, ACE 60,781 รายการ)
security ID, แฮช, offset, เจ้าของ, กลุ่ม, control flag และจำนวน ACE ตรงกับพาร์เซอร์อ้างอิง
และชนิด แฟล็ก mask, SID และ object type ของทุก ACE ตรงกับ `dissect.ntfs` แฮชที่บันทึกไว้
ทุกค่าเป็นของตัวบอกนั้นจริง สำเนา mirror ทุกชุดตรงกับรายการของตน และตัวบอกทุกรายการมี
SDDL รวมถึงเงื่อนไขของ callback ACE ทั้ง 3,384 รายการ

## SRUM { #srum }

[ys-srum-parser](https://github.com/Yamato-Security/ys-srum-parser) พัฒนาต่อจาก crate
[ese](https://github.com/Sootmark/ese) และ [srum](https://github.com/Sootmark/srum) ของ Sootmark จาก
ฐานข้อมูลจริง 11 ชุด ทุกคอลัมน์ในรายการที่ส่งออก 45,255 รายการตรงกับการถอดรหัสโดยอิสระของ
ค่าที่ `dissect.esedb` เปิดเผย

## การบันทึกการเข้าถึงของผู้ใช้ { #user-access-logging }

`parse-ese ual` อ่านฐานข้อมูล UAL ด้วยตัวอ่าน ESE ตัวเดียวกัน จากฐานข้อมูลจริง 16 ชุด (308 แถว
โดย 145 แถวเป็นแถวไคลเอนต์) ทุกค่าตรงกับการถอดรหัสโดยอิสระของค่าที่ `dissect.esedb` เปิดเผย
ในทุกแถวไคลเอนต์ วันที่มีจำนวนคำขออยู่ในช่วงตั้งแต่วันตาม UTC ของ `InsertDate` ถึงวันตาม UTC ของ
`LastAccess` และผลรวมของจำนวนเหล่านั้นเท่ากับ `TotalAccesses`

## บัญชี Active Directory { #active-directory-accounts }

`parse-ese ntds` อ่าน `ntds.dit` ด้วยตัวอ่าน ESE ตัวเดียวกันและการเล่นซ้ำบันทึกธุรกรรมแบบเดียวกับ
`gpo-analysis` ทุกคอลัมน์ที่ส่งออกของ principal ทุกรายการ (ยกเว้น `SourceFile` และ `Problems`) ได้รับการเปรียบเทียบ
กับการอ่านโดยอิสระ ได้แก่ dissect.database 1.1 ของ Fox-IT สำหรับอ็อบเจกต์และแอตทริบิวต์ และตัวอ่าน ESE ของ
dissect สำหรับแถวของ `link_table` ซึ่งตัวอ่าน ESE ของ impacket (0.13.1) อ่านได้ตรงกันทุกแถว สคริปต์เปรียบเทียบ
ถอดรหัสเมทาดาทาของการเป็นสมาชิกกลุ่ม เมทาดาทาการจำลองแบบของการลบ เวลาแบบ LargeInteger
และแฟล็กของบัญชีและกลุ่มด้วยตัวเองตามข้อกำหนดของ Microsoft

| ฐานข้อมูล | Principal | ค่าที่เปรียบเทียบ | ต่างกัน |
|---|---:|---:|---:|
| domain controller ของ DFIR Artifact Museum ตามสภาพที่เป็นอยู่ (`--no-log-replay`) | 97 | 4,365 | 0 |
| ฐานข้อมูลเดียวกันหลังเล่นซ้ำล็อก (dissect อ่านสำเนาที่ `ese-recover` เขียนไว้) | 97 | 4,365 | 0 |
| domain controller ของ GOAD (จากชุดทดสอบของ dissect.database) | 183 | 8,235 | 0 |
| ตัวอย่าง `fve` ของ dissect.database | 93 | 4,185 | 0 |
| ตัวอย่าง `large` ของ dissect.database | 41,346 | 1,860,570 | 0 |

ตัวอ่าน ESE ทั้งสองตัวให้ผลตรงกันในทุกแถวของ `link_table` (84, 137, 90 และ 29,063 แถว) ฐานข้อมูล GOAD
มีการเป็นสมาชิกกลุ่มที่ถูกนำออกหนึ่งรายการ และเมทาดาทาของค่านั้นระบุเวลาที่นำออกตรงกับ `link_deltime`
ของค่านั้นในวินาทีเดียวกัน ไม่มีตัวอย่างใดที่มี constrained delegation หรือ resource-based delegation
group managed service account บัญชีที่มีวันหมดอายุ หรือการเป็นสมาชิกที่ถูกปิดการใช้งาน (deactivated) การทดสอบหน่วย
(unit test) จึงครอบคลุมกรณีเหล่านี้ด้วยค่าสังเคราะห์ การทดสอบยังตรวจสอบด้วยว่าไม่มีค่าใดของแอตทริบิวต์ลับ
(แฮชรหัสผ่าน supplemental credentials ค่าความลับของ trust และของ LSA และ PEK) หลุดไปถึงเอาต์พุตรูปแบบใดเลย
ฐานข้อมูล AD LDS จะถูกรายงานไว้แต่ไม่ถูกอ่าน และสำเนาที่ถูกตัดท้ายหรือเสียหายจะยังคงได้ส่วนที่อ่านได้
รายละเอียดและ checksum อยู่ใน `test_files/ntds/README.md`

## เว็บเบราว์เซอร์ { #web-browsers }

[ys-browser-parser](https://github.com/Yamato-Security/ys-browser-parser) เป็น fork ที่ดูแลต่อจาก crate
browser, sqlite และ plist ของ Sootmark ซึ่งได้รับเลือกหลังจากเปรียบเทียบกับไลบรารี Rust อีกตัวหนึ่ง
และกับ Plaso, Velociraptor (SQLiteHunter) และ Hindsight บนฐานข้อมูลชุดเดียวกัน `parse-sqlite browser`
ได้รับการเปรียบเทียบกับไลบรารี `sqlite3` ที่อ่านสำเนาของแต่ละฐานข้อมูลพร้อมไฟล์ `-wal` บนฐานข้อมูลสาธารณะ
38 ชุด ได้แก่ ไฟล์ทดสอบของ Plaso (Chrome 8 ถึง 68, Firefox 2 ถึง 118) โปรไฟล์ที่สร้างโดย Chromium 150
และ Firefox 140 และฐานข้อมูลทดสอบประวัติฟอร์มของ ys-browser-parser การเข้าชมทั้ง 293 รายการ
การดาวน์โหลด 21 รายการ คุกกี้ 692 รายการ และรายการฟอร์ม 41 รายการตรงกันทั้งหมด รายการที่ถูกลบ
ถูกกู้คืนเฉพาะในกรณีที่มีการลบรายการจริงเท่านั้น ได้แก่ หน้าเว็บสองหน้าและการเข้าชมสองรายการที่ถูกลบจาก
ประวัติของ Firefox 140 พร้อมเวลา URL และชื่อเรื่อง และรายการฟอร์มที่ถูกลบในฐานข้อมูลทดสอบ

## ไทม์ไลน์ของ Windows { #windows-timeline }

`parse-sqlite activities-cache` อ่าน `ActivitiesCache.db` ด้วยตัวอ่าน SQLite ของ
[ys-browser-parser](https://github.com/Yamato-Security/ys-browser-parser) โดยนำไฟล์ `-wal` มาใช้ด้วย
และได้รับการเปรียบเทียบบนฐานข้อมูลสาธารณะสามชุดของ DFIR Artifact Museum (สองชุดจาก Windows 10
และหนึ่งชุดจาก Windows 11 ซึ่งทุกตารางอยู่ในไฟล์ `-wal`) และบนฐานข้อมูลสังเคราะห์ ดังนี้

- เทียบกับไลบรารี `sqlite3` ของ Python ที่อ่านสำเนาของแต่ละฐานข้อมูลพร้อมไฟล์ `-wal` โดยถอดรหัสฟิลด์แยกต่างหาก
  ค่าทั้ง 2,637 ค่าของกิจกรรม 84 รายการตรงกันทั้งหมด และค่าทั้ง 285 ค่าของระเบียนสังเคราะห์ก็ตรงกันทั้งหมด
- เทียบกับตัวอ่าน SQLite และ WAL ของ `dissect.database` เอง ค่าที่เปรียบเทียบทั้ง 1,255 ค่าตรงกันทั้งหมด
- เทียบกับพาร์เซอร์ `windows_timeline` ของ Plaso เหตุการณ์การใช้งานแอปพลิเคชัน 33 รายการมีเวลาเริ่มต้น
  แอปพลิเคชัน และระยะเวลาตรงกัน และเหตุการณ์อื่นอีก 44 รายการมีเวลาเริ่มต้น ชื่อที่แสดง และคำอธิบายตรงกัน
  (อ่านจากสำเนาที่ไม่มีกิจกรรมการตั้งค่า ซึ่งเพย์โหลด base64 ของกิจกรรมเหล่านั้นทำให้คิวรีของ Plaso หยุดทำงาน)

สถานะที่ commit แล้วทุกสถานะในไฟล์ `-wal` ของฐานข้อมูลจาก DFIR Artifact Museum (57 และ 146 commit)
ได้รับการอ่านด้วย `sqlite3` เช่นกัน ไม่มีกิจกรรมใดถูกลบในสถานะเหล่านั้น และ Juntei ก็ไม่ได้กู้คืนรายการใดเลย
แถวเวอร์ชันเก่าที่ล็อกเก็บไว้เป็นสถานะก่อนหน้าของกิจกรรมที่ยังอยู่ในตาราง ส่วนในฐานข้อมูลสังเคราะห์
กิจกรรมที่ถูกลบและการดำเนินการที่อัปโหลดแล้วคือสองแถวที่ Juntei กู้คืน

## Internet Explorer และ Edge รุ่นเก่า (WebCache) { #internet-explorer-and-legacy-edge-webcache }

`parse-ese webcache` อ่าน `WebCacheV01.dat` ด้วย
[ys-browser-parser](https://github.com/Yamato-Security/ys-browser-parser) และได้รับการเปรียบเทียบกับตัวอ่าน ESE
ของ `dissect.database` บนฐานข้อมูล WebCache สาธารณะสองชุดของ Plaso ได้แก่ ชุดหนึ่งของ Internet Explorer 11
และอีกชุดหนึ่งของ Windows 10 ที่อยู่ในสถานะ dirty ซึ่งมีประวัติ การดาวน์โหลด และคุกกี้ของ Edge รุ่นเก่า
แถวทั้ง 4,156 แถวตรงกันทุกค่า ได้แก่ คอนเทนเนอร์ 44 รายการ รายการประวัติ 182 รายการ การดาวน์โหลด 6 รายการ
คุกกี้ 170 รายการ และรายการอื่น 3,754 รายการ การเปรียบเทียบนี้ถอดรหัสเรคคอร์ดการดาวน์โหลดด้วยวิธีของตนเอง
โดยอิสระ เรคคอร์ดที่ฐานข้อมูลทำเครื่องหมายว่าถูกลบไม่ได้ถูกนำมารวมทั้งสองฝั่ง

## ดัชนี Windows Search { #windows-search-index }

`parse-ese windows-search` อ่าน `Windows.edb` ด้วยตัวอ่าน ESE ของ
[ys-srum-parser](https://github.com/Yamato-Security/ys-srum-parser) และได้รับการเปรียบเทียบกับ `esedbexport`
ของ libyal และ SIDR ของ Stroz Friedberg บนดัชนีสาธารณะสามชุดซึ่งปล่อยไว้ในสถานะ dirty ทั้งหมด ได้แก่
ดัชนี Windows 7 ของ Plaso (`SystemIndex_0A`) และดัชนี Windows 10 และ Windows 11 ของ DFIR Artifact Museum
(`SystemIndex_PropertyStore` รูปแบบ ESE รุ่นแก้ไข 110 และ 200) ทุกพาธ เจ้าของ ชนิด ชื่อคอมพิวเตอร์ ขนาด
และเวลาเปรียบเทียบแล้วตรงกัน ได้แก่ ค่า 6,691 ค่าของ property store ของ Windows 11 เทียบกับ `esedbexport`
ค่า 6,332 ค่าของ Windows 10 เทียบกับ SIDR และสตริงของ Windows 7 ในการเข้ารหัสทั้งสามแบบเทียบกับ `esedbexport`
ส่วนหนึ่งของดัชนี Windows 10 อยู่เฉพาะในเพจใบ (leaf page) ที่เพจกิ่ง (branch page) ไปไม่ถึง เครื่องมือทั้งสอง
อ่านเพจเหล่านั้นได้ และ Juntei ก็อ่านได้เช่นกัน มีคอลัมน์ gatherer หนึ่งคอลัมน์ที่ต่างกันโดยเจตนา คือ ESE จะทำ
เครื่องหมาย `Priority` เป็น NULL เมื่อรายการถูกรวบรวมแล้ว ซึ่งเครื่องมือทั้งสองพิมพ์ค่าจากไบต์ที่เหลืออยู่ในเรคคอร์ด

`parse-sqlite windows-search` อ่านดัชนี SQLite ของ Windows 11 22H2 ขึ้นไปด้วยตัวอ่าน SQLite ของ
[ys-browser-parser](https://github.com/Yamato-Security/ys-browser-parser) และได้รับการเปรียบเทียบบนฐานข้อมูลคู่ของ
22H2 ของ DFIR Artifact Museum กับโมดูล `sqlite3` ของ Python ซึ่งต้องลงทะเบียน collation ทางภาษา (linguistic
collation) ของ gatherer ก่อนจึงจะเปิด `Windows-gather.db` ได้ และกับการถอดรหัสทุกค่าโดยอิสระตามชนิดของ variant
ที่แถวเมทาดาทาของค่านั้นระบุไว้ รายการทั้ง 572 รายการตรงกัน พร้อมค่าคุณสมบัติทั้ง 20,646 ค่าและแถว gatherer
572 แถว ได้แก่ ค่า CSV 13,536 ค่าและค่า JSON 25,954 ค่า ปลั๊กอิน `search` ของ dissect.target ของ Fox-IT ซึ่งอ่าน
เฉพาะ `Windows.db` ให้ผลตรงกันในพาธ ขนาด ชนิด ข้อความสรุป และเวลา 3,736 ค่า (ภายใน 2 ไมโครวินาทีที่สูญหายไป
จากการแปลงเลขทศนิยมแบบ floating-point ของปลั๊กอิน) ตัวอ่าน SQLite ของปลั๊กอินเองข้ามค่า 227 ค่าที่เก็บอยู่ใน
เซลล์ภายใน (interior cell) ของ b-tree ซึ่ง SQLite และ Juntei อ่านได้ ฐานข้อมูลคู่สังเคราะห์ที่แถวล่าสุดมีอยู่เฉพาะใน
write-ahead log ถูกอ่านแบบเดียวกับที่ SQLite อ่าน โดยไม่มีไฟล์ใดถูกเปลี่ยนแปลง

## Outlook { #outlook }

`parse-file outlook` อ่านไฟล์ PST, OST, `.msg` และ `.oft` ด้วย
[ys-outlook-parser](https://github.com/Yamato-Security/ys-outlook-parser) ซึ่งตัวอ่าน PST และ OST เป็น fork
ของ [outlook-pst-rs](https://github.com/microsoft/outlook-pst-rs) ของ Microsoft และตัวอ่าน `.msg`
เขียนขึ้นจากข้อกำหนดแบบเปิด (open specifications) ของ Microsoft

- **PST และ OST**: ไฟล์ PST และ OST สาธารณะ 66 ไฟล์ (Apache Tika, artemis, ตัวอย่างของ Aspose.Email,
  DFIR Artifact Museum, Enron, ตัวอย่างของ GroupDocs, java-libpst, ข้อมูลทดสอบของ libyal, outlook-pst-rs
  และ pst-extractor) ได้รับการเปรียบเทียบกับ libpff ทีละคุณสมบัติ ได้แก่ คุณสมบัติทุกตัวของทุกที่เก็บข้อมูล
  โฟลเดอร์ ข้อความ ผู้รับ และสิ่งที่แนบ และข้อมูลของสิ่งที่แนบทุกรายการ ข้อเท็จจริง 324,175 รายการตรงกัน
  และไม่มีรายการใดที่ต่างกันโดยไม่มีคำอธิบาย ส่วนที่เหลือคือสิ่งที่มีเพียง ys-outlook-parser อ่านได้
  (ข้อเท็จจริง 15,846 รายการของข้อความ ผู้รับ และสิ่งที่แนบที่ libpff อ่านไม่สำเร็จ และของที่เก็บข้อมูลหนึ่งที่
  libpff เปิดไม่ได้ และอีก 8,223 รายการของรายการที่ซ่อนอยู่) เซลล์ของผู้รับที่ libpff ให้ค่าว่างหรือศูนย์ทั้งที่แถว
  ระบุว่าไม่มีค่าเหล่านั้น (49,077) entry id และชนิดของโฟลเดอร์ที่คำนวณแบบเดียวกับ MAPI (2,004) และออบเจกต์
  กับข้อความที่ฝังอยู่ซึ่ง libpff ให้มาเป็นข้อมูลดิบ (480) มีสองไฟล์ที่ไม่มีตัวอ่านใดอ่านได้เลย
- **`.msg` และ `.oft`**: ไฟล์สาธารณะ 214 ไฟล์ ซึ่งมีข้อความ ผู้รับ และสิ่งที่แนบ 2,404 รายการ และคุณสมบัติ
  41,002 รายการ ได้รับการเปรียบเทียบกับ extract-msg ข้อเท็จจริง 110,114 รายการตรงกัน และทั้ง 791 รายการ
  ที่ต่างกันมีคำอธิบายทุกรายการ ได้แก่ 601 รายการเป็นข้อผิดพลาดของ extract-msg เกี่ยวกับเวลา 35 รายการมาจาก
  ไฟล์ ANSI ที่ extract-msg ถอดรหัสด้วยโค้ดเพจที่ผิด และที่เหลือคือสิ่งที่ extract-msg ละเว้นหรือเพิ่มเข้ามา
- **ข้อมูลนำเข้าที่เสียหาย**: ไฟล์ `.msg` ที่ถูกดัดแปลง (mutated) มากกว่า 260,000 ไฟล์ และ PST ที่ถูกดัดแปลง
  160,000 ไฟล์ รวมถึงไฟล์ที่สร้างขึ้นเป็นพิเศษ (crafted) ถูกอ่านได้โดยไม่เกิดการแครช การค้าง หรือการใช้
  หน่วยความจำอย่างไม่จำกัด

## ทางลัด LNK { #lnk-shortcuts }

[ys-lnk-parser](https://github.com/Yamato-Security/ys-lnk-parser) เป็น fork ที่ดูแลต่อจาก crate
[shell](https://github.com/Sootmark/shell) ของ Sootmark ได้รับการเปรียบเทียบกับทางลัดสาธารณะ 1,118
ไฟล์ จาก 30 คอลัมน์ CSV ที่มีร่วมกับพาร์เซอร์อ้างอิง มีค่าที่แตกต่างกัน 16 ค่า ได้แก่
พาธเป้าหมาย 13 รายการที่เกี่ยวข้องกับ item ที่เสียหาย ถูกตัดทอน เป็น placeholder, MTP หรือ Control Panel
รายการ extra-data block สองรายการที่เกี่ยวข้องกับบล็อกที่ไม่รู้จักหรือถูกตัดทอน และ MFT reference หนึ่งรายการที่
พาร์เซอร์อ้างอิงอ่านจากไบต์อื่น Juntei รายงานโครงสร้างที่เสียหายแทนที่จะ
normalize โดยไม่แจ้ง

## Jump Lists { #jump-lists }

[ys-jump-lists-parser](https://github.com/Yamato-Security/ys-jump-lists-parser) ใช้งานด้าน
compound file และ Jump List ของ Sootmark โดยลิงก์ที่ฝังอยู่จะถูกถอดรหัสด้วย `ys-lnk-parser` จาก Jump Lists สาธารณะ
77 ไฟล์ เซลล์เปรียบเทียบที่มีร่วมกันทั้งหมด 13,057 เซลล์ รวมถึง timestamp ละเอียดถึง 100 ns ตรงกับ
พาร์เซอร์อ้างอิง ไฟล์หกไฟล์ที่พาร์เซอร์อ้างอิงปฏิเสธ (custom list ที่ว่าง ไม่มี footer หรือไฟล์
ที่ไม่ใช่ Jump List) ได้รับการถอดรหัสหรือรายงานอย่างชัดเจนโดย Juntei

## ถังรีไซเคิล { #recycle-bin }

`parse-file recycle-bin` เป็นพาร์เซอร์ที่ Juntei พัฒนาขึ้นเอง บนตัวอย่างสาธารณะของ
[rifiuti2](https://github.com/abelcheung/rifiuti2) ทุกเรคคอร์ดที่ rifiuti2 อ่านได้มีเวลาที่ลบ (ละเอียดถึงวินาที
ตามที่ rifiuti2 แสดง) ขนาด และพาธตรงกัน รวม 25 เรคคอร์ดจากสามโฟลเดอร์ที่มีไฟล์ `$I` ของ Windows Vista และ
Windows 10 Juntei ยังอ่านสิ่งที่ rifiuti2 ปฏิเสธได้ด้วย ได้แก่ โฟลเดอร์ที่มีไฟล์ `$I` ทั้งสองเวอร์ชันปนกัน
ส่วนหัว `$I` ที่ไม่มีพาธ และเรคคอร์ดที่ถูกตัดทอน โดยรายงานความเสียหายของแต่ละรายการ ไฟล์ `$I` ในข้อมูลทดสอบ
ของ Plaso ให้เวลา ขนาด และพาธตามที่ชุดทดสอบของ Plaso คาดหวัง

## แคชบิตแมปของ RDP { #rdp-bitmap-cache }

`parse-file rdp-cache` เป็นพาร์เซอร์ที่ Juntei พัฒนาขึ้นเอง บน kofu ซึ่งเป็นหนึ่งในหกโฮสต์ของชุดข้อมูล CODE BLUE 2026
CTF ไทล์ทั้ง 1,911 ไทล์ในไฟล์ `Cache????.bin` สามไฟล์ของโฮสต์นี้ตรงกับภาพที่
[bmc-tools](https://github.com/ANSSI-FR/bmc-tools) สร้างขึ้นทุกพิกเซล ไทล์ 1,980 ไทล์ในไฟล์ `Cache0000.bin`
สาธารณะของโจทย์ "Phantom Connection" จาก ApoorvCTF 2025 ก็ตรงกันเช่นกัน โดย 105 ไทล์ในจำนวนนี้มีขนาด
64 × 48 พิกเซล bmc-tools อ่านทุกไทล์ว่ากว้าง 64 พิกเซล ไทล์ที่แคบกว่าซึ่งอยู่ที่ขอบขวาของหน้าจอจึงออกมาเบี้ยว
ส่วน Juntei อ่านแต่ละไทล์ตามความกว้างจริงของไทล์นั้น

ไม่พบแคช `.bmc` สาธารณะที่มีไทล์อยู่ ตัวอย่างข้างต้นเช่นเดียวกับไคลเอนต์ Windows 10 ขึ้นไปอื่น ๆ มีเพียงไฟล์
`bcache24.bmc` ที่ว่างเปล่า จึงทดสอบการอ่าน `.bmc` ด้วยไฟล์ที่สร้างขึ้นตามรูปแบบนี้ ได้แก่ ไทล์ที่ไม่ได้บีบอัด
ของความลึกสีทั้งสี่แบบ ไทล์ที่เล็กกว่าช่องและตามด้วยส่วนท้ายของไทล์ก่อนหน้า ช่องที่เสียหาย และไทล์ 16 บิตแบบสุ่ม
3,000 ไทล์ที่บีบอัดด้วย RLE ซึ่งใช้ order ครบทุกชนิดของ MS-RDPBCGR 3.1.9
โดยไม่มี order ใดยาวเลยท้ายแถวแรกของไทล์ Juntei และ bmc-tools ถอดรหัสทั้ง 3,000 ไทล์ได้พิกเซลเดียวกัน
เมื่อ order เริ่มต้นที่แถวแรกและยาวเลยแถวนั้นไป ทั้งสองจะให้ผลต่างกัน: Juntei ทำตามข้อกำหนดและตัวถอดรหัสของ
FreeRDP ซึ่งใช้กฎของแถวแรกตลอดทั้ง order ขณะที่ bmc-tools เปลี่ยนกฎกลางคัน

## ShimCache { #shimcache }

[ys-shimcache-parser](https://github.com/Yamato-Security/ys-shimcache-parser) เป็น fork ที่ดูแลต่อจาก
[shimcache-forensic](https://github.com/SecurityRonin/shimcache-forensic) ของ Security Ronin
พร้อมการรองรับไฮฟ์รีจิสทรีและบันทึกธุรกรรม บนไฮฟ์ `SYSTEM` สาธารณะ 20 ไฮฟ์ (24 control set และ 7,290 รายการ) รวมกับ
ค่า AppCompatCache แบบแยกเดี่ยว 17 ค่า ทุกรายการตรงกับพาธ เวลา แฟล็กการเรียกใช้งาน แฟล็ก และ
ตำแหน่งที่พาร์เซอร์อ้างอิงส่งออก

## การกักกันของ Microsoft Defender { #microsoft-defender-quarantine }

[ys-defender-history-parser](https://github.com/Yamato-Security/ys-defender-history-parser) เป็น
fork ที่ดูแลต่อจาก crate
[defender](https://github.com/Sootmark/defender) ของ Sootmark โฟลเดอร์ quarantine ที่เขียนในรูปแบบของ Defender
โดยเครื่องมือทดสอบของพาร์เซอร์ ถูกถอดรหัสได้อย่างสอดคล้องกันโดยตัวอ่าน quarantine ของ
`dissect.target` ที่เป็นอิสระ

## บันทึกการป้องกันของ Microsoft Defender { #microsoft-defender-protection-logs }

`parse-file defender-logs` อ่านล็อกด้วย `read_mplog` ของพาร์เซอร์ตัวเดียวกัน บนล็อกการป้องกันสาธารณะสามไฟล์ของ
DFIRArtifactMuseum พาร์เซอร์อ่านทุกแถวที่ [mplog_parser](https://github.com/Intrinsec/mplog_parser) ของ Intrinsec อ่านได้
รวมถึงรายการที่พาร์เซอร์นั้นพลาดไป การทดสอบของ Juntei นับรายการแต่ละประเภทจากข้อความในตัวล็อกเอง และตรวจสอบว่า
ทุกค่าที่พาร์เซอร์อ่านได้อยู่ในคอลัมน์ใดคอลัมน์หนึ่งหรืออยู่ใน `Details`

## บันทึกของเครื่องมือเข้าถึงระยะไกล { #remote-access-tool-logs }

`parse-file remote-access` อ่านล็อกแบบข้อความของเครื่องมือเหล่านี้ด้วยตัวเอง AnyDesk 9.8.3 บน Windows 11 และ
AnyDesk 8.1.0 บน Ubuntu จากข้อมูลแล็บของ DLEAPP ให้ทุกแถวการเชื่อมต่อ แถวการถ่ายโอน และเหตุการณ์ใน trace
ที่ DLEAPP คาดหวัง ที่บรรทัดและเวลาเดียวกัน มีเพียงบรรทัดคำสั่งสองบรรทัดที่ต่างกัน ด้วยช่องว่างท้ายบรรทัดที่
Juntei ตัดออก รายการการเชื่อมต่อของ TeamViewer 15.50.5 จากไฟล์ทดสอบของ plaso ให้ค่าเดียวกับ plaso
และล็อกของ TeamViewer ให้ 1,013 รายการเท่ากับ plaso เมื่อแปลงด้วยออฟเซ็ตของบรรทัด `Start:`
เซสชันในล็อกตรงกับเวลาเริ่มและสิ้นสุดของการเชื่อมต่อขาเข้า การทดสอบยังตรวจสอบรายการการเชื่อมต่อของ
AnyDesk เทียบกับ trace ของ AnyDesk สำหรับคำขอเดียวกันด้วย ไม่พบไฟล์จริงของ Atera หรือ ScreenConnect
ที่มีสัญญาอนุญาตให้ใช้ได้ การทดสอบจึงใช้ไฟล์ที่เขียนขึ้นจากบรรทัดที่ Synacktiv, JPCERT/CC และ Trend Micro
เผยแพร่ไว้ (Atera) และจากรูปแบบไฟล์การตั้งค่าของ .NET (ScreenConnect)

## ไฟล์งานตามกำหนดเวลา { #scheduled-task-files }

`parse-file scheduled-tasks` อ่าน XML ด้วยตัวเอง ตามสคีมาของ Task Scheduler ของ Microsoft
การอ่านแยกต่างหากที่เขียนขึ้นด้วย ElementTree ของ Python เพื่อใช้เปรียบเทียบ พบรายละเอียดการลงทะเบียน การตั้งค่า
ทริกเกอร์ (พร้อมเขตเวลาที่ขอบเวลาแต่ละค่าอ้างอิง) principal และค่าของ action ตรงกันในไฟล์งานทั้ง 204 ไฟล์
จากเครื่อง Windows 10 และ Windows Server 2022 ของ DFIR Artifact Museum รวม 5,976 ฟิลด์
และเอาต์พุต CSV มีค่าเดียวกับ JSONL ไฟล์ทดสอบสังเคราะห์ครอบคลุมทริกเกอร์และ action ทุกประเภท การตั้งค่าทุกรายการ
UTF-16 ทั้งสองลำดับไบต์ UTF-8 ส่วนเติม (padding) element ที่ไม่รู้จัก และไฟล์ที่เสียหาย ElementTree
ปฏิเสธไฟล์ที่เสียหาย การทดสอบจึงตรวจสอบสิ่งที่ Juntei เก็บไว้ได้จากไฟล์เหล่านั้น

ไฟล์ `.job` ของ Task Scheduler 1.0 ถูกอ่านตามหัวข้อ 2.4 ของ
[MS-TSCH](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-tsch/96446df7-7683-40e0-a713-b01933b93b18)
ของ Microsoft โดยมีพาร์เซอร์ `winjob` ของ plaso เป็นข้อมูลอ้างอิงที่สอง การอ่านแยกต่างหากที่เขียนขึ้นด้วยโมดูล
`struct` ของ Python จากข้อกำหนดเพียงอย่างเดียวเพื่อใช้เปรียบเทียบ อ่านทุกฟิลด์ของส่วนที่มีความยาวคงที่
เวลาที่ทำงานครั้งล่าสุด สตริง ข้อมูลผู้ใช้ (user data) และข้อมูลสำรอง (reserved data) ทุกค่าของทริกเกอร์
(รวมถึงวัน สัปดาห์ และเดือนของทริกเกอร์แต่ละประเภท) และลายเซ็นของงาน (job signature) การอ่านนี้ใช้ชื่อ `SCHED_*`
จากรายการค่าคงที่ข้อผิดพลาดและความสำเร็จของ Task Scheduler ของ Microsoft ซึ่งมี 43 ชื่อเหมือนกับตารางของ Juntei
ในไฟล์ทดสอบ `wintask.job` ของ Windows 7 จาก plaso และไฟล์สังเคราะห์ 17 ไฟล์ที่มีเนื้อหาแบบ `.job`
การอ่านนี้พบค่าเดียวกันในทั้ง 3,181 ฟิลด์ และเอาต์พุต CSV มีค่าเดียวกับ JSONL (792 เซลล์) `wintask.job`
ยังให้ค่าที่การทดสอบของ plaso คาดหวังด้วย ได้แก่ การทำงานครั้งล่าสุดเมื่อ 2013-08-24 12:42:00.112
ทริกเกอร์รายวันตั้งแต่ 2013-07-12 15:42 ที่ไม่มีวันที่สิ้นสุด โปรแกรม พารามิเตอร์ และผู้สร้าง `Brian`
ไฟล์สังเคราะห์ครอบคลุมเวอร์ชันผลิตภัณฑ์ (product version) ของ Windows Vista, 7, 8, 8.1 และ 10
ทุกฟิลด์และทริกเกอร์ทุกประเภท รหัสสถานะ ลายเซ็นของงาน เวอร์ชันและค่าที่ไม่รู้จัก ออฟเซ็ตที่อยู่นอกไฟล์
สตริงที่ยาวกว่าไฟล์ จำนวนทริกเกอร์ที่มากเกินกว่าที่ไฟล์จะมีได้ ทริกเกอร์ 300 รายการ และไฟล์ที่ถูกตัดท้าย
เมื่อนำไฟล์เหล่านี้มาทำสำเนา 3,000 ชุดที่สุ่มเปลี่ยน แทรก หรือตัดไบต์ออก การอ่านทั้งสองแบบให้ผลตรงกันในทั้ง
280,413 ฟิลด์ของสำเนา 2,952 ชุดที่ยังมีงานอยู่ และ Juntei อ่านสำเนาทุกชุดได้โดยไม่หยุดทำงาน
Juntei อ่านฟิลด์ที่ข้อกำหนดเรียกว่าขนาดของอาร์เรย์ทริกเกอร์ (size of the trigger array) เป็นจำนวนทริกเกอร์
ตามที่ Windows เขียนและที่ plaso อ่าน ไม่พบไฟล์ `.job` สาธารณะอื่นที่มีสัญญาอนุญาตที่เข้ากันได้
(DFIR Artifact Museum มีเพียง XML ของงาน)

## อาร์ติแฟกต์ที่ได้จากรีจิสทรี { #registry-derived-artifacts }

[ys-registry-parser](https://github.com/Yamato-Security/ys-registry-parser) ได้รับการเปรียบเทียบกับ
[yarp](https://github.com/msuhanov/yarp) สำหรับคีย์และค่าที่จัดสรรแล้ว การเล่นซ้ำธุรกรรมของไฮฟ์ที่อยู่ในสถานะ dirty
การกู้คืน free cell, cell slack, ข้อมูลที่อยู่เกิน hive bin และเรคคอร์ดที่ถูกลบหรือถูกแทนที่จากการเล่นซ้ำ
การเปรียบเทียบเฉพาะอาร์ติแฟกต์ได้แก่

- บริการ ค่า และ failure action จากไฮฟ์ `SYSTEM` ของ Windows 7 และ Windows 11 ที่อยู่ในสถานะ dirty
- RecentDocs ที่ถอดรหัสด้วย yarp และ libfwsi จากไฮฟ์ `NTUSER.DAT` สาธารณะเก้าไฮฟ์
- งานตามกำหนดเวลาที่ถอดรหัสโดยอิสระด้วย yarp จากไฮฟ์ `SOFTWARE` สาธารณะเจ็ดไฮฟ์ ครอบคลุม
  Windows 7–11, Server 2012 R2 และ Server 2022 และ
- โครงสร้างบัญชี SAM ที่เปรียบเทียบกับ `dissect.target` จากไฮฟ์ `SAM` สาธารณะเจ็ดไฮฟ์

ดู[กิตติกรรมประกาศ](../acknowledgements.md) สำหรับรายการเครื่องมืออ้างอิง งานวิจัยด้านรูปแบบไฟล์
ข้อกำหนด และแหล่งหลักฐานสาธารณะทั้งหมด
