# วิเคราะห์ข้อมูลที่รวบรวมโดยอัตโนมัติ { #automatic-collection-parsing }

`auto-parse` เป็นวิธีที่เร็วที่สุดในการแปลงชุดข้อมูล triage ของ Windows ที่เก็บรวบรวมจากคอมพิวเตอร์หลายเครื่องให้เป็น
ไดเรกทอรีการวิเคราะห์ที่มีโครงสร้าง เพียงระบุรากของหลักฐานและไดเรกทอรีเอาต์พุตใหม่ คำสั่งนี้จะค้นหา
ระบบที่ถูกเก็บรวบรวม ระบุชื่อคอมพิวเตอร์ และเรียกใช้พาร์เซอร์ของ Juntei ทุกตัวที่ใช้ได้
แบบขนาน

```bash
juntei auto-parse -d <EVIDENCE> -o <OUTPUT>
```

เอาต์พุตเริ่มต้นเป็น CSV สามารถเพิ่มไทม์ไลน์ JSONL สำหรับ `jq` หรือการนำเข้า SIEM โดยยังคงผลลัพธ์ CSV
เหล่านั้นไว้ได้ดังนี้

```bash
juntei auto-parse -d <EVIDENCE> -o <OUTPUT> -j <OUTPUT>/timeline.jsonl
```

!!! warning "แยกโครงสร้างไดเรกทอรีเอาต์พุตและหลักฐานออกจากกัน"
    Juntei จะปฏิเสธไดเรกทอรีเอาต์พุตที่อยู่ภายใน `<EVIDENCE>` หรือมี `<EVIDENCE>` อยู่ภายใน ซึ่ง
    ป้องกันไม่ให้ข้อมูลที่สร้างขึ้นถูกค้นพบซ้ำเป็นหลักฐาน และป้องกันไม่ให้ `--clobber`
    แตะต้องไฟล์ในชุดข้อมูลต้นทาง

## อิมเมจดิสก์ VHDX { #vhdx-disk-images }

บนโวลุ่ม NTFS ในอิมเมจ VHDX, E01 และ Ex01 นั้น Juntei อ่านไฟล์ Windows Overlay Filter (WOF) ที่เก็บในเครื่องทีละบล็อก (XPRESS4K, XPRESS8K, XPRESS16K และ LZX) ตรวจสอบเนื้อหาหลังคลายการบีบอัด ข้ามชื่อแฝงสำหรับเรียกใช้แอปและจุดเชื่อมต่อไดเรกทอรี แล้วรายงานไฟล์ที่อ่านไม่ได้ใน `ImageErrors` ไฟล์ OneDrive ที่ดาวน์โหลดแล้วและโฟลเดอร์ OneDrive จะอ่านได้เหมือนไฟล์และโฟลเดอร์อื่น ลิงก์สัญลักษณ์และไฟล์แบบออนไลน์เท่านั้นไม่มีข้อมูลในเครื่อง จึงเป็นไฟล์แทนที่ว่าง และจะรายงานใน `ImageErrors` เฉพาะเมื่อพาร์เซอร์ต้องอ่านไฟล์นั้น

