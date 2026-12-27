# ดัชนี Windows Search { #windows-search-index }

## สิ่งที่ดัชนีบันทึกไว้ { #what-the-index-records }

Windows Search (บริการ `WSearch`) จะรวบรวมข้อมูล (crawl) จากโปรไฟล์ผู้ใช้ เมนู Start กล่องจดหมายของ Outlook ประวัติของ Internet Explorer ไฟล์ออฟไลน์ และสิ่งอื่นใดที่อยู่ในขอบเขตของมัน แล้วเก็บสิ่งที่อ่านได้ไว้ในดัชนี จนถึง Windows 11 21H2 ดัชนีคือ `Windows.edb` ซึ่งเป็นฐานข้อมูล ESE ส่วน Windows 11 22H2 ขึ้นไปเก็บตารางชุดเดียวกันไว้ในฐานข้อมูล SQLite ได้แก่ property store ใน `Windows.db` และตาราง gatherer ใน `Windows-gather.db` สองส่วนของดัชนีมีความสำคัญต่อการตรวจสอบ:

- **property store** (`SystemIndex_PropertyStore` หรือ `SystemIndex_0A` บน Windows 7 หรือ `SystemIndex_1_PropertyStore` ใน `Windows.db` ซึ่งมีหนึ่งแถวต่อหนึ่งค่า) ซึ่งเก็บคุณสมบัติที่ทำดัชนีไว้ของแต่ละรายการ ได้แก่ พาธ ชื่อ ชนิด และขนาด เจ้าของ เวลาสร้าง แก้ไข และเข้าถึงที่ตัวสร้างดัชนี (indexer) คัดลอกมาจากไฟล์ เวลาที่ตัวสร้างดัชนีอ่านรายการนั้น ชื่อเรื่องและผู้เขียนของเอกสาร ส่วนต้นของข้อความ ชื่อคอมพิวเตอร์ และคุณสมบัติ (property) อื่นอีกหลายร้อยรายการ
- ตาราง **gatherer** (`SystemIndex_Gthr`, `SystemIndex_GthrPth`) ซึ่งเป็นระเบียนของ crawler เองสำหรับแต่ละรายการ ได้แก่ พาธแบบ URL เวลาแก้ไขขณะที่ถูกจัดเข้าคิว หมายเลขและแฟล็กของการรวบรวม (crawl) และตัวนับการลบ

รายการจะยังคงอยู่ในดัชนีหลังจากไฟล์ ข้อความ หรือหน้าเว็บหายไปแล้ว จนกว่า crawler จะสังเกตเห็นการลบ ดัชนีจึงระบุชื่อไฟล์ที่ไม่มีอยู่แล้ว พร้อมเมทาดาทาและข้อความที่คัดมาบางส่วน ตามสภาพ ณ เวลาที่ทำดัชนี

<span class="evidence-strength">ข้อสรุปที่ดีที่สุด:</span> ตัวสร้างดัชนีได้อ่านรายการที่พาธที่บันทึกไว้ พร้อมเมทาดาทาที่บันทึกไว้ ณ เวลา `GatherTime` บนคอมพิวเตอร์ที่ระบุชื่อ ดัชนีแสดงว่าไฟล์มีอยู่และมีเนื้อหาอะไร แต่ไม่ได้แสดงว่าผู้ใช้เปิดไฟล์นั้น

## ตำแหน่งและการเก็บรวบรวม { #location-and-collection }

```text
C:\ProgramData\Microsoft\Search\Data\Applications\Windows\Windows.edb
C:\ProgramData\Microsoft\Search\Data\Applications\Windows\Windows.db
C:\ProgramData\Microsoft\Search\Data\Applications\Windows\Windows-gather.db
```

