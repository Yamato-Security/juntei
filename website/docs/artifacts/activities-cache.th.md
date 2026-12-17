# ไทม์ไลน์ของ Windows (ActivitiesCache.db) { #windows-timeline-activitiescachedb }

## สิ่งที่ฐานข้อมูลบันทึกไว้ { #what-the-database-records }

Windows 10 เวอร์ชัน 1803 เพิ่ม Timeline (ไทม์ไลน์) ซึ่งเป็นประวัติกิจกรรมที่ Task View
แสดงไว้ใต้หน้าต่างที่เปิดอยู่ บริการผู้ใช้ Connected Devices Platform (`CDPUserSvc`) บันทึก "กิจกรรม"
(activity) ไว้ในฐานข้อมูล SQLite ชื่อ `ActivitiesCache.db`
โดยมีหนึ่งไฟล์ต่อหนึ่งบัญชีที่ลงชื่อเข้าใช้คอมพิวเตอร์ ได้แก่

- แอปพลิเคชัน ไฟล์ หรือหน้าเว็บที่เปิด (`ActivityType` 5, `Open`) พร้อมพาธและ URI
  ของเนื้อหาของเอกสารเมื่อแอปพลิเคชันรายงานข้อมูลเหล่านั้น
- แอปพลิเคชันที่กำลังใช้งานอยู่เบื้องหน้า (`ActivityType` 6, `AppInUse`) พร้อมเวลาเริ่มต้น เวลาสิ้นสุด
  และจำนวนวินาทีที่ผู้ใช้ใช้งานแอปนั้นจริง
- การคัดลอกหรือการวาง (`ActivityType` 16, `CopyPaste`) และเมื่อใช้คลิปบอร์ดบนคลาวด์
  จะมีตัวข้อความที่คัดลอกด้วย (`ActivityType` 10, `Clipboard`)
- การตั้งค่า Windows ที่เก็บไว้ในฐานข้อมูลนี้ (`ActivityType` 11, `Settings`) เช่น แสงกลางคืน (night
  light) ปากกา และ Quick Settings ในรูปเพย์โหลดแบบไบนารี

ตาราง `Activity` เก็บกิจกรรม ส่วน `ActivityOperation`
เก็บการเปลี่ยนแปลงที่อยู่ในคิวเพื่อรออัปโหลดไปยังคลาวด์ของบัญชี โดยมีหนึ่งแถวต่อการเพิ่ม การปรับปรุง
หรือการลบที่อยู่ในคิวแต่ละรายการ และ `Activity_PackageId`
แสดงรายการชื่อแอปพลิเคชันที่ใช้ค้นหากิจกรรมแต่ละรายการได้

เมื่อเปิดตัวเลือก "Send my activity history to Microsoft" (ส่งประวัติกิจกรรมของฉันไปยัง Microsoft)
กิจกรรมจะถูกอัปโหลด และกิจกรรมจากอุปกรณ์อื่นของบัญชีจะถูกดึงลงมาเก็บในฐานข้อมูลนี้ Microsoft
หยุดอัปโหลดกิจกรรมใหม่สำหรับบัญชี Microsoft ในเดือนกรกฎาคม 2021
ส่วนบัญชีที่ทำงานและโรงเรียนยังคงซิงโครไนซ์ต่อไป Windows 11 ไม่มีมุมมอง Timeline และการอัปเดตเดือนมกราคม
2024 (KB5034204) ได้นำตัวเลือกการส่งประวัติกิจกรรมออกจาก Windows 11 22H2 และ 23H2 แต่ Windows 11
ยังคงเขียนฐานข้อมูลนี้ โดยมีระเบียนน้อยกว่าและมีอายุสั้นกว่า

