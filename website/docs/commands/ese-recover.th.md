# การเล่นซ้ำล็อก ESE { #ese-log-replay }

SRUM (`SRUDB.dat`), WebCache ของ Internet Explorer และ Edge รุ่นเก่า (`WebCacheV01.dat`), ดัชนี
Windows Search (`Windows.edb`) และ User Access Logging (`Current.mdb` และไฟล์ `.mdb` อื่น ๆ)
เป็นฐานข้อมูล Extensible Storage Engine (ESE) ESE เขียนการเปลี่ยนแปลงทุกครั้งลงในบันทึกธุรกรรมก่อน
แล้วจึงเขียนลงในไฟล์ฐานข้อมูลภายหลัง ฐานข้อมูลที่คัดลอกมาขณะที่ Windows เปิดใช้งานอยู่จึงมักอยู่ในสถานะ
*dirty* กล่าวคือ เฮดเดอร์ของฐานข้อมูลระบุว่า Dirty Shutdown และการเปลี่ยนแปลงล่าสุดของธุรกรรมที่คอมมิตแล้ว
ยังคงมีอยู่เฉพาะในบันทึก

Juntei อ่านบันทึกเหล่านั้นและเล่นซ้ำในหน่วยความจำ เช่นเดียวกับที่การกู้คืนแบบ soft recovery ของ Windows เอง
(`esentutl /r`) ทำ โดยไม่เปลี่ยนแปลงฐานข้อมูลหรือบันทึก

## ไฟล์ของสตรีมบันทึก { #files-of-a-log-stream }

บันทึกอยู่ข้างฐานข้อมูลและใช้ชื่อฐาน (base name) ความยาวสามอักขระร่วมกัน:

| ไฟล์ | เนื้อหา |
|---|---|
| `<base>.log` | รุ่น (generation) ปัจจุบันของบันทึก |
| `<base>XXXXX.log`, `<base>XXXXXXXX.log` | รุ่นที่เขียนเสร็จแล้ว โดยมีหมายเลขเป็นเลขฐานสิบหก |
| `<base>.chk` | เช็กพอยต์ (checkpoint) ซึ่งเป็นจุดเริ่มต้นของการเล่นซ้ำ |
| `<base>res00001.jrs`, `<base>tmp.log` | บันทึกสำรอง ซึ่งไม่จำเป็นสำหรับการเล่นซ้ำ |

