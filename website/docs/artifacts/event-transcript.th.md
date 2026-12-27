# ข้อมูลการวินิจฉัย (EventTranscript.db) { #diagnostic-data-eventtranscriptdb }

## สิ่งที่ฐานข้อมูลบันทึกไว้ { #what-the-database-records }

Windows ส่งข้อมูลการวินิจฉัยไปยัง Microsoft ผ่านบริการ Connected User Experiences and Telemetry
(`DiagTrack`) เมื่อเปิด **"Turn on the Diagnostic Data Viewer"** (การตั้งค่า > ความเป็นส่วนตัวและความปลอดภัย >
การวินิจฉัยและคำติชม ใต้หัวข้อ "View diagnostic data") บริการนี้จะเก็บสำเนาของทุกเหตุการณ์ไว้ในฐานข้อมูล
SQLite ชื่อ `EventTranscript.db` ด้วย เพื่อให้แอป "Diagnostic Data Viewer" นำไปแสดง
การตั้งค่านี้ปิดอยู่โดยค่าเริ่มต้น คอมพิวเตอร์ส่วนใหญ่จึงไม่มีฐานข้อมูลนี้

แต่ละเหตุการณ์มีชื่อ (เช่น `Win32kTraceLogging.AppInteractivitySummary` หรือ
`Microsoft.NotepadApp.ProcessLaunchStart`) เวลา SID ของผู้ใช้ที่เหตุการณ์เกี่ยวข้อง (ว่างเปล่าสำหรับระบบ)
ไบนารีที่บันทึกเหตุการณ์ producer (Windows, Microsoft Edge และอื่น ๆ) และเพย์โหลด JSON
โดย `data` เก็บฟิลด์ของเหตุการณ์เอง ส่วน `ext` เก็บอุปกรณ์ ระบบปฏิบัติการ แอป และผู้ใช้ที่เป็นที่มาของเหตุการณ์
แท็กความเป็นส่วนตัว (privacy tag) จัดกลุ่มเหตุการณ์ เช่น Browsing History, Product and Service Usage, Product and
Service Performance, Software Setup and Inventory, Device Connectivity and Configuration และอื่น ๆ
เหตุการณ์ที่เป็นประโยชน์ต่อการตรวจสอบ ได้แก่

- `Win32kTraceLogging.AppInteractivitySummary`: แอปที่อยู่เบื้องหน้า พร้อม
  `AggregationStartTime` ระยะเวลาที่แอปได้รับโฟกัส และจำนวนวินาทีของการป้อนข้อมูลจากแป้นพิมพ์ เมาส์
  และอุปกรณ์อื่น แยกตาม ID และเวอร์ชันของแอป
- เหตุการณ์ `…HistoryJournal…` ของ Microsoft Edge (ติดแท็ก Browsing History): หน้าที่นำทางไป
  พร้อม `navigationUrl` ชื่อหน้า แท็บ และ referrer
- การเปิดแอป (`Microsoft.NotepadApp.ProcessLaunchStart` และอื่น ๆ) เหตุการณ์การติดตั้งและอัปเดตซอฟต์แวร์
  อุปกรณ์และไดรเวอร์ของอุปกรณ์

<span class="evidence-strength">ข้อสรุปที่ดีที่สุด:</span> ไคลเอนต์เทเลเมทรีได้บันทึกเหตุการณ์นี้พร้อมเพย์โหลดนี้
ณ เวลาของเหตุการณ์ตามนาฬิกาของตนเอง สิ่งที่เหตุการณ์แสดงขึ้นอยู่กับ producer และเพย์โหลด
เหตุการณ์จำนวนมากเป็นสรุปตามรอบเวลาหรือรายงานสถานะ ไม่ใช่การกระทำ

## ตำแหน่งและการเก็บรวบรวม { #location-and-collection }

