# บันทึกของตัวช่วยความเข้ากันได้ของโปรแกรม { #program-compatibility-assistant-logs }

## สิ่งที่ล็อกบันทึกไว้ { #what-the-logs-record }

บริการตัวช่วยความเข้ากันได้ของโปรแกรม (Program Compatibility Assistant หรือ PCA) (`PcaSvc`) คอยเฝ้าดูว่า
โปรแกรมมีปัญหาความเข้ากันได้หรือไม่ ตั้งแต่ Windows 11 22H2 บริการนี้ยังเก็บไฟล์ข้อความไว้สามไฟล์ด้วย
`parse-file pca` อ่าน:

- **`PcaAppLaunchDic.txt`**: หนึ่งบรรทัดต่อหนึ่งโปรแกรม พร้อมพาธแบบเต็มและเวลาที่โปรแกรมถูกเปิดใช้
  ครั้งล่าสุด (`LastLaunch`) เมื่อโปรแกรมถูกเรียกใช้อีกครั้ง บรรทัดของโปรแกรมนั้นจะถูกอัปเดต การทดสอบของ
  Sygnia พบการเปิดใช้จากเดสก์ท็อปและจากหน้าต่างของโปรแกรมอื่น (Explorer, หน้าดาวน์โหลดของเบราว์เซอร์,
  7-Zip) รวมถึงผ่าน RDP ด้วย แต่ไม่พบการเปิดใช้จากบรรทัดคำสั่ง โดยงานตามกำหนดเวลา หรือด้วย PsExec
- **`PcaGeneralDb0.txt` และ `PcaGeneralDb1.txt`**: หนึ่งบรรทัดต่อเหตุการณ์ความเข้ากันได้หนึ่งรายการ พร้อม
  เวลา ชนิดเรคคอร์ด พาธของโปรแกรม คำอธิบาย ผู้จำหน่าย และเวอร์ชันของไฟล์ ID โปรแกรม และข้อความ
  Sygnia ระบุชนิดเรคคอร์ดไว้สี่ชนิด:
  - `0` ตัวติดตั้งที่ล้มเหลวหรือถูกสั่งให้จบการทำงานระหว่างการติดตั้ง (`InstallerFailed`)
  - `1` ไดรเวอร์ที่ Windows บล็อกไว้ (`DriverBlocked`) พร้อมเหตุผล เช่น `BlockReasonHvci`
  - `2` โปรแกรมที่ออกด้วยรหัสการออก (exit code) ที่ไม่ใช่ศูนย์ (`AbnormalExit`) พร้อมรหัสนั้น
  - `3` การเรียกตัวแก้ปัญหา (resolver) ของ PCA (`PcaResolve`) พร้อมชื่อและผลลัพธ์

<span class="evidence-strength">ข้อสรุปที่ดีที่สุด:</span> โปรแกรมที่พาธที่บันทึกไว้ถูกเปิดใช้ ณ เวลาที่บันทึกไว้
(`LastLaunch`) หรือได้ทำงานและออกด้วยรหัสที่บันทึกไว้ (`AbnormalExit`) เวลาที่เปิดใช้เป็นเพียงการเปิดใช้
ครั้งล่าสุดที่ launch dictionary บันทึกไว้เท่านั้น การไม่มีรายการไม่ได้แสดงว่าโปรแกรมไม่เคยทำงาน

## ตำแหน่งและการเก็บรวบรวม { #location-and-collection }

```text
C:\Windows\appcompat\pca\PcaAppLaunchDic.txt
C:\Windows\appcompat\pca\PcaGeneralDb0.txt
C:\Windows\appcompat\pca\PcaGeneralDb1.txt
```

