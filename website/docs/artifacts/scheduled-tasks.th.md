# ไฟล์งานตามกำหนดเวลา { #scheduled-task-files }

## สิ่งที่ไฟล์บันทึกไว้ { #what-the-files-record }

Task Scheduler 2.0 (Windows Vista ขึ้นไป) เก็บงาน (task) ที่ลงทะเบียนไว้ทุกงานเป็นไฟล์ XML ใต้
`C:\Windows\System32\Tasks` ไฟล์ใช้ชื่องานและไม่มีนามสกุล และอยู่ในโฟลเดอร์ที่ตรงกับโฟลเดอร์ของงานเอง เช่น
งาน `\Microsoft\Windows\Defrag\ScheduledDefrag` คือไฟล์
`Tasks\Microsoft\Windows\Defrag\ScheduledDefrag` ไฟล์เข้ารหัสเป็น UTF-16LE พร้อม byte order mark
`schtasks /query /xml` และคอนโซล Task Scheduler ส่งออก XML แบบเดียวกันนี้

แต่ละไฟล์เป็นไปตามสคีมาของ Task Scheduler ของ Microsoft:

- **`RegistrationInfo`**: URI ของงาน (ชื่องาน) ผู้สร้าง (author) คำอธิบาย วันที่ลงทะเบียน แหล่งที่มา เวอร์ชัน
  เอกสารประกอบ และ security descriptor
- **`Triggers`**: เวลาที่งานเริ่มทำงาน ได้แก่ ณ เวลาที่กำหนด ตามกำหนดการรายวัน รายสัปดาห์ หรือรายเดือน
  เมื่อเริ่มระบบ เมื่อลงชื่อเข้าใช้ เมื่อเครื่องว่าง (idle) เมื่อมีเหตุการณ์ใน event log เมื่องานถูกลงทะเบียน
  เมื่อเซสชันเปลี่ยนสถานะ (เชื่อมต่อ ตัดการเชื่อมต่อ ล็อก หรือปลดล็อก) และในงานในตัวของ Windows 8 ขึ้นไป
  เมื่อสถานะ WNF เปลี่ยน ทริกเกอร์แต่ละรายการอาจมีขอบเวลาเริ่มและขอบเวลาสิ้นสุด
  (start/end boundary คือเวลาที่ทริกเกอร์เริ่มมีผลและเวลาที่หมดอายุ) การทำซ้ำ การหน่วงเวลา และเวลาจำกัด
- **`Principals`**: บัญชีที่งานใช้รัน (ผู้ใช้หรือกลุ่ม) พร้อมประเภทการลงชื่อเข้าใช้ (logon type) และ
  ระดับสิทธิ์ในการรัน (run level)
- **`Settings`**: งานเปิดใช้งานอยู่และถูกซ่อนหรือไม่ เวลาจำกัดของงาน การตั้งค่าเกี่ยวกับเครื่องว่าง เครือข่าย
  พลังงาน และการเริ่มใหม่ และอื่น ๆ
- **`Actions`**: สิ่งที่งานรัน ได้แก่ โปรแกรมพร้อมอาร์กิวเมนต์และไดเรกทอรีทำงาน COM handler (class ID และข้อมูล)
  และในระบบเก่า อีเมลและกล่องข้อความ

<span class="evidence-strength">ข้อสรุปที่ดีที่สุด:</span> มีการลงทะเบียนงานที่มีนิยามนี้ไว้บนคอมพิวเตอร์ กล่าวคือ
action เหล่านี้จะรันด้วยบัญชีนี้เมื่อทริกเกอร์เหล่านี้ทำงาน ไฟล์ไม่ได้แสดงว่างานเคยทำงานหรือไม่ หรือทำงานเมื่อใด

## ตำแหน่งและการเก็บรวบรวม { #location-and-collection }

```text
C:\Windows\System32\Tasks\<folder>\<task name>
```