```text
C:\ProgramData\Microsoft\Diagnosis\EventTranscript\EventTranscript.db
C:\ProgramData\Microsoft\Diagnosis\EventTranscript\EventTranscript.db-wal
C:\ProgramData\Microsoft\Diagnosis\EventTranscript\EventTranscript.db-shm
```

ฐานข้อมูลมีอยู่เฉพาะขณะที่เปิดใช้ Diagnostic Data Viewer อยู่ การปิดใช้จะลบฐานข้อมูลทิ้ง
บริการเปิดฐานข้อมูลค้างไว้ในโหมด write-ahead log (WAL) ของ SQLite เหตุการณ์ล่าสุดจึงอยู่ใน
`EventTranscript.db-wal` เท่านั้นจนกว่า SQLite จะคัดลอกลงในไฟล์ฐานข้อมูล ให้เก็บรวบรวมไฟล์ `-wal` เสมอ
ส่วนไฟล์ `-shm` เป็นเพียงดัชนีของล็อกและไม่จำเป็น ให้คัดลอกไฟล์จาก Volume Shadow Copy
หรือใช้เครื่องมือเก็บรวบรวมที่อ่านไฟล์ที่ถูกล็อกได้ อินพุตแบบไดเรกทอรีและ `auto-parse` จะอ่าน
`EventTranscript.db` ทุกไฟล์ไม่ว่าจะอยู่ลึกเพียงใด พร้อมไฟล์ที่อยู่ข้างกัน ใช้ `-f` สำหรับฐานข้อมูลเดียว

การตั้งค่าอยู่ในรีจิสทรี ได้แก่ `HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Diagnostics\DiagTrack\EventTranscriptKey`
(`EnableEventTranscript` เป็น 1 ขณะที่เปิดใช้ viewer) และระดับข้อมูลการวินิจฉัยใน
`HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\DataCollection` (`AllowTelemetry` เป็น 3
สำหรับข้อมูลการวินิจฉัยแบบเลือกได้ (optional diagnostic data)) Juntei ไม่ได้อ่านค่าเหล่านี้

## ข้อควรระวังสำหรับนักวิเคราะห์ { #analyst-cautions }

- `Time` คือคอลัมน์ `timestamp` ของเหตุการณ์ เป็น FILETIME แบบ UTC และเป็นเวลาเดียวกันกับ `time`
  ในเพย์โหลดในทุกฐานข้อมูลที่ทดสอบ อย่างไรก็ตาม เวลานี้มาจากนาฬิกาของไคลเอนต์เทเลเมทรี
  ซึ่งอาจต่างจากนาฬิการะบบ บน VM ในแล็บที่ถูกหยุดชั่วคราวแล้วทำงานต่อ เวลาของทุกเหตุการณ์ช้ากว่านาฬิการะบบ
  4 วัน 10 ชั่วโมง เพราะ Windows ปรับนาฬิการะบบให้เดินหน้าหลังการทำงานต่อแต่ละครั้ง
  แต่นาฬิกาของไคลเอนต์เทเลเมทรีไม่ได้ปรับตาม ให้เปรียบเทียบเหตุการณ์บางรายการกับแหล่งข้อมูลอื่นก่อนจะเชื่อถือเวลาเหล่านี้
  เหตุการณ์ `AppInteractivitySummary` ช่วยได้ เพราะเวลาของเหตุการณ์คือจุดสิ้นสุดของช่วงการรวบรวม
  `AggregationStartTime` บวก `AggregationDurationMS` จึงควรใกล้กับเวลาของเหตุการณ์
  และในฐานข้อมูลของ VM ในแล็บ `AggregationStartTime` มาจากนาฬิการะบบ
- โดยค่าเริ่มต้น ฐานข้อมูลเก็บเหตุการณ์ไว้ไม่เกิน 1 GB หรือ 30 วัน แล้วแต่ว่าข้อใดถึงก่อน
  และเหตุการณ์ที่เก่ากว่าจะถูกลบ (ตามเอกสาร Diagnostic Data Viewer ของ Microsoft
  โดยแอป viewer สามารถเปลี่ยนขีดจำกัดเหล่านี้ได้) `TelClientSynthetic.EventTranscriptEnabled_0`
  บันทึกเวลาที่เปิดใช้ viewer และเป็นเหตุการณ์แรกบน VM ในแล็บ
