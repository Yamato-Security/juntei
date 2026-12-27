# Capability Access Manager (CapabilityAccessManager.db) { #capability-access-manager-capabilityaccessmanagerdb }

## สิ่งที่ฐานข้อมูลบันทึกไว้ { #what-the-databases-record }

การตั้งค่าความเป็นส่วนตัวของ Windows กำหนดว่าแอปใดใช้กล้อง ไมโครโฟน ตำแหน่งที่ตั้ง
และความสามารถ (capability) อื่นที่ละเอียดอ่อนได้บ้าง บริการ Capability Access Manager (`camsvc`)
เป็นผู้บังคับใช้การตั้งค่าเหล่านี้ และใน Windows 11 รุ่นใหม่ บริการนี้ยังบันทึกการใช้งานทุกครั้งไว้ในฐานข้อมูล SQLite ด้วย ได้แก่

- **`CapabilityAccessManager.db`** เก็บหนึ่งแถวต่อการใช้ความสามารถหนึ่งครั้ง ไม่ว่าจะเป็นการใช้โดยแอปแบบแพ็กเกจ
  (`PackagedUsageHistory` พร้อมชื่อตระกูลแพ็กเกจ) หรือโดยโปรแกรมเดสก์ท็อป
  (`NonPackagedUsageHistory` พร้อมพาธ คำอธิบายไฟล์ และ SHA-1 ของไฟล์) โดยมี SID ของผู้ใช้
  และเวลาเริ่มต้นและเวลาหยุด นอกจากนี้ยังเก็บโปรแกรมที่ขอใช้ความสามารถขณะที่ความสามารถนั้นถูกปิดสำหรับทุกคน
  (`NonPackagedGlobalPromptHistory`, `PackagedGlobalPromptHistory`) และ ID ของไฟล์และของโปรแกรม
  ที่พบสำหรับพาธโปรแกรมแต่ละพาธ (`NonPackagedIdentityRelationship`) ค่าอื่นทั้งหมดอยู่ในตารางอ้างอิง
  (lookup table) เช่น `Capabilities`, `BinaryFullPaths`, `Users` และ `AppNames` โดยแถวต่าง ๆ เก็บไว้เพียง ID
- **`CapabilityConsentStorage.db`** เก็บการตั้งค่าความเป็นส่วนตัว ได้แก่ สวิตช์สำหรับทั้งคอมพิวเตอร์
  (`SystemGlobal`) สวิตช์ของผู้ใช้แต่ละคน (`UserGlobal`) สวิตช์สำหรับแอปเดสก์ท็อปของผู้ใช้แต่ละคน
  (`ClassicGlobal`) และการตั้งค่าของผู้ใช้แต่ละคนสำหรับแอปแบบแพ็กเกจแต่ละแอป (`App`)

บน VM ในแล็บ (Windows 11 build 26300) Windows เขียนแถวการใช้งานเฉพาะเมื่อการใช้งานหยุดลง
โดยเขียนหนึ่งแถวต่อการใช้งานหนึ่งครั้ง โปรแกรมที่ใช้ตำแหน่งที่ตั้งสองครั้งจึงมีสองแถว
การใช้งานที่ยังดำเนินอยู่ขณะคัดลอกฐานข้อมูลจะไม่อยู่ในฐานข้อมูล

<span class="evidence-strength">ข้อสรุปที่ดีที่สุด:</span> โปรแกรมที่พาธนี้หรือแอปแบบแพ็กเกจนี้ใช้ความสามารถนั้น
ในช่วงระหว่างเวลาเริ่มต้นและเวลาหยุด ภายใต้ SID ของผู้ใช้นั้น แถวไม่ได้บอกว่าโปรแกรมทำอะไรกับกล้อง ไมโครโฟน
หรือตำแหน่งที่ตั้ง และไม่ได้บอกว่าใครนั่งอยู่หน้าเครื่อง

### คีย์ ConsentStore ในรีจิสทรี { #the-registrys-consentstore-keys }