<span class="evidence-strength">ข้อสรุปที่ดีที่สุด:</span> ประวัติกิจกรรมของบัญชีได้บันทึกกิจกรรมนั้นไว้
พร้อมแอปพลิเคชัน เอกสาร และเวลาที่บันทึกไว้
กิจกรรมที่ซิงโครไนซ์มาจากอุปกรณ์อื่นของบัญชีเดียวกันก็อยู่ในฐานข้อมูลด้วย
การมีอยู่ของกิจกรรมเพียงอย่างเดียวจึงไม่ได้แสดงว่ามีสิ่งใดทำงานบนคอมพิวเตอร์ที่เป็นที่มาของฐานข้อมูล

## ตำแหน่งและการเก็บรวบรวม { #location-and-collection }

```text
C:\Users\<user>\AppData\Local\ConnectedDevicesPlatform\<account folder>\ActivitiesCache.db
C:\Users\<user>\AppData\Local\ConnectedDevicesPlatform\<account folder>\ActivitiesCache.db-wal
C:\Users\<user>\AppData\Local\ConnectedDevicesPlatform\<account folder>\ActivitiesCache.db-shm
```

ชื่อโฟลเดอร์บัญชีบอกว่าเป็นบัญชีใด ได้แก่ `L.<name>` สำหรับบัญชีภายในเครื่อง, `AAD.<identifier>`
สำหรับบัญชีที่ทำงานหรือโรงเรียน (Microsoft Entra ID) และตัวระบุสำหรับบัญชี Microsoft
โปรไฟล์หนึ่งอาจมีหลายโฟลเดอร์บัญชี

ฐานข้อมูลอยู่ในโหมด write-ahead log (WAL) ของ SQLite
และบริการจะเปิดฐานข้อมูลค้างไว้ขณะที่ผู้ใช้ลงชื่อเข้าใช้อยู่ การเปลี่ยนแปลงล่าสุดจะอยู่ใน
`ActivitiesCache.db-wal` เท่านั้นจนกว่า SQLite จะคัดลอกลงในไฟล์ฐานข้อมูล และบน Windows 11
ตัวไฟล์ฐานข้อมูลเองอาจเป็นเพจว่างเพียงเพจเดียว โดยทุกตารางอยู่ในไฟล์ `-wal` ให้เก็บรวบรวมไฟล์ `-wal`
ที่อยู่ข้างฐานข้อมูลเสมอ ส่วนไฟล์ `-shm` เป็นเพียงดัชนีของล็อกและไม่จำเป็นต่อการอ่านล็อก
อินพุตแบบไดเรกทอรีและ `auto-parse` จะอ่าน `ActivitiesCache.db` ทุกไฟล์ไม่ว่าจะอยู่ลึกเพียงใด
พร้อมไฟล์ที่อยู่ข้างกัน ใช้ `-f` สำหรับฐานข้อมูลเดียว

## ข้อควรระวังสำหรับนักวิเคราะห์ { #analyst-cautions }

- กิจกรรมที่ซิงโครไนซ์อาจมาจากอุปกรณ์อื่นของบัญชี `PlatformDeviceID` ระบุอุปกรณ์ที่บันทึกกิจกรรม
  บนคอมพิวเตอร์ที่ไม่เคยซิงโครไนซ์ ทุกกิจกรรมจะมีค่าเดียวกัน เวลา `CreatedInCloud`
  ที่มีค่าหมายความว่าระเบียนนั้นผ่านคลาวด์ของบัญชีมาแล้ว `IsLocalOnly` เป็น 1
  หมายถึงกิจกรรมที่เก็บไว้บนอุปกรณ์นี้และไม่เคยถูกอัปโหลด
- `StartTime` ของกิจกรรม `Open` คือเวลาที่แอปพลิเคชันรายงานกิจกรรม ซึ่งมักเป็นเวลาที่เปิดไฟล์หรือหน้าเว็บ
  `EndTime` ของกิจกรรม `AppInUse` เป็นจุดปิดช่วงเวลาที่แอปอยู่เบื้องหน้า ซึ่งอาจรวมช่วงหยุดสั้น ๆ ไว้ด้วย
  (`MergedGap` ในเพย์โหลด ซึ่งเป็น 600 วินาทีในตัวอย่าง) `ActiveDurationSeconds`
  นับวินาทีที่ผู้ใช้ใช้งานจริงในช่วงนั้น และอาจสั้นกว่า `EndTime` ลบ `StartTime`
