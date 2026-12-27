# การแจ้งเตือนของ Windows (wpndatabase.db) { #windows-notifications-wpndatabasedb }

## สิ่งที่ฐานข้อมูลบันทึกไว้ { #what-the-database-records }

แอปใช้ Windows Push Notification Platform เพื่อแสดงการแจ้งเตือนแบบโทสต์ ปรับปรุงไทล์และแบดจ์บนเมนู Start
และรับการแจ้งเตือนแบบพุชชนิด raw บริการ Windows Push Notifications User Service
(`WpnUserService_<id>`) ของผู้ใช้แต่ละคนเก็บข้อมูลเหล่านี้ไว้ในฐานข้อมูล SQLite ชื่อ `wpndatabase.db`
ในโปรไฟล์ของผู้ใช้ ได้แก่

- `Notification`: หนึ่งแถวต่อการแจ้งเตือนแต่ละรายการที่ Windows เก็บไว้ พร้อมชนิด (`toast`, `tile`,
  `badge` หรือ `raw` โดย `toastCondensed` หมายถึงโทสต์ที่ถูกย่อเหลือเพียงตัวยึดตำแหน่ง) เพย์โหลด XML
  ที่แอปให้มา (ชื่อเรื่องและข้อความที่โทสต์แสดง อาร์กิวเมนต์สำหรับเปิดแอป รูปภาพ และปุ่ม) แท็กและกลุ่มของแอป
  เวลาที่มาถึง และเวลาที่หมดอายุ
- `NotificationHandler`: หนึ่งแถวต่อแอปแต่ละแอปที่ลงทะเบียนกับแพลตฟอร์ม พร้อม app ID ของแอป (ซึ่งเป็น
  AppUserModelID, ชื่อตระกูลแพ็กเกจ (package family name) พร้อมแอป หรือพาธของโปรแกรมเดสก์ท็อป) ชนิด
  และเวลาที่แถวถูกสร้างและเปลี่ยนแปลงครั้งล่าสุด
- `HandlerSettings` และ `HandlerAssets`: การตั้งค่าและแอสเซ็ตการแจ้งเตือนของแต่ละแอป
- `NotificationData`: ค่าที่แอปผูก (bind) เข้ากับโทสต์ เช่น ค่าและชื่อเรื่องของแถบความคืบหน้า
- `WNSPushChannel`: ช่องทางพุชบนคลาวด์ที่แอปเปิดไว้กับ Windows Push Notification Services พร้อม URI
  และเวลา
- `TimedNotification` (Windows 11) และ `TransientTable`: ตัวตั้งเวลาและรายละเอียดการส่ง ซึ่งมักว่างเปล่า
- `Metadata`: จำนวนการแจ้งเตือนของแต่ละชนิดที่ Windows เก็บไว้ต่อแอป

การแจ้งเตือนจะอยู่ในตารางจนกว่าจะหมดอายุ หรือจนกว่าผู้ใช้ แอป หรือขีดจำกัดของแอปจะนำออก บน VM ในแล็บ
โทสต์หมดอายุสามวันหลังจากมาถึง เว้นแต่แอปจะกำหนดเวลาอื่น การปิดหรือนำโทสต์ออกจะลบแถวของโทสต์นั้น
และเมื่อเกิน 20 โทสต์ต่อแอป (`toast:maxCount`) Windows จะแทนที่โทสต์ที่เก่าที่สุดด้วยแถว `toastCondensed`
ซึ่งเก็บ ID แท็ก กลุ่ม และเวลาไว้แต่ไม่มีเพย์โหลด การแทนที่โทสต์ด้วยโทสต์ที่มีแท็กและกลุ่มเดียวกัน
จะลบแถวเดิมและเขียนแถวใหม่ที่มี ID ใหม่ โทสต์ที่ตั้งเวลาไว้จะถูกเขียนเมื่อ Windows ส่งโทสต์นั้นเท่านั้น
ส่วนไทล์และแบดจ์ของแอปเดสก์ท็อปที่ไม่ได้อยู่ในรูปแพ็กเกจจะไม่ถูกจัดเก็บ