อินพุตแบบไดเรกทอรีและ `auto-parse` ค้นหาไฟล์เหล่านี้จากชื่อไฟล์ ไม่ว่าจะอยู่ในโฟลเดอร์ใด Windows เขียนลง
ฐานข้อมูลทั่วไป (general database) ไฟล์หนึ่งจนมีขนาดประมาณ 2 MB จากนั้นจะล้างอีกไฟล์หนึ่งแล้วเขียนต่อที่ไฟล์นั้น
จึงมีเหตุการณ์ถูกเก็บไว้ระหว่าง 2 ถึง 4 MB ให้เก็บรวบรวมทั้งโฟลเดอร์ `pca` Kumade เก็บรวบรวมโฟลเดอร์นี้
โดยค่าเริ่มต้น

ข้อมูลในรีจิสทรีของ Program Compatibility Assistant (`Compatibility Assistant\Store`) เป็นอาร์ติแฟกต์แยกต่างหาก
ดู [ความเข้ากันได้ของแอปพลิเคชัน](appcompat.md)

## ข้อควรระวังสำหรับนักวิเคราะห์ { #analyst-cautions }

- **เวลาเป็น UTC** Sygnia พบว่าเวลาใน launch dictionary เป็น UTC ฐานข้อมูลทั่วไปใช้นาฬิกาเดียวกัน
  บน VM ทดสอบสาธารณะ การเปิดใช้ครั้งล่าสุดของ MusicBee อยู่ที่ 16:07:48.304 และเรคคอร์ด PCA resolve
  ที่เกิดจากการเปิดใช้นั้นอยู่ที่ 16:07:48.536
- **มีการบันทึกการเปิดใช้เพียงบางส่วน** โปรแกรมที่เริ่มจากบรรทัดคำสั่ง สคริปต์ บริการ งานตามกำหนดเวลา
  หรือจากระยะไกลจะไม่มีบรรทัดการเปิดใช้ บน VM ทดสอบสาธารณะ FreeFileSync มีการออกที่ผิดปกติหลังจาก
  การเปิดใช้ครั้งล่าสุดที่บันทึกไว้ แสดงว่าโปรแกรมทำงานอีกครั้งด้วยวิธีที่ launch dictionary ไม่ได้บันทึก
- **บรรทัดการเปิดใช้อาจสูญเสียเวลา** Windows เขียน launch dictionary ด้วยโค้ดเพจ ANSI (CP-1252) และตัด
  บรรทัดที่อักขระตัวแรกที่อยู่นอกโค้ดเพจนั้น เช่น อักษรซีริลลิกหรืออักษรญี่ปุ่น พาธบางส่วนจะถูกเก็บไว้โดยไม่มี
  `Time` และ `Problems` จะบอกสาเหตุ Sygnia ยังพบด้วยว่าหลังจากนั้น Windows จะหยุดเพิ่มโปรแกรมใหม่ลงในไฟล์