- `LastModifiedTime` และ `LastModifiedOnClient` คือเวลาที่ระเบียนถูกเปลี่ยนแปลงครั้งล่าสุดโดยบริการ
  และบนอุปกรณ์ที่บันทึกระเบียนนั้น ตามลำดับ กิจกรรมการใช้งานแอปจะถูกปรับปรุงตลอดช่วงที่ยังดำเนินอยู่
  ค่าเหล่านี้จึงใกล้กับเวลาสิ้นสุดของกิจกรรม ไม่ใช่เวลาเริ่มต้น
- `ExpirationTime` คือเวลาที่ Windows จะลบระเบียน ซึ่งมักอยู่ในอนาคตเมื่อเทียบกับเวลาอื่น ได้แก่ 30
  วันหลังกิจกรรมสำหรับไฟล์ที่เปิดและแอปพลิเคชันที่ใช้งาน 7 วันสำหรับการคัดลอกและการวาง
  และหลายปีสำหรับการตั้งค่าในตัวอย่าง ระเบียนที่หมดอายุจะถูกลบ
  ไฟล์ที่เปิดและแอปพลิเคชันที่ใช้งานจึงครอบคลุมเพียงราว 30 วันล่าสุด
- เชลล์บันทึกทุกโปรแกรมที่เริ่มทำงานและที่กำลังใช้งาน
  แต่ไฟล์และหน้าเว็บที่เปิดจะปรากฏเฉพาะสำหรับแอปพลิเคชันที่รายงานข้อมูลเหล่านั้น เช่น Notepad, Office และ
  Edge รุ่นเก่า
- กิจกรรม `Clipboard` เก็บข้อความที่คัดลอก ซึ่งอาจเป็นรหัสผ่านหรือข้อมูลอ่อนไหวอื่น
- `App` คือตัวระบุแอปพลิเคชันตามที่บันทึกไว้ พาธที่ขึ้นต้นด้วย GUID ของ known folder
  (`{1AC14E77-…}\notepad.exe`) จะถูกแปลงใน `AppPath` เป็นตำแหน่งเริ่มต้นของโฟลเดอร์นั้น
  (`%windir%\system32\notepad.exe`) แต่โฟลเดอร์จริงอาจแตกต่างออกไป
- `ActivityStatus` เป็น 3 และ `OperationType` 3 (`Deleted`) ที่ยังรอดำเนินการ
  บ่งบอกการลบที่ยังไม่เสร็จสมบูรณ์
- ไฟล์ `-wal` เก็บเพจเวอร์ชันเก่าไว้ แถว `Activity` และ `ActivityOperation`
  ที่ถูกลบซึ่งยังหลงเหลืออยู่ในไฟล์นั้นหรือในพื้นที่ว่างจะถูกกู้คืนพร้อม `Status` เป็น `Deleted`
  ระดับความเชื่อมั่น และตำแหน่งที่พบ ส่วนเวอร์ชันก่อนหน้าของกิจกรรมที่ยังอยู่ในตาราง (เช่น
  ช่วงการใช้งานก่อนที่จะยาวขึ้น) จะไม่ถูกเขียนออกมา ระดับความเชื่อมั่นของการกู้คืนมักเป็น `Low`
  เพราะคอลัมน์ GUID เก็บข้อมูลเป็นไบต์ ซึ่ง SQLite ไม่ได้คาดหวังในคอลัมน์ที่ประกาศชนิดเป็น `GUID`

## วิเคราะห์ด้วย Juntei { #parse-with-juntei }