- `UserSID` ว่างเปล่าสำหรับเหตุการณ์ของระบบ SID ที่รู้จักกันทั่วไปจะถูกแปลงเป็นชื่อใน `User`
  ส่วน SID ของบัญชีภายในเครื่องหรือบัญชีโดเมนจะไม่ถูกแปลงเป็นชื่อ เพราะฐานข้อมูลไม่ได้เก็บชื่อไว้
  `ext.user.localId` และ `ext.device.localId` ในเพย์โหลดเป็นตัวระบุผู้ใช้และอุปกรณ์สำหรับเทเลเมทรี ไม่ใช่ชื่อ
- `LoggingBinary` คือโปรแกรมหรือ DLL ที่บันทึกเหตุการณ์ (`svchost_?<dll>?` สำหรับบริการใน
  `svchost.exe`, ชื่อเต็มของแพ็กเกจ (package full name) สำหรับแอปแบบแพ็กเกจ และ `?unknown?` เมื่อ Windows ไม่ทราบ)
  ซึ่งไม่ใช่โปรแกรมที่เหตุการณ์กล่าวถึงเสมอไป ให้อ่านเพย์โหลด
- แท็กมาจากตารางของฐานข้อมูลเอง (`event_tags` และ `tag_descriptions`)
  โดยเป็นภาษาอังกฤษเมื่อฐานข้อมูลมีชื่อภาษาอังกฤษ
- เพย์โหลดถูกเก็บไว้เป็นออบเจ็กต์ JSON ตามเดิม เพย์โหลดที่ไม่ใช่ออบเจ็กต์ JSON หรือยาวเกิน 1 MiB
  จะถูกเก็บเป็นข้อความ (ตัดที่ 1 MiB) และระบุใน `Problems`
- ไฟล์ `-wal` เก็บเพจเวอร์ชันเก่าไว้ เหตุการณ์ที่ถูกลบซึ่งยังหลงเหลืออยู่ในไฟล์นั้นหรือในพื้นที่ว่างจะถูกกู้คืนพร้อม
  `Status` เป็น `Deleted` ระดับความเชื่อมั่น และตำแหน่งที่พบ สำเนาของเหตุการณ์ที่ยังอยู่ในตารางจะไม่ถูกเขียนออกมา
  ส่วนเรคคอร์ดที่ได้จากการ carving (สร้างขึ้นใหม่ตามโครงสร้างของตาราง) ที่ไม่มีเวลาจะถูกตัดออก
  และนับรวมในปัญหาของฐานข้อมูล

## วิเคราะห์ด้วย Juntei { #parse-with-juntei }

```text
Usage: juntei parse-sqlite event-transcript <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Directory to search recursively for EventTranscript.db
  -f, --file <FILE>      File path to EventTranscript.db (its -wal file next to it is read too)

Output:
  -o, --output <FILE>       Save every record to this file
  -t, --output-type <TYPE>  csv (default), json or jsonl
  -C, --clobber             Overwrite the output file when saving
```

```bash
juntei parse-sqlite event-transcript -d EventTranscript -o event-transcript.csv
juntei parse-sqlite event-transcript -f EventTranscript.db -t jsonl \
  | jq 'select(.EventName | test("HistoryJournal")) | {Time, url: .Payload.data.navigationUrl}'
```

CSV เป็นรูปแบบไฟล์เริ่มต้น เมื่อใช้ `-t csv`, `-t json` หรือ `-t jsonl` โดยไม่มี `-o` จะเขียนระเบียนไปยัง
stdout หากไม่มีทั้งสองตัวเลือกจะแสดงเพียงสรุป เพิ่ม `-C` เพื่อเขียนทับเอาต์พุตที่มีอยู่
เอาต์พุตจะไม่ถูกเขียนทับฐานข้อมูล หรือไฟล์ `-wal` หรือ `-shm` ของฐานข้อมูลนั้นเลย แม้จะใช้ `-C`