| ฐานข้อมูล | โฟลเดอร์ | ชื่อฐาน |
|---|---|---|
| `SRUDB.dat` | `C:\Windows\System32\sru\` | `SRU` |
| `WebCacheV01.dat` | `%LOCALAPPDATA%\Microsoft\Windows\WebCache\` | `V01` |
| `Windows.edb` | `C:\ProgramData\Microsoft\Search\Data\Applications\Windows\` | `MSS`, `edb` (`*.jtx`, `*.jcp`) |
| `ntds.dit` | `C:\Windows\NTDS\`, `C:\Windows\Logs\` | `edb` |
| `Current.mdb`, `{GUID}.mdb`, `SystemIdentity.mdb` | `C:\Windows\System32\LogFiles\Sum\` | `Svc` |

`auto-parse --no-log-replay` ใช้หน้าข้อมูลเดิมทั้งในตารางและไทม์ไลน์ JSONL เมื่อระบุ `-l` คำสั่ง `ese-recover` จะค้นหาเฉพาะโฟลเดอร์ที่ระบุ แม้ใช้ `-C` ก็ไม่สามารถเขียนทับฐานข้อมูลต้นฉบับหรือบันทึกได้

domain controller อาจเก็บบันทึกและเช็กพอยต์ไว้แยกจาก `ntds.dit` ไฮฟ์ `SYSTEM` ระบุโฟลเดอร์เหล่านี้ไว้ใน `Services\NTDS\Parameters` (`Database log files path` และ `DSA Working Directory`) หากข้อมูลที่เก็บรวบรวมมีไฮฟ์นี้และ `ntds.dit` อยู่ในเส้นทางที่ไฮฟ์ระบุ Juntei จะค้นหาในโฟลเดอร์เหล่านั้นบนทุกวอลุ่มของข้อมูลชุดเดียวกัน และใช้เฉพาะโฟลเดอร์ที่มีสตรีมบันทึกของฐานข้อมูล Juntei ถือว่าโฟลเดอร์ที่ตั้งชื่อตามอักษรไดรฟ์ (`C`, `C:`, `C%3A` หรือ `%5C%5C.%5CC%3A` ของ Velociraptor) หรือโฟลเดอร์ที่มีหมายเลข (`Volume2` หรือ `Volume-2`) เป็นวอลุ่ม หากไม่มีไฮฟ์ Juntei จะค้นหาใน `Windows\Logs`

ให้เก็บรวบรวมทั้งโฟลเดอร์ Juntei ใช้สตรีมบันทึกที่ไฟล์มีลายเซ็นบันทึก (log signature) ตรงกับฐานข้อมูล
ไม่ว่าจะมีชื่อฐานใดก็ตาม และไม่นำไฟล์ของสตรีมอื่นมาใช้

## ในพาร์เซอร์ { #in-the-parsers }

`parse-ese srum`, `parse-ese ual`, `parse-ese webcache` และ `parse-ese windows-search` จะเล่นซ้ำบันทึก
เป็นค่าเริ่มต้นเมื่อฐานข้อมูลอยู่ในสถานะ dirty และมีบันทึกกับเช็กพอยต์อยู่ข้างฐานข้อมูล คอนโซลจะแสดงสิ่งที่ถูกเล่นซ้ำ:

```text
SRUDB.dat: recovered the dirty database in memory with its transaction logs (SRU.chk and 12 log files): generations 0x7 to 0xC (2026-12-17 06:55:05.642 UTC to 2026-12-17 06:55:05.811 UTC), 3356 log records, 237 page changes redone (1415 already in the file), 61 transactions committed, 0 left open and rolled back.
```

สรุปผลลัพธ์จะนับฐานข้อมูลที่กู้คืนด้วยวิธีนี้ (`Recovered with transaction logs (in memory)`)
และฐานข้อมูลที่ยังอยู่ในสถานะ dirty ภายใต้ [`auto-parse`](auto-parse.md) ระเบียนของแต่ละงานใน
`manifest.json` จะแสดงรายการฐานข้อมูลที่อยู่ในสถานะ dirty ใน `EseLogReplay` ได้แก่ ไฟล์ที่ใช้
รุ่นของบันทึก จำนวนระเบียนและธุรกรรม หรือเหตุผลที่การเล่นซ้ำถูกปฏิเสธ เมื่อใช้ `--vhdx` หรือ `--e01`
ไฟล์ของสตรีมบันทึกที่อยู่ข้างฐานข้อมูลที่ถูกคัดลอกจะถูกคัดลอกไปพร้อมกันด้วย

`--no-log-replay` จะอ่านฐานข้อมูลที่อยู่ในสถานะ dirty ตามสภาพที่เป็นอยู่ เหมือนที่ Juntei เวอร์ชันก่อนหน้าทำ
ใช้ตัวเลือกนี้เพื่อดูว่าตัวไฟล์เพียงอย่างเดียวมีข้อมูลอะไร เช่น เพื่อเปรียบเทียบกับผลลัพธ์ที่เล่นซ้ำแล้ว

## เมื่อการเล่นซ้ำถูกปฏิเสธ { #when-replay-is-refused }

Juntei เลือกที่จะปฏิเสธแทนการคาดเดา จากนั้นจะอ่านฐานข้อมูลตามสภาพที่เป็นอยู่ แสดงเหตุผล รายงานเป็นปัญหา
และนับฐานข้อมูลนั้นว่ายังอยู่ในสถานะ dirty Juntei จะปฏิเสธเมื่อ:

- รุ่นของบันทึกหายไป เสียหาย หรือมาจากสตรีมบันทึกอื่น (แต่ละรุ่นต้องต่อจากรุ่นก่อนหน้า
  โดยมีเวลาสร้างและ checksum ที่ตรงกัน)
- ฐานข้อมูลต้องการรุ่นของบันทึกที่ใหม่กว่าบันทึกล่าสุดที่พบ
- ระเบียนบันทึกเป็นชนิดที่ Juntei ไม่เล่นซ้ำ ได้แก่ การย่อขนาดฐานข้อมูล การย้ายเพจ การล้างข้อมูล (scrubbing)
  หรือรูปแบบบันทึกของ Windows 7
- เพจไม่ตรงกับที่บันทึกคาดไว้
- การเล่นซ้ำจะต้องเก็บเพจที่เปลี่ยนแปลงเกิน 1 GiB อ่านระเบียนบันทึกเกิน 50 ล้านรายการ
  หรืออ่านบันทึกเกิน 4 GiB

ฐานข้อมูลที่อยู่ในสถานะ dirty ซึ่งไม่มีสตรีมบันทึกของตนเองอยู่ข้างกัน จะถูกอ่านตามสภาพที่เป็นอยู่
และถูกนับว่ายังอยู่ในสถานะ dirty เช่นเดิม

## `ese-recover` { #ese-recover }

`juntei ese-recover` จะเขียนสำเนาที่กู้คืนแล้วของฐานข้อมูลที่อยู่ในสถานะ dirty โดยเล่นซ้ำบันทึกแล้ว
และทำเครื่องหมายเฮดเดอร์เป็น Clean Shutdown สำหรับเครื่องมือที่อ่านได้เฉพาะฐานข้อมูลที่สอดคล้องกัน (consistent)
ฐานข้อมูลและบันทึกจะถูกอ่านเท่านั้น และสำเนาจะไม่ถูกเขียนลงบนไฟล์ใดไฟล์หนึ่งในนั้นเลย แม้จะใช้ `-C`

```text
Version: 1.3.1 (IIS Armageddon Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei ese-recover -f <FILE> -o <FILE> [OPTIONS]

Input:
  -f, --file <FILE>  The dirty ESE database (SRUDB.dat, WebCacheV01.dat, Windows.edb, Current.mdb, ntds.dit, ...)
  -l, --logs <DIR>   Override log discovery with this folder (.log/.chk or .jtx/.jcp)

Output:
  -o, --output <FILE>  The recovered copy to write (never one of the inputs, which are only read)
  -C, --clobber        Overwrite the output file

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei ese-recover -f SRUDB.dat -o SRUDB-recovered.dat
juntei ese-recover -f evidence/WebCacheV01.dat -l evidence/WebCache -o WebCacheV01-recovered.dat
```

คอนโซลจะแสดงไฟล์ที่ถูกเล่นซ้ำ รุ่นของบันทึกและเวลาของแต่ละรุ่น จำนวนต่าง ๆ และค่า SHA-256 ของฐานข้อมูล
และของสำเนา ฐานข้อมูลที่ถูกปิดอย่างสมบูรณ์อยู่แล้วจะถูกคัดลอกโดยไม่เปลี่ยนแปลง เมื่อไม่พบบันทึกของฐานข้อมูล
หรือการเล่นซ้ำถูกปฏิเสธ `ese-recover` จะจบการทำงานด้วยสถานะ 1 และไม่เขียนสิ่งใดเลย

## การเปรียบเทียบกับ `esentutl /r` { #comparison-with-esentutl-r }

| | Juntei | `esentutl /r` |
|---|---|---|
| ไฟล์หลักฐาน | อ่านเท่านั้น การเล่นซ้ำทำในหน่วยความจำ หรือเขียนลงไฟล์ใหม่ด้วย `ese-recover` | เปลี่ยนแปลงฐานข้อมูลและบันทึกในตำแหน่งเดิม จึงต้องรันกับสำเนา |
| แพลตฟอร์ม | Linux, macOS และ Windows | Windows เท่านั้น |
| เวอร์ชันของฐานข้อมูล | บันทึกตั้งแต่ Windows 8 และ Windows Server 2012 ขึ้นไป | เวอร์ชันที่ ESE ของตนรองรับ Windows รุ่นเก่ากว่าอาจปฏิเสธฐานข้อมูลที่ใหม่กว่า |
| บันทึกที่หายไปหรือเสียหาย | ปฏิเสธพร้อมแจ้งเหตุผล และอ่านฐานข้อมูลตามสภาพที่เป็นอยู่ | หยุดพร้อมแสดงข้อผิดพลาด |
| ธุรกรรมที่ยังเปิดค้างอยู่ | ย้อนกลับ (roll back) | ย้อนกลับ (roll back) |
| บันทึกของ Windows 7 | ปฏิเสธ | เล่นซ้ำได้โดย Windows เวอร์ชันที่รองรับ |

## การตรวจสอบความถูกต้อง { #validation }

การเล่นซ้ำนี้พอร์ตมาจากโค้ดการกู้คืนของ Extensible Storage Engine ของ Microsoft (สัญญาอนุญาต MIT)
และอยู่ใน [ys-srum-parser](https://github.com/Yamato-Security/ys-srum-parser) ทุกตาราง ดัชนี และค่ายาว
(long value) ที่ได้ ตรงกับผลการกู้คืนของ Windows เองใน 19 สถานการณ์ที่สร้างด้วย ESE ของ Windows 11
(การแทรก การแยกเพจ การอัปเดต การลบและการรวมเพจ ค่ายาว ดัชนีรอง การอัปเดตแบบ escrow ธุรกรรมที่ยังเปิดค้าง
เพจขนาด 4, 8 และ 32 KB และรูปแบบฐานข้อมูลรุ่นเก่า) และใน `SRUDB.dat` ของ Windows 11 ที่อยู่ในสถานะ dirty
จากระบบจริง บันทึกของ Windows 7 จะถูกปฏิเสธเพราะไม่มีตัวอย่างสำหรับทดสอบ