<span class="evidence-strength">ข้อสรุปที่ดีที่สุด:</span> Windows ได้รับการแจ้งเตือนจากแอป
ณ เวลาที่มาถึง พร้อมข้อความและการดำเนินการที่แอปกำหนดให้ การมีอยู่ของการแจ้งเตือนไม่ได้แสดงว่าผู้ใช้เห็น
อ่าน หรือตอบสนองต่อการแจ้งเตือนนั้น และข้อความคือสิ่งที่แอปเขียน

## ตำแหน่งและการเก็บรวบรวม { #location-and-collection }

```text
C:\Users\<user>\AppData\Local\Microsoft\Windows\Notifications\wpndatabase.db
C:\Users\<user>\AppData\Local\Microsoft\Windows\Notifications\wpndatabase.db-wal
C:\Users\<user>\AppData\Local\Microsoft\Windows\Notifications\wpndatabase.db-shm
```

ฐานข้อมูลอยู่ในโหมด write-ahead log (WAL) ของ SQLite
และบริการจะเปิดฐานข้อมูลค้างไว้ขณะที่ผู้ใช้ลงชื่อเข้าใช้อยู่ การเปลี่ยนแปลงล่าสุดจะอยู่ใน
`wpndatabase.db-wal` เท่านั้นจนกว่า SQLite จะคัดลอกลงในไฟล์ฐานข้อมูล
ซึ่งโดยค่าเริ่มต้นจะเกิดขึ้นเมื่อล็อกมีประมาณ 1,000 เพจ บน VM ในแล็บ
โทสต์ทั้งหมดของเซสชันทดสอบหนึ่งยังคงอยู่ในไฟล์ `-wal` เท่านั้น ให้เก็บรวบรวมไฟล์ `-wal`
ที่อยู่ข้างฐานข้อมูลเสมอ ส่วนไฟล์ `-shm` เป็นเพียงดัชนีของล็อก
เวลาในระบบไฟล์ของไฟล์ที่เปิดค้างอยู่อาจตามหลังเนื้อหาของไฟล์
จึงไม่ควรใช้เวลาเหล่านั้นระบุวันเวลาของการแจ้งเตือน อินพุตแบบไดเรกทอรีและ `auto-parse` จะอ่าน
`wpndatabase.db` ทุกไฟล์ไม่ว่าจะอยู่ลึกเพียงใด พร้อมไฟล์ที่อยู่ข้างกัน ใช้ `-f` สำหรับฐานข้อมูลเดียว

Windows 10 บิลด์แรก ๆ เก็บการแจ้งเตือนไว้ในไฟล์อื่นชื่อ `appdb.dat` ในโฟลเดอร์เดียวกัน
Juntei ไม่อ่านไฟล์นี้

## ข้อควรระวังสำหรับนักวิเคราะห์ { #analyst-cautions }

- `ArrivalTime` คือเวลาที่ Windows จัดเก็บการแจ้งเตือน บน VM ในแล็บ
  เวลานี้อยู่ระหว่างเวลาที่บันทึกไว้ทันทีก่อนและหลังการเรียกของแอป สำหรับโทสต์ที่ตั้งเวลาไว้
  เวลานี้คือเวลาที่ส่ง
- `ExpiryTime` เป็นกำหนดเวลาที่ตั้งไว้ล่วงหน้า ได้แก่ `ExpirationTime` ของแอป หรือหากไม่มี
  (บน VM ในแล็บ) จะเป็นสามวันหลังจากมาถึง เวลาที่อยู่ในอดีต ณ เวลาที่เก็บรวบรวม
  หมายความว่า Windows ยังไม่ได้ลบแถวนั้น
- `BootTime` คือการบูตที่การแจ้งเตือนมาถึง (`BootId` ซึ่งเป็น FILETIME ที่ตรงกับเวลาบูตที่ WMI
  รายงานบน VM ในแล็บ) `ExpiresOnReboot` ถูกตั้งค่าเมื่อแอปขอให้การแจ้งเตือนออกจากศูนย์การแจ้งเตือน
  เมื่อรีสตาร์ตครั้งถัดไป