- **ฐานข้อมูลทั่วไปเปลี่ยนรูปพาธ** พาธในฐานข้อมูลเป็นตัวพิมพ์เล็ก ไม่มีอักษรไดรฟ์ โฟลเดอร์มักถูกแทนที่ด้วย
  ตัวแปร เช่น `%programfiles%` และ `%USERPROFILE%` และชื่อผู้ใช้ถูกแทนที่ (`%USERNAME%` หรืออักขระ `x`
  ต่อจาก `\users\`) ให้จับคู่พาธเหล่านี้กับ launch dictionary และอาร์ติแฟกต์อื่นด้วยส่วนท้ายของพาธ
- **`ProgramID` คือ ID โปรแกรมของ Amcache** ให้ค้นหาค่านี้ใน `InventoryApplication` และ
  `InventoryApplicationFile` ของ Amcache

## วิเคราะห์ด้วย Juntei { #parse-with-juntei }

```text
Usage: juntei parse-file pca <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find PcaAppLaunchDic.txt and PcaGeneralDb<n>.txt
  -f, --file <FILE>      Parse one file

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json, or jsonl
  -C, --clobber             Overwrite an existing output
```

```bash
juntei parse-file pca -d evidence/ -o pca.csv
juntei parse-file pca -d evidence/ -t jsonl | jq 'select(.EventType == "LastLaunch")'
juntei parse-file pca -f PcaGeneralDb0.txt -o pca-db0.csv
```

CSV เป็นรูปแบบไฟล์เริ่มต้น เมื่อใช้ `-t csv`, `-t json` หรือ `-t jsonl` โดยไม่มี `-o` จะเขียนเรคคอร์ด
ไปยัง stdout หากไม่มีทั้งสองตัวเลือกจะแสดงเพียงสรุป ได้แก่ จำนวนไฟล์และเรคคอร์ด การเปิดใช้ล่าสุด และ
โปรแกรมที่ออกอย่างผิดปกติบ่อยที่สุด เพิ่ม `-C` เพื่อเขียนทับเอาต์พุตที่มีอยู่ เอาต์พุตจะไม่ถูกเขียนทับ
ไฟล์อินพุตใด ๆ เลย แม้จะใช้ `-C`

Juntei เขียนหนึ่งเรคคอร์ดต่อหนึ่งบรรทัด ตามลำดับในไฟล์ ความเสียหายไม่ทำให้การทำงานหยุดลง ไฟล์ว่าง หรือ
ไฟล์ที่มีชื่อตรงกันแต่ไม่มีบรรทัดใดในรูปแบบของไฟล์นั้นเลย จะถูกรายงานและข้ามไป บรรทัดที่ถูกตัดสั้นหรือ
มีวันที่ที่ไม่มีอยู่จริงยังคงได้เรคคอร์ด และ `Problems` จะบอกว่ามีอะไรผิดปกติ

## ฟิลด์เอาต์พุต { #output-fields }

| ฟิลด์ | การตีความ |
|---|---|
| `Time` | เวลาที่เขียนไว้ เป็น UTC (RFC 3339 ลงท้ายด้วย `Z`) ละเอียดถึงมิลลิวินาที ว่างเปล่าเมื่อบรรทัดไม่มีเวลาที่ถูกต้อง |
| `TimeZone` | `UTC` เมื่อมี `Time` |
| `Log` | `PcaAppLaunchDic`, `PcaGeneralDb0` หรือ `PcaGeneralDb1` |
| `EventType` | `LastLaunch`, `InstallerFailed`, `DriverBlocked`, `AbnormalExit`, `PcaResolve` หรือ `Other` สำหรับเรคคอร์ดชนิดอื่น |
| `RecordType` | ชนิดเรคคอร์ดของฐานข้อมูลทั่วไปตามที่เขียนไว้ (`0` ถึง `4`) เครื่องมืออื่นเรียกค่านี้ว่า run status |
| `Path` | พาธของโปรแกรมตามที่เขียนไว้ |
| `PathUser` | โฟลเดอร์ที่อยู่ใต้ `Users` ในพาธ เมื่อพาธระบุไว้ ว่างเปล่าเมื่อฐานข้อมูลแทนที่ชื่อผู้ใช้ไปแล้ว |
| `Description` | คำอธิบายของไฟล์ จากฐานข้อมูลทั่วไป |
| `Vendor` | ผู้จำหน่าย (บริษัท) ของไฟล์ จากฐานข้อมูลทั่วไป |
| `Version` | เวอร์ชันของไฟล์ จากฐานข้อมูลทั่วไป |
| `ProgramID` | ID โปรแกรมของ Amcache จากฐานข้อมูลทั่วไป |
| `ExitCode` | รหัสการออกของการออกที่ผิดปกติ จากข้อความ (`0xc0000005`) |
| `Message` | ข้อความของฐานข้อมูลทั่วไปตามที่เขียนไว้ |
| `SourceFile` | ไฟล์ที่อ่าน เป็นพาธสัมพัทธ์จากไดเรกทอรีอินพุต หรือชื่อไฟล์เมื่อใช้ `-f` |
| `Line` | หมายเลขบรรทัดในไฟล์ |
| `Problems` | บรรทัดที่ถูกตัดหรือเสียหาย ข้อความที่ไม่ถูกต้อง หรือพาธที่ไม่ใช่ Unicode ห้ามซ่อนไว้ |

JSON และ JSONL มีฟิลด์เดียวกัน โดย `Line` เป็นตัวเลข `Problems` เป็นรายการ และค่าว่างเป็น `null`

## พฤติกรรมในไทม์ไลน์ { #timeline-behavior }

`auto-parse` บันทึกเรคคอร์ดเป็น `ProcessExecution/PCA.csv` (หรือ `.json`/`.jsonl`) และเพิ่มลงในไทม์ไลน์
แบบรวม `-j` เมื่อใช้ `-Z` เวลาจะแสดงตามออฟเซ็ตที่ระบุ `super-timeline` สร้างหนึ่งเหตุการณ์จาก `Time`
ของแต่ละเรคคอร์ด ได้แก่ `PCA last launch`, `PCA abnormal process exit`, `PCA installer failed`,
`PCA driver blocked` หรือ `PCA resolve called`

## กลยุทธ์การตรวจสอบ { #investigation-strategy }

1. แสดงรายการเรคคอร์ด `LastLaunch` ในโฟลเดอร์ที่ผู้ใช้เขียนได้ (`Downloads`, `AppData`, `Temp`) และบน
   ไดรฟ์แบบถอดได้หรือไดรฟ์เครือข่าย พร้อมเวลาของเรคคอร์ดเหล่านั้น
2. มองหาโปรแกรมที่ไม่มีอยู่บนดิสก์แล้ว เพราะบรรทัดการเปิดใช้ยังคงอยู่หลังจากไฟล์ถูกลบ
3. อ่านเรคคอร์ด `AbnormalExit` เพื่อหาเครื่องมือที่แครชหรือถูกหยุด และอ่านเรคคอร์ด `DriverBlocked`
   เพื่อหาไดรเวอร์ที่มีช่องโหว่ซึ่งผู้โจมตีพยายามโหลด
4. เชื่อม `ProgramID` กับ Amcache เพื่อดูแฮชของไฟล์ และเปรียบเทียบเวลากับ Prefetch, BAM และ event log

## เวอร์ชันที่ทดสอบ { #tested-versions }

การทดสอบใช้ไฟล์สาธารณะที่มีผลลัพธ์ซึ่งเครื่องมืออื่นอ่านได้อย่างอิสระ:

- ไฟล์จาก Windows 11 Pro 22H2 ใน DFIRArtifactMuseum ซึ่งมาจาก VM ในบทความของ Andrew Rathbun
  ตรวจสอบเทียบกับ PCAParser ของเขา ได้ครบทั้ง 231 แถวและทุกฟิลด์ตรงกัน
- ไฟล์ทดสอบของ plaso ตรวจสอบเทียบกับพาร์เซอร์ PCA ของ plaso
- ไฟล์ที่เขียนขึ้นสำหรับการทดสอบจากงานวิจัยของ Sygnia ได้แก่ พาธที่ใช้ CP-1252 บรรทัดที่ถูกตัดที่อักขระ
  นอก CP-1252 การขึ้นบรรทัดแบบ CRLF เรคคอร์ดของฐานข้อมูลทั่วไปชนิดละหนึ่งรายการ บรรทัดที่ถูกตัดสั้น
  วันที่ที่ไม่มีอยู่จริง และไฟล์ว่าง

## รายละเอียดเพิ่มเติม { #further-details }

- [ความเข้ากันได้ของแอปพลิเคชัน](appcompat.md): ข้อมูลในรีจิสทรีของ Program Compatibility Assistant
- [Amcache](amcache.md): ID โปรแกรม พร้อมแฮช
- [Sygnia: Diving into the new Windows 11 PCA artifact](https://www.sygnia.co/blog/new-windows-11-pca-artifact/)
- [AboutDFIR: New Windows 11 Pro (22H2) Evidence of Execution Artifact](https://aboutdfir.com/new-windows-11-pro-22h2-evidence-of-execution-artifact/)
- [PCAParser](https://github.com/AndrewRathbun/PCAParser)
- [พาร์เซอร์ PCA ของ plaso](https://github.com/log2timeline/plaso/blob/main/plaso/parsers/winpca.py)
