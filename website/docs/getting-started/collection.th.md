# การเก็บรวบรวมหลักฐาน { #collecting-evidence }

Juntei พาร์สไฟล์ที่รวบรวมจาก Windows แล้ว ใช้เครื่องมือเก็บหลักฐานที่เชื่อถือได้และรักษาเมทาดาทาต้นฉบับเมื่อทำได้

[auto-parse --vhdx](../commands/auto-parse.md#vhdx-disk-images): Linux / macOS / Windows.

[auto-parse --e01](../commands/auto-parse.md#e01-and-ex01-disk-images): Linux / macOS / Windows.

## ตำแหน่งทั่วไป { #common-locations }

| อาร์ติแฟกต์ | ตำแหน่งทั่วไป |
|---|---|
| Amcache | `C:\Windows\AppCompat\Programs\Amcache.hve` |
| `$MFT` | ไฟล์เมทาดาทาของวอลุ่ม NTFS `C:\$MFT` |
| `$LogFile` | ไฟล์เมทาดาทาของวอลุ่ม NTFS `C:\$LogFile` |
| Prefetch | `C:\Windows\Prefetch\*.pf` |
| USN Journal | สตรีมเมทาดาทาของ NTFS `C:\$Extend\$UsnJrnl:$J` |
| SRUM | `C:\Windows\System32\sru\SRUDB.dat` |
| การบันทึกการเข้าถึงของผู้ใช้ (Windows Server) | `C:\Windows\System32\LogFiles\Sum\` |
| Internet Explorer และ Edge รุ่นเก่า (WebCache) | `%LOCALAPPDATA%\Microsoft\Windows\WebCache\` |
| ดัชนี Windows Search | `C:\ProgramData\Microsoft\Search\Data\Applications\Windows\Windows.edb` (Windows 7 ถึง 11 21H2 ส่วน `Windows.db` และ `Windows-gather.db` ตั้งแต่ 22H2) |
| ไทม์ไลน์ของ Windows | `%LOCALAPPDATA%\ConnectedDevicesPlatform\<account folder>\ActivitiesCache.db` พร้อมไฟล์ `-wal` และ `-shm` |
| การแจ้งเตือนของ Windows | `%LOCALAPPDATA%\Microsoft\Windows\Notifications\wpndatabase.db` พร้อมไฟล์ `-wal` และ `-shm` |
| Outlook | `%LOCALAPPDATA%\Microsoft\Outlook\*.ost`, `%USERPROFILE%\Documents\Outlook Files\*.pst` (`%LOCALAPPDATA%\Microsoft\Outlook\*.pst` ก่อน Outlook 2010), `%APPDATA%\Microsoft\Templates\*.oft` และไฟล์ `.msg` ไม่ว่าจะถูกบันทึกไว้ที่ใด |
| เว็บเบราว์เซอร์ | `%LOCALAPPDATA%\Google\Chrome\User Data\`, `%LOCALAPPDATA%\Microsoft\Edge\User Data\`, `%APPDATA%\Mozilla\Firefox\Profiles\` และโฟลเดอร์โปรไฟล์ของเบราว์เซอร์อื่น ๆ |
| LNK / Recent | `%APPDATA%\Microsoft\Windows\Recent\*.lnk` และตำแหน่งอื่นของผู้ใช้/ระบบ |
| Jump Lists | `%APPDATA%\Microsoft\Windows\Recent\AutomaticDestinations` และ `CustomDestinations` |
| แคชบิตแมปของ RDP | `%LOCALAPPDATA%\Microsoft\Terminal Server Client\Cache\` |
| ถังรีไซเคิล | `$Recycle.Bin\<SID>\$I*` และ `$R*` บนทุกวอลุ่ม |
| ShimCache | ไฮฟ์ `SYSTEM`: `...\Session Manager\AppCompatCache\AppCompatCache` |
| การกักกันของ Defender | `C:\ProgramData\Microsoft\Windows Defender\Quarantine` |
| ฐานข้อมูล Active Directory (domain controller) | `C:\Windows\NTDS\ntds.dit` พร้อม `edb*.log` และ `edb.chk` |
| SYSVOL (domain controller) | `C:\Windows\SYSVOL\domain\Policies\` (`SYSVOL_DFSR` บนโดเมนที่ย้ายไปใช้ DFSR แล้ว) |
| แคชนโยบายกลุ่มและนโยบายภายในเครื่อง | `C:\Windows\System32\GroupPolicy\` |
| รีจิสทรีระดับเครื่อง | `C:\Windows\System32\config\SYSTEM`, `SOFTWARE`, `SAM`, `SECURITY` |
| รีจิสทรีของผู้ใช้ | `%USERPROFILE%\NTUSER.DAT`, `%LOCALAPPDATA%\Microsoft\Windows\UsrClass.dat` |

## ไฟล์ที่ต้องเก็บรวบรวมไปด้วยกัน { #files-that-must-travel-together }

โดยค่าเริ่มต้น Juntei จะพยายามเล่นบันทึกธุรกรรมซ้ำในหน่วยความจำสำหรับฐานข้อมูล ESE ด้านล่าง ให้เก็บบันทึกที่ตรงกันครบทุกลำดับและไฟล์จุดตรวจสอบพร้อมกับฐานข้อมูลแต่ละชุด หากเล่นซ้ำไม่ได้ Juntei จะแจ้งเหตุผลและอ่านฐานข้อมูลเดิม ตรวจสอบสถานะการเล่นซ้ำก่อนสรุปว่าข้อมูลรวมการเปลี่ยนแปลงล่าสุดแล้ว

- เก็บรวบรวมไฮฟ์รีจิสทรีพร้อมไฟล์ `.LOG`, `.LOG1` และ `.LOG2` ที่อยู่ข้างกัน Juntei สามารถเล่นซ้ำบันทึก
  สำหรับคำสั่งรีจิสทรีและ ShimCache ได้เมื่อไฮฟ์อยู่ในสถานะ dirty
- เก็บรวบรวม `SRUDB.dat` ของ SRUM พร้อมบันทึกธุรกรรม `SRU*.log` และ `SRU.chk` ที่อยู่ข้างกัน เมื่อฐานข้อมูล
  อยู่ในสถานะ dirty Juntei จะเล่นซ้ำบันทึกในหน่วยความจำ หากไม่มีบันทึกเหล่านี้ เรคคอร์ดที่มีอยู่เฉพาะในบันทึกจะใช้ไม่ได้
- เก็บรวบรวม `$MFT` ไปพร้อมกับ `$Extend/$J` เมื่อทำได้ เรคคอร์ด USN จัดเก็บ parent file reference
  ไม่ใช่พาธที่สมบูรณ์ MFT จะช่วยให้ resolve พาธได้ดีขึ้น
- เก็บรวบรวม `$LogFile` พร้อมกับ `$MFT` ของวอลุ่มเดียวกันในเวลาที่ใกล้เคียงกันที่สุด `$LogFile` วนทับ
  อย่างรวดเร็ว การเก็บรวบรวมที่ล่าช้าอาจทำให้เรคคอร์ด redo/undo ก่อนหน้าสูญหายไปทั้งหมด
- เก็บรวบรวม SRUM พร้อมไฮฟ์ `SOFTWARE` ที่ตรงกันเพื่อ resolve ชื่อบัญชีและชื่อโปรไฟล์ Wi-Fi
- เก็บรวบรวมไดเรกทอรี `Sum` ของการบันทึกการเข้าถึงของผู้ใช้ทั้งหมด เพราะ `SystemIdentity.mdb` ระบุชื่อบทบาทและ
  ฐานข้อมูล `{GUID}.mdb` รายปี เช่นเดียวกับ SRUM Juntei จะเล่นซ้ำบันทึกธุรกรรม `Svc*.log` และ `Svc.chk`
  ที่อยู่ข้างฐานข้อมูลที่อยู่ในสถานะ dirty
- เก็บรวบรวมฐานข้อมูลของเบราว์เซอร์พร้อมไฟล์ `-wal` ที่อยู่ข้างกัน (`places.sqlite-wal`,
  `cookies.sqlite-wal`) เพราะการเปลี่ยนแปลงล่าสุด และเพจเวอร์ชันเก่าที่ใช้กู้คืนรายการที่ถูกลบ
  จะอยู่ในไฟล์เหล่านั้นจนกว่าเบราว์เซอร์จะทำ checkpoint เท่านั้น
- เก็บรวบรวม `ActivitiesCache.db` พร้อมไฟล์ `ActivitiesCache.db-wal` ที่อยู่ข้างกัน เพราะบริการเก็บกิจกรรม
  ล่าสุดไว้ในไฟล์ `-wal` และบน Windows 11 ทุกตารางอาจอยู่ในไฟล์นั้น ขณะที่ไฟล์ฐานข้อมูลเป็นเพียงเพจว่าง
- เก็บรวบรวม `wpndatabase.db` พร้อมไฟล์ `wpndatabase.db-wal` ที่อยู่ข้างกัน เพราะการแจ้งเตือนล่าสุด
  และเพจเวอร์ชันเก่าที่ใช้กู้คืนการแจ้งเตือนที่ถูกลบจะอยู่ในไฟล์ `-wal` จนกว่า SQLite จะคัดลอกล็อกลงในฐานข้อมูล
  ซึ่งโดยค่าเริ่มต้นจะเกิดขึ้นเมื่อล็อกมีประมาณ 1,000 เพจ
- เก็บรวบรวมโฟลเดอร์ `WebCache` ทั้งหมด เพราะ Windows เปิด `WebCacheV01.dat` ค้างไว้ตลอดเวลาที่ผู้ใช้
  ลงชื่อเข้าใช้อยู่ และการเปลี่ยนแปลงล่าสุดจะมีอยู่เฉพาะในบันทึกธุรกรรม `V01*.log` ซึ่ง Juntei เล่นซ้ำในหน่วยความจำ
- เก็บรวบรวมโฟลเดอร์ `Applications\Windows` ทั้งหมดของ Windows Search จากอิมเมจ จาก Volume Shadow Copy
  หรือหลังจากหยุดบริการ `WSearch` แล้ว เพราะ `Windows.edb` ถูกเปิดค้างไว้ขณะที่บริการทำงาน และการเปลี่ยนแปลง
  ล่าสุดจะมีอยู่เฉพาะในบันทึกธุรกรรม `MSS*.log` ซึ่ง Juntei เล่นซ้ำในหน่วยความจำ บน Windows 11 22H2 ขึ้นไป
  การเปลี่ยนแปลงล่าสุดของ `Windows.db` และ `Windows-gather.db` จะอยู่ในไฟล์ `-wal` ของแต่ละไฟล์ ซึ่ง Juntei
  อ่านด้วย จึงให้เก็บรวบรวมไฟล์เหล่านี้ไปด้วย
- เก็บรวบรวมไฟล์ OST และ PST ของ Outlook ขณะที่ Outlook ปิดอยู่ หรือเก็บจากอิมเมจดิสก์หรือ Volume Shadow
  Copy เพราะ Outlook เปิดไฟล์เหล่านี้ค้างไว้ตลอดเวลาที่ทำงาน และให้ค้นหา PST นอกโฟลเดอร์เริ่มต้นด้วย
  เพราะผู้ใช้มักย้ายไฟล์เก็บถาวรไปไว้ในโฟลเดอร์ ไดรฟ์ และการแชร์ไฟล์อื่น
- เก็บรวบรวมโครงสร้าง `Quarantine` ของ Defender ทั้งหมด เพื่อให้จับคู่ Entries, ResourceData และ Resources ได้
- เก็บรวบรวมโฟลเดอร์ NTDS ทั้งหมดของ domain controller (`ntds.dit`, `edb*.log` ทุกไฟล์ และ `edb.chk`)
  ณ จุดเวลาเดียวกัน พร้อม SYSVOL จาก domain controller เครื่องเดียวกัน การเปลี่ยนแปลงล่าสุดของฐานข้อมูล
  อาจมีอยู่เฉพาะในบันทึกธุรกรรม ซึ่ง Juntei เล่นซ้ำในหน่วยความจำ ดู
  [ฐานข้อมูลที่อยู่ในสถานะ dirty](../commands/gpo-analysis.md#a-dirty-database)

## ข้อควรระวังสำหรับระบบที่กำลังทำงาน { #live-system-cautions }

ไฟล์ที่เปิดอยู่อาจเปลี่ยนแปลงระหว่างการคัดลอก ไฮฟ์รีจิสทรีและฐานข้อมูล ESE อาจอยู่ในสถานะ dirty ภายใน
ShimCache อาจยังไม่ flush รายการล่าสุดในหน่วยความจำจนกว่าจะปิดเครื่อง เครื่องมือเก็บรวบรวมทางนิติวิทยาศาสตร์
ที่ใช้ volume snapshot หรือการเข้าถึงข้อมูลดิบดีกว่าการคัดลอกไฟล์ตามปกติ

## ความปลอดภัย { #safety }

หลักฐานอาจมีมัลแวร์ ตัวอย่าง exploit ไฟล์ LNK ที่เป็นอันตราย และข้อความที่เป็นสูตรสเปรดชีต
ให้วิเคราะห์บนระบบที่แยกออกจากเครือข่าย อย่าเรียกใช้สตรีมที่กู้คืนมา และใช้ `--extract` เฉพาะเมื่อคุณ
ตั้งใจจะจัดการกับเนื้อหาที่เป็นอันตราย ให้เก็บรักษาต้นฉบับที่ไม่ได้แตะต้องแยกไว้ต่างหาก