- `HandlerCreatedTime` ของตัวจัดการ (handler) คือเวลาที่แอปลงทะเบียนกับแพลตฟอร์มเป็นครั้งแรก
  (บน VM ในแล็บ คือโทสต์แรกของ app ID ใหม่) และ `HandlerModifiedTime`
  คือเวลาที่แถวของตัวจัดการเปลี่ยนแปลงครั้งล่าสุด ทั้งสองค่าเขียนเป็นข้อความใน UTC
  ตัวจัดการยังคงอยู่หลังจากการแจ้งเตือนของตนหายไปแล้ว
  จึงแสดงได้ว่าแอปเคยส่งการแจ้งเตือนแม้การแจ้งเตือนเหล่านั้นจะหายไปนานแล้ว
- ชื่อเรื่อง เนื้อหา และรูปภาพคือสิ่งที่แอปใส่ไว้ในเพย์โหลด app ID ถูกเลือกโดยโปรแกรมที่แสดงการแจ้งเตือน
  โปรแกรมใดก็สามารถแสดงโทสต์ภายใต้ ID ของ PowerShell หรือ ID ที่แต่งขึ้นเองได้
  ดังที่ข้อมูลทดสอบจากแล็บทำ
- `DisplayTimestamp` คือเวลาที่แอปเลือกให้แสดง ไม่ใช่เวลาที่การแจ้งเตือนมาถึง
  ค่าที่ไม่มีเขตเวลาจะถูกเก็บไว้ตามที่เขียน
- แถว `toastCondensed` ไม่มีข้อความ โทสต์ฉบับเต็มที่ถูกแทนที่อาจยังหลงเหลืออยู่เป็นแถวที่ถูกลบ
- การแจ้งเตือนที่ผู้ใช้หรือแอปนำออกไปแล้วจะไม่อยู่ในตาราง
  แถวที่ถูกลบซึ่งยังหลงเหลืออยู่ในพื้นที่ว่างหรือในเพจเวอร์ชันเก่าของไฟล์ `-wal` จะถูกกู้คืนพร้อม
  `Status` เป็น `Deleted` ระดับความเชื่อมั่น และตำแหน่งที่พบ ระดับความเชื่อมั่นมักเป็น `Low`
  ข้อมูลที่มีรูปแบบเข้ากับแถวได้แต่ไม่มีเวลาที่ถูกต้องจะระบุเช่นนั้นไว้ใน `Problems`
  ส่วนเวอร์ชันก่อนหน้าของแถวที่ยังอยู่ (ID และชนิดเดียวกัน) จะไม่ถูกเขียนออกมา
- Microsoft ไม่ได้จัดทำเอกสารอธิบายคีย์ของ `HandlerSettings` จึงเก็บไว้ตามที่จัดเก็บ
  แอปเดสก์ท็อปใหม่บน VM ในแล็บมีค่า `s:toast` และ `s:banner` เป็น 1
- URI ของช่องทางพุชมีโทเค็นการเข้าถึงสำหรับบริการคลาวด์ของแอป ให้ถือว่าเป็นข้อมูลอ่อนไหว
- `DataVersion` เก็บไว้ตามที่จัดเก็บ บน VM ในแล็บ Windows
  เขียนค่านี้ใหม่ในทุกแถวหลังจากมีโทสต์ที่ผูกข้อมูลไว้

## วิเคราะห์ด้วย Juntei { #parse-with-juntei }

```text
Usage: juntei parse-sqlite notifications <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Directory to search recursively for Windows notification databases
                         (wpndatabase.db)
  -f, --file <FILE>      File path to one wpndatabase.db (its -wal file next to it is read too)

Output:
  -o, --output <FILE>       Save every record to this file
  -t, --output-type <TYPE>  csv (default), json or jsonl
  -C, --clobber             Overwrite the output file when saving
```

```bash
juntei parse-sqlite notifications -d Users -o notifications.csv
juntei parse-sqlite notifications -f wpndatabase.db -t jsonl \
  | jq 'select(.RecordType == "Notification") | {ArrivalTime, AppID, Title, Body, Launch}'
```