การตั้งค่าเดียวกันนี้อยู่ในรีจิสทรีด้วย ภายใต้
`Software\Microsoft\Windows\CurrentVersion\CapabilityAccessManager\ConsentStore\<capability>` โดยอยู่ใน
`HKLM` สำหรับทั้งคอมพิวเตอร์ และอยู่ใน `NTUSER.DAT` ของผู้ใช้แต่ละคนสำหรับสวิตช์ของผู้ใช้ โดยมีคีย์ย่อย
`NonPackaged` สำหรับแอปเดสก์ท็อป และคีย์ย่อยหนึ่งคีย์ต่อหนึ่งตระกูลแพ็กเกจ ค่า `Value` ของคีย์เหล่านี้คือ `Allow`,
`Deny` หรือ `Prompt` ซึ่งตรงกับ 1, 2 และ 3 ในฐานข้อมูล ก่อนจะมีฐานข้อมูลนี้ Windows
เก็บไว้ที่นั่นเพียงการใช้งานครั้งล่าสุดของแต่ละแอป เป็น FILETIME ในค่า `LastUsedTimeStart` และ `LastUsedTimeStop`
ของคีย์ย่อยหนึ่งคีย์ต่อตระกูลแพ็กเกจหรือต่อพาธของโปรแกรมเดสก์ท็อป (ใช้ `#` แทน `\`)

`parse-sqlite capability-access` ไม่ได้อ่านคีย์ `ConsentStore` ให้อ่านคีย์เหล่านี้ด้วย
[`parse-registry read`](registry.md):

```bash
juntei parse-registry read -f NTUSER.DAT --key-regex 'CapabilityAccessManager\\ConsentStore' \
  --qword-as-filetime -o consentstore.csv
```

## ตำแหน่งและการเก็บรวบรวม { #location-and-collection }

```text
C:\ProgramData\Microsoft\Windows\CapabilityAccessManager\CapabilityAccessManager.db
C:\ProgramData\Microsoft\Windows\CapabilityAccessManager\CapabilityAccessManager.db-wal
C:\ProgramData\Microsoft\Windows\CapabilityAccessManager\CapabilityAccessManager.db-shm
C:\ProgramData\Microsoft\Windows\CapabilityAccessManager\CapabilityConsentStorage.db
C:\ProgramData\Microsoft\Windows\CapabilityAccessManager\CapabilityConsentStorage.db-wal
C:\ProgramData\Microsoft\Windows\CapabilityAccessManager\CapabilityConsentStorage.db-shm
```

ฐานข้อมูลคู่เดียวเก็บข้อมูลของผู้ใช้ทุกคนในคอมพิวเตอร์ ฐานข้อมูลทั้งสองอยู่ในโหมด write-ahead log (WAL)
ของ SQLite และบริการจะเปิดฐานข้อมูลค้างไว้ บน VM ในแล็บ ทุกแถวของการทดสอบอยู่ใน
`CapabilityAccessManager.db-wal` เท่านั้น หากไม่มีไฟล์นี้ ไฟล์ฐานข้อมูลจะมีแต่ตารางว่าง ให้เก็บรวบรวม
ไฟล์ `-wal` เสมอ ส่วนไฟล์ `-shm` เป็นเพียงดัชนีของล็อกและไม่จำเป็น เนื่องจากบริการเปิดไฟล์ค้างไว้
ให้คัดลอกไฟล์จาก Volume Shadow Copy หรือใช้เครื่องมือเก็บรวบรวมที่อ่านไฟล์ที่ถูกล็อกได้
อินพุตแบบไดเรกทอรีและ `auto-parse` จะอ่านฐานข้อมูลทั้งสองไม่ว่าจะอยู่ลึกเพียงใด พร้อมไฟล์ที่อยู่ข้างกัน
ใช้ `-f` สำหรับฐานข้อมูลเดียว

## ข้อควรระวังสำหรับนักวิเคราะห์ { #analyst-cautions }

- เวลาเป็น FILETIME แบบ UTC `StartTime` คือเวลาที่เริ่มใช้งาน และ `StopTime` คือเวลาที่หยุดใช้งาน
  ส่วน `DurationSeconds` คือผลต่างของทั้งสอง เวลาหยุดที่มาก่อนเวลาเริ่มต้นจะถูกเก็บไว้และระบุใน `Problems`
- แถวจะถูกเขียนเมื่อการใช้งานหยุดลง โปรแกรมที่ยังบันทึกอยู่ขณะเก็บรวบรวมข้อมูลจากคอมพิวเตอร์
  จะไม่มีแถวของการใช้งานนั้น และโปรแกรมที่จบการทำงานอย่างกะทันหันก็อาจไม่มีแถวเช่นกัน
- `AccessBlocked` เป็น 1 หมายถึงการใช้งานที่การตั้งค่าบล็อกไว้ ในการทดสอบ แถวลักษณะนี้มีเพียงเวลาหยุด
  และไม่มีระยะเวลา
- การใช้งานในฐานะ SYSTEM เช่น การใช้งานของบริการ มี `UserSid` เป็น 0 ในฐานข้อมูลของ VM ในแล็บ
  ระเบียนจึงไม่มี SID ของผู้ใช้ ชื่อบริการจะอยู่ใน `ServiceName` เมื่อ Windows เขียนไว้
  SID ที่รู้จักกันทั่วไปจะถูกแปลงเป็นชื่อใน `User` ส่วน SID ของบัญชีภายในเครื่องหรือบัญชีโดเมนจะไม่ถูกแปลงเป็นชื่อ
  เพราะฐานข้อมูลไม่ได้เก็บชื่อไว้
- `AppName` คือคำอธิบายไฟล์ของโปรแกรมตามที่ Windows อ่านจากไฟล์
  ซึ่งอาจถูกเปลี่ยนในไฟล์ที่ถูกเปลี่ยนชื่อหรือปลอมแปลง `SHA1` (จาก `FileID`) ระบุไฟล์ที่ทำงาน
- แถว global prompt หมายความว่าโปรแกรมขอใช้ความสามารถขณะที่ความสามารถนั้นถูกปิดสำหรับทุกคน บน VM
  ในแล็บ คำขอที่เกิดขึ้นขณะที่ตำแหน่งที่ตั้งถูกปิดสำหรับทั้งคอมพิวเตอร์ได้เขียนแถวที่ไม่มี
  `ShownTime` ซึ่งหมายความว่าไม่มีการแสดงพรอมต์
- การปฏิเสธแอปเดสก์ท็อปไม่ได้ทำให้โปรแกรมหยุดขอสิทธิ์ บน VM ในแล็บ คำขอนั้นเขียนเพียงสตริงของโปรแกรม
  ลงในตารางอ้างอิง โดยไม่มีแถวการใช้งานหรือแถวพรอมต์
- `Label`, `Context`, `AccessGUID` และ `ProgramID` ถูกเก็บไว้ตามที่จัดเก็บ ความหมายของค่าเหล่านี้
  ไม่มีเอกสารอธิบาย และเป็น 0 สำหรับการใช้งานบน VM ในแล็บ `ProgramID` มีรูปแบบเดียวกับ program ID
  ของ Amcache
- ตารางที่ชื่อลงท้ายด้วย `WithConsentID` และ `ShowGlobalPrompts` ว่างเปล่าบน VM ในแล็บ
  ค่าของตารางเหล่านี้จึงถูกเก็บไว้เป็นตัวเลข โดยไม่มีขอบเขตหรือชื่อการตั้งค่า
- ไฟล์ `-wal` เก็บเพจเวอร์ชันเก่าไว้ แถวที่ถูกลบซึ่งยังหลงเหลืออยู่ในไฟล์นั้นหรือในพื้นที่ว่างจะถูกกู้คืนพร้อม
  `Status` เป็น `Deleted` ระดับความเชื่อมั่น และตำแหน่งที่พบ ส่วนเวอร์ชันก่อนหน้าของแถวที่ยังอยู่ในตาราง
  เช่น การตั้งค่าก่อนที่จะเปลี่ยน จะไม่ถูกเขียนออกมา เรคคอร์ดที่ได้จากการ carving
  (สร้างขึ้นใหม่ตามโครงสร้างของตาราง) ซึ่งมีค่าที่ตารางไม่สามารถเก็บได้จะถูกตัดออก
  และนับรวมในปัญหาของฐานข้อมูล

## วิเคราะห์ด้วย Juntei { #parse-with-juntei }

```text
Usage: juntei parse-sqlite capability-access <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Directory to search recursively for CapabilityAccessManager.db and
                         CapabilityConsentStorage.db
  -f, --file <FILE>      File path to one of the databases (its -wal file next to it is read too)

Output:
  -o, --output <FILE>       Save every record to this file
  -t, --output-type <TYPE>  csv (default), json or jsonl
  -C, --clobber             Overwrite the output file when saving
```

```bash
juntei parse-sqlite capability-access -d CapabilityAccessManager -o capability-access.csv
juntei parse-sqlite capability-access -f CapabilityAccessManager.db -t jsonl \
  | jq 'select(.RecordType == "Usage") | {StartTime, StopTime, Capability, BinaryPath, PackageFamilyName, UserSID}'
```

CSV เป็นรูปแบบไฟล์เริ่มต้น เมื่อใช้ `-t csv`, `-t json` หรือ `-t jsonl` โดยไม่มี `-o` จะเขียนระเบียนไปยัง
stdout หากไม่มีทั้งสองตัวเลือกจะแสดงเพียงสรุป เพิ่ม `-C` เพื่อเขียนทับเอาต์พุตที่มีอยู่
เอาต์พุตจะไม่ถูกเขียนทับฐานข้อมูล หรือไฟล์ `-wal` หรือ `-shm` ของฐานข้อมูลเหล่านั้นเลย แม้จะใช้ `-C`

Juntei อ่านฐานข้อมูลโดยไม่พึ่ง SQLite และไม่แก้ไขฐานข้อมูล โดยนำเฟรมที่ commit แล้วในไฟล์ `-wal`
แต่ละไฟล์มาใช้แบบเดียวกับที่ SQLite ทำ Juntei เขียนหนึ่งระเบียนต่อแถวการใช้งาน แถวพรอมต์ และแถวตัวตนแต่ละแถว
และต่อการตั้งค่าแต่ละรายการ โดยแทนที่ ID ทุกตัวด้วยค่าจากตารางอ้างอิงของ ID นั้น แล้วตามด้วยแถวที่ถูกลบซึ่งกู้คืนได้
ตารางและคอลัมน์ถูกค้นหาจากชื่อ จึงอ่านสคีมารุ่นเก่าได้ด้วย (ซึ่งไม่มีคอลัมน์ `Context` และ
`BinaryName` และไม่มีตาราง `PackagedGlobalPromptHistory` และ `BinaryNames`)
ส่วนคอลัมน์ที่ Juntei ไม่ได้ตีความจะเก็บค่าไว้ใน `OtherColumns`

สรุปจะนับฐานข้อมูล (และจำนวนฐานข้อมูลที่นำไฟล์ `-wal` มาใช้) การใช้งาน การใช้งานแยกตามความสามารถ
แอปและโปรแกรม SID ของผู้ใช้ การใช้งานที่ถูกบล็อก ช่วงของเวลาการใช้งาน แถวพรอมต์และแถวตัวตน การตั้งค่า
แถวที่ถูกลบซึ่งกู้คืนได้ แถวจากเฟรมล็อกที่ยังไม่ได้ commit หรือไม่ถูกต้อง และปัญหา ฐานข้อมูลที่ไฟล์ `-wal`
หายไป อ่านไม่ได้ หรือเสียหาย จะถูกรายงานและอ่านเท่าที่ทำได้ ไฟล์ที่ใช้ชื่อใดชื่อหนึ่งในสองชื่อนี้แต่ไม่ใช่ฐานข้อมูลประเภทนี้
จะถูกรายงานและข้ามไป ไฟล์อื่นยังคงถูกอ่านตามปกติ

## ฟิลด์เอาต์พุต { #output-fields }

| ฟิลด์ | การตีความ |
|---|---|
| `SourceFile` | ฐานข้อมูลที่อ่าน เป็นพาธสัมพัทธ์จากไดเรกทอรีอินพุต หรือชื่อไฟล์เมื่อใช้ `-f` |
| `RecordType` | `Usage` (การใช้ความสามารถ), `GlobalPrompt` (คำขอขณะที่ความสามารถถูกปิดสำหรับทุกคน), `Identity` (ID ของไฟล์และของโปรแกรมสำหรับพาธโปรแกรม) หรือ `Consent` (การตั้งค่าความเป็นส่วนตัว) |
| `Table` | ตารางที่แถวนั้นอยู่ |
| `Status` | `Live` คือแถวที่ยังอยู่ ส่วน `Deleted` คือแถวที่กู้คืนหลังถูกลบ `Uncommitted` มาจากธุรกรรมที่ยังไม่คอมมิต และ `InvalidWAL` มาจากเฟรมบันทึกที่ไม่ถูกต้อง ทั้งสองประเภทยังคงอยู่ในผลส่งออก แต่ไม่นับเป็นแถวที่ถูกลบและไม่รวมใน `super-timeline` |
| `StartTime`, `StopTime` | เวลาที่การใช้งานเริ่มต้นและหยุด (UTC) จาก `LastUsedTimeStart` และ `LastUsedTimeStop` ว่างเปล่าเมื่อเป็น 0 |
| `DurationSeconds` | `StopTime` ลบ `StartTime` เป็นวินาที เมื่อมีค่าทั้งสองและเวลาหยุดไม่มาก่อนเวลาเริ่มต้น |
| `ShownTime` | `ShownTime` ของแถวพรอมต์ (UTC) คือเวลาที่แสดงพรอมต์ ว่างเปล่าเมื่อเป็น 0 (ไม่มีการแสดงพรอมต์) |
| `LastObservedTime` | `LastObservedTime` ของแถวตัวตน (UTC) |
| `Capability` | ความสามารถตามชื่อที่ Windows ใช้ ได้แก่ `webcam`, `microphone`, `location`, `humanPresence`, `systemAIModels` และอื่น ๆ |
| `AppType` | `Packaged` (แอปแบบแพ็กเกจ) หรือ `NonPackaged` (โปรแกรมเดสก์ท็อป) |
| `PackageFamilyName` | ชื่อตระกูลแพ็กเกจ (package family name) ของแอปแบบแพ็กเกจ |
| `BinaryPath`, `BinaryName` | พาธเต็มของโปรแกรมเดสก์ท็อป และชื่อไฟล์ของโปรแกรมในแถวพรอมต์ |
| `AppName` | ชื่อของแอป ได้แก่ คำอธิบายไฟล์ของโปรแกรมเดสก์ท็อป หรือชื่อที่แสดงของแอปแบบแพ็กเกจ |
| `ServiceName` | บริการที่ใช้ความสามารถ เมื่อ Windows เขียนไว้ |
| `UserSID`, `User`, `UserSource` | SID ของผู้ใช้ตามที่จัดเก็บไว้ `User` ระบุชื่อเฉพาะ SID ที่รู้จักกันทั่วไป (`UserSource` เป็น `WellKnownSID`) และว่างเปล่าสำหรับ SID อื่น |
| `AccessBlocked` | 1 เมื่อการตั้งค่าบล็อกการใช้งาน และ 0 เมื่อไม่ได้บล็อก |
| `Scope`, `Setting`, `SettingValue` | ขอบเขตของการตั้งค่า (`System`, `User`, `DesktopApps` สำหรับแอปเดสก์ท็อปทั้งหมดของผู้ใช้, `App` สำหรับแอปแบบแพ็กเกจหนึ่งแอป) ชื่อการตั้งค่า (`Allow`, `Deny`, `Prompt`) และหมายเลขของการตั้งค่า หมายเลขอื่นไม่มีชื่อ |
| `ConsentID` | consent ID ของแถวในตาราง `WithConsentID` |
| `FileID`, `SHA1` | ID ของไฟล์โปรแกรม (`0000` ตามด้วย SHA-1 ของไฟล์) และ SHA-1 นั้น |
| `ProgramID`, `AccessGUID`, `Label`, `Context` | ตามที่จัดเก็บไว้ คอลัมน์ ID จะว่างเปล่าเมื่อเป็น 0 |
| `RowID` | ID ของแถวในตาราง ตารางการตั้งค่าไม่มี row ID |
| `OtherColumns` | คอลัมน์ของแถวที่ไม่ได้ตีความ พร้อมค่า |
| `Confidence`, `RecoveredFrom`, `LostColumns` | สำหรับแถวที่กู้คืน ได้แก่ ระดับความเชื่อมั่นว่าตรงกับตารางของตน ตำแหน่งที่พบเรคคอร์ด (เพจ ออฟเซ็ต พื้นที่ว่าง หรือเฟรม `-wal` ที่เก่ากว่า) และคอลัมน์ที่ค่าสูญหาย |
| `Problems` | ID ที่ไม่มีในตารางอ้างอิง เวลาที่ไม่ใช่เวลา เวลาหยุดที่มาก่อนเวลาเริ่มต้น และความเสียหาย ห้ามซ่อนไว้ |

เวลาที่ไม่ใช่ FILETIME หลังปี 1980 จะไม่ถูกใส่ในฟิลด์และจะถูกระบุใน `Problems` JSON และ JSONL
มีฟิลด์เดียวกันในลำดับเดียวกันโดยค่ามีชนิดข้อมูล ตัวเลขยังคงเป็นตัวเลข และค่าที่ขาดหายเป็น `null`
ส่วน `OtherColumns` เป็นออบเจ็กต์ และ `LostColumns` เป็นรายการ

## พฤติกรรมในไทม์ไลน์ { #timeline-behavior }

`auto-parse` บันทึกระเบียนเป็น `ProcessExecution/CapabilityAccess.csv` (หรือ `.json`/`.jsonl`)
และเพิ่มลงในไทม์ไลน์แบบรวม `-j` ส่วน `super-timeline` สร้างหนึ่งเหตุการณ์ต่อเวลาแต่ละรายการของการใช้งาน:

| ฟิลด์ | เหตุการณ์ |
|---|---|
| `StartTime` | `Capability use started (<capability>)` |
| `StopTime` | `Capability use stopped (<capability>)` |

ทั้งสองเป็น `recorded_activity` พาธของเหตุการณ์คือพาธของโปรแกรม หากไม่มีจะใช้ชื่อตระกูลแพ็กเกจ
และผู้ใช้ของเหตุการณ์คือชื่อของ SID ที่รู้จักกันทั่วไป หากไม่มีจะใช้ SID ระเบียนพรอมต์ ระเบียนตัวตน
และระเบียนการตั้งค่าจะอยู่ในเอาต์พุตที่วิเคราะห์แล้วเท่านั้น

## กลยุทธ์การตรวจสอบ { #investigation-strategy }

1. กรอง `RecordType` ให้เป็น `Usage` แล้วเรียงตาม `StartTime` เพื่อดูว่าโปรแกรมใดใช้กล้อง ไมโครโฟน
   หรือตำแหน่งที่ตั้งในช่วงเกิดเหตุ ใช้นานเท่าใด และภายใต้ SID ใด
2. มองหาโปรแกรมเดสก์ท็อปในโฟลเดอร์ที่ผิดปกติ (`Users\<name>\AppData`, `ProgramData`, `Temp`)
   และเครื่องมือเข้าถึงระยะไกลที่ใช้ไมโครโฟนหรือกล้อง ตรวจสอบ `SHA1` เทียบกับ Amcache และไฟล์ที่รู้จัก
3. อ่านระเบียน `Consent` เพื่อดูการตั้งค่า ณ เวลาที่เก็บรวบรวม และอ่านระเบียน `GlobalPrompt`
   เพื่อดูโปรแกรมที่ขอสิทธิ์ขณะที่การเข้าถึงถูกปิด
4. ดูแถวที่มี `Status` เป็น `Deleted` ซึ่งเป็นการใช้งานที่เก่ากว่าที่ Windows ลบออกจากตารางแล้ว
5. ยืนยันด้วย [Prefetch](prefetch.md), [BAM](bam.md), [Amcache](amcache.md),
   [SRUM](srum.md) และเหตุการณ์การสร้างโปรเซส

## เวอร์ชันที่ทดสอบ { #tested-versions }

- ฐานข้อมูลของ VM ในแล็บจาก Windows 11 build 26300 (สคีมาเวอร์ชัน 1538 และ 257) ได้แก่
  การใช้ตำแหน่งที่ตั้งโดย PowerShell และโปรแกรมทดสอบ ทั้งในฐานะผู้ใช้และในฐานะ SYSTEM
  คำขอขณะที่ตำแหน่งที่ตั้งถูกปิด และการตั้งค่า 14 รายการที่ตรวจสอบเทียบกับคีย์ `ConsentStore` ของรีจิสทรี
  แถวเหล่านี้ถูกสร้างขึ้นใหม่ตามนิยามตารางของ VM และทั้งหมดอยู่ในไฟล์ `-wal` เหมือนบน VM
- ฐานข้อมูลสังเคราะห์ ได้แก่ ทุกตาราง แอปแบบแพ็กเกจ การอ้างอิงที่ชี้ไปยังค่าที่ไม่มีอยู่ การใช้งานที่ถูกบล็อก
  การใช้งานของบริการ แถวที่ถูกลบและแถวที่ยังไม่ได้ commit สคีมารุ่นเก่า (1537) และไฟล์ที่เสียหาย
  ไฟล์ที่หายไป และไฟล์ชนิดอื่น
- ฐานข้อมูลทดสอบของ dissect.target (การใช้งานของ Edge และ Sound Recorder) ซึ่งใช้ในเครื่องเท่านั้น
  โดยค่าตรงกับการทดสอบของ dissect.target

ผลลัพธ์ได้รับการเปรียบเทียบกับการอ่านอย่างอิสระด้วยโมดูล `sqlite3` ของ Python ดู
[การตรวจสอบความถูกต้องของพาร์เซอร์](../resources/validation.md#capability-access-manager)

## รายละเอียดเพิ่มเติม { #further-details }

- [Microsoft — Policy CSP: Privacy (การตั้งค่าการเข้าถึงของแอปแยกตามความสามารถ)](https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-privacy)
- [SQLite — Write-Ahead Logging](https://www.sqlite.org/wal.html)
- [dissect.target — ปลั๊กอิน Capability Access Manager](https://github.com/fox-it/dissect.target/blob/main/dissect/target/plugins/os/windows/cam.py)