Juntei อ่านฐานข้อมูลโดยไม่พึ่ง SQLite และไม่แก้ไขฐานข้อมูล โดยนำเฟรมที่ commit แล้วในไฟล์ `-wal`
มาใช้แบบเดียวกับที่ SQLite ทำ Juntei เขียนหนึ่งระเบียนต่อแถวของ `events_persisted` แต่ละแถว
พร้อม producer กลุ่ม provider แท็ก และหมวดหมู่จากตารางของแต่ละรายการ แล้วตามด้วยเหตุการณ์ที่ถูกลบซึ่งกู้คืนได้
คอลัมน์ถูกค้นหาจากชื่อ จึงอ่านชื่อ producer ได้ทั้งของ `user_version` 11
(`producer_id_text`) และ 12 (`producer_id_name`) และฐานข้อมูลที่ไม่มีตารางอ้างอิงจะเก็บ ID ไว้ตามเดิม
Juntei อ่านเหตุการณ์จากฐานข้อมูลหนึ่งได้สูงสุด 5,000,000 รายการ

สรุปจะนับฐานข้อมูล (และจำนวนฐานข้อมูลที่นำไฟล์ `-wal` มาใช้) เหตุการณ์ ชื่อเหตุการณ์ เหตุการณ์แยกตาม producer
SID ของผู้ใช้ ช่วงของเวลาเหตุการณ์ เหตุการณ์ที่ไม่มีเวลา เหตุการณ์ที่ถูกลบซึ่งกู้คืนได้
แถวจากเฟรมล็อกที่ยังไม่ได้ commit หรือไม่ถูกต้อง และปัญหา ฐานข้อมูลที่ไฟล์ `-wal` หายไป อ่านไม่ได้ หรือเสียหาย
จะถูกรายงานและอ่านเท่าที่ทำได้ ไฟล์ชื่อ `EventTranscript.db` ที่ไม่ใช่ฐานข้อมูลนี้จะถูกรายงานและข้ามไป
ฐานข้อมูลอื่นยังคงถูกอ่านตามปกติ

## ฟิลด์เอาต์พุต { #output-fields }