CSV เป็นรูปแบบไฟล์เริ่มต้น เมื่อใช้ `-t csv`, `-t json` หรือ `-t jsonl` โดยไม่มี `-o` จะเขียนระเบียนไปยัง
stdout หากไม่มีทั้งสองตัวเลือกจะแสดงเพียงสรุป เพิ่ม `-C` เพื่อเขียนทับเอาต์พุตที่มีอยู่
เอาต์พุตจะไม่ถูกเขียนทับฐานข้อมูล หรือไฟล์ `-wal` หรือ `-shm` ของฐานข้อมูลนั้นเลย แม้จะใช้ `-C`

Juntei อ่านฐานข้อมูลโดยไม่พึ่ง SQLite และไม่แก้ไขฐานข้อมูล โดยนำเฟรมที่ commit แล้วในไฟล์ `-wal`
มาใช้แบบเดียวกับที่ SQLite ทำ Juntei เขียนไฟล์เดียวที่มีคอลัมน์ `RecordType` ได้แก่

- `Notification`: หนึ่งระเบียนต่อแถว `Notification` แต่ละแถว พร้อม app ID ชนิด และเวลาของตัวจัดการ
  และค่า `NotificationData` ของการแจ้งเตือนนั้น
- `Handler`: หนึ่งระเบียนต่อแถว `NotificationHandler` แต่ละแถว รวมถึงแอปที่ไม่มีการแจ้งเตือน
  พร้อมจำนวนการแจ้งเตือนที่ยังอยู่ของตัวจัดการ ตลอดจนการตั้งค่าและแอสเซ็ต
- `PushChannel` และ `TimedNotification`: หนึ่งระเบียนต่อแถวของตารางเหล่านั้นแต่ละแถว
  พร้อม app ID ของตัวจัดการ

แล้วตามด้วยแถวที่ถูกลบซึ่งกู้คืนได้ ตัวจัดการและช่องทางมีจำนวนน้อย
และการเก็บไว้ในไฟล์เดียวกับการแจ้งเตือนทำให้บริบทของทุกแอปอยู่ในตารางเดียว ให้กรองด้วย `RecordType`
เพื่อแยกออกจากกัน ตารางและคอลัมน์ถูกค้นหาจากชื่อ จึงอ่านได้ทั้งสคีมาของ Windows 10 และ Windows 11
ส่วนคอลัมน์ที่ Juntei ไม่ได้ตีความจะเก็บค่าไว้ใน `OtherColumns`

XML ของเพย์โหลดถูกอ่านโดยไม่รวม document type declaration และภายในขีดจำกัดของขนาด ความลึก
และจำนวนองค์ประกอบ (element) ชื่อเรื่องคือข้อความแรกของ binding แรกที่มีข้อความ
และเนื้อหาคือข้อความที่เหลือของ binding นั้น ส่วนข้อความที่วางไว้เป็น attribution จะแยกเก็บต่างหาก
ไทล์จะใส่ข้อความซ้ำใน binding ของแต่ละขนาด จึงอ่านเฉพาะ binding แรก แต่แสดงรายการเทมเพลตของทุก binding
เพย์โหลดที่ไม่ well-formed จะเก็บส่วนที่อ่านได้ก่อนถึงจุดที่เสียหาย พร้อมหมายเหตุใน `Problems`
การแจ้งเตือนแบบ raw มีข้อมูลเฉพาะของแอป ซึ่งเก็บไว้ตามที่จัดเก็บและไม่ได้อ่านเป็น XML

สรุปจะนับฐานข้อมูล (และจำนวนฐานข้อมูลที่นำไฟล์ `-wal` มาใช้) ผู้ใช้ เวอร์ชันของสคีมา
การแจ้งเตือนแยกตามชนิด แอปที่มีการแจ้งเตือน ตัวจัดการ ช่องทางพุช แถวที่ถูกลบซึ่งกู้คืนได้
ช่วงของเวลามาถึง ระเบียนที่ไม่มีเวลาใดเลย และปัญหา ฐานข้อมูลที่ไฟล์ `-wal` หายไป อ่านไม่ได้ หรือเสียหาย
จะถูกรายงานและอ่านเท่าที่ทำได้ ไฟล์ชื่อ `wpndatabase.db` ที่ไม่ใช่ฐานข้อมูลการแจ้งเตือนจะถูกรายงานและข้ามไป
ฐานข้อมูลอื่นยังคงถูกอ่านตามปกติ

## ฟิลด์เอาต์พุต { #output-fields }