เมื่อใช้ `--vhdx` คำสั่ง `auto-parse` อ่าน VHDX แบบเนทีฟบน **Linux, macOS และ Windows** ผ่าน [ys-vhdx-parser](https://github.com/Yamato-Security/ys-vhdx-parser) โดยไม่ต้องเมานต์ OS ใช้ FUSE หรือมีสิทธิ์ผู้ดูแลระบบ

```bash
# A directory of images, searched recursively
juntei auto-parse -d /cases/vhdx --vhdx -o parsed
# One image
juntei auto-parse -d host1.vhdx --vhdx -o parsed -j timeline.jsonl
```

เมื่อใช้ `--image-layout auto` โวลุ่มที่มี `Windows` อยู่ที่รากและไม่มีเครื่องหมายของชุดข้อมูลที่เก็บรวบรวม จะถูกถือว่าเป็นดิสก์สำหรับการกู้คืนดัชนีไดเรกทอรี สำหรับชุดข้อมูลที่เก็บรวบรวมแบบเชิงตรรกะ โดยเฉพาะชุดที่ไฟล์ถูกวางรวมไว้ที่รากของโวลุ่ม ให้ใช้ `--image-layout collection` ซึ่งจะอ่านเฉพาะดัชนีที่ส่งออกมาแล้ว ใช้ `--image-layout disk` เพื่อกู้คืนดัชนีดั้งเดิมของดิสก์อย่างชัดแจ้ง แหล่งที่มาของดัชนีดั้งเดิมจะลงท้ายด้วย `:$INDEX_ALLOCATION:$I30`

Juntei คัดลอกไฟล์ที่จำเป็นสำหรับการแยกวิเคราะห์จากโวลุ่ม NTFS ในอิมเมจไปยังพื้นที่ทำงานส่วนตัว ตัวอย่างเช่น ไฮฟ์รีจิสทรี เมตาดาตาของ NTFS ฐานข้อมูล บันทึกของ IIS และเว็บเซิร์ฟเวอร์อื่น บันทึกของ Windows Firewall บันทึกข้อความของ PowerShell ประวัติเชลล์ แคชรูปขนาดย่อ และงานตามกำหนดเวลา สำหรับฐานข้อมูล ESE นั้น Juntei จะคัดลอกบันทึกธุรกรรมและไฟล์จุดตรวจสอบที่อยู่ในโฟลเดอร์เดียวกันด้วย (ดู [การเล่นซ้ำล็อก ESE](ese-recover.md)) โดยทั่วไปไฟล์ปกติอื่น ๆ จะแสดงเป็นไฟล์ว่างที่คงเวลาแก้ไขเดิมไว้ เมื่อ `persistence-hunter` ต้องใช้เนื้อหาของไฟล์ เช่น โปรแกรมที่รายการเริ่มต้นระบบอ้างถึง จึงจะอ่านเนื้อหานั้นจากอิมเมจโดยตรง

**ต้องมีพื้นที่ดิสก์ชั่วคราวเพียงพอสำหรับไฟล์ที่คัดลอก** นอกเหนือจากผลลัพธ์ การอ่านใช้บัฟเฟอร์ที่มีขนาดจำกัด และส่วนที่เป็นศูนย์ทั้งหมดจะถูกเขียนเป็นช่องว่าง (hole) หากระบบไฟล์ของเครื่องรองรับ ชื่อไฟล์ โครงสร้างไดเรกทอรี ฮาร์ดลิงก์ และเวลาแก้ไขไฟล์เดิมจะถูกรักษาไว้ เวลาแก้ไขของไฟล์ประวัติ PowerShell ต้นทาง และเวลาสร้าง แก้ไข และเข้าถึงของไฟล์ LNK และ Jump List ต้นทาง มาจากสแนปช็อตของเมทาดาทา NTFS เดิม ไม่ใช่จากไฟล์ชั่วคราว พื้นที่ทำงานจะถูกลบเมื่อจบการทำงานตามปกติ รวมถึงเมื่อมีการรายงานข้อผิดพลาดของพาร์เซอร์ แต่การบังคับหยุดอาจทิ้งไฟล์ชั่วคราวไว้ อิมเมจต้นทางถูกเปิดแบบอ่านอย่างเดียว และการอัปเดตล็อก VHDX ที่ค้างอยู่จะถูกนำมาใช้ในหน่วยความจำเท่านั้น

การค้นหาคอมพิวเตอร์ เอาต์พุตแยกตามโฮสต์ CSV/JSON/JSONL และ `-j` ใช้ขั้นตอนการพาร์สเดียวกับไดเรกทอรีหลักฐานทั่วไป `Image` ใน `manifest.json` ระบุอิมเมจต้นฉบับ ส่วน `EvidenceRoot` ระบุพาธสัมพัทธ์ภายในโครงสร้างอิมเมจที่เตรียมไว้ อิมเมจ โวลุ่ม และไฟล์ที่อ่านไม่ได้ รวมถึงชื่อไฟล์ที่แสดงอย่างปลอดภัยไม่ได้ จะถูกรายงานใน `ImageErrors` และในแถวที่ล้มเหลวของ `manifest.csv` หลักฐานที่อ่านได้ยังคงถูกพาร์ส และโปรเซสจะจบด้วยสถานะ 1 หากอินพุตอิมเมจใดไม่สมบูรณ์ ชื่อที่ไม่ปลอดภัยหรือกำกวมจะถูกปฏิเสธ แทนที่จะถูกเปลี่ยนชื่อโดยไม่แจ้ง นอกจากดัชนีไดเรกทอรีที่เตรียมไว้ตามที่อธิบายข้างต้นแล้ว จะไม่แยกสตรีม NTFS ที่มีชื่อ เช่น alternate data stream `Zone.Identifier` ส่วนอาร์ติแฟกต์ที่เก็บรวบรวมไว้แล้วเป็นไฟล์ปกติภายในอิมเมจ triage ยังคงใช้งานได้

คำสั่ง [`mount` แยกต่างหาก](mount.md) เปิดระบบไฟล์ให้โปรแกรมอื่นและยังต้องใช้ Linux FUSE โดย `auto-parse --vhdx` ไม่ได้เรียกใช้คำสั่งนี้

พื้นที่เตรียมข้อมูลใช้ไดเรกทอรีส่วนตัวบนระบบไฟล์ของผลลัพธ์เป็นค่าเริ่มต้น ใช้ `--temp-dir` เพื่อเลือกไดเรกทอรีที่มีอยู่บนดิสก์อื่น เมทาดาทาต้นฉบับเก็บแยกบนระบบไฟล์ผลลัพธ์ จึงยังแยกวิเคราะห์ไฟล์ที่อ่านได้แล้วเมื่อดิสก์เตรียมข้อมูลเต็ม ควรสำรองพื้นที่สำหรับทั้งสำเนาและผลลัพธ์ หากวอลุ่มผลลัพธ์เต็มจะบันทึกผลไม่ได้ Ctrl+C หยุดโปรเซสตัวแยกวิเคราะห์ ล้างพื้นที่ส่วนตัว และออกด้วยรหัส 130 แต่ SIGKILL หรือไฟดับยังอาจทิ้งสำเนาไว้ การค้นหาอิมเมจจะข้ามไดเรกทอรีย่อยที่อ่านไม่ได้ แต่รากอินพุตที่อ่านไม่ได้ยังเป็นข้อผิดพลาด

ไดเรกทอรีเตรียมข้อมูลต้องอยู่นอกไดเรกทอรีผลลัพธ์ บน Linux และ macOS สัญญาณ SIGTERM และ SIGHUP จะหยุดโปรเซสตัวแยกวิเคราะห์และล้างพื้นที่ทำงานด้วย

```bash
juntei auto-parse --vhdx -d evidence.vhdx -o parsed --temp-dir /large-disk/work
```

## อิมเมจดิสก์ E01 และ Ex01 { #e01-and-ex01-disk-images }

`--e01` อ่านอิมเมจแบบกายภาพ EWF1 (`.E01`) และ EWF2 (`.Ex01`) แบบเนทีฟบน **Linux, macOS และ Windows** โดยไม่ต้องใช้ FUSE การเมานต์ของ OS หรือสิทธิ์ผู้ดูแลระบบ ใช้ [ys-e01-parser](https://github.com/Yamato-Security/ys-e01-parser) และกระบวนการแยกวิเคราะห์ NTFS เดียวกับที่อธิบายไว้ข้างต้น

สำหรับอิมเมจที่แบ่งส่วน ให้ระบุส่วนแรก เก็บไฟล์ประกอบทั้งหมดรวมถึง `.E02` ไว้ข้างกันด้วยชื่อเดิม รองรับทั้งดิสก์เต็ม (MBR/GPT) และวอลุ่ม NTFS เดี่ยว ใช้ `--vhdx --e01` สำหรับไดเรกทอรีที่มีทั้งสองรูปแบบ

ข้อกำหนดพื้นที่ชั่วคราวและเมทาดาทาต้นฉบับเหมือนกัน อิมเมจ E01 มักเก็บทั้งดิสก์ และอิมเมจทั้งหมดจะถูกเตรียมข้อมูลก่อนเริ่มแยกวิเคราะห์ แต่จะคัดลอกเฉพาะไฟล์ที่พาร์เซอร์อ่าน ซึ่งมักเป็นส่วนเล็ก ๆ ของพื้นที่ที่ใช้งาน อิมเมจเปิดแบบอ่านอย่างเดียว ช่องว่างจากการเก็บข้อมูลและความเสียหายที่พบขณะเปิดหรืออ่านจะแสดงใน `ImageErrors` และ `manifest.csv` โดยเก็บผลลัพธ์ที่อ่านได้และจบด้วยรหัส 1 ตรวจเฉพาะข้อมูลที่เข้าถึง ไม่ใช่ทุกชังก์หรือแฮชของสื่อทั้งหมด ปฏิเสธไฟล์เชิงตรรกะ `.L01` และ `.Lx01` และไม่มีตัวเลือกรหัสผ่าน

คำสั่ง `mount` ที่แยกต่างหากยังต้องใช้ Linux FUSE แต่การแยกวิเคราะห์อัตโนมัติแบบเนทีฟไม่ต้องใช้

```bash
juntei auto-parse --e01 -d evidence -o parsed
juntei auto-parse --e01 -d disk.E01 -o parsed
juntei auto-parse --vhdx --e01 -d evidence -o parsed -j timeline.jsonl
```

สำหรับอิมเมจ VHDX และ E01 นั้น Juntei จะเทียบ `SYSTEM\MountedDevices` กับ GUID ของพาร์ทิชัน GPT หรือกับลายเซ็นดิสก์ MBR และตำแหน่งเริ่มต้นเป็นไบต์ โดยกำหนดอักษรไดรฟ์เมื่อจับคู่ได้เพียงรายการเดียว วิธีนี้ช่วยค้นหาฐานข้อมูล Active Directory และบันทึกที่อยู่คนละโวลุ่ม ตรวจสอบการจับคู่และที่มาได้ที่ `ImageDriveMappings` ใน `manifest.json`

เมื่อวิเคราะห์อิมเมจเดียว หากหลักฐานอื่นยืนยันว่าโวลุ่ม NTFS ลำดับที่สามที่อ่านได้คือไดรฟ์ D ให้ตรวจสอบตำแหน่งไบต์ที่แสดงก่อนใช้ `--map-drive D=Volume-3` ระบุตัวเลือกนี้ซ้ำสำหรับไดรฟ์อื่นได้ ห้ามระบุอักษรหรือโวลุ่มเดิมซ้ำ การกำหนดเองมีลำดับความสำคัญสูงกว่า

```bash
juntei auto-parse --e01 -d disk.E01 --map-drive D=Volume-3 -o parsed
```

## เขตเวลาของเอาต์พุต { #output-time-zone }

timestamp ที่พาร์สแล้วใช้ UTC เป็นค่าเริ่มต้น โดยไม่ขึ้นกับเขตเวลาท้องถิ่นของคอมพิวเตอร์ของนักวิเคราะห์ UTC
ใช้รูปแบบของ Windows event log `2026-10-20T08:46:38.2001668Z` ได้แก่ วันที่/เวลาแบบ ISO 8601 มี `T`
คั่นระหว่างวันที่และเวลา และ `Z` สำหรับ UTC ตัวเลขทศนิยมที่มีอยู่จะถูกเก็บรักษาไว้
`GeneratedUTC` ของ `manifest.json` ก็ใช้รูปแบบนี้เช่นกัน ส่วน `Start time` และ `End time` บนคอนโซล
เป็นเวลาท้องถิ่นของคอมพิวเตอร์ของนักวิเคราะห์ เช่น `2026-11-04 09:15:02` ไม่ว่าเขตเวลาของเอาต์พุต
จะเป็นอย่างไร

เลือก offset การแสดงผลแบบคงที่ด้วย `-Z, --timezone`:

```bash
juntei auto-parse -d evidence/ -o parsed-jst/ --timezone "+09:00"
juntei auto-parse -d evidence/ -o parsed-offset/ -Z "-01:00"
juntei auto-parse -d evidence/ -o parsed-half-hour/ -Z "+02:30"
```

offset คือค่า `HH:MM` แบบมีเครื่องหมายและเป็นตัวเลขสองหลัก (ชั่วโมง `00–23` นาที `00–59`) ชื่อเช่น
`JST` ค่าแบบย่อเช่น `+9` และช่วงค่าที่ไม่ถูกต้องจะทำให้เกิดข้อผิดพลาดพร้อมตัวอย่างไวยากรณ์
ให้ละตัวเลือกนี้หรือใช้ `--timezone "+00:00"` สำหรับ UTC offset แบบคงที่ไม่ได้ใช้กฎเวลา
ออมแสง

ตัวเลือกนี้มีผลกับ timestamp ที่พาร์สแล้วในผลลัพธ์ CSV, JSON และ JSONL ของแต่ละอาร์ติแฟกต์ และ
การส่งออก JSONL เพิ่มเติมด้วย `-j` ตัวอย่างเช่น `2026-10-20T08:46:38.2001668Z` จะกลายเป็น
`2026-10-20T17:46:38.2001668+09:00` ซึ่งทั้งสองค่าอธิบายช่วงเวลาเดียวกัน

ชื่อฟิลด์ยังคงเดิม รวมถึงชื่อที่ลงท้ายด้วย `UTC` ซึ่งมีอยู่แล้ว ค่าที่แปลงแล้วจะระบุ
offset ที่เลือกไว้อย่างชัดเจน `OutputTimeZone` ใน manifest ทั้งสองจะบันทึก offset การแสดงผลที่ร้องขอ
ขณะที่ `GeneratedUTC` ยังคงเป็นเมทาดาทาการทำงานแบบ UTC บันทึกของแต่ละพาร์เซอร์จะเก็บข้อมูลสรุปแบบ UTC ดั้งเดิมของพาร์เซอร์ไว้

ตัวเลข FILETIME/epoch ดิบ ดิกชันนารีค่ารีจิสทรี การกำหนดค่าเขตเวลาของต้นทาง เมทาดาทา
แบบข้อความ ค่าที่มีเฉพาะวันที่ และค่านาฬิกาท้องถิ่นที่ไม่ทราบ offset จะถูกเก็บรักษาไว้ตามเดิม Juntei
จะไม่เติม `Z` ให้กับเวลาท้องถิ่นที่ไม่ทราบ offset นาฬิกา shell item ที่มาจาก FAT (`Item*UTC` ใน
ShellBags/OpenSaveMRU และ `TargetItems` ของ LNK/Jump List) ไม่มี offset ที่บันทึกไว้ ป้ายชื่อ
UTC แบบดั้งเดิมหรือคำต่อท้าย `Z` ที่แสดงผลไม่ได้พิสูจน์ว่าเป็น UTC ตัวเลือก offset จึงเก็บค่าเหล่านี้ไว้ตามเดิม
คอลัมน์ CSV ที่มีข้อมูลสรุปแบบข้อความอิสระจะเก็บ
ข้อความตามที่บันทึกไว้ ส่วน JSON/JSONL จะเก็บ timestamp ที่พาร์สแล้วแบบซ้อนกันไว้เป็นฟิลด์ที่มีโครงสร้าง

UTC ใช้เอาต์พุตของพาร์เซอร์ที่มีอยู่โดยตรง offset ที่ไม่ใช่ศูนย์ที่ระบุอย่างชัดเจนจะเพิ่มขั้นตอนการจัดรูปแบบ
แบบสตรีมภายใน worker ของแต่ละพาร์เซอร์ ซึ่งเปลี่ยนค่าที่แสดงผลโดยไม่เปลี่ยนหลักฐาน

หาก offset จะทำให้ timestamp เลื่อนออกนอกช่วงปี `0000–9999` ค่านั้นจะคง offset
ดั้งเดิมที่ระบุไว้ ค่าที่มีทศนิยมเกินเก้าหลักก็จะคงเดิมเช่นกันแทนที่จะ
ถูกปัดเศษ Juntei จะบันทึกคำเตือนไว้ในไฟล์ `*-logs.txt` ของพาร์เซอร์และแปลง
timestamp อื่น ๆ ต่อไป CSV/JSON ที่ผิดรูปแบบหรือข้อผิดพลาดของเอาต์พุตยังคงทำให้งานล้มเหลว และไฟล์ผลลัพธ์
ดั้งเดิมที่ได้รับผลกระทบจะไม่ถูกเปลี่ยนแปลง

## สิ่งที่คำสั่งนี้ค้นพบ { #what-it-discovers }

Juntei ค้นหาแบบเรียกซ้ำสำหรับไดเรกทอรีชื่อ `Windows` ที่มีไดเรกทอรี `System32`, `Prefetch`
หรือ `AppCompat` อยู่ภายใน โดยไม่สนใจตัวพิมพ์เล็กใหญ่ การรู้จักสองชื่อหลังยังรองรับการเก็บรวบรวม
แบบเจาะจงที่มีเพียง Prefetch หรือ Amcache ด้วย วิธีนี้จะไม่รวมไดเรกทอรีโปรไฟล์ผู้ใช้ เช่น
`AppData\Roaming\Microsoft\Windows` การติดตั้งแบบเก่าที่ซ้อนอยู่ เช่น
`C:\Windows.old\Windows` จะถูกกำหนดให้เป็นส่วนหนึ่งของวอลุ่มที่เก็บรวบรวมด้านนอกแทนที่จะกลายเป็นคอมพิวเตอร์
ที่ซ้ำกัน ความลึกสูงสุดเริ่มต้นคือ 10 ซึ่งครอบคลุมพาธทั่วไปของ Velociraptor เช่น

```text
<EVIDENCE>/<collection>/uploads/auto/C%3A/Windows
```

ให้เปลี่ยนขีดจำกัดเฉพาะเมื่อชุดข้อมูลซ้อนกันลึกกว่านั้น:

```bash
juntei auto-parse -d evidence -o parsed --max-depth 15
```

สำหรับแต่ละระบบที่ค้นพบ ชื่อคอมพิวเตอร์จะถูกเลือกตามลำดับต่อไปนี้

1. `hostname` ใน `client_info.json` ของไดเรกทอรีบรรพบุรุษที่ใกล้ที่สุด (โดยเก็บค่าไว้เป็น `FQDN` ใน manifest)
2. `ComputerName` ในไฮฟ์รีจิสทรี `SYSTEM` ที่เก็บรวบรวมมา
3. ชื่อไดเรกทอรีของชุดข้อมูลที่ใกล้ที่สุดซึ่งใช้ได้ โดยข้ามไดรฟ์และโครงสร้าง `uploads/auto` ของ Velociraptor
   และตัดคำต่อท้าย เช่น `_F.…` ออก

ชื่อจะถูกปรับให้ปลอดภัยสำหรับใช้เป็นชื่อไดเรกทอรี ชื่อที่ซ้ำกันจะได้รับคำต่อท้ายเป็นตัวเลขทั้งใน
ไดเรกทอรีเอาต์พุตและค่า `Comp` เพื่อให้ยังแยกแยะระบบต่าง ๆ ได้ใน JSON
manifest จะเก็บชื่อโฮสต์ตามที่ค้นพบทุกประการไว้ในฟิลด์ `Hostname` แยกต่างหาก

หลังจากแสดงรายการระบบแล้ว `auto-parse` จะพิมพ์บรรทัด `Timezone:` หนึ่งบรรทัดไว้เหนือ
`Parser tasks` โดยตรง ซึ่งแสดงเขตเวลาเอาต์พุตที่เลือก: `UTC` โดยค่าเริ่มต้น หรือค่าเช่น
`UTC+09:00` เมื่อใช้ `--timezone "+09:00"` ป้ายชื่อเป็นสีเขียวและค่าใช้สีข้อความเริ่มต้นของ
เทอร์มินัล เช่นเดียวกับค่าสรุปอื่น ๆ `-K, --no-color` จะแสดงบรรทัดนี้แบบไม่มีสี
การกำหนดค่าเขตเวลาของระบบที่เก็บรวบรวมมาดูได้จากผลลัพธ์
[ข้อมูลระบบ](../artifacts/system-info.md)

## พาร์เซอร์ที่เรียกใช้ { #parsers-it-runs }

[**อาร์ติแฟกต์ 295 ชนิดใน 72 กลุ่ม**](../overview/supported-evidence.md#individual-artifacts)

พาร์เซอร์หนึ่งตัวที่ล้มเหลวจะไม่หยุดพาร์เซอร์ตัวอื่น `auto-parse` เรียกใช้งานเหล่านี้กับคอมพิวเตอร์ทุกเครื่อง
ที่ค้นพบ งานแต่ละงานใช้คำสั่งที่จัดกลุ่มตามแหล่งที่มาเดียวกับการพาร์สด้วยตนเอง เช่น
`parse-ntfs mft`, `parse-registry amcache`, `parse-ese srum` และ `parse-file prefetch`:

- Amcache
- [ไฟล์นโยบายกลุ่ม](../artifacts/group-policy.md#files) (`parse-file group-policy`)
- [สถานะนโยบายกลุ่มในรีจิสทรี](../artifacts/group-policy.md#registry) (`parse-registry group-policy`)
- `$MFT`
- เรคคอร์ด redo/undo ของ NTFS ใน `$LogFile`
- เรคคอร์ด Prefetch และไทม์ไลน์การเรียกใช้งานจาก Prefetch แยกต่างหาก
- USN Journal
- ดัชนีไดเรกทอรี `$I30`
- บูตเซกเตอร์ `$Boot` และตัวบอกความปลอดภัย `$Secure:$SDS`
- SRUM
- การบันทึกการเข้าถึงของผู้ใช้ (UAL)
- [ฐานข้อมูลผู้ออกใบรับรองของ AD CS](../artifacts/certlog.md): คำขอใบรับรองทุกรายการของ CA พร้อมใบรับรอง
  และหมายเหตุเมื่อคำขอระบุตัวตนอื่นที่ไม่ใช่ผู้ขอ
- [รายการเพิกถอนใบรับรอง](../artifacts/certlog.md#crls)
- การวิเคราะห์นโยบายกลุ่มจาก `ntds.dit` ของ domain controller พร้อม SYSVOL และคอมพิวเตอร์ทุกเครื่องที่เก็บรวบรวมมา
- บัญชี Active Directory ใน `ntds.dit` ของ domain controller ได้แก่ ผู้ใช้ คอมพิวเตอร์ กลุ่ม บัญชีบริการที่มีการจัดการ (managed service account)
  และบัญชีความเชื่อถือ (trust account) พร้อมแฟล็ก delegation เวลา และการเป็นสมาชิกกลุ่ม
- ไทม์ไลน์ของ Windows (`ActivitiesCache.db`): กิจกรรม การอัปโหลดที่รอดำเนินการ และแถวที่ถูกลบซึ่งกู้คืนได้
- [Capability Access Manager](../artifacts/capability-access.md) (`CapabilityAccessManager.db`,
  `CapabilityConsentStorage.db`): การใช้กล้อง ไมโครโฟน ตำแหน่งที่ตั้ง และความสามารถอื่น ๆ
  คำขอสิทธิ์ และการตั้งค่าความเป็นส่วนตัว
- [ข้อมูลการวินิจฉัย](../artifacts/event-transcript.md) (`EventTranscript.db`): เหตุการณ์ที่ Windows
  เก็บไว้ให้ Diagnostic Data Viewer
- การแจ้งเตือนของ Windows (`wpndatabase.db`): การแจ้งเตือนแบบโทสต์ ไทล์ แบดจ์ และ raw พร้อมข้อความ
  แอปที่ลงทะเบียนรับการแจ้งเตือน ช่องทางพุช และการแจ้งเตือนที่ถูกลบซึ่งกู้คืนได้
- ประวัติ การดาวน์โหลด คุกกี้ และประวัติฟอร์มของเว็บเบราว์เซอร์ (เบราว์เซอร์ที่ใช้ Chromium และ Firefox เป็นพื้นฐาน)
- WebCache ของ Internet Explorer และ Edge รุ่นเก่า: ประวัติ การดาวน์โหลด คุกกี้ และรายการแคช
- งาน BITS (`qmgr.db`): การดาวน์โหลดและการอัปโหลดแต่ละรายการที่เข้าคิวไว้ พร้อม URL พาธในเครื่อง เจ้าของ สถานะ
  ข้อผิดพลาด และบรรทัดคำสั่งแจ้งเตือน รวมถึงเรคคอร์ดก่อนหน้าที่กู้คืนจากฐานข้อมูลด้วยการ carving
- ดัชนี Windows Search: ไฟล์ โฟลเดอร์ อีเมล และหน้าเว็บทุกรายการที่ทำดัชนีไว้ พร้อมเมทาดาทาและ
  ข้อความที่คัดมาบางส่วน จาก `Windows.edb` และจากฐานข้อมูล SQLite ของ Windows 11 22H2 ขึ้นไป รวมไว้ในตารางเดียว
- ไฟล์ PST, OST, MSG และ OFT ของ Outlook: โฟลเดอร์ รายการ ผู้รับ สิ่งที่แนบ ผู้ติดต่อ รายการปฏิทิน
  และงาน
- ทางลัด LNK
- Jump Lists
- [แท็บของ Notepad](../artifacts/notepad-tabs.md): แท็บของ Notepad ใน Windows 11 พร้อมไฟล์ การตั้งค่า และข้อความ (เล่นซ้ำการแก้ไขที่ยังไม่ได้บันทึก) และลำดับแท็บของหน้าต่าง
- ถังรีไซเคิล: พาธเดิม ขนาด เวลาที่ลบ และผู้ใช้ของรายการที่ถูกลบ
- [แคชรูปขนาดย่อ](../artifacts/thumbcache.md): รูปขนาดย่อทุกรูปที่ Explorer แคชไว้ พร้อม ID แคช ชนิดของภาพ ขนาด
  และ SHA-256 (ไม่ได้บันทึกตัวภาพ)
- ไฟล์งานตามกำหนดเวลา (`Windows\System32\Tasks` และ `Windows\Tasks\*.job`): action บัญชีที่ใช้รัน ทริกเกอร์
  การตั้งค่า และรายละเอียดการลงทะเบียนของแต่ละงาน และการทำงานครั้งล่าสุดของไฟล์ `.job`
- แคชบิตแมปของ RDP: ไทล์ของหน้าจอระยะไกลที่ผู้ใช้เห็น พร้อมภาพคอลลาจของแคชแต่ละไฟล์
- ล็อกของ AnyDesk, TeamViewer, Splashtop, RustDesk, Atera และ ScreenConnect: การเชื่อมต่อ คำขอเซสชัน
  ID และที่อยู่ระยะไกล การยืนยันตัวตน การถ่ายโอนไฟล์ คำสั่ง และการสิ้นสุดเซสชัน
- ShimCache
- Persistence Hunter (การตรวจสอบการคงอยู่ข้ามแหล่งข้อมูล 131 รายการพร้อมโปรไฟล์ allow/block)
- ประวัติการตรวจจับของ Defender: การตรวจจับทุกครั้งพร้อมสถานะ ผู้ใช้ โปรเซส และทรัพยากร
  รวมถึงภัยคุกคามที่ไม่เคยถูกกักกัน
- เมทาดาทาการกักกันของ Defender
- ประวัติของกล่องโต้ตอบ Open และ Save As
- คีย์และค่ารีจิสทรีทั้งหมด รวมถึงข้อมูลที่ถูกลบซึ่งกู้คืนได้
- บริการ, RecentDocs, TaskCache, บัญชี SAM, ตำแหน่งการเริ่มอัตโนมัติผ่านรีจิสทรี, UserAssist, BAM,
  โปรแกรมที่ติดตั้ง, MuiCache, ShellBags และอุปกรณ์ USB
- ข้อมูลระบบ: ชื่อ เวอร์ชัน Windows เขตเวลา การปิดเครื่องครั้งล่าสุด โปรไฟล์ และ SID
- นโยบายการตรวจสอบ (audit policy): เหตุการณ์ด้านความปลอดภัยใดบ้างที่ระบบถูกตั้งค่าให้บันทึก
- การกำหนดค่าบูต (BCD และ BCD-Template)
- โปรไฟล์เครือข่าย อินเทอร์เฟซ แชร์ port proxy และเส้นทาง
- ชื่อและเวลาของ LSA secrets และการเข้าสู่ระบบโดเมนที่แคชไว้ซึ่งใช้งานอยู่ (ไม่มีการถอดรหัสใด ๆ)
- [ข้อมูลรับรองและคีย์ของ DPAPI](../artifacts/dpapi.md): มาสเตอร์คีย์, CREDHIST, ไฟล์ของ Credential Manager, vault, โปรไฟล์ Wi-Fi และคีย์ของเบราว์เซอร์ Chromium พร้อมสิ่งที่ `DPAPI_SYSTEM` ของคอมพิวเตอร์เครื่องนั้นเองเปิดได้ (ไม่รับรหัสผ่านใด ๆ และไม่เปิดเผยความลับใด ๆ)
- [บันทึกของตัวช่วยความเข้ากันได้ของโปรแกรม](../artifacts/pca.md)
- [บันทึกการใช้งาน .NET CLR](../artifacts/clr-usage-logs.md)
- [คลังข้อมูล WMI](../artifacts/wmi-repository.md)
- [ประวัติ PowerShell](../artifacts/powershell-history.md), [ทรานสคริปต์ PowerShell](../artifacts/powershell-transcripts.md), [ประวัติเชลล์ Unix และ REPL](../artifacts/shell-history.md)
- [CryptnetUrlCache](../artifacts/cryptnet-url-cache.md)
- [บันทึกของไฟร์วอลล์ Windows](../artifacts/firewall.md)
- [ล็อก IIS W3C และ HTTPERR](execution.md#parse-file-iis)
- [บันทึกการเข้าถึงเว็บ](../artifacts/web-access-logs.md) (Apache, Nginx และ Tomcat)
- [บันทึกการป้องกันของ Defender](../artifacts/defender-logs.md)
- [ความเข้ากันได้ของแอปพลิเคชัน](../artifacts/appcompat.md), [FeatureUsage, RecentApps และรายการที่ปักหมุดบนแถบงาน](../artifacts/featureusage.md), [ประวัติแอปพลิเคชัน](../artifacts/app-history.md)
- [รายการ MRU](../artifacts/mru.md), [Microsoft Office](../artifacts/office.md), [การตั้งค่าความปลอดภัย](../artifacts/security-settings.md)

Persistence Hunter เก็บผลลัพธ์ทุกระดับความรุนแรง (`--min-severity info`) รวมถึงรายการที่ตรงกับ allow เพียงบางส่วน
`LOW` เป็นการจัดประเภทที่ควรตรวจสอบ การไม่มีเมทาดาทาลายเซ็นก็อาจทำให้คำสั่งที่เป็นอันตราย
ได้ระดับนี้เช่นกัน การรวบรวมแบบอัตโนมัติจะไม่ตัดรายการเหล่านี้ออกโดยใช้เกณฑ์ medium
เริ่มต้นของคำสั่งที่เรียกใช้ด้วยตนเอง

hunter ใช้ worker หนึ่งตัวภายในโพรเซสพาร์เซอร์อัตโนมัติแต่ละโพรเซส ซึ่งป้องกันไม่ให้ `auto-parse -T <N>`
คูณงบประมาณโพรเซสด้วย pool ขนาดเท่าจำนวน CPU อีกชุดในทุกโพรเซสลูก ส่วน
`persistence-hunter -T <N>` แบบเรียกใช้เดี่ยวจะควบคุมจำนวนเธรด worker ของ hunter เอง

เอาต์พุต `$MFT` แบบ CSV มี timestamp และชื่อสั้นทั้งหมด เอาต์พุตรีจิสทรีมีข้อมูลดิบและ
การตีความค่า `REG_QWORD` เป็น FILETIME เอาต์พุต SRUM แบบ JSON และ JSONL มีเมทาดาทา
สถานะของค่า ไฟล์ของ Defender และสตรีม resident ของ `$MFT` **จะไม่ถูกแยกออกมา** โดยอัตโนมัติ

เมื่อใช้ `--mft-slack` เอาต์พุต `$MFT` จะรวมชื่อไฟล์ที่หลงเหลืออยู่ใน slack ของระเบียน FILE ด้วย ในรูปแบบเดียวกับที่ [`parse-ntfs mft -x`](../artifacts/mft.md) เขียน: แถวที่ทำเครื่องหมาย `FromSlack` ใน CSV และ `SlackFileNames` ใน JSON และ JSONL ส่วน `--code-page` ใช้กับไฟล์ LNK, Jump List, ShellBags และ OpenSaveMRU

อาร์ติแฟกต์ที่ไม่ได้ถูกเก็บรวบรวมจะเป็นงานที่ `skipped` ตามปกติ ไม่ใช่ความล้มเหลว

## โครงสร้างเอาต์พุต { #output-layout }

ผลลัพธ์ถูกจัดระเบียบตามคอมพิวเตอร์และหมวดหมู่การตรวจสอบ ไดเรกทอรีหมวดหมู่ใช้
PascalCase เช่น `Accounts` และ `FileAndFolderOpening` ตารางของ Amcache และ Jump Lists จะอยู่
ในหมวดหมู่ของตนโดยตรงพร้อมคำนำหน้าชื่อไฟล์ ชื่อไดเรกทอรีของคอมพิวเตอร์จะคงการสะกดตามที่ค้นพบ ไดเรกทอรีเอาต์พุต
ที่มีอยู่แล้วจะไม่ถูกย้ายโครงสร้าง ให้เลือกไดเรกทอรีเอาต์พุตใหม่เมื่อเปลี่ยนจากรูปแบบการตั้งชื่อแบบเก่า พาร์เซอร์แต่ละตัวจะเขียน
ไฟล์ `<artifact>-logs.txt` ไว้ข้างผลลัพธ์ รวมถึงกรณีที่อาร์ติแฟกต์ไม่ได้ถูกเก็บรวบรวม
CSV แยกตารางออกจากกันเพราะแต่ละอาร์ติแฟกต์มีคอลัมน์ต่างกัน:

```text
<OUTPUT>/
├── manifest.json
├── manifest.csv
├── HOST1/
│   ├── Accounts/
│   │   ├── CertLog.csv
│   │   ├── CertLog-CRLs.csv
│   │   ├── CertLog-logs.txt
│   │   ├── DPAPI.csv
│   │   ├── DPAPI-logs.txt
│   │   ├── Registry-LsaSecrets.csv
│   │   ├── Registry-LsaSecrets-logs.txt
│   │   ├── Registry-SAM.csv
│   │   └── Registry-SAM-logs.txt
│   ├── Applications/
│   │   ├── Registry-AppHistory.csv
│   │   ├── Registry-AppHistory-logs.txt
│   │   ├── Registry-InstalledPrograms.csv
│   │   └── Registry-InstalledPrograms-logs.txt
│   ├── BrowserActivity/
│   │   ├── Browser-Cookies.csv
│   │   ├── Browser-Downloads.csv
│   │   ├── Browser-FormHistory.csv
│   │   ├── Browser-History.csv
│   │   ├── Browser-logs.txt
│   │   ├── WebCache-Containers.csv
│   │   ├── WebCache-Cookies.csv
│   │   ├── WebCache-Downloads.csv
│   │   ├── WebCache-Entries.csv
│   │   ├── WebCache-History.csv
│   │   └── WebCache-logs.txt
│   ├── Communication/
│   │   ├── Notifications.csv
│   │   ├── Notifications-logs.txt
│   │   ├── Outlook-Attachments.csv
│   │   ├── Outlook-Calendar.csv
│   │   ├── Outlook-Contacts.csv
│   │   ├── Outlook-Files.csv
│   │   ├── Outlook-Folders.csv
│   │   ├── Outlook-Items.csv
│   │   ├── Outlook-Recipients.csv
│   │   ├── Outlook-Tasks.csv
│   │   └── Outlook-logs.txt
│   ├── ExternalDevices/
│   │   ├── Registry-USB.csv
│   │   └── Registry-USB-logs.txt
│   ├── FileAndFolderOpening/
│   │   ├── JumpLists-AutomaticDestinations.csv
│   │   ├── JumpLists-CustomDestinations.csv
│   │   ├── JumpLists-logs.txt
│   │   ├── LNK.csv
│   │   ├── LNK-logs.txt
│   │   ├── NotepadTabs.csv
│   │   ├── NotepadTabs-logs.txt
│   │   ├── Registry-Office.csv
│   │   ├── Registry-Office-logs.txt
│   │   ├── Registry-MRU.csv
│   │   ├── Registry-MRU-logs.txt
│   │   ├── Registry-OpenSaveMRU.csv
│   │   ├── Registry-OpenSaveMRU-logs.txt
│   │   ├── Registry-RecentDocs.csv
│   │   ├── Registry-RecentDocs-logs.txt
│   │   ├── Registry-ShellBags.csv
│   │   └── Registry-ShellBags-logs.txt
│   ├── FileExistence/
│   │   ├── RecycleBin.csv
│   │   ├── RecycleBin-logs.txt
│   │   ├── Registry-Amcache-Devices.csv
│   │   ├── Registry-Amcache-Files.csv
│   │   ├── Registry-Amcache-Summary.csv
│   │   ├── Registry-Amcache-logs.txt
│   │   ├── Registry-ShimCache.csv
│   │   ├── Registry-ShimCache-logs.txt
│   │   ├── Thumbcache.csv
│   │   ├── Thumbcache-logs.txt
│   │   ├── WindowsSearch.csv
│   │   └── WindowsSearch-logs.txt
│   ├── FileSystem/
│   │   ├── Boot.csv
│   │   ├── Boot-logs.txt
│   │   ├── I30.csv
│   │   ├── I30-logs.txt
│   │   ├── LogFile.csv
│   │   ├── LogFile-logs.txt
│   │   ├── MFT.csv
│   │   ├── MFT-logs.txt
│   │   ├── SecureSDS.csv
│   │   ├── SecureSDS-logs.txt
│   │   ├── UsnJournal.csv
│   │   └── UsnJournal-logs.txt
│   ├── NetworkActivity/
│   │   ├── BitsJobs.csv
│   │   ├── BitsJobs-logs.txt
│   │   ├── CryptnetUrlCache.csv
│   │   ├── CryptnetUrlCache-logs.txt
│   │   ├── FirewallLogs.csv
│   │   ├── FirewallLogs-logs.txt
│   │   ├── IIS-Requests.csv  # when IIS logs are found
│   │   ├── IIS-SigmaAlerts.csv  # with --sigma or --sigma-rules
│   │   ├── IIS-logs.txt
│   │   ├── Registry-Networks.csv
│   │   ├── Registry-Networks-logs.txt
│   │   ├── SRUM-NetworkConnections.csv
│   │   ├── SRUM-NetworkUsages.csv
│   │   ├── SRUM-PushNotifications.csv
│   │   ├── WebAccessLogs-Requests.csv
│   │   ├── WebAccessLogs-SigmaAlerts.csv
│   │   └── WebAccessLogs-logs.txt
│   ├── LateralMovement/
│   │   ├── GPO-GPOs.csv  # and the other GPO-<Table>.csv tables, from a domain controller
│   │   ├── GPO-logs.txt
│   │   ├── NTDS.csv  # accounts, computers and groups, from a domain controller
│   │   ├── NTDS-logs.txt
│   │   ├── RdpCache/  # collages; also every tile with --extract-rdp-tiles
│   │   ├── RdpCache.csv
│   │   ├── RdpCache-logs.txt
│   │   ├── Registry-RemoteAccess.csv
│   │   ├── Registry-RemoteAccess-logs.txt
│   │   ├── RemoteAccessLogs.csv
│   │   ├── RemoteAccessLogs-logs.txt
│   │   ├── UAL-Clients.csv
│   │   ├── UAL-RoleAccess.csv
│   │   ├── UAL-SystemIdentity.csv
│   │   └── UAL-logs.txt
│   ├── Persistence/
│   │   ├── PersistenceHunter.csv
│   │   ├── PersistenceHunter-logs.txt
│   │   ├── Registry-BCD.csv
│   │   ├── Registry-BCD-logs.txt
│   │   ├── Registry-Persistence.csv
│   │   ├── Registry-Persistence-logs.txt
│   │   ├── Registry-Services.csv
│   │   ├── Registry-Services-logs.txt
│   │   ├── Registry-TaskCache.csv
│   │   ├── Registry-TaskCache-logs.txt
│   │   ├── ScheduledTasks.csv
│   │   ├── ScheduledTasks-logs.txt
│   │   ├── WMIRepository.csv
│   │   └── WMIRepository-logs.txt
│   ├── ProcessExecution/
│   │   ├── ActivitiesCache.csv
│   │   ├── ActivitiesCache-logs.txt
│   │   ├── CapabilityAccess.csv
│   │   ├── CapabilityAccess-logs.txt
│   │   ├── Registry-AppCompat.csv
│   │   ├── Registry-AppCompat-logs.txt
│   │   ├── Registry-FeatureUsage.csv
│   │   ├── Registry-FeatureUsage-logs.txt
│   │   ├── Registry-BAM.csv
│   │   ├── Registry-BAM-logs.txt
│   │   ├── Registry-MuiCache.csv
│   │   ├── Registry-MuiCache-logs.txt
│   │   ├── Prefetch.csv
│   │   ├── Prefetch-logs.txt
│   │   ├── PrefetchTimeline.csv
│   │   ├── PrefetchTimeline-logs.txt
│   │   ├── PCA.csv
│   │   ├── PCA-logs.txt
│   │   ├── CLRUsageLogs.csv
│   │   ├── CLRUsageLogs-logs.txt
│   │   ├── SRUM-AppResourceUseInfo.csv
│   │   ├── SRUM-AppTimelineProvider.csv
│   │   ├── Registry-UserAssist.csv
│   │   └── Registry-UserAssist-logs.txt
│   ├── Registry/
│   │   ├── Registry-Dump.csv
│   │   └── Registry-Dump-logs.txt
│   ├── SecurityProducts/
│   │   ├── Registry-SecuritySettings.csv
│   │   ├── Registry-SecuritySettings-logs.txt
│   │   ├── DefenderHistory.csv
│   │   ├── DefenderHistory-logs.txt
│   │   ├── DefenderLogs.csv
│   │   ├── DefenderLogs-logs.txt
│   │   ├── DefenderQuarantine.csv
│   │   ├── DefenderQuarantine-logs.txt
│   │   └── DefenderQuarantined/  # only with -x
│   ├── ShellHistory/
│   │   ├── PowerShellHistory.csv
│   │   ├── PowerShellHistory-logs.txt
│   │   ├── PowerShellTranscripts.csv
│   │   ├── PowerShellTranscripts-logs.txt
│   │   ├── ShellHistory.csv
│   │   └── ShellHistory-logs.txt
│   └── SystemInformation/
│       ├── EventTranscript.csv
│       ├── EventTranscript-logs.txt
│       ├── GroupPolicy.csv
│       ├── GroupPolicy-logs.txt
│       ├── Registry-AuditPolicy.csv
│       ├── Registry-AuditPolicy-logs.txt
│       ├── Registry-GroupPolicy.csv
│       ├── Registry-GroupPolicy-logs.txt
│       ├── Registry-SystemInfo.csv
│       ├── Registry-SystemInfo-logs.txt
│       ├── SRUM-IdentityMap.csv
│       ├── SRUM-VfuProvider.csv
│       └── SRUM-logs.txt
└── HOST2/
    └── …
```


| หมวดหมู่ | อาร์ติแฟกต์ |
|---|---|
| `Accounts` | บัญชีภายในเครื่อง SAM, ชื่อและเวลาของ LSA secrets, มาสเตอร์คีย์ของ DPAPI ข้อมูลรับรอง vault โปรไฟล์ Wi-Fi และคีย์ของเบราว์เซอร์, คำขอใบรับรองของ AD CS |
| `Applications` | ประวัติแอปพลิเคชัน (ร่องรอยของเครื่องมือจากบุคคลที่สาม) |
| `Applications` | โปรแกรมที่ติดตั้ง |
| `BrowserActivity` | ประวัติ การดาวน์โหลด คุกกี้ และประวัติฟอร์มของเว็บเบราว์เซอร์ พร้อมรายการที่ถูกลบซึ่งกู้คืนได้ รวมถึง WebCache ของ Internet Explorer และ Edge รุ่นเก่า |
| `Communication` | ไฟล์ PST, OST, MSG และ OFT ของ Outlook: โฟลเดอร์ รายการ ผู้รับ สิ่งที่แนบ ผู้ติดต่อ รายการปฏิทิน และงาน รวมถึงการแจ้งเตือนของ Windows (`wpndatabase.db`) |
| `ExternalDevices` | อุปกรณ์และวอลุ่ม USB |
| `FileAndFolderOpening` | Jump Lists, ทางลัด LNK, Microsoft Office, รายการ MRU, แท็บของ Notepad, กล่องโต้ตอบ Open และ Save As, RecentDocs, ShellBags |
| `FileExistence` | Amcache, ถังรีไซเคิล, ShimCache, แคชรูปขนาดย่อ, ดัชนี Windows Search |
| `FileSystem` | `$Boot`, `$I30`, `$LogFile`, `$MFT`, `$Secure:$SDS`, USN Journal |
| `NetworkActivity` | งาน BITS (การดาวน์โหลดและการอัปโหลดที่เข้าคิวไว้); แคช URL ของ CryptoAPI (การดาวน์โหลดด้วย `certutil -urlcache`, CRL และการตอบกลับ OCSP); บันทึกของไฟร์วอลล์ Windows (การเชื่อมต่อที่อนุญาตและแพ็กเก็ตที่ถูกทิ้ง); คำขอ IIS และการแจ้งเตือน Sigma ของคำขอเหล่านั้นเมื่อใช้ `--sigma`; โปรไฟล์เครือข่าย อินเทอร์เฟซ แชร์ port proxy และเส้นทาง; การเชื่อมต่อ ปริมาณการรับส่งข้อมูล และ push notification ของ SRUM; ล็อกการเข้าถึงของ Apache, Nginx และ Tomcat พร้อมการแจ้งเตือน Sigma |
| `LateralMovement` | การเชื่อมต่อขาออกของผู้ใช้ผ่าน Remote Desktop, PuTTY และ WinSCP, ไดรฟ์ที่แมปและแชร์; ล็อกของ AnyDesk, TeamViewer, Splashtop, RustDesk, Atera และ ScreenConnect; แคชบิตแมปของ RDP (ไทล์ของหน้าจอระยะไกล); การบันทึกการเข้าถึงของผู้ใช้ (ไคลเอนต์ของบทบาทต่าง ๆ บนเซิร์ฟเวอร์); นโยบายกลุ่มจาก `ntds.dit` และ SYSVOL ของ domain controller; รวมถึงบัญชี คอมพิวเตอร์ และกลุ่มของ Active Directory จาก `ntds.dit` |
| `Persistence` | ผลการตรวจพบของ Persistence Hunter, การกำหนดค่าบูต (BCD), การเริ่มอัตโนมัติผ่านรีจิสทรี, บริการ, TaskCache, ไฟล์งานตามกำหนดเวลา (`Windows\System32\Tasks` และ `Windows\Tasks\*.job`), คลังข้อมูล WMI |
| `ProcessExecution` | ความเข้ากันได้ของแอปพลิเคชัน, BAM และ DAM, Capability Access Manager (การใช้กล้อง ไมโครโฟน และตำแหน่งที่ตั้ง), บันทึกการใช้งาน .NET CLR, FeatureUsage และรายการที่ปักหมุด, MuiCache, Prefetch, ไทม์ไลน์ Prefetch, กิจกรรมแอปพลิเคชัน/CPU ของ SRUM, UserAssist, ไทม์ไลน์ของ Windows (`ActivitiesCache.db`) |
| `Registry` | คีย์และค่าของไฮฟ์ทั่วไป รวมถึงเรคคอร์ดที่กู้คืน |
| `SecurityProducts` | ประวัติการตรวจจับของ Defender; เมทาดาทาการกักกันของ Defender และเนื้อหาที่แยกออกมา (ไม่บังคับ); การตั้งค่าความปลอดภัย (Defender, UAC, การป้องกันข้อมูลรับรอง, RDP, ไฟร์วอลล์, การบันทึก) |
| `ShellHistory` | ประวัติคำสั่ง PowerShell PSReadLine (เวลาแก้ไขไฟล์เป็นเมทาดาทา ไม่มีเวลาที่คำสั่งทำงาน) และประวัติของเชลล์ Unix (Git Bash และ WSL) และของพรอมต์ Python และ Node.js |
| `SystemInformation` | ชื่อ เวอร์ชัน Windows เขตเวลา การปิดเครื่องครั้งล่าสุด โปรไฟล์ SID และนโยบายการตรวจสอบ; ข้อมูลการวินิจฉัย (`EventTranscript.db`); พลังงาน/ความจุ, identity map และ provider ที่ไม่รู้จักของ SRUM |

หมวดหมู่ช่วยจัดระเบียบการตรวจสอบ แต่ไม่ใช่หลักฐานของกิจกรรมใดกิจกรรมหนึ่ง ตัวอย่างเช่น
รายการ Amcache และ ShimCache เพียงลำพังไม่ได้ยืนยันการเรียกใช้งาน SRUM บันทึกการใช้ทรัพยากร
ให้ศึกษาคู่มืออาร์ติแฟกต์ก่อนสรุปว่าโปรแกรมได้ทำงาน

CSV, JSON และ JSONL ใช้หมวดหมู่เดียวกัน ไฟล์ `<artifact>-logs.txt` หนึ่งไฟล์ต่องานพาร์เซอร์หนึ่งงานจะมี
คำสั่งที่ใช้จริงและข้อความต่าง ๆ เช่น `HOST1/FileSystem/MFT-logs.txt` และ
`HOST1/ProcessExecution/Prefetch-logs.txt` JSON และ JSONL ใช้ชื่อไฟล์บันทึกเดียวกัน
Amcache และ Jump Lists แต่ละตัวมีบันทึกที่ใช้ร่วมกันหนึ่งไฟล์อยู่ข้างตารางที่มีคำนำหน้า ตาราง provider ของ SRUM จะถูกวางโดยตรง
ใน `NetworkActivity`, `ProcessExecution` และ `SystemInformation` พร้อมไฟล์
`SystemInformation/SRUM-logs.txt` ที่ใช้ร่วมกัน ไม่มีการสร้างไดเรกทอรีย่อย `logs/`

ชื่อไฟล์ CSV เริ่มต้นได้แก่ `Registry-SAM.csv`, `LNK.csv`, `RecycleBin.csv`, `RdpCache.csv`, `Registry-RecentDocs.csv`, `Registry-ShimCache.csv`, `LogFile.csv`,
`I30.csv`, `MFT.csv`, `UsnJournal.csv`, `Boot.csv`, `SecureSDS.csv`, `Registry-Networks.csv`, `Registry-Persistence.csv`, `Registry-Services.csv`, `Registry-TaskCache.csv`, `Registry-BCD.csv`,
`PersistenceHunter.csv`,
`PCA.csv`,
`CLRUsageLogs.csv`,
`BitsJobs.csv`,
`CryptnetUrlCache.csv`,
`FirewallLogs.csv`,
`NotepadTabs.csv`,
`WebAccessLogs-Requests.csv`, `WebAccessLogs-SigmaAlerts.csv`,
`NTDS.csv`,
`PowerShellHistory.csv`, `PowerShellTranscripts.csv`,
`ShellHistory.csv`,
`ScheduledTasks.csv`, `WMIRepository.csv`,
`Registry-LsaSecrets.csv`,
`DPAPI.csv`,
`GroupPolicy.csv`, `Registry-GroupPolicy.csv`,
`PrefetchTimeline.csv`, `Prefetch.csv`, `Registry-UserAssist.csv`, `Registry-AppCompat.csv`, `Registry-Office.csv`, `Registry-FeatureUsage.csv`, `Registry-AppHistory.csv`, `Registry-MRU.csv`, `Registry-SystemInfo.csv`, `Registry-RemoteAccess.csv`, `RemoteAccessLogs.csv`, `Registry-OpenSaveMRU.csv`, `Registry-InstalledPrograms.csv`, `Registry-BAM.csv`, `Registry-MuiCache.csv`, `Registry-ShellBags.csv`, `Registry-USB.csv`, `Registry-SecuritySettings.csv`, `Registry-AuditPolicy.csv`, `Registry-Dump.csv`, `DefenderHistory.csv`, `DefenderLogs.csv`, `DefenderQuarantine.csv`, `Thumbcache.csv`, `WindowsSearch.csv`, `ActivitiesCache.csv`, `Notifications.csv`, `CapabilityAccess.csv` และ
`EventTranscript.csv` ตารางที่ได้จากรีจิสทรีใช้คำนำหน้า `Registry-` รวมถึง
`Registry-ShimCache.csv`, `Registry-UserAssist.csv`, `Registry-BAM.csv` และ `Registry-SystemInfo.csv`
คีย์และค่าของไฮฟ์ทั่วไปอยู่ใน `Registry-Dump.csv` ตาราง Amcache ได้แก่
`FileExistence/Registry-Amcache-Devices.csv`, `Registry-Amcache-Files.csv`
และ `Registry-Amcache-Summary.csv` Jump Lists ใช้
`FileAndFolderOpening/JumpLists-AutomaticDestinations.csv` และ
`JumpLists-CustomDestinations.csv` ไม่มีไดเรกทอรีย่อยสำหรับ Amcache หรือ Jump Lists
ตาราง SRUM ใช้ชื่อไฟล์ `SRUM-` ไว้ใต้หมวดหมู่ของตนโดยตรง เช่น
`NetworkActivity/SRUM-NetworkConnections.csv`
คำขอ IIS อยู่ใน `NetworkActivity/IIS-Requests.csv` พร้อม `IIS-logs.txt` ส่วนผลที่ตรงกับกฎเมื่อใช้ `--sigma` หรือ
`--sigma-rules` จะอยู่ใน `IIS-SigmaAlerts.csv` ดู
[ล็อก IIS W3C และ HTTPERR](execution.md#parse-file-iis)
ตารางของการบันทึกการเข้าถึงของผู้ใช้อยู่ใน `LateralMovement` โดยแยกหนึ่งไฟล์ต่อหนึ่งตาราง เช่น
`UAL-Clients.csv` และ `UAL-SystemIdentity.csv` พร้อม `UAL-logs.txt` ดู
[การบันทึกการเข้าถึงของผู้ใช้ (UAL)](../artifacts/ual.md#automatic-parsing)
ตารางของนโยบายกลุ่มอยู่ใน `LateralMovement` โดยแยกหนึ่งไฟล์ต่อหนึ่งตาราง เช่น `GPO-GPOs.csv` และ
`GPO-Affected.csv` พร้อม `GPO-logs.txt` ดู
[การวิเคราะห์นโยบายกลุ่ม](gpo-analysis.md#in-auto-parse-and-super-timeline)
บัญชี Active Directory อยู่ใน `LateralMovement/NTDS.csv` ข้างตารางของนโยบายกลุ่ม พร้อม
`NTDS-logs.txt` ดู [บัญชี Active Directory](../artifacts/ntds.md#automatic-parsing)
เรคคอร์ดของ DPAPI อยู่ใน `Accounts/DPAPI.csv` พร้อม `DPAPI-logs.txt` ซึ่งมีเมทาดาทาและสิ่งที่ `DPAPI_SYSTEM` ของคอมพิวเตอร์เครื่องนั้นเองเปิดได้ โดยแสดงเพียงความยาวของความลับ ดู [ข้อมูลรับรองและคีย์ของ DPAPI](../artifacts/dpapi.md#automatic-parsing)
เรคคอร์ดของแคชบิตแมปของ RDP อยู่ใน `LateralMovement/RdpCache.csv` และภาพคอลลาจของแคชแต่ละไฟล์อยู่ใน
`LateralMovement/RdpCache/<user>/<cache file>/` โดยมีไทล์ทุกไทล์อยู่ข้างกันเมื่อระบุ
`--extract-rdp-tiles` ดู [แคชบิตแมปของ RDP](../artifacts/rdp-cache.md#automatic-parsing)
ตารางของเว็บเบราว์เซอร์อยู่ใน `BrowserActivity` ได้แก่ `Browser-History.csv`, `Browser-Downloads.csv`,
`Browser-Cookies.csv` และ `Browser-FormHistory.csv` พร้อม `Browser-logs.txt` ดู
[เว็บเบราว์เซอร์](../artifacts/browser.md#automatic-parsing)
ตาราง WebCache ของ Internet Explorer และ Edge รุ่นเก่าก็อยู่ที่นี่เช่นกัน ได้แก่ `WebCache-History.csv`,
`WebCache-Downloads.csv`, `WebCache-Cookies.csv`, `WebCache-Entries.csv` และ `WebCache-Containers.csv`
พร้อม `WebCache-logs.txt` ดู [Internet Explorer และ Edge รุ่นเก่า](../artifacts/webcache.md#automatic-parsing)
ตารางของ Outlook อยู่ใน `Communication` ได้แก่ `Outlook-Files.csv`, `Outlook-Folders.csv`,
`Outlook-Items.csv`, `Outlook-Recipients.csv`, `Outlook-Attachments.csv`, `Outlook-Contacts.csv`,
`Outlook-Calendar.csv` และ `Outlook-Tasks.csv` พร้อม `Outlook-logs.txt` ดู
[Outlook](../artifacts/outlook.md#automatic-parsing)
การแจ้งเตือนของ Windows อยู่ใน `Communication/Notifications.csv` พร้อม `Notifications-logs.txt` ดู
[การแจ้งเตือนของ Windows](../artifacts/notifications.md#timeline-behavior)
ดู[ตารางการจัดวาง SRUM ทั้งหมด](../artifacts/srum.md#categorized-auto-parse-output)

บันทึกใช้ชื่อตามชื่ออาร์ติแฟกต์ที่ขึ้นต้นด้วยตัวพิมพ์ใหญ่ เช่น `Registry-SAM-logs.txt`, `PrefetchTimeline-logs.txt`
และ `Registry-UserAssist-logs.txt` ไฟล์ JSON/JSONL ใช้ชื่อหลักเดียวกัน เช่น `MFT.jsonl` ส่วน
ตัวระบุ `Artifact` ของเรคคอร์ดสำหรับการสอบถามคือ `mft` เอาต์พุตแบบหลายตารางจะมี
`Registry-Amcache-logs.txt` หรือ `JumpLists-logs.txt` อยู่ข้างตาราง บันทึก SRUM ที่ใช้ร่วมกัน
อยู่ใน `SystemInformation`


`manifest.json` บันทึก `Hostname` ดั้งเดิมที่ค้นพบ ตัวตน `Comp` ของเอาต์พุต/เรคคอร์ดที่ไม่ซ้ำกัน
ที่มาของชื่อโฮสต์ พาธของหลักฐาน `Category` ของอาร์ติแฟกต์ บรรทัดคำสั่ง ระยะเวลา exit
code พาธของผลลัพธ์ พาธของบันทึก ไทม์ไลน์ JSONL ที่ร้องขอและข้อผิดพลาดในการส่งออก (ถ้ามี) มีการร้องขอให้แยกไฟล์ของ Defender หรือไม่
และแต่ละงาน
สำเร็จ ได้ผลลัพธ์บางส่วน ถูกข้าม หรือล้มเหลว งานที่อ่านฐานข้อมูล ESE ที่อยู่ในสถานะ dirty จะแสดงรายการฐานข้อมูลเหล่านั้นใน
`EseLogReplay` พร้อมบันทึกธุรกรรมที่เล่นซ้ำ หรือเหตุผลที่ไม่ได้เล่นซ้ำ

Auto-parse ไม่เขียนพาธแบบสัมบูรณ์ใด ๆ ดังนั้นจึงสามารถแชร์ผลลัพธ์ได้โดยไม่เปิดเผยว่าหลักฐาน
ผลลัพธ์ หรือ Juntei อยู่ที่ใดบนระบบที่ใช้วิเคราะห์

- พาธของหลักฐานเป็นพาธสัมพัทธ์จากไดเรกทอรีหลักฐาน เทอร์มินัลแสดงคอมพิวเตอร์แต่ละเครื่องพร้อม
  ไดเรกทอรีในหลักฐาน (`HOST1: ./HOST1_F`) และพาร์เซอร์ทำงานในไดเรกทอรีหลักฐานและ
  ได้รับพาธในรูปแบบดังกล่าว คอลัมน์พาธต้นทางของผลลัพธ์ (`SourceFile`, `SourcePath`, …) บันทึก
  และ `EvidenceRoot` และ `WindowsDirectories` ของ manifest จะแสดงตำแหน่งของแต่ละไฟล์ใน
  หลักฐาน (`./HOST1_F/C/Windows/Prefetch/CMD.EXE-6D6290C5.pf`)
- พาธของผลลัพธ์ใน manifest และบันทึก (`Output`, `OutputFiles`, `Log`, `JSON-Timeline`, พาธ
  เอาต์พุตใน `Command`) และ `ExtractedFile` ของ Defender เป็นพาธสัมพัทธ์จากไดเรกทอรีเอาต์พุต
  (`./HOST1/ProcessExecution/Prefetch.csv`, `../siem.jsonl` สำหรับไทม์ไลน์ที่อยู่ข้างไดเรกทอรีนั้น) `Command`
  ขึ้นต้นด้วยชื่อโปรแกรม (`juntei`) พาธหลักฐานในคำสั่งเป็นพาธสัมพัทธ์จากไดเรกทอรีหลักฐาน
  และพาธเอาต์พุตเป็นพาธสัมพัทธ์จากไดเรกทอรีเอาต์พุต
- `EvidenceDirectory` และ `OutputDirectory` คือชื่อของไดเรกทอรีทั้งสอง `ManifestVersion` 2
  ระบุ manifest ที่บันทึกพาธผลลัพธ์จากไดเรกทอรีเอาต์พุต manifest รุ่นก่อนหน้าไม่มี
  `ManifestVersion` และบันทึกพาธตามที่ระบุให้กับ `-o` การเรียกใช้ซ้ำด้วย `-C` อ่านได้ทั้งสองแบบ
- เทอร์มินัลแสดงพาธเอาต์พุตหรือไทม์ไลน์ตามที่ระบุเมื่อเป็นพาธสัมพัทธ์ และแสดงจาก
  ไดเรกทอรีปัจจุบันเมื่อเป็นพาธสัมบูรณ์ (`../results/`)

หลังจากจำนวนโพรเซสแบบขนาน เทอร์มินัลจะแสดงขนาดรวมของไฟล์ของ
ระบบ Windows ที่ค้นพบ (`Total filesize: 26.1 MiB`)

ข้อความแสดงความคืบหน้าจะแสดงคอมพิวเตอร์และอาร์ติแฟกต์ที่กำลังทำงานอยู่ ตามด้วยขนาดอินพุต
โดยประมาณ เช่น `HOST1 / prefetch (~2.0 MiB)` กลุ่มของไฟล์จะใช้ขนาดรวมกัน ส่วนงาน
MFT, LogFile หรือ USN Journal แต่ละงานจะแสดงขนาดอินพุตของตนเอง ค่าประมาณไม่รวมบันทึกธุรกรรม
เสริมและไฟล์สำหรับเสริมข้อมูล และไม่ได้คาดการณ์ขนาดของเอาต์พุตที่พาร์สแล้ว

`manifest.csv` ให้ดัชนีงานเดียวกันในรูปตารางที่ใช้กับสเปรดชีตได้สะดวก โดยมีหนึ่งแถวต่อ
งานพาร์เซอร์หนึ่งงาน ประกอบด้วย `Comp`, `Hostname` ดั้งเดิม, `FQDN`, `HostnameSource`, `EvidenceRoot`,
`Artifact`, `Category`, `OutputType`, `Purpose`, `Status`, `DurationMs`, `ExitCode`, `Output`, `OutputFiles`, `Log`,
`Error` และ `Command` `Purpose` เป็น `artifact` สำหรับผลลัพธ์ที่จัดหมวดหมู่ หรือ `json_timeline` สำหรับ
รอบการทำงาน JSONL แบบเนทีฟเพิ่มเติมที่ใช้ร่วมกับ CSV `OutputType` คือรูปแบบเอาต์พุตจริงของพาร์เซอร์
`Command` เป็นอาร์เรย์ JSON ของไฟล์ปฏิบัติการและอาร์กิวเมนต์ ซึ่งเก็บรักษาช่องว่างและเครื่องหมายคำพูดไว้
สำหรับ SRUM `Output` คือไดเรกทอรีของคอมพิวเตอร์ `OutputFiles` เป็นอาร์เรย์ JSON ของพาธเอาต์พุต
ของ provider ที่แน่นอน และ `Category` ระบุตำแหน่งบันทึกที่ใช้ร่วมกัน (`SystemInformation`)
ไฟล์ถูกจัดหมวดหมู่ทีละไฟล์ `OutputFiles` ยังปรากฏใน manifest แบบ JSON ด้วย

กรอง `Status` เป็น `skipped` หรือ `failed` เพื่อค้นหางานที่ต้องตรวจทาน `Error` ของงานที่ถูกข้าม
อาจว่างเปล่า โดยมีคำอธิบายอยู่ในไฟล์ `Log` ของงานนั้น

ตรวจสอบงาน WMI ที่มีสถานะ `partial` ด้วย หากถอดรหัสข้อมูลได้ไม่ครบหรือต้องใช้รุ่นเก่า `auto-parse` จะเก็บแถวที่อ่านได้ รวมแถวเหล่านั้นไว้ในไฟล์ JSONL รวมเมื่อขอส่งออก แล้วจบด้วยรหัส 1 หากกู้คืนได้ครบจากสำเนาอื่นในรุ่นเดียวกัน ระบบจะแจ้งเตือนเท่านั้น

ข้อมูลสรุปในเทอร์มินัลมีจำนวนและขนาดรวมของไฟล์ปกติที่อยู่ภายใต้
ไดเรกทอรีเอาต์พุตในขณะนั้น รวมถึง manifest ทั้งสอง บันทึกของพาร์เซอร์ และไฟล์ที่แยกออกมา จะไม่ติดตาม
symbolic link ขนาดจะปรับหน่วยโดยอัตโนมัติด้วยตัวจัดรูปแบบเดียวกับ `Total filesize`
โดยใช้หน่วยเช่น `KiB`, `MiB` และ `GiB`:

```text
Results saved: output/ ( 125 files / 40.5 MiB )
```

ตาราง Amcache และ SRUM ใช้ `-Source1`, `-Source2` ฯลฯ เมื่อมีการเก็บรวบรวมฐานข้อมูลต้นทาง
หลายชุด บันทึกของพาร์เซอร์ที่ใช้ร่วมกันจะบันทึกการจับคู่พาธดั้งเดิมกับพาธสุดท้าย และเรคคอร์ด JSON/JSONL
จะเก็บแหล่งที่มาของต้นทางไว้ งาน Amcache/Jump Lists แบบ CSV จะแสดงพาธตารางที่แน่นอนใน
`OutputFiles` ของ manifest ส่วน `Output` คือไดเรกทอรีหมวดหมู่การตรวจสอบ การส่งออก JSON และ JSONL
ของ Amcache และ Jump Lists เป็นไฟล์เดียวอยู่แล้ว โดยมีชื่อว่า `Registry-Amcache.json[l]` และ
`JumpLists.json[l]` ไทม์ไลน์ `-j` แบบรวมจะเก็บเนื้อหาเรคคอร์ดและค่า `Artifact` เหมือนเดิม
`--clobber` ใช้ manifest ก่อนหน้าเพื่อล้างเอาต์พุตที่บันทึกไว้ รวมถึงชื่อแบบเก่า
ขณะที่ยังคงไฟล์ในหมวดหมู่ที่ไม่เกี่ยวข้องไว้ ชุดข้อมูลวอลุ่มเดียวตามปกติจะเขียนเรคคอร์ด `$MFT` และ USN Journal ลงใน
`FileSystem/MFT.csv` และ `FileSystem/UsnJournal.csv` โดยตรง วอลุ่มเพิ่มเติมที่เก็บรวบรวมมาจะใช้ไฟล์
ข้างเคียงที่มีหมายเลข เช่น `FileSystem/MFT-2.csv` และ `FileSystem/MFT-2-logs.txt`

## สำเนาเงาของ Kumade { #kumade-shadow-copies }

ระบุโฟลเดอร์ส่งออกทั้งหมดของ Kumade ด้วย `-d` เก็บ `Plan.json` หรือ `Manifest.jsonl` ไว้กับโฟลเดอร์ของแต่ละโวลุ่ม ไม่จำเป็นต้องสร้างหรือเมานต์สแนปช็อต โครงสร้างเดิมแบบ `C/VSS1_…` ต้องใช้พื้นที่ชั่วคราวในโฟลเดอร์ผลลัพธ์เพื่อแยกสำเนาของไฟล์ปัจจุบัน

แต่ละแหล่งมีรายการของตนเอง `SourceVolume` และ `KumadeSourceID` ระบุโวลุ่มและโฟลเดอร์ต้นทาง `SourceKind` แยกการเก็บข้อมูลโดยตรง (`Live`) สแนปช็อตที่สร้างขณะเก็บข้อมูล (`CollectorSnapshot`) และสแนปช็อตก่อนหน้า (`Historical`) หากทราบรหัสและเวลาสร้างสแนปช็อต จะแสดงใน `ShadowCopyID` และ `ShadowCopyCreatedUTC`

เปิด `SystemInformation/ShadowCopyFindings.csv` ในโฟลเดอร์ของแหล่งข้อมูลเก่าเพื่อดูระเบียน EVTX และคีย์รีจิสทรีที่พบเฉพาะในสำเนาเก่า รวมถึงค่าที่หายไปหรือเปลี่ยนแปลง `ComparisonUnavailable` ระบุส่วนที่เปรียบเทียบไม่ได้ ระยะเวลาเก็บรักษา การหมุนเวียนล็อก และขอบเขตการเก็บข้อมูลอาจทำให้ผลต่างกัน เวลาของเหตุการณ์หรือเวลาที่เขียนคีย์ครั้งล่าสุดไม่ยืนยันว่าข้อมูลหายไปเมื่อใด

## การนำเข้า JSON และ SIEM { #json-and-siem-ingestion }

เรคคอร์ด JSON หรือ JSONL ทุกรายการจะได้รับฟิลด์ระดับบนสุดสองฟิลด์ ได้แก่

- `Comp`: ระบบต้นทาง
- `Artifact`: พาร์เซอร์ของ Juntei ที่สร้างเรคคอร์ด เช่น `mft` หรือ `prefetch-timeline`

`-j, --json-timeline <FILE>` สร้างไฟล์ JSONL เพิ่มเติมหนึ่งไฟล์ ไม่ว่ารูปแบบผลลัพธ์แต่ละรายการ
จะเป็นแบบใด เอาต์พุตที่จัดหมวดหมู่และบันทึกทั้งหมดจะยังคงอยู่:

```bash
# Default CSV tables plus a SIEM timeline
juntei auto-parse -d evidence -o parsed -j parsed/timeline.jsonl

# Pretty JSON results plus a SIEM timeline
juntei auto-parse -d evidence -o parsed-json -t json -j parsed-json/timeline.jsonl

# Individual JSONL results plus a consolidated JSONL timeline
juntei auto-parse -d evidence -o parsed-jsonl -t jsonl -j parsed-jsonl/timeline.jsonl
```

ชื่อไฟล์จะถูกใช้ตามที่ระบุ พาธสัมพัทธ์จะอ้างอิงจากไดเรกทอรีทำงานปัจจุบัน
ไฟล์อาจอยู่ที่รากของเอาต์พุต ไดเรกทอรีย่อยของเอาต์พุตอื่นที่ไม่ได้สงวนไว้ หรืออยู่นอกไดเรกทอรี
เอาต์พุตก็ได้ หลักฐาน manifest ผลลัพธ์/บันทึกของแต่ละคอมพิวเตอร์ และไดเรกทอรีชั่วคราวของพาร์เซอร์ไม่สามารถ
ใช้เป็นปลายทางได้ ไฟล์ที่มีอยู่แล้วต้องใช้ `-C` และการส่งออกที่ล้มเหลวจะไม่แตะต้องไฟล์นั้น

ใน **โหมด CSV** Juntei จะทำรอบ JSONL แบบเนทีฟเพิ่มเติม เพื่อให้ไฟล์ SIEM เก็บรักษาชนิด
ตัวเลขและบูลีน ข้อมูลแบบซ้อน ฟิลด์ดิบ และเมทาดาทาที่ตาราง CSV อาจละเว้นไว้
งานเพิ่มเติมเหล่านี้ใช้ขีดจำกัดการทำงานพร้อมกัน `-T` เดียวกัน ไม่แยกเนื้อหาที่ถูกกักกันซ้ำ และ
มีบันทึกประกอบ `*-json-timeline-logs.txt` แยกต่างหาก manifest ทั้งสองแยกแยะวัตถุประสงค์และ
รูปแบบเอาต์พุตของงานเหล่านี้ ไฟล์ JSONL ชั่วคราวจะถูกลบหลังการทำงานสำเร็จ และจะถูกเก็บไว้หาก
พาร์เซอร์หรือการส่งออกล้มเหลว ให้วางแผนเผื่อเวลาประมวลผลและพื้นที่ดิสก์ชั่วคราวที่เพิ่มขึ้น

ใน **โหมด JSON** Juntei จะสตรีมผลลัพธ์ที่มีอยู่ให้เป็น JSONL แบบกะทัดรัดโดยไม่พาร์ส
หลักฐานซ้ำ รายงาน Amcache จะถูกขยายเป็นเรคคอร์ดสรุป ไฟล์ และอุปกรณ์แยกรายการ
แบบเดียวกับ JSONL แบบเนทีฟ ใน **โหมด JSONL** เรคคอร์ดที่มีคำอธิบายประกอบอยู่แล้วจะถูกรวมเข้าด้วยกันโดยตรง
ทุกโหมดใช้โครงสร้างเรคคอร์ด SIEM เดียวกัน ชุดข้อมูลเก็บ timestamp และฟิลด์ของอาร์ติแฟกต์
แบบเนทีฟไว้ โดยไม่สร้าง timestamp เหตุการณ์ร่วมขึ้นมาเอง หรือเรียงลำดับอาร์ติแฟกต์ต่างชนิดกันแบบรวมทั้งหมด

จะเก็บตาราง `Findings` ไว้เฉพาะเมื่อมีอยู่ในรายงานเก่าเท่านั้น เอาต์พุตจากพาร์เซอร์ใหม่จะไม่สร้างตารางนี้

```bash
jq -c 'select(.Comp == "HOST1" and .Artifact == "prefetch")' parsed/timeline.jsonl
jq -r 'select(.Artifact == "mft") | .FullPath? // empty' parsed/timeline.jsonl
```

`manifest.json` บันทึกพาธ `JSON-Timeline` ที่ร้องขอและ `JSON-TimelineError` (ถ้ามี) เรคคอร์ดงาน
ใน manifest นี้และ `manifest.csv` ยังคงชี้ไปยังเอาต์พุตของอาร์ติแฟกต์ที่เก็บไว้ งานที่ทำเฉพาะไทม์ไลน์ CSV
ที่สำเร็จจะอ้างอิงไฟล์ JSONL สุดท้ายแทนไฟล์ชั่วคราวที่ถูกลบไปแล้ว หากพาร์เซอร์ใดล้มเหลว
การทำงานจะจบลงโดยไม่สำเร็จ และไทม์ไลน์จะมีเฉพาะผลลัพธ์ที่สำเร็จ ให้ตรวจสอบ manifest
และบันทึกของหมวดหมู่ก่อนถือว่าไทม์ไลน์สมบูรณ์ ข้อมูลสรุปจำนวน/ขนาดไฟล์ครอบคลุมไฟล์ภายใน
ไดเรกทอรีเอาต์พุต ไทม์ไลน์ที่อยู่ภายนอกจะถูกรายงานแยกเป็น `JSONL timeline: <FILE>`

## ประสิทธิภาพ { #performance }

งานพาร์เซอร์แต่ละงานเป็นโพรเซสแยกกัน ดังนั้นอาร์ติแฟกต์ที่ใช้ CPU มากจึงทำงานพร้อมกันได้ และความเสียหายใน
พาร์เซอร์หนึ่งตัวจะไม่ทำให้การทำงานทั้งหมดหยุดลง โดยค่าเริ่มต้น Juntei ใช้จำนวน CPU เชิงตรรกะ ให้จำกัด
การทำงานพร้อมกันเมื่อหลักฐานอยู่บนดิสก์ที่ช้าหรือระบบมีหน่วยความจำน้อย:

```bash
juntei auto-parse -d evidence -o parsed -T 4
```

## การใช้งาน { #usage }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei auto-parse -d <EVIDENCE> -o <OUTPUT> [OPTIONS]

Web Server Sigma:
      --sigma               Scan IIS, Apache, Nginx and Tomcat requests with the bundled webserver Sigma rules
      --sigma-rules <PATH>  Also load webserver rules from a YAML file or directory (enables the scan)

Input:
  -d, --directory <EVIDENCE>       Evidence directory containing one or more collected Windows systems
      --max-depth <DEPTH>          Maximum directory depth at which to discover a Windows directory [default: 10]
      --vhdx                       Parse VHDX images natively on Linux, macOS and Windows (read-only; temporary disk space required)
      --e01                        Parse E01/Ex01 images natively (split images from their first segment; temporary disk space required)
      --temp-dir <DIR>             Directory for private image staging (default: output filesystem)
      --image-layout <LAYOUT>      Source layout for native directory indexes (auto detects Windows at the volume root) [default: auto] [possible values: auto, disk, collection]
      --map-drive <LETTER=VOLUME>  Assign a drive letter in one image, e.g. D=Volume-3 (repeatable)
      --no-log-replay              Read ESE databases without replaying transaction logs

Output:
  -o, --output <DIR>                  New directory in which to create per-computer results
  -t, --output-type <TYPE>            Output type: csv (default), json, or jsonl [default: csv]
  -j, --json-timeline <FILE>          Create a single JSONL timeline to import into a SIEM
  -Z, --timezone <OFFSET>             Display parsed timestamps using a fixed UTC offset (UTC by default) [default: +00:00]
  -C, --clobber                       Overwrite outputs in an existing directory (never deletes unrelated files)
  -x, --extract-defender-quarantined  Extract Defender-quarantined files
      --extract-rdp-tiles             Save each RDP bitmap cache tile as a BMP image too, not only the collages

Performance:
  -T, --threads <N>  Parser processes to run at once (default: logical CPU count)

Parsing:
      --code-page <NUMBER>  Windows code page for ANSI strings in LNK files, Jump Lists, ShellBags and OpenSaveMRU [default: 1252]
      --mft-slack           Recover the file names left in the slack of $MFT records

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

ควรใช้ไดเรกทอรีเอาต์พุตใหม่เมื่อทำได้ `-C` จะลบหรือเขียนทับเฉพาะเป้าหมายที่สร้างขึ้น
สำหรับการทำงานครั้งนี้เท่านั้น ดังนั้นอาร์ติแฟกต์ที่ไม่มีอยู่แล้วจะไม่ทิ้งผลลัพธ์ที่ล้าสมัยไว้ คำสั่งนี้ไม่ลบ
ไฟล์ที่ไม่เกี่ยวข้องหรือโครงสร้างเอาต์พุตทั้งหมด นอกจากนี้ยังลบไดเรกทอรี
`SecurityProducts/DefenderQuarantined/` และ `LateralMovement/RdpCache/` ของแต่ละคอมพิวเตอร์ และไดเรกทอรี
`defender-quarantined/` ที่สงวนไว้จากโครงสร้างแบบแบนเดิม ก่อนการพาร์ส ไม่ว่าการทำงานครั้งใหม่จะใช้ `-x` หรือ
`--extract-rdp-tiles` หรือไม่

ให้ใช้ไดเรกทอรีเอาต์พุตใหม่เมื่อเปลี่ยนจากโครงสร้างแบบแบนแบบเก่า ไฟล์ CSV/JSON เดิม
จะไม่ถูกย้ายหรือลบโดยอัตโนมัติ

!!! danger "ให้ถือว่าเนื้อหาของ Defender ที่แยกออกมาเป็นมัลแวร์"
    `-x, --extract-defender-quarantined` เขียนเนื้อหาที่ถูกกักกันลงดิสก์ภายใต้ไดเรกทอรี
    `SecurityProducts/DefenderQuarantined/` ของแต่ละคอมพิวเตอร์ สตรีมไบนารีที่กู้คืนจะลงท้ายด้วย `.quarantined` และ Juntei
    จะลบสิทธิ์การเรียกใช้งานออก ตัวบอกความปลอดภัยแบบไบนารีแต่ละรายการยังได้รับรายงาน `.security_descriptor.txt` ที่อ่านได้
    ซึ่งมีความเป็นเจ้าของ สิทธิ์ และ SDDL ห้ามเรียกใช้ payload ที่กู้คืนมาโดยเด็ดขาด ให้ใช้ระบบวิเคราะห์
    ที่แยกออกจากเครือข่าย และคาดว่าซอฟต์แวร์แอนติไวรัสหรือ EDR จะแจ้งเตือนหรือลบเนื้อหาที่กู้คืนมา

ดู[การอ่านตัวบอกความปลอดภัยที่กู้คืน](../artifacts/defender-quarantine.md#reading-the-recovered-security-descriptor)
สำหรับฟิลด์ของรายงานและข้อจำกัดทางนิติวิทยาศาสตร์

Auto-parse ยังอ่านการเชื่อมต่อระยะไกลของผู้ใช้ (RDP, PuTTY, WinSCP และไดรฟ์ที่แมป) ด้วย

## สร้างซุปเปอร์ไทม์ไลน์ตามลำดับเวลา { #build-a-chronological-super-timeline }

หลังการพาร์ส ให้ใช้ [`super-timeline`](super-timeline.md) เพื่อขยาย timestamp ที่บันทึกไว้ให้เป็นเหตุการณ์ที่มีป้ายกำกับ
เพิ่ม `--sort` เพื่อเรียงลำดับเหตุการณ์เหล่านั้นรวมกันข้ามคอมพิวเตอร์และอาร์ติแฟกต์:

```bash
juntei super-timeline -d output/ -o SuperTimeline.csv --sort
```

การส่งออก `-j, --json-timeline` ที่มีอยู่เดิมยังคงเป็นไฟล์ JSONL ที่รวมเรคคอร์ดเนทีฟไว้ด้วยกัน
ไฟล์นี้คง schema ของพาร์เซอร์แต่ละตัวไว้ โดยไม่ขยายฟิลด์ timestamp และไม่เรียงลำดับเหตุการณ์
ให้เก็บไฟล์นี้และผลลัพธ์ของพาร์เซอร์แต่ละตัวไว้สำหรับการตรวจทานในระดับหลักฐาน

## ประวัติ PowerShell { #powershell-history }

ค้นหาไฟล์ `<Host>_history.txt` ที่อยู่ในโฟลเดอร์ `PSReadLine` โดยตรงแบบเรียกซ้ำ และคัดลอกระหว่างเตรียมไฟล์จาก VHDX/E01 ไฟล์ที่มีส่วนท้ายเหมือนกันแต่อยู่นอกโฟลเดอร์นี้จะไม่รวมอยู่ด้วย สำหรับสำเนาที่เปลี่ยนชื่อหรืออยู่ในตำแหน่งกำหนดเอง ให้แยกวิเคราะห์อย่างชัดเจนด้วย `parse-file powershell-history -f <FILE>`

บันทึกผลเป็น `ShellHistory/PowerShellHistory.csv` (หรือ `.json`/`.jsonl` ตามรูปแบบที่เลือก) พร้อมรายการในแมนนิเฟสต์และล็อกพาร์เซอร์ตามปกติ `FileLastWriteTime` คือเวลาแก้ไขไฟล์ต้นทาง รวมถึงเมทาดาทาอิมเมจเดิม ไม่ใช่เวลาที่คำสั่งทำงาน `auto-parse -Z` เปลี่ยนออฟเซ็ตที่แสดงพร้อมกับเวลาเอาต์พุตอื่น ส่วนพาร์เซอร์เดี่ยวไม่มีตัวเลือก `-Z` ไทม์ไลน์ `-j` แบบรวมจะมีแถวประวัติด้วย แถวเหล่านี้ไม่มีเวลา `super-timeline` จึงไม่สร้างเหตุการณ์จากแถวเหล่านี้ และนับเป็นระเบียนที่ไม่มีเวลา ดู [ประวัติ PowerShell](../artifacts/powershell-history.md)

## ทรานสคริปต์ PowerShell { #powershell-transcripts }

ค้นหาไฟล์ที่ชื่อ `PowerShell_transcript.*.txt` ในทุกโฟลเดอร์ และคัดลอกระหว่างเตรียมไฟล์จาก VHDX/E01 บันทึกผลเป็น `ShellHistory/PowerShellTranscripts.csv` (หรือ `.json`/`.jsonl` ตามรูปแบบที่เลือก) เวลาเป็นเวลาท้องถิ่นของคอมพิวเตอร์ที่ไม่มีออฟเซ็ต `-Z` จึงคงเวลาไว้ตามที่เขียน และ `super-timeline` ต้องใช้ `--assume-offset` เพื่อจัดวางเวลาเหล่านี้ในไทม์ไลน์ คำสั่งที่ไม่มีเวลาเริ่มจะอยู่ในผลการพาร์สเท่านั้น ดู [ทรานสคริปต์ PowerShell](../artifacts/powershell-transcripts.md)

## ประวัติเชลล์ Unix และ REPL { #unix-shell-and-repl-histories }

ค้นหา `.bash_history`, `.sh_history`, `.zsh_history`, `.zhistory`, `.local\share\fish\fish_history`,
`.python_history` และ `.node_repl_history` ในโปรไฟล์ผู้ใช้ โปรไฟล์บริการ และโปรไฟล์ระบบ รวมถึงในโฟลเดอร์โฮม
ของดิสทริบิวชัน WSL (`rootfs\home\<user>` และ `rootfs\root` รวมถึง `lxss\home\<user>` และ `lxss\root`
ของ WSL รุ่นแรก) และคัดลอกระหว่างเตรียมไฟล์จาก VHDX/E01 ไฟล์ชื่อเดียวกันในโฟลเดอร์อื่นจะไม่รวมอยู่ด้วย
บันทึกผลเป็น `ShellHistory/ShellHistory.csv` (หรือ `.json`/`.jsonl` ตามรูปแบบที่เลือก) เวลาเป็น UTC `-Z`
จึงแสดงเวลาตามออฟเซ็ตที่ระบุ และ `super-timeline` สร้างหนึ่งเหตุการณ์จากแต่ละรายการที่มีเวลา รายการส่วนใหญ่
ไม่มีเวลาและจะอยู่ในผลการพาร์สเท่านั้น ดู [ประวัติเชลล์ Unix และ REPL](../artifacts/shell-history.md)

## แท็บของ Notepad { #notepad-tabs }

ค้นหาไฟล์ที่ตั้งชื่อตาม GUID (`<GUID>.bin`, `<GUID>.0.bin` และ `<GUID>.1.bin`) ในโฟลเดอร์ `TabState` และ `WindowState` ของทุกโปรไฟล์ และคัดลอกระหว่างเตรียมไฟล์จาก VHDX/E01 ไฟล์ชื่อเดียวกันในโฟลเดอร์อื่นจะไม่รวมอยู่ด้วย บันทึกผลเป็น `FileAndFolderOpening/NotepadTabs.csv` (หรือ `.json`/`.jsonl` ตามรูปแบบที่เลือก) เวลาของไฟล์ที่ Notepad เก็บไว้เป็น UTC `-Z` จึงแสดงเวลาตามออฟเซ็ตที่ระบุ และ `super-timeline` สร้างเหตุการณ์จากเวลาของไฟล์ที่เก็บไว้ในแต่ละแท็บ ดู [แท็บของ Notepad](../artifacts/notepad-tabs.md)

## แคชรูปขนาดย่อ { #thumbnail-caches }

ค้นหาไฟล์ `thumbcache_*.db` ซึ่งรวมถึง `thumbcache_idx.db` ในทุกโฟลเดอร์ และคัดลอกระหว่างเตรียมไฟล์จาก VHDX/E01
บันทึกผลเป็น `FileExistence/Thumbcache.csv` (หรือ `.json`/`.jsonl` ตามรูปแบบที่เลือก) หนึ่งแถวต่อรูปขนาดย่อ
ที่แคชไว้หนึ่งรูป ไม่ได้บันทึกตัวภาพ หากต้องการภาพ ให้รัน `parse-file thumbcache --extract <DIR>` กับโฟลเดอร์
`Explorer` ที่เก็บรวบรวมมา มีเพียงดัชนีของ Windows Vista ที่มีเวลา คือเวลาแก้ไขครั้งล่าสุดของไฟล์ต้นทาง `-Z`
จะแสดงเวลาเหล่านี้ตามออฟเซ็ตที่ระบุ และ `super-timeline` สร้างหนึ่งเหตุการณ์จากแต่ละเวลา ดู
[แคชรูปขนาดย่อ](../artifacts/thumbcache.md)