| ฟิลด์ | การตีความ |
|---|---|
| `SourceFile` | ฐานข้อมูลที่อ่าน เป็นพาธสัมพัทธ์จากไดเรกทอรีอินพุต หรือชื่อไฟล์เมื่อใช้ `-f` |
| `Status` | `Live` คือแถวที่ยังอยู่ ส่วน `Deleted` คือแถวที่กู้คืนหลังถูกลบ `Uncommitted` มาจากธุรกรรมที่ยังไม่คอมมิต และ `InvalidWAL` มาจากเฟรมบันทึกที่ไม่ถูกต้อง ทั้งสองประเภทยังคงอยู่ในผลส่งออก แต่ไม่นับเป็นแถวที่ถูกลบและไม่รวมใน `super-timeline` |
| `Time` | เวลาของเหตุการณ์ (UTC) จาก `timestamp` ตามนาฬิกาของไคลเอนต์เทเลเมทรี |
| `EventName`, `EventNameHash` | `full_event_name` (ชื่อของ provider และชื่อของเหตุการณ์) และแฮชของชื่อนั้น ซึ่งตารางแท็กใช้อ้างอิง |
| `Producer`, `ProducerID` | ชื่อ producer จาก `producers` (Windows, Microsoft Edge และอื่น ๆ) และ ID ของ producer |
| `ProviderGroupGUID`, `ProviderGroupID` | GUID ของกลุ่ม provider จาก `provider_groups` และ ID ของกลุ่ม |
| `LoggingBinary`, `FriendlyLoggingBinary` | ไบนารีที่บันทึกเหตุการณ์และชื่อที่อ่านง่ายของไบนารีนั้น โดยตัดอักขระ NUL ที่บางแถวมีต่อท้ายออก |
| `UserSID`, `User`, `UserSource` | SID ที่เหตุการณ์เกี่ยวข้อง ตามที่จัดเก็บไว้ `User` ระบุชื่อเฉพาะ SID ที่รู้จักกันทั่วไป (`UserSource` เป็น `WellKnownSID`) และว่างเปล่าสำหรับ SID อื่น |
| `Tags` | แท็กความเป็นส่วนตัวของเหตุการณ์ จาก `event_tags` และ `tag_descriptions` (คั่นด้วย `, ` ใน CSV) แท็กที่ไม่มีคำอธิบายจะเก็บหมายเลขไว้ |
| `Categories` | หมวดหมู่ของเหตุการณ์ จาก `event_categories` และ `categories` เมื่อฐานข้อมูลมีหมวดหมู่ |
| `EventKeywords`, `IsCore`, `CompressedPayloadSize` | ตามที่จัดเก็บไว้ ได้แก่ บิต keyword ของเหตุการณ์ ข้อมูลว่าเป็นเหตุการณ์หลัก (core event) หรือไม่ และขนาดที่บีบอัดของเพย์โหลดเมื่อส่ง |
| `Payload` | เพย์โหลด JSON เป็นข้อความ JSON แบบกะทัดรัดใน CSV และเป็นออบเจ็กต์ใน JSON และ JSONL เป็นข้อความเมื่อไม่ใช่ออบเจ็กต์ JSON หรือยาวเกินไป (ดู `Problems`) |
| `RowID` | row ID ของเหตุการณ์ |
| `OtherColumns` | คอลัมน์ของแถวที่ไม่ได้ตีความและมีค่า (`extra1` ถึง `extra3`) |
| `Confidence`, `RecoveredFrom`, `LostColumns` | สำหรับแถวที่กู้คืน ได้แก่ ระดับความเชื่อมั่นว่าตรงกับตารางของตน ตำแหน่งที่พบเรคคอร์ด (เพจ ออฟเซ็ต พื้นที่ว่าง หรือเฟรม `-wal` ที่เก่ากว่า) และคอลัมน์ที่ค่าสูญหาย |
| `Problems` | เวลาที่ไม่ใช่เวลา ID ที่ไม่มีในตาราง เพย์โหลดที่ไม่ใช่ออบเจ็กต์ JSON หรือถูกตัด และความเสียหาย ห้ามซ่อนไว้ |

เวลาที่เป็น 0 ทำให้ฟิลด์ว่างเปล่า ส่วนเวลาที่ไม่ใช่ FILETIME หลังปี 1980 จะไม่ถูกใส่ในฟิลด์และจะถูกระบุใน
`Problems` JSON และ JSONL มีฟิลด์เดียวกันในลำดับเดียวกันโดยค่ามีชนิดข้อมูล ตัวเลขยังคงเป็นตัวเลข
และค่าที่ขาดหายเป็น `null` ส่วน `Tags`, `Categories` และ `LostColumns` เป็นรายการ และ `Payload` และ
`OtherColumns` เป็นออบเจ็กต์ `auto-parse -Z` แปลง `Time` และคงเพย์โหลดไว้ตามที่จัดเก็บ

## พฤติกรรมในไทม์ไลน์ { #timeline-behavior }

`auto-parse` บันทึกระเบียนเป็น `SystemInformation/EventTranscript.csv` (หรือ `.json`/`.jsonl`)
และเพิ่มลงในไทม์ไลน์แบบรวม `-j` ส่วน `super-timeline` สร้างหนึ่งเหตุการณ์ต่อเหตุการณ์ที่มีเวลาแต่ละรายการ:

| ฟิลด์ | เหตุการณ์ |
|---|---|
| `Time` | `Diagnostic data event (<event name>)` |