| ฟิลด์ | การตีความ |
|---|---|
| `SourceFile` | ฐานข้อมูลที่อ่าน เป็นพาธสัมพัทธ์จากไดเรกทอรีอินพุต หรือชื่อไฟล์เมื่อใช้ `-f` |
| `User`, `UserSource` | ผู้ใช้ ได้แก่ โฟลเดอร์โปรไฟล์ในพาธของฐานข้อมูล (`ProfilePath`) ว่างเปล่าสำหรับฐานข้อมูลที่อยู่นอกโฟลเดอร์โปรไฟล์ |
| `RecordType` | `Notification`, `Handler`, `PushChannel` หรือ `TimedNotification` |
| `Status` | `Live` คือแถวที่ยังอยู่ ส่วน `Deleted` คือแถวที่กู้คืนหลังถูกลบ `Uncommitted` มาจากธุรกรรมที่ยังไม่คอมมิต และ `InvalidWAL` มาจากเฟรมบันทึกที่ไม่ถูกต้อง ทั้งสองประเภทยังคงอยู่ในผลส่งออก แต่ไม่นับเป็นแถวที่ถูกลบและไม่รวมใน `super-timeline` |
| `ArrivalTime`, `ExpiryTime` | เวลาที่การแจ้งเตือนมาถึงและเวลาที่หมดอายุ (UTC) |
| `NotificationType` | `toast`, `tile`, `badge`, `raw` หรือ `toastCondensed` ตามที่จัดเก็บไว้ |
| `AppID`, `HandlerType` | app ID และชนิดของตัวจัดการ ได้แก่ `app:desktop` (โปรแกรมเดสก์ท็อปหรือ app ID ที่โปรแกรมนั้นลงทะเบียน), `app:immersive` (แอปแบบแพ็กเกจ) หรือ `app:system` (คอมโพเนนต์ของ Windows) |
| `Title`, `Body`, `Attribution` | ข้อความในเพย์โหลด ได้แก่ บรรทัดแรก บรรทัดอื่น ๆ ที่เชื่อมด้วยตัวขึ้นบรรทัดใหม่ และข้อความที่วางไว้เป็น attribution |
| `Launch`, `ActivationType`, `Scenario` | อาร์กิวเมนต์ `launch` ขององค์ประกอบราก (สิ่งที่การคลิกโทสต์จะเปิดหรือส่งให้แอป), `activationType` และ `scenario` (เช่น `reminder`, `alarm` หรือ `incomingCall`) |
| `Template` | เทมเพลตของแต่ละ binding เชื่อมด้วย `, ` ได้แก่ `ToastGeneric` สำหรับโทสต์ส่วนใหญ่ และขนาดต่าง ๆ ของไทล์ เช่น `TileSmall, TileMedium, TileWide` |
| `ImageSources` | `src` ของทุกรูปภาพ เชื่อมด้วย ` \| ` ใน CSV |
| `Actions` | `Content`, `Args` (`arguments` ของรายการ) และ `ActivationType` ของปุ่มหรือรายการเมนูแต่ละรายการ ในรูป `content (arguments)` ที่เชื่อมด้วย ` \| ` ใน CSV |
| `BadgeValue` | `value` ของแบดจ์ ซึ่งเป็นตัวเลขหรือชื่อสัญลักษณ์ (glyph) |
| `DisplayTimestamp` | `displayTimestamp` ของเพย์โหลดใน UTC หรือตามที่เขียนไว้เมื่อไม่มีเขตเวลา |
| `Tag`, `Group` | แท็กและกลุ่มที่แอปกำหนดให้การแจ้งเตือน ตามที่จัดเก็บไว้ การแจ้งเตือนใหม่ที่มีแท็กและกลุ่มเดียวกันจะแทนที่รายการเดิม |
| `NotificationData` | ค่าที่ผูกเข้ากับ `{placeholders}` ของเพย์โหลด แยกตามคีย์ |
| `ExpiresOnReboot` | การแจ้งเตือนจะถูกนำออกเมื่อบูตครั้งถัดไปหรือไม่ |
| `BootTime` | `BootId` คือเวลาเริ่มต้นของการบูตที่การแจ้งเตือนมาถึง (UTC) |
| `HandlerCreatedTime`, `HandlerModifiedTime` | เวลาที่แถวของตัวจัดการถูกสร้างและเปลี่ยนแปลงครั้งล่าสุด (UTC) ในระเบียนการแจ้งเตือนและระเบียนช่องทาง ค่าเหล่านี้เป็นของตัวจัดการของการแจ้งเตือนหรือช่องทางนั้น |
| `NotificationCount` | ในระเบียนตัวจัดการ: จำนวนการแจ้งเตือนที่ยังอยู่ของตัวจัดการ |
| `HandlerSettings`, `HandlerAssets` | ในระเบียนตัวจัดการ: แถว `HandlerSettings` และ `HandlerAssets` ของตัวจัดการ แยกตามคีย์ |
| `WNSID`, `ParentID` | `WNSId` ของตัวจัดการ (ในตัวอย่างเป็น `NonImmersivePackage` สำหรับโปรแกรมเดสก์ท็อป, `System` หรือชื่อแพ็กเกจสำหรับคอมโพเนนต์ของ Windows และว่างเปล่าสำหรับแอปแบบแพ็กเกจ) และ `ParentId` |
| `ChannelID`, `ChannelURI` | ID และ URI ของช่องทางพุช |
| `ChannelCreatedTime`, `ChannelExpiryTime` | เวลาที่เปิดช่องทางพุชและเวลาที่ช่องทางนั้นหมดอายุ (UTC) |
| `URL` | `Url` ของการแจ้งเตือนที่ตั้งเวลาไว้ |
| `NotificationID`, `Order` | `Id` ของการแจ้งเตือน (ยังคงเดิมเมื่อ Windows ย่อการแจ้งเตือน) และ `Order` ซึ่งเป็นคีย์ของแถว (ได้ค่าใหม่สำหรับแถวใหม่แต่ละแถว) |
| `HandlerID` | `RecordId` ของตัวจัดการ |
| `ActivityID` | GUID `ActivityId` ของการแจ้งเตือน ว่างเปล่าเมื่อเป็นศูนย์ทั้งหมด |
| `PayloadType`, `DataVersion` | ตามที่จัดเก็บไว้ |
| `TransientTable` | แถว `TransientTable` ของการแจ้งเตือน ในรูปออบเจ็กต์ |
| `Payload` | เพย์โหลดตามที่จัดเก็บไว้ ได้แก่ ข้อความ XML, ข้อความ UTF-16 ที่มี byte order mark ซึ่งถอดรหัสแล้ว หรือเลขฐานสิบหกสำหรับไบต์แบบอื่น |
| `OtherColumns` | คอลัมน์ของแถวที่ไม่ได้ตีความ พร้อมค่า (เช่น `WNFEventName` และ `ContainerSid` ของตัวจัดการ, `DeviceVersion` ของช่องทางพุช และ `TimerEventId` และ `WnfStateName` ของการแจ้งเตือนที่ตั้งเวลาไว้) |
| `Confidence`, `RecoveredFrom`, `LostColumns` | สำหรับแถวที่กู้คืน ได้แก่ ระดับความเชื่อมั่นว่าตรงกับตารางของตน ตำแหน่งที่พบเรคคอร์ด (เพจ ออฟเซ็ต พื้นที่ว่าง หรือเฟรม `-wal` ที่เก่ากว่า) และคอลัมน์ที่ค่าสูญหาย |
| `Problems` | ค่าที่ถอดรหัสไม่ได้ เวลาที่ไม่ใช่เวลา ความเสียหายของเพย์โหลด ตัวจัดการที่หายไป และความเสียหายอื่น ๆ ห้ามซ่อนไว้ |