```text
Usage: juntei parse-sqlite activities-cache <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Directory to search recursively for Windows Timeline databases
                         (ActivitiesCache.db)
  -f, --file <FILE>      File path to one ActivitiesCache.db (its -wal file next to it is read too)

Output:
  -o, --output <FILE>       Save every record to this file
  -t, --output-type <TYPE>  csv (default), json or jsonl
  -C, --clobber             Overwrite the output file when saving
```

```bash
juntei parse-sqlite activities-cache -d Users -o timeline-activities.csv
juntei parse-sqlite activities-cache -f ActivitiesCache.db -t jsonl \
  | jq 'select(.ActivityTypeName == "Open") | {StartTime, App, DisplayText, Description}'
```

CSV เป็นรูปแบบไฟล์เริ่มต้น เมื่อใช้ `-t csv`, `-t json` หรือ `-t jsonl` โดยไม่มี `-o` จะเขียนระเบียนไปยัง
stdout หากไม่มีทั้งสองตัวเลือกจะแสดงเพียงสรุป เพิ่ม `-C` เพื่อเขียนทับเอาต์พุตที่มีอยู่
เอาต์พุตจะไม่ถูกเขียนทับฐานข้อมูล หรือไฟล์ `-wal` หรือ `-shm` ของฐานข้อมูลนั้นเลย แม้จะใช้ `-C`

Juntei อ่านฐานข้อมูลโดยไม่พึ่ง SQLite และไม่แก้ไขฐานข้อมูล โดยนำเฟรมที่ commit แล้วในไฟล์ `-wal`
มาใช้แบบเดียวกับที่ SQLite ทำ Juntei เขียนหนึ่งระเบียนต่อแถว `Activity` และต่อแถว `ActivityOperation`
แต่ละแถว พร้อมแถว `Activity_PackageId` ของกิจกรรมเดียวกัน แล้วตามด้วยแถวที่ถูกลบซึ่งกู้คืนได้
ตารางและคอลัมน์ถูกค้นหาจากชื่อ จึงอ่านได้ทั้งสคีมาของ Windows 10 รุ่นเก่าที่มีคอลัมน์น้อยกว่า
และสคีมารุ่นใหม่ที่มีคอลัมน์มากกว่า ส่วนคอลัมน์ที่ Juntei ไม่ได้ตีความจะเก็บค่าไว้ใน `OtherColumns`

สรุปจะนับฐานข้อมูล (และจำนวนฐานข้อมูลที่นำไฟล์ `-wal` มาใช้) บัญชี กิจกรรม
การดำเนินการที่รออยู่และแถวที่ถูกลบซึ่งกู้คืนได้ กิจกรรมแยกตามชนิด กิจกรรมที่เก็บเฉพาะในเครื่อง
กิจกรรมที่สร้างบนคลาวด์ ตัวระบุอุปกรณ์ ช่วงของเวลาเริ่มต้น ระเบียนที่ไม่มีเวลาใดเลย และปัญหา
ฐานข้อมูลที่ไฟล์ `-wal` หายไป อ่านไม่ได้ หรือเสียหาย จะถูกรายงานและอ่านเท่าที่ทำได้ ไฟล์ชื่อ
`ActivitiesCache.db` ที่ไม่ใช่ฐานข้อมูล Timeline จะถูกรายงานและข้ามไป ฐานข้อมูลอื่นยังคงถูกอ่านตามปกติ

## ฟิลด์เอาต์พุต { #output-fields }