Windows 7 ถึง Windows 11 21H2 และ Windows Server รุ่นที่ออกในปีเดียวกัน เก็บดัชนีไว้ใน `Windows.edb` ซึ่ง `parse-ese windows-search` เป็นผู้อ่าน ส่วน Windows 11 22H2 ขึ้นไปเก็บไว้ในฐานข้อมูล SQLite ในโฟลเดอร์เดียวกัน ซึ่ง `parse-sqlite windows-search` เป็นผู้อ่าน ได้แก่ `Windows.db` และ `Windows-gather.db` ที่อยู่ข้างกัน โดยแต่ละไฟล์มีไฟล์ `-wal` ของตนเอง ส่วน `Windows-usn.db` ที่อยู่ในโฟลเดอร์เดียวกันจะไม่ถูกอ่าน ระบบที่อัปเกรดเป็น 22H2 อาจยังเก็บ `Windows.edb` เดิมไว้ข้างฐานข้อมูลใหม่

ให้เก็บรวบรวมโฟลเดอร์ `Applications\Windows` ทั้งหมดจากอิมเมจดิสก์ Volume Shadow Copy หรือหลังจากหยุดบริการ `WSearch` แล้ว เพราะฐานข้อมูลถูกเปิดค้างไว้ขณะที่บริการทำงาน การเปลี่ยนแปลงล่าสุดของ `Windows.edb` จะมีอยู่เฉพาะในบันทึกธุรกรรม `MSS*.log` เมื่อบันทึกเหล่านี้และ `MSS.chk` อยู่ข้างดัชนีที่อยู่ในสถานะ dirty Juntei จะเล่นซ้ำบันทึกในหน่วยความจำโดยไม่เปลี่ยนแปลงไฟล์ใด ๆ (ดู [การเล่นซ้ำล็อก ESE](../commands/ese-recover.md)) หากไม่มีไฟล์เหล่านี้ หรือเมื่อใช้ `--no-log-replay` ดัชนีจะยังอยู่ในสถานะ dirty และเอาต์พุตจะระบุเช่นนั้นและอ่านสิ่งที่อยู่บนดิสก์ ส่วนการเปลี่ยนแปลงล่าสุดของฐานข้อมูล SQLite จะอยู่ในไฟล์ `-wal` ของแต่ละฐานข้อมูล ซึ่ง Juntei อ่านโดยไม่เปลี่ยนแปลงทั้งไฟล์เหล่านั้นและตัวฐานข้อมูล ให้เก็บรวบรวมไฟล์เหล่านี้ไปพร้อมกับฐานข้อมูล มิฉะนั้นการเปลี่ยนแปลงเหล่านั้นจะขาดหายไป เมื่อใช้ `-d` แต่ละคำสั่งจะอ่านดัชนีทุกไฟล์ในรูปแบบของตนไม่ว่าจะอยู่ลึกเพียงใด และระบุชื่อดัชนีในอีกรูปแบบหนึ่งไว้สำหรับอีกคำสั่งหนึ่ง `auto-parse` อ่านทั้งสองรูปแบบลงในเอาต์พุตเดียวกัน ใช้ `-f` สำหรับไฟล์เดียว

## ข้อควรระวังสำหรับนักวิเคราะห์ { #analyst-cautions }