`ArrivalTime`, `ExpiryTime`, `BootTime` และเวลาของช่องทางพุชถูกจัดเก็บเป็น FILETIME
และเขียนใน UTC ด้วยความละเอียด 100 นาโนวินาที เวลาของตัวจัดการถูกจัดเก็บเป็นข้อความที่ SQLite เขียนใน UTC
(`YYYY-MM-DD HH:MM:SS`) ค่าศูนย์หมายถึงไม่ได้ตั้งค่าและทำให้ฟิลด์ว่างเปล่า
ค่าที่ไม่ใช่เวลาจะไม่ถูกใส่ในฟิลด์และจะถูกระบุใน `Problems`

JSON และ JSONL มีฟิลด์เดียวกันในลำดับเดียวกันโดยค่ามีชนิดข้อมูล ตัวเลขยังคงเป็นตัวเลข
`ExpiresOnReboot` เป็น `true` หรือ `false` และค่าที่ขาดหายเป็น `null` ส่วน `ImageSources`, `Actions`,
`TransientTable` และ `LostColumns` เป็นรายการ และ `NotificationData`, `HandlerSettings`,
`HandlerAssets` และ `OtherColumns` เป็นออบเจ็กต์ที่เก็บคีย์ไว้ตามที่จัดเก็บ