| ฟิลด์ | การตีความ |
|---|---|
| `SourceFile` | ฐานข้อมูลที่อ่าน เป็นพาธสัมพัทธ์จากไดเรกทอรีอินพุต หรือชื่อไฟล์เมื่อใช้ `-f` |
| `User`, `UserSource` | ผู้ใช้ ได้แก่ โฟลเดอร์โปรไฟล์ในพาธของฐานข้อมูล (`ProfilePath`) หรือหากไม่มี จะใช้ชื่อในโฟลเดอร์บัญชี `L.<name>` (`AccountFolder`) |
| `AccountFolder` | โฟลเดอร์ใน `ConnectedDevicesPlatform` ที่เก็บฐานข้อมูล ได้แก่ `L.<name>`, `AAD.<identifier>` หรือตัวระบุบัญชี Microsoft |
| `RecordType` | `Activity` หรือ `ActivityOperation` (การเปลี่ยนแปลงที่อยู่ในคิวรออัปโหลด) |
| `Status` | `Live` คือแถวที่ยังอยู่ ส่วน `Deleted` คือแถวที่กู้คืนหลังถูกลบ `Uncommitted` มาจากธุรกรรมที่ยังไม่คอมมิต และ `InvalidWAL` มาจากเฟรมบันทึกที่ไม่ถูกต้อง ทั้งสองประเภทยังคงอยู่ในผลส่งออก แต่ไม่นับเป็นแถวที่ถูกลบและไม่รวมใน `super-timeline` |
| `StartTime`, `EndTime` | เวลาที่กิจกรรมเริ่มต้นและสิ้นสุด (UTC) `EndTime` ว่างเปล่าเมื่อไม่ได้ตั้งค่า |
| `ActiveDurationSeconds` | `activeDurationSeconds` ในเพย์โหลด คือจำนวนวินาทีที่ผู้ใช้ใช้งานจริงในแอปพลิเคชันที่กำลังใช้งาน |
| `ActivityType`, `ActivityTypeName` | หมายเลขชนิด และชื่อหากทราบ ได้แก่ 5 `Open`, 6 `AppInUse`, 10 `Clipboard`, 11 `Settings`, 16 `CopyPaste` หมายเลขอื่นไม่มีชื่อ |
| `App`, `AppPlatform` | แอปพลิเคชันจาก `AppId` คือรายการแรกที่ไม่ว่างตามแพลตฟอร์ม (`packageId`, `x_exe_path`, `windows_win32`, `windows_universal`, `alternateId` แล้วจึงเป็นแพลตฟอร์มอื่น) และแพลตฟอร์มนั้น |
| `AppPath` | `App` ที่แปลง GUID ของ known folder ที่ขึ้นต้นเป็นพาธเริ่มต้นของโฟลเดอร์ พาธเต็มคงไว้ตามเดิม และว่างเปล่าสำหรับชื่อแอปพลิเคชัน เช่น `Microsoft.Windows.Explorer` |
| `AppDisplayName`, `DisplayText`, `Description`, `ContentURI` | `appDisplayName`, `displayText`, `description` (มักเป็นพาธของเอกสาร) และ `contentUri` ในเพย์โหลด (ไฟล์หรือหน้าเว็บ พร้อมตัวระบุวอลุ่มและออบเจ็กต์สำหรับไฟล์) |
| `PayloadType`, `UserTimezone` | `type` ในเพย์โหลด (`UserEngaged` สำหรับแอปพลิเคชันที่กำลังใช้งาน) และ `userTimezone` ซึ่งเป็นการตั้งค่าเขตเวลา ณ เวลาที่บันทึก |
| `ClipboardText` | ข้อความของ `ClipboardPayload` ที่ถอดรหัสจาก base64 |
| `Group`, `Tag` | `Group` (`Copy` หรือ `Paste` สำหรับการคัดลอกหรือการวาง) และ `Tag` ตามที่จัดเก็บไว้ |
| `ActivityStatus`, `ActivityStatusName` | 1 `Active`, 2 `Updated`, 3 `Deleted`, 4 `Ignored` |
| `OperationType`, `OperationTypeName` | สำหรับการดำเนินการที่รออยู่ โดยใช้ชื่อชุดเดียวกัน บอกว่าการอัปโหลดจะทำอะไร |
| `OperationOrder` | ลำดับของการดำเนินการที่รออยู่ในคิวอัปโหลด SQLite จะนำหมายเลขกลับมาใช้ใหม่เมื่อคิวว่าง |
| `IsLocalOnly` | 1 สำหรับกิจกรรมที่เก็บไว้บนอุปกรณ์นี้เท่านั้น |
| `CreatedInCloud` | เวลาที่บริการคลาวด์สร้างระเบียน (UTC) ว่างเปล่าสำหรับระเบียนที่ไม่เคยผ่านคลาวด์ |
| `PlatformDeviceID` | ตัวระบุของอุปกรณ์ที่บันทึกกิจกรรม |
| `LastModifiedTime` | เวลาที่บริการเปลี่ยนแปลงระเบียนครั้งล่าสุด (UTC) |
| `LastModifiedOnClient`, `OriginalLastModifiedOnClient` | เวลาที่ระเบียนถูกเปลี่ยนแปลงครั้งล่าสุดบนอุปกรณ์ที่บันทึก และเวลาแบบเดียวกันก่อนหน้านั้นที่เก็บไว้คู่กัน (UTC) |
| `ExpirationTime`, `LocalExpirationTime` | เวลาที่ Windows จะลบระเบียนจากทุกที่ และจากอุปกรณ์นี้เท่านั้น (UTC) |
| `CreatedTime`, `OperationExpirationTime` | เวลาที่การดำเนินการที่รออยู่ถูกจัดเข้าคิว และเวลาที่หมดอายุ (UTC) |
| `ID` | ตัวระบุของกิจกรรม เป็น GUID ที่อ่านตามที่ Windows จัดเก็บ (สามกลุ่มแรกเป็น little-endian) เครื่องมือที่พิมพ์ไบต์ตามลำดับในไฟล์จะแสดงกลุ่มเหล่านั้นกลับด้าน |
| `ParentActivityID` | กิจกรรมที่กิจกรรมนี้สังกัดอยู่ เช่น ช่วงการใช้งานของการคัดลอก ว่างเปล่าเมื่อไม่มี |
| `AppActivityID`, `GroupAppActivityID`, `MatchID`, `EnterpriseID` | ตัวระบุที่แอปพลิเคชันหรือบริการกำหนดให้กิจกรรม ตามที่จัดเก็บไว้ |
| `PackageID-Hash` | `PackageIdHash` ซึ่งเป็นแฮชของตัวตนแอปพลิเคชัน |
| `Priority`, `ETag`, `UserActionState`, `IsRead` | ตามที่จัดเก็บไว้ `ETag` เพิ่มขึ้นทุกครั้งที่มีการเปลี่ยนแปลงในฐานข้อมูล ช่วงที่ขาดหายแสดงว่ามีแถวที่ถูกเปลี่ยนแปลงหรือลบไปหลังจากนั้น |
| `AppID` | JSON ของ `AppId` ตามที่จัดเก็บไว้ |
| `PackageIDs` | แถว `Activity_PackageId` ของกิจกรรม ในรูป `platform: name` ที่เชื่อมด้วย ` \| ` ใน CSV |
| `Payload`, `ClipboardPayload`, `OriginalPayload` | เพย์โหลดตามที่จัดเก็บไว้ (JSON หรือข้อความ base64 ของกิจกรรมการตั้งค่า) |
| `OtherColumns` | คอลัมน์ของแถวที่ไม่ได้ตีความ พร้อมค่า (เช่น `DdsDeviceId`, `CorrelationVector`, `ThrottleReleaseTime`) |
| `Confidence`, `RecoveredFrom`, `LostColumns` | สำหรับแถวที่กู้คืน ได้แก่ ระดับความเชื่อมั่นว่าตรงกับตารางของตน ตำแหน่งที่พบเรคคอร์ด (เพจ ออฟเซ็ต พื้นที่ว่าง หรือเฟรม `-wal` ที่เก่ากว่า) และคอลัมน์ที่ค่าสูญหาย |
| `Problems` | ค่าที่ถอดรหัสไม่ได้ เวลาที่ไม่ใช่เวลา และความเสียหาย ห้ามซ่อนไว้ |