- วิเคราะห์สำเนาหลักฐานที่ไม่มีการเปลี่ยนแปลง Juntei ใช้การแมปไฟล์เข้าหน่วยความจำเพื่อให้อ่านได้อย่างมีประสิทธิภาพ ห้ามแก้ไขหรือตัดทอนฐานข้อมูลระหว่างอ่าน
- `GatherTime` คือเวลาที่ตัวสร้างดัชนีอ่านรายการ ไม่ใช่เวลาที่ผู้ใช้สร้าง เปลี่ยนแปลง หรือเปิดรายการนั้น การทำดัชนีทำงานอยู่เบื้องหลัง มักเกิดขึ้นหลังการเปลี่ยนแปลงหลายนาทีถึงหลายชั่วโมง และจะหยุดชั่วคราวขณะที่คอมพิวเตอร์กำลังทำงานหนักหรือใช้แบตเตอรี่
- `DateCreated`, `DateModified` และ `DateAccessed` เป็นสำเนาที่ตัวสร้างดัชนีคัดลอกมาจากไฟล์ ค่าเหล่านี้จะถูกปรับปรุงใหม่เมื่อรายการถูกทำดัชนีอีกครั้ง จึงอธิบายไฟล์ ณ เวลา `GatherTime`
- `ItemPath` คือพาธสำหรับแสดงผล ส่วน `ItemURL` และ `GatherPath` คือ URL ของ crawler ได้แก่ `file:` สำหรับไฟล์ (โดยวอลุ่มอยู่ในรูป `[GUID]` บน Windows 8 ขึ้นไป), `iehistory://{SID}/` สำหรับประวัติของ Internet Explorer, `mapi://` สำหรับรายการของ Outlook, `csc://{SID}/` สำหรับไฟล์ออฟไลน์ และ `winrt://{SID}/` สำหรับเนื้อหาของแอป Windows
- `User` คือโปรไฟล์ที่ระบุชื่อในพาธของรายการ (`C:\Users\<name>\…`) เป็นตำแหน่งที่รายการอยู่ ไม่ใช่ผู้ที่สร้างรายการ ส่วน `FileOwner` คือเจ้าของไฟล์ตามที่ตัวสร้างดัชนีเห็น
- `AutoSummary` คือส่วนต้นของข้อความในรายการ อาจอ้างถึงเอกสารที่ถูกลบหรือเข้ารหัสไปแล้วในภายหลัง และเป็นข้อความที่คัดมาแบบถูกตัดสั้น ไม่ใช่ตัวเอกสาร
- ฐานข้อมูลที่อยู่ในสถานะ dirty ซึ่งอ่านโดยไม่มีบันทึกของตนอาจมีเพจที่เพจกิ่ง (branch page) ยังไปไม่ถึง Juntei จะไล่ตามสายโซ่ของเพจใบ (leaf page) เอง และระบุในสรุปว่าอ่านได้กี่เพจด้วยวิธีนี้ การเปลี่ยนแปลงล่าสุดของฐานข้อมูลยังคงอยู่ในบันทึกธุรกรรม
- รายการในตาราง gatherer ที่ไม่มีแถวใน property store (`InTables` เป็น `Gthr`) คือรายการที่ถูกจัดเข้าคิวหรือถูกรวบรวมแล้ว แต่คุณสมบัติยังไม่ถูกเขียนหรือถูกลบออกไปแล้ว พาธ ชื่อ และเวลาของ gatherer ยังคงอยู่
- Windows 7 เก็บสตริงในการเข้ารหัส (encoding) แบบบีบอัดและปิดบังของตนเอง Juntei ถอดรหัสค่าเหล่านี้ ค่าที่ถอดรหัสไม่ได้จะคงอยู่ในรูปเลขฐานสิบหก พร้อมหมายเหตุใน `Problems`
- ดัชนี SQLite ระบุชนิดของแต่ละคุณสมบัติไว้ในตารางเมทาดาทา และ Juntei ถอดรหัสทุกค่าตามชนิดนั้น ค่าที่ไม่ตรงกับชนิดของตนจะคงอยู่ตามที่จัดเก็บไว้ พร้อมหมายเหตุใน `Problems` `System_ThumbnailCacheId` เป็นตัวเลขเมื่ออ่านจากดัชนีทั้งสองแบบ [แคชรูปขนาดย่อ](thumbcache.md#link-a-thumbnail-to-its-file) อธิบายวิธีจับคู่ค่านี้กับแคชรูปขนาดย่อ

## วิเคราะห์ด้วย Juntei { #parse-with-juntei }

```text
Usage: juntei parse-ese windows-search <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Directory to search recursively for Windows Search indexes
                         (Windows.edb; the SQLite Windows.db of Windows 11 22H2 and later is
                         named for parse-sqlite windows-search)
  -f, --file <FILE>      File path to one Windows.edb

Output:
  -o, --output <FILE>       Save every indexed item to this file
  -t, --output-type <TYPE>  csv (default), json, or jsonl
  -C, --clobber             Overwrite the output file when saving
```

```text
Usage: juntei parse-sqlite windows-search <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Directory to search recursively for Windows Search indexes (Windows.db
                         with Windows-gather.db in the same folder; Windows.edb is named for
                         parse-ese windows-search)
  -f, --file <FILE>      File path to one Windows.db or Windows-gather.db (the other one and
                         each one's -wal file next to it are read too)

Output:
  -o, --output <FILE>       Save every indexed item to this file
  -t, --output-type <TYPE>  csv (default), json, or jsonl
  -C, --clobber             Overwrite the output file when saving
```

```bash
juntei parse-ese windows-search -f Windows.edb -o windows-search.csv
juntei parse-sqlite windows-search -f Windows.db -o windows-search-22h2.csv
juntei parse-sqlite windows-search -d evidence/ -t jsonl \
  | jq 'select(.Store == "file") | {ItemPath, DateModified, GatherTime, FileOwner, AutoSummary}'
```

CSV เป็นรูปแบบไฟล์เริ่มต้น เมื่อใช้ `-t csv`, `-t json` หรือ `-t jsonl` โดยไม่มี `-o` จะเขียนระเบียนไปยัง stdout หากไม่มีทั้งสองตัวเลือกจะแสดงเพียงสรุป เพิ่ม `-C` เพื่อเขียนทับเอาต์พุตที่มีอยู่ เอาต์พุตจะไม่ถูกเขียนทับไฟล์อินพุตใด ๆ เลย แม้จะใช้ `-C`

Juntei เขียนหนึ่งระเบียนต่อรายการที่ทำดัชนีไว้หนึ่งรายการ โดยเชื่อม (join) property store กับตาราง gatherer ด้วยตัวระบุของรายการ ทั้งสองคำสั่งเขียนฟิลด์ชุดเดียวกัน ผลลัพธ์จาก Windows ทุกเวอร์ชันจึงรวมอยู่ในตารางเดียวได้ สรุปจะนับฐานข้อมูลตามสคีมา ฐานข้อมูลที่อยู่ในสถานะ dirty ฐานข้อมูล SQLite ที่อ่านพร้อม write-ahead log รายการที่อยู่ในทั้งสองตาราง รายการที่อยู่เฉพาะใน gatherer และเฉพาะใน property store โฟลเดอร์ รายการที่ถูกทำเครื่องหมายว่าลบแล้ว รายการต่อ store รายการที่ไม่มีเวลาที่จัดเก็บไว้ และปัญหา

`parse-sqlite windows-search -f` รับฐานข้อมูล SQLite ไฟล์ใดไฟล์หนึ่งก็ได้ และอ่านอีกไฟล์หนึ่งที่อยู่ข้างกันด้วย แม้ทั้งสองไฟล์จะถูกเปลี่ยนชื่อในแบบเดียวกัน (`Host-Windows.db` กับ `Host-Windows-gather.db`) หากไม่มี `Windows-gather.db` รายการจะไม่มีฟิลด์ของ gatherer หากไม่มี `Windows.db` จะอ่านเฉพาะระเบียนของ gatherer เพียงอย่างเดียว

ความเสียหายไม่ทำให้การทำงานหยุดลง ฐานข้อมูลที่ถูกตัดสั้นจะเก็บรายการที่เพจที่เหลืออยู่มีไว้ และสรุปจะบอกว่าอ่านอะไรไม่ได้ ไฟล์ชื่อ `Windows.edb` หรือ `Windows.db` ที่ไม่ใช่ดัชนี Windows Search จะถูกรายงานและข้ามไป ฐานข้อมูลอื่นยังคงถูกอ่านตามปกติ

## ฟิลด์เอาต์พุต { #output-fields }

| ฟิลด์ | การตีความ |
|---|---|
| `DocumentID` | ตัวระบุของรายการในดัชนี ได้แก่ `WorkID` ของ property store (`DocID` บน Windows 7, `WorkId` ใน `Windows.db`) และ `DocumentID` ของแถว gatherer |
| `InTables` | `Gthr+PropertyStore`, `Gthr` (รายการที่ถูกจัดเข้าคิวหรือรวบรวมแล้วแต่ไม่มีคุณสมบัติ) หรือ `PropertyStore` |
| `ItemPath` | `System_ItemPathDisplay` คือพาธตามที่ Windows แสดง ว่างเปล่าเมื่อ property store ไม่มีแถวของรายการนั้น |
| `ItemURL` | `System_ItemUrl` คือ URL ของ crawler สำหรับรายการ (`file:`, `iehistory://`, `mapi://`, `csc://`, `winrt://`) |
| `GatherPath` | พาธของ gatherer ซึ่งประกอบขึ้นจากต้นไม้ขอบเขต (scope) และชื่อไฟล์ของแถว |
| `Name` | `System_ItemName` หรือชื่อไฟล์ของแถว gatherer |
| `ItemType`, `ItemTypeText` | `System_ItemType` (นามสกุลไฟล์ หรือ `Directory`) และชื่อสำหรับแสดงผล |
| `Kind` | `System_Kind` ได้แก่ `document`, `folder`, `link`, `program`, `email`, `picture`, … หากมีหลายค่าจะเชื่อมด้วย `\|` |
| `MimeType` | `System_MIMEType` |
| `Store` | `System_Search_Store` ได้แก่ `file`, `mapi` (Outlook), `iehistory`, `csc` (ไฟล์ออฟไลน์) หรือ `winrt` (แอป Windows) |
| `IsFolder`, `IsDeleted` | `System_IsFolder` และ `System_IsDeleted` ตามที่จัดเก็บไว้ |
| `DeletedCount` | ตัวนับการลบของแถว gatherer |
| `Size` | `System_Size` เป็นไบต์ ว่างเปล่าสำหรับโฟลเดอร์ ซึ่งเก็บค่าตัวแทน (placeholder) ไว้ |
| `FileAttributes` | `System_FileAttributes` เป็นตัวเลข (16 ไดเรกทอรี, 32 อาร์ไคฟ์, 2 ซ่อน, …) |
| `FileOwner` | `System_FileOwner` (`DOMAIN\user`) ตามที่ตัวสร้างดัชนีอ่านได้ |
| `DateCreated`, `DateModified`, `DateAccessed` | เวลาของไฟล์ตามที่ตัวสร้างดัชนีคัดลอกมา (UTC) |
| `ItemDate` | `System_ItemDate` คือวันที่ของตัวรายการเอง เช่น เวลาส่งของข้อความ หรือวันที่ถ่ายของรูปภาพ สำหรับไฟล์มักเป็นเวลาแก้ไขละเอียดถึงระดับวินาที |
| `GatherTime` | `System_Search_GatherTime` คือเวลาที่ตัวสร้างดัชนีอ่านรายการ (UTC) |
| `GatherLastModified` | `LastModified` ของแถว gatherer คือเวลาแก้ไขของรายการขณะที่ crawler จัดเข้าคิว (UTC) ค่า 0 หรือ 1 ติกหมายถึงยังไม่ได้ตั้งเวลา และจะเก็บไว้เฉพาะในข้อมูลดิบของตัวรวบรวม |
| `Title`, `Author` | `System_Title` และ `System_Author` |
| `AutoSummary` | `System_Search_AutoSummary` คือส่วนต้นของข้อความในรายการ |
| `CompName` | `System_ComputerName` คือคอมพิวเตอร์ที่เป็นเจ้าของดัชนี |
| `TargetURL`, `DateVisited` | URL และเวลาเข้าชมของรายการประวัติ Internet Explorer (`System_Link_TargetUrl`, `System_Link_DateVisited`) |
| `ActivityApp`, `ActivityText`, `ActivityContentURI`, `ActivityStartTime`, `ActivityEndTime` | รายการประวัติกิจกรรมของ Windows 10 (`System_Activity_*`, `System_ActivityHistory_*`) |
| `User`, `UserSource` | โปรไฟล์ที่ระบุชื่อในพาธของรายการ และพาธที่อ่านค่านั้นมา (`ItemPath`, `ItemURL` หรือ `GatherPath`) ว่างเปล่าเมื่ออยู่นอกโปรไฟล์ |
| `ScopeID`, `SDID` | ตัวระบุขอบเขต (scope) และตัวบอกความปลอดภัยของแถว gatherer |
| `CrawlNumber` | `CrawlNumberCrawled` ของแถว gatherer |
| `GatherFlags` | `TransactionFlags` ของแถว gatherer เป็นตัวเลข 32 บิตแบบมีเครื่องหมาย (signed) ในทั้งสองรูปแบบ |
| `Priority` | ลำดับความสำคัญของการรวบรวมสำหรับรายการที่ยังอยู่ในคิว ESE จะทำเครื่องหมายเป็น NULL เมื่อรายการถูกรวบรวมแล้ว จึงว่างเปล่าสำหรับรายการส่วนใหญ่ |
| `PropertyCount` | จำนวนคุณสมบัติที่ property store เก็บไว้สำหรับรายการนั้น |
| `OtherProperties` | คุณสมบัติอื่นทั้งหมด ในรูป `Name=Value` คั่นด้วย `; ` |
| `SourceFile` | ฐานข้อมูลที่อ่าน เป็นพาธสัมพัทธ์จากไดเรกทอรีอินพุต หรือชื่อไฟล์เมื่อใช้ `-f` สำหรับดัชนี SQLite คือ `Windows.db` หรือ `Windows-gather.db` เมื่ออ่านไฟล์นั้นเพียงไฟล์เดียว |
| `Problems` | ค่าที่ถอดรหัสไม่ได้ เวลาที่ไม่ใช่เวลา แถวซ้ำ และความเสียหาย ห้ามซ่อนไว้ ตรวจสอบคำเตือนของฐานข้อมูลเกี่ยวกับไฟล์ WAL ที่หายไปหรือเฟรมที่ถูกข้าม หลังเช็กพอยต์ การไม่มีไฟล์ WAL อาจเป็นเรื่องปกติ |

JSON และ JSONL มีฟิลด์เดียวกันโดยค่ามีชนิดข้อมูล ตัวเลขยังคงเป็นตัวเลข และค่าที่ขาดหายเป็น `null` แทนที่จะมี `OtherProperties` จะมี `Properties` ซึ่งเป็นคุณสมบัติทุกรายการของรายการนั้นพร้อมชื่อ ตัวระบุที่เป็นตัวเลข ชนิด (ชนิดคอลัมน์ของ ESE หรือชนิดของ variant เช่น `VT_LPWSTR` หรือ `VT_FILETIME` ในดัชนี SQLite) และค่า และสำหรับเวลาจะมีจำนวน tick ดิบของ FILETIME ไว้ข้างเวลาที่อ่านได้ `Gather` เก็บคอลัมน์ของแถว gatherer

## พฤติกรรมในไทม์ไลน์ { #timeline-behavior }

`auto-parse` บันทึกระเบียนของทั้งสองรูปแบบเป็น `FileExistence/WindowsSearch.csv` (หรือ `.json`/`.jsonl`) และเพิ่มลงในไทม์ไลน์แบบรวม `-j` ส่วน `super-timeline` สร้างเหตุการณ์จาก `DateCreated`, `DateModified` และ `DateAccessed` (เวลาของไฟล์ตามที่ Windows Search บันทึกไว้) จาก `GatherTime` (เวลาที่รายการถูกทำดัชนี) จาก `DateVisited` ของรายการประวัติ Internet Explorer และจาก `ActivityStartTime` และ `ActivityEndTime` ของกิจกรรม `GatherLastModified` จะกลายเป็นเหตุการณ์เฉพาะสำหรับรายการที่ property store ไม่มีเวลาแก้ไขให้ รายการที่ไม่มีเวลาใดเลยในกลุ่มนี้จะยังอยู่ในเอาต์พุตที่วิเคราะห์แล้ว และนับเป็นรายการที่ไม่มีเวลา

## กลยุทธ์การตรวจสอบ { #investigation-strategy }

1. กรอง `Store` ให้เป็น `file` แล้วค้นหาไฟล์ ชื่อ และคำที่เกี่ยวข้องกับคดีใน `ItemPath`, `Name` และ `AutoSummary` ดัชนีระบุชื่อไฟล์ที่ถูกลบไปแล้วในภายหลังด้วย
2. อ่าน `GatherTime` เป็นเวลาล่าสุดที่ไฟล์มีอยู่พร้อมเมทาดาทาที่บันทึกไว้ และอ่าน `DateModified` เป็นเวลาแก้ไขของไฟล์ ณ ขณะนั้น
3. ใช้ `FileOwner` และ `User` เพื่อเชื่อมโยงไฟล์กับบัญชี แล้วยืนยันด้วย `$MFT`, USN Journal และ `$Secure:$SDS`
4. สำหรับอีเมล (`Store` เป็น `mapi`) และประวัติ Internet Explorer (`iehistory`) ให้เชื่อมโยงต่อไปยังไฟล์ของ Outlook และ WebCache เพื่อดูระเบียนฉบับเต็ม
5. เปรียบเทียบดัชนีระหว่างโฮสต์ `CompName` ระบุชื่อคอมพิวเตอร์ที่เป็นเจ้าของดัชนี และดัชนีที่เก็บรวบรวมจากอิมเมจจะระบุชื่อไฟล์บนอิมเมจนั้น

## เวอร์ชันที่ทดสอบ { #tested-versions }

การทดสอบใช้ดัชนีสาธารณะที่มีผลลัพธ์ซึ่งเครื่องมืออื่นอ่านได้อย่างอิสระ:

- ดัชนี Windows 7 ของ plaso (`SystemIndex_0A`) ตรวจสอบเทียบกับ `esedbexport` ของ libyal รวมถึงการเข้ารหัสสตริงของ Windows 7
- ดัชนี Windows 10 ของ DFIRArtifactMuseum ซึ่งปล่อยไว้ในสถานะ dirty ตรวจสอบเทียบกับ SIDR ของ Stroz Friedberg และดัชนี Windows 11 ของแหล่งเดียวกัน (รูปแบบ ESE รุ่นแก้ไข 200) ตรวจสอบเทียบกับ `esedbexport`
- ดัชนี SQLite ของ Windows 11 22H2 ของ DFIRArtifactMuseum ตรวจสอบเทียบกับโมดูล `sqlite3` ของ Python และการถอดรหัสทุกค่าโดยอิสระ (ครบทั้ง 572 รายการและ 20,646 ค่า) และเทียบกับปลั๊กอิน `search` ของ dissect.target ของ Fox-IT
- ฐานข้อมูล SQLite คู่สังเคราะห์ที่แถวล่าสุดมีอยู่เฉพาะใน write-ahead log พร้อมค่าที่ไม่ตรงกับชนิดของตน
- ฐานข้อมูลที่ถูกตัดสั้น ฐานข้อมูลว่าง หรือฐานข้อมูลชนิดอื่น

## รายละเอียดเพิ่มเติม { #further-details }

- [Microsoft — ภาพรวม Windows Search](https://learn.microsoft.com/en-us/windows/win32/search/-search-3x-wds-overview)
- [Microsoft — Extensible Storage Engine](https://learn.microsoft.com/en-us/windows/win32/extensible-storage-engine/extensible-storage-engine)
- [SQLite — รูปแบบไฟล์ฐานข้อมูล](https://www.sqlite.org/fileformat2.html)
- [Microsoft — PROPVARIANT และชนิดของ variant](https://learn.microsoft.com/en-us/windows/win32/api/propidlbase/ns-propidlbase-propvariant)
- [libesedb — รูปแบบไฟล์ฐานข้อมูล ESE](https://github.com/libyal/libesedb/blob/main/documentation/Extensible%20Storage%20Engine%20%28ESE%29%20Database%20File%20%28EDB%29%20format.asciidoc)
- [esedb-kb — Windows Search](https://github.com/libyal/esedb-kb/blob/main/documentation/Windows%20Search.asciidoc)
- [Stroz Friedberg — SIDR](https://github.com/strozfriedberg/sidr)
- [Microsoft — ซอร์สโค้ด Extensible Storage Engine](https://github.com/microsoft/Extensible-Storage-Engine)