เหตุการณ์นี้เป็น `recorded_activity` พาธของเหตุการณ์คือไบนารีที่บันทึกเหตุการณ์ และผู้ใช้คือชื่อของ SID
ที่รู้จักกันทั่วไป หากไม่มีจะใช้ SID เพย์โหลดจะอยู่ในเอาต์พุตที่วิเคราะห์แล้วเท่านั้น
เหตุการณ์ที่ไม่มีเวลาจะยังอยู่ในเอาต์พุตที่วิเคราะห์แล้ว และนับเป็นเหตุการณ์ที่ไม่มีเวลา

## กลยุทธ์การตรวจสอบ { #investigation-strategy }

1. ตรวจสอบนาฬิกาก่อน โดยเปรียบเทียบเวลาของเหตุการณ์แรกและเหตุการณ์สุดท้ายกับเวลาที่เก็บรวบรวม
   และเปรียบเทียบ `AggregationStartTime` ของเหตุการณ์ `AppInteractivitySummary` กับเวลาของเหตุการณ์นั้น
2. กรอง `Tags` ให้เป็น Browsing History แล้วอ่าน `Payload.data.navigationUrl` เพื่อดูหน้าที่ Edge
   นำทางไป
3. อ่านเหตุการณ์ `AppInteractivitySummary` เพื่อดูแอปที่อยู่เบื้องหน้า ระยะเวลา และปริมาณการป้อนข้อมูล
   และอ่านเหตุการณ์การเปิดแอปเพื่อดูโปรแกรมที่เริ่มทำงาน
4. ดู `Tags` ที่เป็น Software Setup and Inventory เพื่อดูซอฟต์แวร์ที่ติดตั้ง อัปเดต หรือถอนการติดตั้ง
5. ยืนยันด้วย [เว็บเบราว์เซอร์](browser.md), [ไทม์ไลน์ของ Windows](activities-cache.md),
   [SRUM](srum.md), [Prefetch](prefetch.md) และ event log

## เวอร์ชันที่ทดสอบ { #tested-versions }

- ฐานข้อมูลสาธารณะของ Plaso: Windows 10 build 19041, `user_version` 11, เหตุการณ์ของ Windows และ
  Microsoft Edge 2,526 รายการ โดยค่าตรงกับการทดสอบของ Plaso
- ฐานข้อมูลของ VM ในแล็บ: Windows 11 build 26300, `user_version` 12 พร้อมไฟล์ `-wal`
  เหตุการณ์หกรายการจากฐานข้อมูลนี้ถูกเก็บไว้ในการทดสอบ โดยแทนที่ตัวระบุแล้ว
- ฐานข้อมูลสังเคราะห์ ได้แก่ แท็กในสองภาษา หมวดหมู่ การอ้างอิง producer และกลุ่ม provider
  ที่ชี้ไปยังค่าที่ไม่มีอยู่ เพย์โหลดที่ไม่ใช่ JSON หรือยาวเกินไป เวลาที่ขาดหาย เหตุการณ์ที่ถูกลบและที่ยังไม่ได้ commit
  ตารางเหตุการณ์ที่ไม่มีตารางอ้างอิง และไฟล์ที่เสียหาย ไฟล์ที่หายไป และไฟล์ชนิดอื่น

ผลลัพธ์ได้รับการเปรียบเทียบกับการอ่านอย่างอิสระด้วยโมดูล `sqlite3` ของ Python ดู
[การตรวจสอบความถูกต้องของพาร์เซอร์](../resources/validation.md#diagnostic-data)

## รายละเอียดเพิ่มเติม { #further-details }

- [Microsoft — ภาพรวมของ Diagnostic Data Viewer](https://learn.microsoft.com/en-us/windows/privacy/diagnostic-data-viewer-overview)
- [SQLite — Write-Ahead Logging](https://www.sqlite.org/wal.html)
- [Plaso — พาร์เซอร์ EventTranscript](https://github.com/log2timeline/plaso/blob/main/plaso/parsers/sqlite_plugins/windows_eventtranscript.py)