## พฤติกรรมในไทม์ไลน์ { #timeline-behavior }

`auto-parse` บันทึกระเบียนเป็น `Communication/Notifications.csv` (หรือ `.json`/`.jsonl`)
และเพิ่มลงในไทม์ไลน์แบบรวม `-j` ส่วน `super-timeline` สร้างหนึ่งเหตุการณ์ต่อเวลาที่มีค่าแต่ละรายการ:

| ระเบียน | ฟิลด์ | เหตุการณ์ |
|---|---|---|
| `Notification` | `ArrivalTime` | `Windows notification arrived (<type>)` |
| `Notification` | `ExpiryTime` | `Windows notification expiration (<type>, scheduled removal)` |
| `Handler` | `HandlerCreatedTime` | `Windows notification handler created (app registered for notifications)` |
| `Handler` | `HandlerModifiedTime` | `Windows notification handler last modified` (เฉพาะเมื่อแตกต่างจากเวลาสร้าง) |
| `PushChannel` | `ChannelCreatedTime` | `Windows push notification channel created` |
| `PushChannel` | `ChannelExpiryTime` | `Windows push notification channel expiration (scheduled)` |

`<type>` คือชนิดของการแจ้งเตือน การมาถึงเป็น `recorded_activity`
การสร้างและการเปลี่ยนแปลงครั้งล่าสุดของตัวจัดการ และการสร้างช่องทาง เป็น `activity_metadata` และเวลาหมดอายุเป็น
`configuration_metadata` ซึ่งเป็นเวลาที่กำหนดไว้ล่วงหน้าและไม่ได้อธิบายสิ่งใดที่เกิดขึ้นแล้ว
พาธของเหตุการณ์คือ app ID เวลาของตัวจัดการปรากฏเพียงครั้งเดียวในระเบียนของตัวจัดการเอง
ไม่ได้ปรากฏซ้ำในการแจ้งเตือนแต่ละรายการ `BootTime` และ `DisplayTimestamp` ไม่สร้างเหตุการณ์
ระเบียนที่ไม่มีเวลาใดเลยจะยังอยู่ในเอาต์พุตที่วิเคราะห์แล้ว และนับเป็นระเบียนที่ไม่มีเวลา

## กลยุทธ์การตรวจสอบ { #investigation-strategy }

1. แสดงรายการระเบียน `Handler` เพื่อดูว่าแอปใดลงทะเบียนรับการแจ้งเตือน และตั้งแต่เมื่อใด
   โปรแกรมเดสก์ท็อปที่ไม่คาดคิดหรือ app ID ที่ดูเหมือนแต่งขึ้นควรได้รับการตรวจสอบให้ละเอียดขึ้น
2. อ่านระเบียน `Notification` ตาม `ArrivalTime` ได้แก่ ตัวอย่างข้อความแชตและอีเมล
   การแจ้งเตือนภัยจากผลิตภัณฑ์ความปลอดภัย การแจ้งเตือนของเบราว์เซอร์ การเตือนความจำ
   และอาร์กิวเมนต์สำหรับเปิดแอปที่โทสต์จะเปิด
3. ตรวจสอบแถวที่มี `Status` เป็น `Deleted` เพื่อดูการแจ้งเตือนที่ถูกนำออกไปในภายหลัง
   และแถว `toastCondensed` เพื่อดูแอปที่ส่งโทสต์จำนวนมาก