ให้เก็บรวบรวมโครงสร้าง `Tasks` ทั้งหมด พร้อมไฮฟ์ `SOFTWARE` (คีย์ `TaskCache` ในไฮฟ์นี้เก็บฝั่งรีจิสทรีของทุกงาน
และเวลาที่งานทำงานครั้งล่าสุด) และ event log `Microsoft-Windows-TaskScheduler/Operational` อินพุตแบบไดเรกทอรีและ
`auto-parse` อ่านทุกไฟล์ใต้โฟลเดอร์ `Windows\System32\Tasks` แต่ละแห่ง เมื่อโฟลเดอร์ที่ระบุด้วย `-d` มีชื่อว่า
`Tasks` เอง (โฟลเดอร์ `Tasks` ที่คัดลอกมา) ทุกไฟล์ในโฟลเดอร์นั้นจะถูกอ่าน และชื่องานจะเริ่มต้นจากโฟลเดอร์นั้น
`-f` อ่านไฟล์งานหนึ่งไฟล์หรือไฟล์ XML ที่ส่งออกมาจากตำแหน่งใดก็ได้ หากไฟล์อยู่นอกโฟลเดอร์ `Tasks`
งานจะถูกตั้งชื่อตาม URI

Juntei ยังไม่อ่านไฟล์ `.job` ของ Task Scheduler 1.0 ใน `C:\Windows\Tasks`

## ข้อควรระวังสำหรับนักวิเคราะห์ { #analyst-cautions }

- **วันที่ลงทะเบียนคือค่าที่โปรแกรมที่ลงทะเบียนงานเขียนไว้** `RegistrationInfo/Date` มาจาก XML ไม่ใช่จากระบบไฟล์
  คอนโซลและ `schtasks /create` มักเขียนเวลาที่ลงทะเบียน แต่ตัวติดตั้งหรือเครื่องมือของผู้โจมตีอาจไม่เขียนค่านี้เลย
  หรือเขียนค่าใดก็ได้ และงานในตัวมักมีวันที่เก่า (2005 ถึง 2010) จากช่วงที่ Microsoft เขียนงานเหล่านั้น
- **เวลาส่วนใหญ่ไม่มีออฟเซ็ต** วันที่ลงทะเบียนและขอบเวลาของทริกเกอร์เขียนในรูปแบบวันที่ของ XML
  ค่าที่ไม่มีออฟเซ็ตเป็นเวลาท้องถิ่นของคอมพิวเตอร์ `Z` หมายถึง UTC และบางค่ามีออฟเซ็ต เช่น `-08:00`
  Juntei เก็บทุกค่าไว้ตามที่เขียน และระบุว่าค่านั้นอ้างอิงเขตเวลาใดใน `RegistrationTimeZone`
  และใน `StartBoundaryTimeZone` หรือ `EndBoundaryTimeZone` ของขอบเวลาแต่ละค่า (`Local`, `UTC` หรือออฟเซ็ต)
- **ทริกเกอร์คือกำหนดเวลา ไม่ใช่การทำงาน** ขอบเวลาเริ่มคือเวลาที่ทริกเกอร์เริ่มมีผล
  ซึ่งอาจอยู่ก่อนหรือหลังเวลาที่ลงทะเบียนงานเป็นเวลานาน และไม่ได้แสดงว่างานได้ทำงาน
  เวลาที่ทำงานครั้งล่าสุดและผลลัพธ์อยู่ใน [TaskCache](taskcache.md) ส่วนล็อกของ Task Scheduler บันทึกการทำงานแต่ละครั้ง
  (เหตุการณ์ 100, 102, 200 และ 201)
- **ไฟล์และรีจิสทรีอาจไม่ตรงกัน** Task Scheduler เก็บสำเนาของแต่ละงานไว้ใน `TaskCache` หลังการดัดแปลง
  การลงทะเบียนที่ไม่สมบูรณ์ หรือความเสียหาย งานอาจอยู่ในฝั่งหนึ่งแต่ไม่อยู่ในอีกฝั่ง หรือมี action ต่างกันในแต่ละฝั่ง
  ให้เปรียบเทียบทั้งสองฝั่ง แถว action ของคำสั่งนี้และของ `parse-registry taskcache` มี `TaskName` และ
  `ActionIndex` ที่นับจากศูนย์เหมือนกัน
- **`Hidden` ในที่นี้คือการตั้งค่าของงาน** `Settings/Hidden` ซ่อนงานในคอนโซล เว้นแต่จะเลือก
  "Show Hidden Tasks" งานในตัวจำนวนมากใช้การตั้งค่านี้ ส่วน `Hidden` ของ TaskCache เป็นอีกเรื่องหนึ่ง คือ
  งานที่รายการในรีจิสทรีถูกแก้ไขเพื่อซ่อนงานนั้น