เวลาถูกเขียนตามที่จัดเก็บไว้ คือวินาทีแบบ Unix ใน UTC ค่าศูนย์หมายถึงไม่ได้ตั้งค่าและทำให้ฟิลด์ว่างเปล่า
ค่าที่ไม่ใช่เวลา (ติดลบ หรือมากเกินกว่าจะเป็นวินาที) จะไม่ถูกใส่ในฟิลด์และจะถูกระบุใน `Problems`

JSON และ JSONL มีฟิลด์เดียวกันในลำดับเดียวกันโดยค่ามีชนิดข้อมูล ตัวเลขยังคงเป็นตัวเลข และค่าที่ขาดหายเป็น
`null` ส่วน `PackageIDs` เป็นรายการของออบเจ็กต์ที่มี `Platform`, `PackageName` และ `ExpirationTime`,
`OtherColumns` เป็นออบเจ็กต์ และ `LostColumns` เป็นรายการ

## พฤติกรรมในไทม์ไลน์ { #timeline-behavior }

`auto-parse` บันทึกระเบียนเป็น `ProcessExecution/ActivitiesCache.csv` (หรือ `.json`/`.jsonl`)
และเพิ่มลงในไทม์ไลน์แบบรวม `-j` ส่วน `super-timeline` สร้างหนึ่งเหตุการณ์ต่อเวลาที่มีค่าแต่ละรายการ:

| ฟิลด์ | เหตุการณ์ |
|---|---|
| `StartTime` | `Windows Timeline activity start (<type>)` |
| `EndTime` | `Windows Timeline activity end (<type>)` |
| `LastModifiedTime` | `Windows Timeline activity last modified` |
| `LastModifiedOnClient` | `Windows Timeline activity last modified on the client device` |
| `OriginalLastModifiedOnClient` | `Windows Timeline activity originally last modified on the client device` |
| `CreatedInCloud` | `Windows Timeline activity created in the cloud` |
| `ExpirationTime`, `LocalExpirationTime` | `Windows Timeline activity expiration (scheduled removal)`, `… local expiration (scheduled removal)` |
| `CreatedTime` | `Windows Timeline pending operation created` |
| `OperationExpirationTime` | `Windows Timeline pending operation expiration (scheduled removal)` |

`<type>` คือชื่อชนิดหรือ `type <number>` เวลาของกิจกรรมในการดำเนินการที่รออยู่จะมีป้ายกำกับเป็น
`Windows Timeline pending operation: activity start (<type>)` เป็นต้น เวลาเริ่มต้นและสิ้นสุดเป็น
`recorded_activity` เวลาแก้ไขและเวลาบนคลาวด์เป็น `activity_metadata` และเวลาหมดอายุเป็น
`configuration_metadata` ซึ่งเป็นเวลาที่กำหนดไว้ล่วงหน้าและไม่ได้อธิบายสิ่งใดที่เกิดขึ้นแล้ว
พาธของเหตุการณ์คือ URI ของเนื้อหา หากไม่มีจะใช้แอปพลิเคชัน
ระเบียนที่ไม่มีเวลาใดเลยจะยังอยู่ในเอาต์พุตที่วิเคราะห์แล้ว และนับเป็นระเบียนที่ไม่มีเวลา

## กลยุทธ์การตรวจสอบ { #investigation-strategy }

1. ตรวจสอบ `AccountFolder` และ `PlatformDeviceID` ก่อน นับจำนวนตัวระบุอุปกรณ์
   แล้วแยกกิจกรรมของอุปกรณ์อื่นและกิจกรรมที่มี `CreatedInCloud` ออกไปก่อน
   จากนั้นจึงอ่านส่วนที่เหลือเป็นกิจกรรมบนคอมพิวเตอร์เครื่องนี้
2. กรอง `ActivityTypeName` ให้เป็น `Open` แล้วอ่าน `Description` และ `ContentURI` เพื่อดูไฟล์ที่เปิด
   พร้อมแอปพลิเคชันใน `App` หรือ `AppPath`