4. เปรียบเทียบ `ExpiryTime` กับเวลาที่เก็บรวบรวม
   ตารางเก็บเฉพาะการแจ้งเตือนที่ยังไม่หมดอายุหรือยังไม่ถูกนำออก และเฉพาะรายการล่าสุดของแต่ละแอปเท่านั้น
5. ยืนยันด้วยข้อมูลของแอปเอง ตารางการแจ้งเตือนแบบพุชของ [SRUM](srum.md), event log และ
   [Prefetch](prefetch.md) สำหรับโปรแกรมที่ระบุใน `AppID`

## เวอร์ชันที่ทดสอบ { #tested-versions }

การทดสอบใช้ฐานข้อมูลสาธารณะของ Windows 10 จาก Plaso (สคีมาเวอร์ชัน 7) และฐานข้อมูลที่สร้างขึ้นสำหรับการทดสอบ
สองชุดเล่นซ้ำแถวที่ Windows 11 บิลด์ 26300 (สคีมาเวอร์ชัน 8) จัดเก็บไว้บน VM ในแล็บ สำหรับโทสต์สมมุติ
ที่แสดงจาก PowerShell ภายใต้ app ID สามรายการ ได้แก่ ชุดหนึ่งที่การเปลี่ยนแปลงยังอยู่ในไฟล์ `-wal`
และอีกชุดหนึ่งหลังการย่อ การนำออก และ checkpoint ฐานข้อมูลสังเคราะห์มีการแจ้งเตือนทุกชนิด ค่าที่ผิดปกติ
และเพย์โหลดที่เสียหาย ธุรกรรมที่ถูก rollback ตารางที่มีเพียงคอลัมน์ขั้นต่ำ และฐานข้อมูลของโปรแกรมอื่น
การทดสอบยังทำให้เพจเสียหาย ตัดไฟล์ให้สั้นลง และทำให้ล็อกเสียด้วย ผลลัพธ์ได้รับการตรวจสอบเทียบกับ
การอ่านอย่างอิสระด้วยโมดูล `sqlite3` ของ Python และ ElementTree เทียบกับสถานะที่ commit แล้วทุกสถานะ
ของไฟล์ `-wal` แต่ละไฟล์และค่าทดสอบของ Plaso และบน VM ในแล็บ เทียบกับเวลาที่แสดงโทสต์และเวลาบูต

## รายละเอียดเพิ่มเติม { #further-details }

- [Microsoft — สคีมาของไทล์ โทสต์ และแบดจ์](https://learn.microsoft.com/en-us/uwp/schemas/tiles/tiles-xml-schema-portal)
- [Microsoft — สคีมาของโทสต์](https://learn.microsoft.com/en-us/uwp/schemas/tiles/toastschema/schema-root)
- [Microsoft — สคีมาเนื้อหาการแจ้งเตือนของแอป](https://learn.microsoft.com/en-us/windows/apps/develop/notifications/app-notifications/app-notifications-schema)
- [Microsoft — แถบความคืบหน้าและการผูกข้อมูลของโทสต์](https://learn.microsoft.com/en-us/windows/apps/design/shell/tiles-and-notifications/toast-progress-bar)
- [Microsoft — ToastNotification.ExpirationTime](https://learn.microsoft.com/en-us/uwp/api/windows.ui.notifications.toastnotification.expirationtime)
- [Microsoft — ภาพรวมของ Windows Push Notification Services (WNS)](https://learn.microsoft.com/en-us/windows/apps/design/shell/tiles-and-notifications/windows-push-notification-services--wns--overview)
- [SQLite — Write-Ahead Logging](https://www.sqlite.org/wal.html)
- [Plaso — พาร์เซอร์การแจ้งเตือนแบบพุชของ Windows](https://github.com/log2timeline/plaso/blob/main/plaso/parsers/sqlite_plugins/windows_push_notification.py)
- [Velociraptor — นิยามบริการการแจ้งเตือนของ SQLiteHunter](https://github.com/Velocidex/SQLiteHunter/blob/master/definitions/Windows_Notification_Service.yaml)
- [Velociraptor — Windows.Forensics.NotificationsDatabase](https://github.com/Velocidex/velociraptor-docs/blob/master/content/exchange/artifacts/Windows.Forensics.NotificationsDatabase.yaml)