- **ชื่อ ผู้สร้าง และคำอธิบายเป็นข้อความอิสระ** งานในตัวใช้สตริงทรัพยากร เช่น
  `$(@%SystemRoot%\system32\defragsvc.dll,-801)` ทุกคนที่ลงทะเบียนงานสามารถระบุผู้สร้างเป็นอะไรก็ได้
  งานจึงอาจอ้างว่าเป็นของ Microsoft และอยู่ในโฟลเดอร์ `\Microsoft\` ได้
- **URI ที่ไม่ตรงกับพาธของไฟล์** หมายความว่าไฟล์ถูกเปลี่ยนชื่อ หรือถูกคัดลอกเข้ามาภายใต้ชื่ออื่น
  `PathMatchesURI` จะเป็น `false` และสรุปจะแสดงรายการงานเหล่านี้ งานในตัวบางงานมี URI ที่ไม่มีแบ็กสแลชนำหน้า
  ซึ่งไม่นับว่าเป็นความแตกต่าง
- **บัญชีคือบัญชีของ principal** action รันในฐานะ principal ที่ `Context` ของ action ระบุ หรือ principal
  เพียงตัวเดียวเมื่อไม่มี `Context` `User` คือผู้ใช้ของ principal นั้น หรือกลุ่มของ principal เมื่อไม่มีผู้ใช้
  (`UserSource` ระบุว่าเป็นแบบใด) Juntei แปลง SID ที่รู้จักกันทั่วไปเป็นชื่อ เช่น `S-1-5-18`
  (`NT AUTHORITY\SYSTEM`) และ `S-1-5-4` (`INTERACTIVE`) ส่วน SID อื่นคงไว้ตามที่เขียน `LogonType`
  ที่เป็น `Password` หมายความว่ามีการเก็บรหัสผ่านไว้เมื่อลงทะเบียนงาน และ `RunLevel` ที่เป็น
  `HighestAvailable` จะรันงานด้วยสิทธิ์สูงสุดของบัญชี (สำหรับผู้ดูแลระบบคือการรันแบบยกระดับสิทธิ์)
- **action แบบ COM handler รัน DLL** ให้ค้นหา class ID ของ action ในไฮฟ์ `SOFTWARE`
  (`Classes\CLSID\{…}\InprocServer32`) เพื่อดูว่าเป็น DLL ใด
- **action แบบอีเมลและข้อความเป็นของเก่า** Windows 8 ขึ้นไปไม่รองรับ action เหล่านี้แล้ว
  หากพบในงานที่เพิ่งลงทะเบียนไม่นานถือว่าผิดปกติ
- **ความเสียหายไม่ทำให้สิ่งที่อ่านได้หายไป** ไฟล์ที่ถูกตัดหรือมี XML เสียหาย
  จะให้เรคคอร์ดที่มีค่าที่อ่านได้ก่อนถึงจุดที่เสียหาย และ `Problems` จะระบุว่าการอ่านหยุดที่ใด
  element และแอตทริบิวต์ที่ไม่มีในสคีมาจะถูกเก็บไว้ตามที่เขียนใน `UnknownXML`
  ไฟล์ที่ไม่ใช่ XML ของงาน (ไฟล์ว่าง หรือ XML ชนิดอื่น) จะถูกระบุชื่อในเอาต์พุตว่าไม่ได้อ่าน และนับรวมไว้ในสรุป

## วิเคราะห์ด้วย Juntei { #parse-with-juntei }

```text
Usage: juntei parse-file scheduled-tasks <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find Windows\System32\Tasks folders (or read a copied Tasks folder)
  -f, --file <FILE>      Parse one task file or exported task XML

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json or jsonl
  -C, --clobber             Overwrite an existing output