3. ใช้ช่วง `AppInUse`, `ActiveDurationSeconds` และ `EndTime`
   ของช่วงนั้นเพื่อดูว่าโปรแกรมถูกใช้งานนานเท่าใด แล้วจับคู่ `ParentActivityID` ของกิจกรรม `CopyPaste`
   กับช่วงที่กิจกรรมนั้นสังกัดอยู่
4. ดูแถวที่มี `Status` เป็น `Deleted` และแถวที่มี `ActivityStatusName` เป็น `Deleted`
   ซึ่งเป็นกิจกรรมที่ถูกลบออกจาก Timeline หรือถูกลบโดยบริการ
5. ยืนยันด้วย [Prefetch](prefetch.md), [UserAssist](userassist.md), [Jump Lists](jump-lists.md),
   [LNK](lnk.md) และ `$MFT` ตัวระบุวอลุ่มและออบเจ็กต์ใน URI
   ของเนื้อหาสามารถเปรียบเทียบกับตัวระบุออบเจ็กต์ที่ไฟล์ LNK บันทึกไว้ได้

## เวอร์ชันที่ทดสอบ { #tested-versions }

การทดสอบใช้ฐานข้อมูลสาธารณะของ DFIR Artifact Museum โดยมีผลลัพธ์ที่อ่านอย่างอิสระด้วยโมดูล `sqlite3` ของ
Python, dissect.database และ Plaso:

- Windows 10 (สคีมาเวอร์ชัน 29) ที่ข้อมูลทั้งหมดอยู่ในไฟล์ฐานข้อมูล และ Windows 10 (สคีมาเวอร์ชัน 28)
  ที่กิจกรรมส่วนใหญ่อยู่ในไฟล์ `-wal`
- Windows 11 (สคีมาเวอร์ชัน 29) ซึ่งไฟล์ฐานข้อมูลเป็นเพจว่างและทุกตารางอยู่ในไฟล์ `-wal`
- ฐานข้อมูลสังเคราะห์ ได้แก่ สคีมาของ Windows 10 1803 การดำเนินการที่รออยู่ ข้อความในคลิปบอร์ด
  กิจกรรมและการดำเนินการที่ถูกลบ คอลัมน์และชนิดที่ไม่รู้จัก และไฟล์ที่เสียหาย ไฟล์ที่หายไป
  และไฟล์ชนิดอื่น

## รายละเอียดเพิ่มเติม { #further-details }

- [Microsoft — ประวัติกิจกรรมของ Windows และความเป็นส่วนตัวของคุณ](https://support.microsoft.com/en-us/windows/windows-activity-history-and-your-privacy-2b279964-44ec-8c2f-e0c2-6779b07d2cbd)
- [Microsoft — KNOWNFOLDERID](https://learn.microsoft.com/en-us/windows/win32/shell/knownfolderid)
- [SQLite — Write-Ahead Logging](https://www.sqlite.org/wal.html)
- [Plaso — พาร์เซอร์ Windows Timeline](https://github.com/log2timeline/plaso/blob/main/plaso/parsers/sqlite_plugins/windows_timeline.py)
- [Velociraptor — นิยาม ActivitiesCache ของ SQLiteHunter](https://github.com/Velocidex/SQLiteHunter/blob/master/definitions/Windows_ActivitiesCache.yaml)
- [artifacts-kb — ฐานข้อมูล ActivitiesCache](https://artifacts-kb.readthedocs.io/en/latest/sources/windows/ActivitiesCacheDatabase.html)
- [Salt4n6 — อาร์ติแฟกต์ทางนิติวิทยาศาสตร์ของ Timeline ใน Windows 10](https://salt4n6.com/2018/05/03/windows-10-timeline-forensic-artefacts/)
- [kacos2000 — WindowsTimeline](https://github.com/kacos2000/WindowsTimeline)