```

```bash
juntei parse-file scheduled-tasks -d evidence/ -o scheduled-tasks.csv
juntei parse-file scheduled-tasks -d evidence/ -t jsonl | jq 'select(.Hidden == true)'
juntei parse-file scheduled-tasks -f exported-task.xml -t json
```

CSV เป็นรูปแบบไฟล์เริ่มต้น เมื่อใช้ `-t csv`, `-t json` หรือ `-t jsonl` โดยไม่มี `-o`
จะเขียนเรคคอร์ดไปยัง stdout หากไม่มีทั้งสองตัวเลือกจะแสดงเพียงสรุป
ได้แก่ งาน (พร้อมจำนวนงานที่ปิดใช้งานและที่ถูกซ่อน) action และทริกเกอร์แยกตามประเภท บัญชีที่งานใช้รัน
งานที่ URI ไม่ตรงกับพาธ และสิ่งที่งานแต่ละงานนอก `\Microsoft\` รัน
เพิ่ม `-C` เพื่อเขียนทับเอาต์พุตที่มีอยู่ เอาต์พุตจะไม่ถูกเขียนทับไฟล์อินพุตใด ๆ เลย แม้จะใช้ `-C`

Juntei เขียน **หนึ่งเรคคอร์ดต่อหนึ่ง action** ทีละงานตามลำดับพาธ งานที่มีสาม action ให้สามเรคคอร์ด
และงานที่ไม่มี action ก็ยังให้หนึ่งเรคคอร์ด แต่ละเรคคอร์ดมีข้อมูลของงานทั้งหมด
การกรองตามคำสั่ง บัญชี หรือการตั้งค่าจึงพบงานได้โดยไม่ต้อง join และแถวจะตรงกับแถวของ TaskCache
ทริกเกอร์อยู่ใน `Triggers` ในรูปประโยค เช่น
`Every 2 weeks on Monday and Friday from 2024-03-04T22:30:00-05:00` หรือ
`At logon of any user, delay 30 seconds` และอยู่ใน `TriggerDetails` แบบครบถ้วน

การอ่านมีขีดจำกัด ไฟล์ที่ใหญ่กว่า 8 MiB จะไม่ถูกอ่าน และแต่ละไฟล์จะถูกอ่านได้ไม่เกิน 65,536 element ลึกไม่เกิน
128 ระดับ ทริกเกอร์ action และ principal อย่างละไม่เกิน 256 รายการ และ element ที่ไม่รู้จักไม่เกิน 256 รายการ
ซึ่งแต่ละรายการยาวไม่เกิน 16,384 อักขระ จะไม่ใช้การประกาศชนิดเอกสาร (document type declaration) และจะไม่ขยาย
entity ใด ๆ เลย

## ฟิลด์เอาต์พุต { #output-fields }

| ฟิลด์ | การตีความ |
|---|---|
| `RegistrationDate` | `RegistrationInfo/Date` ตามที่เขียน ว่างเปล่าเมื่องานไม่มีค่านี้ ไม่ใช่เวลาของระบบไฟล์ และไม่ใช่หลักฐานว่างานถูกสร้างเมื่อใด |
| `RegistrationTimeZone` | เขตเวลาที่วันที่นั้นอ้างอิง ได้แก่ `Local` (ไม่มีออฟเซ็ต เป็นเวลาท้องถิ่นของคอมพิวเตอร์), `UTC` หรือออฟเซ็ต (`+09:00`) ว่างเปล่าเมื่อค่าไม่ใช่วันที่ |
| `TaskName` | พาธของงานใต้โฟลเดอร์ `Tasks` (`\Microsoft\Windows\Defrag\ScheduledDefrag`) หากอยู่นอกโฟลเดอร์ `Tasks` จะเป็น URI ของงาน (หรือชื่อไฟล์เมื่อไม่มี URI) |
| `Enabled`, `Hidden` | `Settings/Enabled` และ `Settings/Hidden` ของงาน โดยใช้ค่าเริ่มต้นของสคีมา (เปิดใช้งาน ไม่ซ่อน) เมื่อไฟล์ไม่ได้ระบุ ว่างเปล่าเมื่อค่าไม่ใช่ true หรือ false |
| `ActionIndex` | ลำดับของ action ในงาน เริ่มจาก 0 ว่างเปล่าสำหรับงานที่ไม่มี action |
| `ActionCount` | จำนวน action ของงาน |
| `ActionType` | `Exec`, `ComHandler`, `SendEmail` หรือ `ShowMessage` (ชื่ออื่นจะพบได้เฉพาะในไฟล์ที่เสียหายหรือถูกสร้างขึ้นเอง และ `Problems` จะรายงานไว้) |
| `Command`, `Args`, `WorkingDirectory` | คำสั่ง อาร์กิวเมนต์ และไดเรกทอรีทำงานของ action แบบโปรแกรม ตามที่เขียน โดยไม่ขยายตัวแปรสภาพแวดล้อม |
| `COM-ClassID` | class ID ของ COM handler |
| `ActionData` | ข้อมูลของ COM handler (XML ตามที่เขียนเมื่อมี element อยู่ข้างใน), `From -> To: Subject` ของอีเมล หรือ `Title: Body` ของข้อความ |
| `User` | บัญชีที่ action ใช้รัน โดยแปลง SID ที่รู้จักกันทั่วไปเป็นชื่อ |
| `UserSource` | `Principal UserId` หรือ `Principal GroupId` |
| `LogonType`, `RunLevel` | ประเภทการลงชื่อเข้าใช้ของ principal (`InteractiveToken`, `Password`, `S4U`, …) และระดับสิทธิ์ในการรัน (`LeastPrivilege` หรือ `HighestAvailable`) |
| `Triggers` | ทริกเกอร์ทั้งหมดในรูปคำอธิบาย ตามลำดับในไฟล์ ขอบเวลาที่ไม่มีออฟเซ็ตจะมีเครื่องหมาย `(local time)` |
| `Author`, `Description`, `URI` | รายละเอียดการลงทะเบียนตามที่เขียน |
| `PathMatchesURI` | URI ตรงกับพาธของงานหรือไม่ (ไม่สนใจแบ็กสแลชนำหน้าและตัวพิมพ์ใหญ่เล็ก) ว่างเปล่าเมื่อใช้ `-f` นอกโฟลเดอร์ `Tasks` หรือเมื่อไม่มี URI |
| `TaskSource`, `TaskVersion`, `Documentation` | `RegistrationInfo/Source`, `Version` และ `Documentation` |
| `SecurityDescriptor` | `RegistrationInfo/SecurityDescriptor` ซึ่งเป็นสตริง SDDL ตามที่เขียน |
| `Context` | ID ของ principal ที่ `Context` ของ action ระบุ |
| `UserID`, `GroupID` | `UserId` และ `GroupId` ของ principal นั้นตามที่เขียน |
| `Settings` | การตั้งค่าทุกรายการตามที่เขียน (`"true"`, `"PT72H"`) โดยการตั้งค่าที่ซ้อนกัน (`IdleSettings`, `NetworkSettings`, `RestartOnFailure`, `MaintenanceSettings`) เป็นออบเจกต์ |
| `TriggerDetails` | หนึ่งออบเจกต์ต่อทริกเกอร์ ได้แก่ `Type`, `ID` และทุกค่าตามที่เขียน, `StartBoundaryTimeZone` และ `EndBoundaryTimeZone`, กำหนดการ การทำซ้ำ และ `Subscription` กับ `ValueQueries` ของทริกเกอร์แบบเหตุการณ์ `UserID` จะมาพร้อมชื่อใน `User` |
| `PrincipalDetails` | หนึ่งออบเจกต์ต่อ principal พร้อมทุกค่าและชื่อใน `User` หรือ `Group` |
| `ActionDetails` | ทุกค่าของ action ในเรคคอร์ดนี้ (รวมถึง `HeaderFields` และ `Attachments` ของอีเมล) |
| `TaskData` | element `Data` ของงานเอง |
| `UnknownXML` | element และแอตทริบิวต์ที่ไม่มีในสคีมา หรืออยู่ใน namespace อื่น ตามที่เขียน พร้อมตำแหน่งที่พบ (`Task/Settings: <Shiny>true</Shiny>`) |
| `Format`, `FormatVersion` | `XML` และแอตทริบิวต์ `version` ของ `<Task>` ซึ่งเป็นเวอร์ชันสคีมาที่ใช้บันทึกงาน |
| `SourceFile` | ไฟล์งาน เป็นพาธสัมพัทธ์จากไดเรกทอรีอินพุต (หรือชื่อไฟล์เมื่อใช้ `-f`) |
| `Problems` | ข้อผิดพลาดของ XML และจุดที่การอ่านหยุด ค่าที่ไม่ใช่วันที่หรือค่าบูลีน คำสั่งหรือ class ID ที่ขาดหาย `Context` ที่ไม่ตรงกับ principal ใดเลย การมี principal มากกว่าหนึ่งตัว และข้อความที่ไม่ใช่ UTF-16 หรือ UTF-8 ที่ถูกต้อง ห้ามซ่อนไว้ |

ใน CSV รายการข้อความจะถูกรวมโดยคั่นด้วย `; ` และรายละเอียดเป็น JSON แบบกะทัดรัด JSON และ JSONL มีฟิลด์เดียวกัน
โดย `Enabled`, `Hidden` และ `PathMatchesURI` เป็นค่าบูลีน `ActionIndex` และ `ActionCount` เป็นตัวเลข
`Triggers`, `UnknownXML` และ `Problems` เป็นรายการ รายละเอียดเป็นออบเจกต์และรายการ และค่าว่างเป็น `null`

## พฤติกรรมในไทม์ไลน์ { #timeline-behavior }

`auto-parse` บันทึกเรคคอร์ดเป็น `Persistence/ScheduledTasks.csv` (หรือ `.json`/`.jsonl`) และ
เพิ่มลงในไทม์ไลน์แบบรวม `-j` ส่วน `super-timeline` สร้างหนึ่งเหตุการณ์ต่อ action ที่ `RegistrationDate` ของงาน ได้แก่
`Scheduled task registration date (as written in the task)` โดยใช้ชื่องานเป็นพาธ บัญชีเป็นผู้ใช้
และใส่คำสั่งหรือ class ID ไว้ในรายละเอียด วันที่ที่ไม่มีออฟเซ็ตเป็นเวลาท้องถิ่นและต้องใช้ `--assume-offset`
งานที่ไม่มีวันที่ลงทะเบียนจะอยู่ในผลการพาร์สเท่านั้น ขอบเวลาของทริกเกอร์จะไม่กลายเป็นเหตุการณ์เลย เพราะเป็นกำหนดเวลา
ไม่ใช่สิ่งที่เกิดขึ้นแล้ว

## กลยุทธ์การตรวจสอบ { #investigation-strategy }

1. อ่านรายการในสรุปที่แสดงคำสั่งที่งานนอก `\Microsoft\` รัน จากนั้นมองหางานภายใน `\Microsoft\`
   ที่คำสั่งไม่ใช่โปรแกรมของ Windows
2. กรองหางานที่ถูกซ่อน, `LogonType` ที่เป็น `Password` หรือ `S4U`, `RunLevel` ที่เป็น `HighestAvailable`
   และคำสั่งที่อยู่ในโฟลเดอร์ที่ผู้ใช้เขียนได้ (`AppData`, `ProgramData`, `Users\Public`, `Temp`)
   หรือคำสั่งที่รันโปรแกรมโฮสต์สคริปต์ (`powershell -enc`, `cmd /c`, `mshta`, `rundll32`, `regsvr32`, `wscript`)
3. ตรวจสอบช่วงการทำซ้ำที่สั้น และทริกเกอร์แบบลงชื่อเข้าใช้ เริ่มระบบ และเหตุการณ์ ซึ่งทำให้โปรแกรมทำงานอยู่ตลอด
4. เปรียบเทียบกับ `parse-registry taskcache` ด้วย `TaskName` และ `ActionIndex`
   และตรวจสอบเวลาที่ทำงานครั้งล่าสุดและผลลัพธ์ที่ TaskCache บันทึกไว้
5. เชื่อมโยงชื่องานกับเหตุการณ์ Security 4698 ถึง 4702 และเหตุการณ์ Task Scheduler 106 (ลงทะเบียน), 140 (อัปเดต),
   141 (ลบ) และ 200 และ 201 (action เริ่มและเสร็จสิ้น) รวมถึงกับ Prefetch และเหตุการณ์การสร้างโปรเซสของคำสั่งนั้น

## เวอร์ชันที่ทดสอบ { #tested-versions }

ไฟล์งานของ Windows 10 และ Windows Server 2022 จาก DFIR Artifact Museum (ทั้งหมด 204 ไฟล์
ซึ่ง 15 ไฟล์อยู่ในการทดสอบของ Juntei) และไฟล์สังเคราะห์ที่ครอบคลุมทริกเกอร์และ action ทุกประเภท การตั้งค่าทุกรายการ UTF-16
ทั้งสองลำดับไบต์ UTF-8 ส่วนเติม (padding) element ที่ไม่รู้จัก และไฟล์ที่เสียหาย การอ่านแยกต่างหากด้วย
ElementTree ของ Python พบค่าเดียวกันในไฟล์สาธารณะทั้ง 204 ไฟล์

## รายละเอียดเพิ่มเติม { #further-details }

- [แคช Task Scheduler](taskcache.md): ฝั่งรีจิสทรีของแต่ละงาน พร้อมเวลาที่ทำงานครั้งล่าสุด
- [Persistence Hunter](../commands/persistence-hunter.md): ให้คะแนน action ของงานร่วมกับการคงอยู่ (persistence)
  รูปแบบอื่น
- [Microsoft: สคีมาของ Task Scheduler](https://learn.microsoft.com/en-us/windows/win32/taskschd/task-scheduler-schema)
- [Microsoft: schtasks](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/schtasks)
- [MITRE ATT&CK T1053.005 Scheduled Task](https://attack.mitre.org/techniques/T1053/005/)
- [DFIR Artifact Museum](https://github.com/AndrewRathbun/DFIRArtifactMuseum)
