# การวิเคราะห์นโยบายกลุ่ม { #group-policy-analysis }

ผู้โจมตีที่ควบคุมโดเมนได้มักใช้นโยบายกลุ่มเพื่อเข้าถึงคอมพิวเตอร์ทุกเครื่องในคราวเดียว งานตามกำหนดเวลาแบบทันที (immediate
scheduled task) สคริปต์เริ่มระบบ (startup script) หรือผู้ดูแลระบบภายในเครื่องรายใหม่ที่อยู่ใน GPO
จะทำงานบนคอมพิวเตอร์ทุกเครื่องที่ GPO มีผลเมื่อมีการรีเฟรชนโยบายครั้งถัดไป `juntei gpo-analysis`
สร้างนโยบายกลุ่มขึ้นใหม่แบบออฟไลน์จาก `ntds.dit` ของ domain controller พร้อม SYSVOL
และคอมพิวเตอร์ที่เก็บรวบรวมมาเมื่อมีอยู่ เพื่อตอบคำถามต่อไปนี้


- มี GPO ใดอยู่บ้าง GPO ใดเปลี่ยนแปลง และการตั้งค่าแต่ละรายการเปลี่ยนแปลงเมื่อใดบน domain controller เครื่องใด
- GPO เหล่านั้นทำอะไร (งานตามกำหนดเวลา สคริปต์ กลุ่มภายในเครื่อง บริการ ค่ารีจิสทรี สิทธิ์ของผู้ใช้)
- GPO ถูกลิงก์ไว้ที่ใด และใครแก้ไขได้บ้าง
- GPO มีผลกับใคร และคอมพิวเตอร์แต่ละเครื่องที่เก็บรวบรวมมาระบุว่าได้นำอะไรไปใช้
- สิ่งใดมีอยู่ในแหล่งข้อมูลหนึ่งแต่ไม่มีในอีกแหล่งหนึ่ง (GPO ที่มีเฉพาะใน SYSVOL ลิงก์ไปยัง GPO ที่ไม่มีอยู่ หรือ GPO
  ที่มีเฉพาะในบันทึกธุรกรรมของฐานข้อมูลที่อยู่ในสถานะ dirty)

[คู่มือนโยบายกลุ่ม](../artifacts/group-policy-ad.md) อธิบายหลักฐาน ตารางทุกตาราง และระดับที่เชื่อถือค่าแต่ละค่าได้

## วิธีใช้งาน { #usage }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei gpo-analysis -f <NTDS.DIT> -o <DIR> [OPTIONS]

Input:
  -d, --directory <DIR>  Evidence directory: its ntds.dit databases, SYSVOL and collected computers are used
  -f, --file <FILE>      File path to one ntds.dit (the transaction logs beside it are searched as well)
      --sysvol <DIR>     SYSVOL: a Policies folder, the SYSVOL folder or a collection holding it
      --hosts <DIR>      Collected computers whose registry and Group Policy cache confirm what applied
      --no-log-replay    Read ntds.dit without replaying logs. Still search the logs for GPO GUIDs

Output:
  -o, --output <DIR>        Directory to save the tables in
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl
  -C, --clobber             Overwrite files when saving
      --affected-limit <N>  Save at most this many Affected rows per GPO (the counts in GPOs stay complete)
      --no-affected         Leave out the Affected table (the counts in GPOs stay complete)

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

## ตัวอย่าง { #examples }

```bash
# A domain controller's database alone
juntei gpo-analysis -f DC01/C/Windows/NTDS/ntds.dit -o gpo

# With SYSVOL and the collected computers
juntei gpo-analysis -f DC01/C/Windows/NTDS/ntds.dit --sysvol DC01/C/Windows/SYSVOL --hosts collection/ -o gpo

# A collection: the databases, SYSVOL and the computers are found in it
juntei gpo-analysis -d collection/ -o gpo -t jsonl

# A large domain: keep every count, save at most 1,000 Affected rows per GPO
juntei gpo-analysis -f ntds.dit -o gpo --affected-limit 1000
```

## อินพุต { #inputs }

- `-f` อ่านไฟล์ `ntds.dit` หนึ่งไฟล์และค้นหาบันทึกธุรกรรมกับจุดตรวจสอบที่เกี่ยวข้อง
- `-d` อ่าน `ntds.dit` ทุกไฟล์ภายใต้ไดเรกทอรี (แยกหนึ่งโฟลเดอร์ย่อยของเอาต์พุตต่อหนึ่งฐานข้อมูลเมื่อมีหลายไฟล์) โฟลเดอร์
  GPO ของ SYSVOL (`Policies\{GUID}` รวมถึงที่อยู่ภายใต้ `SYSVOL_DFSR`) และคอมพิวเตอร์ทุกเครื่องที่เก็บรวบรวมมา
  โดยค้นหาด้วยวิธีเดียวกับที่ `auto-parse` ใช้
- `--sysvol` ระบุ SYSVOL เมื่ออยู่ที่อื่น ได้แก่ โฟลเดอร์ `Policies` โฟลเดอร์ `SYSVOL` หรือชุดที่เก็บรวบรวมซึ่งมี SYSVOL
  อยู่ สำเนาในโฟลเดอร์ส่วนตัวของ DFS Replication (`DfsrPrivate`) จะถูกอ่านและติดป้ายกำกับไว้ว่าเป็นสำเนาดังกล่าว
- `--hosts` ระบุชุดที่เก็บรวบรวมของคอมพิวเตอร์ Juntei อ่านไฮฟ์ `SOFTWARE` ของคอมพิวเตอร์แต่ละเครื่อง `NTUSER.DAT`
  ของผู้ใช้ แคชนโยบายกลุ่ม และนโยบายภายในเครื่อง (`System32\GroupPolicy`) โดยเล่นซ้ำบันทึกธุรกรรมของไฮฟ์ด้วย

`auto-parse` ใช้เส้นทาง SYSVOL ที่ระบุใน `Netlogon\Parameters\SysVol` แม้ว่า `ntds.dit` และ SYSVOL จะอยู่คนละไดรฟ์ เลือกโฟลเดอร์ที่รวมวอลุ่มของตัวควบคุมโดเมนไว้ด้วยกัน `gpo-analysis -d` แสดงสำเนาอื่นใน `Files` และ `Settings` พร้อมอธิบายเหตุผลที่ไม่นำมาเปรียบเทียบใน `Problems` หากต้องการระบุคู่ที่จะเปรียบเทียบ ให้ใช้ `-f` ร่วมกับ `--sysvol`

ไฟล์นโยบายกลุ่มและสถานะนโยบายกลุ่มของคอมพิวเตอร์จะถูกอ่านด้วยพาร์เซอร์ของ `parse-file group-policy` และ
`parse-registry group-policy` ดู[คู่มือไฟล์นโยบายกลุ่มและสถานะนโยบายกลุ่มในรีจิสทรี](../artifacts/group-policy.md)

ไม่มีการถอดรหัสใด ๆ แฮชรหัสผ่านและคีย์เข้ารหัสของฐานข้อมูลจะไม่ถูกอ่านเลย และ `cpassword`
ของการกำหนดลักษณะนโยบายกลุ่ม (Group Policy Preferences) จะถูกรายงานเพียงว่ามีอยู่โดยไม่แสดงค่า อินพุตจะถูกอ่านเท่านั้น
และไดเรกทอรีเอาต์พุตต้องอยู่นอกอินพุต

## ตารางเอาต์พุต { #output-tables }

การรันทุกครั้งจะเขียนตาราง 13 ตารางชุดเดิมเสมอ เป็น `GPO-<Table>.csv` (หรือ `.json` หรือ `.jsonl`)
แม้ตารางนั้นจะว่าง (มีเพียงตาราง Affected ที่เลือกไม่เขียนได้เมื่อระบุตัวเลือก)

| ตาราง | หนึ่งแถวต่อ |
|---|---|
| `GPOs` | GPO: สถานะ เวอร์ชัน ส่วนขยาย ตัวกรอง WMI เจ้าของ เวลาเปลี่ยนแปลงครั้งล่าสุดของแอตทริบิวต์สำคัญแต่ละรายการ ลิงก์ จำนวนบัญชีที่ GPO มีผลด้วย การเปรียบเทียบกับ SYSVOL และโฮสต์ และแท็ก |
| `Links` | รายการ `gPLink` บนโดเมน OU หรือไซต์: ลำดับลิงก์ การเปิดใช้งาน การบังคับใช้ การบล็อกการสืบทอด ไคลเอนต์นำลิงก์ไปใช้หรือไม่ และเวลาที่ลิงก์ของคอนเทนเนอร์เปลี่ยนแปลงครั้งล่าสุด |
| `Permissions` | รายการใน DACL ของ GPO และเจ้าของ: Apply Group Policy, Read, สิทธิ์ที่ใช้แก้ไข GPO ได้ และผู้แก้ไขที่ไม่ใช่ผู้แก้ไขตามค่าเริ่มต้น |
| `WMIFilters` | ตัวกรอง WMI: ชื่อ ผู้สร้าง คิวรี เวลา และ GPO ที่ใช้ตัวกรองนั้น |
| `Affected` | คู่ของส่วนหนึ่งของ GPO (ส่วนคอมพิวเตอร์หรือส่วนผู้ใช้) กับผู้ใช้หรือคอมพิวเตอร์ที่ส่วนนั้นมีผลด้วย (หรือที่รายการปฏิเสธ (deny) กันออกไป) พร้อมลิงก์ ลำดับกลุ่มที่ให้สิทธิ์ ค่าประมาณของตัวกรอง WMI และการยืนยันจากโฮสต์ |
| `Changes` | แอตทริบิวต์ของ GPO หรือของคอนเทนเนอร์ที่ลิงก์ GPO (`gPLink`, `gPOptions`) หรือของตัวกรอง WMI จากเมทาดาทาการจำลองแบบ (replication): เวลาที่เปลี่ยนแปลงครั้งล่าสุด เวอร์ชัน และ domain controller ต้นทาง |
| `Settings` | เรคคอร์ดของ `parse-file group-policy` สำหรับโฟลเดอร์ GPO ที่อยู่ใน SYSVOL, ในแคชนโยบายกลุ่มของคอมพิวเตอร์ หรือในนโยบายภายในเครื่อง พร้อมชื่อของ GPO และแท็ก |
| `Files` | ไฟล์ในโฟลเดอร์เหล่านั้น พร้อมขนาด เวลาตามที่พบ และ SHA-256 |
| `AppliedOnHosts` | GPO ที่คอมพิวเตอร์ที่เก็บรวบรวมมาระบุว่านำไปใช้แล้วหรือถูกปฏิเสธ สำหรับตัวคอมพิวเตอร์หรือสำหรับผู้ใช้ |
| `Orphans` | GUID ของ GPO ที่พบในแหล่งข้อมูลหนึ่งแต่ไม่มีในอีกแหล่งหนึ่ง |
| `TransactionLogs` | ไฟล์ในชุดบันทึกธุรกรรมที่อยู่ข้างฐานข้อมูล |
| `TransactionLogHits` | GUID ของ GPO ที่พบในบันทึกธุรกรรม |
| `Problems` | ปัญหาที่พบ: สถานะของฐานข้อมูล ล็อกที่ขาดหาย เรคคอร์ดที่เสียหาย ไฟล์ที่อ่านไม่ได้ |

## ขั้นตอนการตรวจสอบ { #investigation-workflow }

1. อ่าน `GPO-Problems` ก่อน ฐานข้อมูลที่อยู่ในสถานะ dirty shutdown อาจขาดการเปลี่ยนแปลงล่าสุด ดู
   [ฐานข้อมูลที่อยู่ในสถานะ dirty](#a-dirty-database)
2. ใน `GPOs` ให้เรียงตาม `Created`, `Changed` และคอลัมน์ `*Changed` เพื่อหา GPO ใหม่และ GPO ที่เพิ่งเปลี่ยนแปลง
   แล้วอ่าน `Tags` โดย `VersionMismatch`, `UnexpectedEditor`, `UnregisteredExtension`,
   `VersionZeroWithSettings`, `InTransactionLog` และ `NoSysvolFolder` เป็นแท็กที่ควรตรวจดู
3. ใน `Changes` ให้ติดตามแอตทริบิวต์ที่สำคัญ (`gPLink` ของคอนเทนเนอร์, `versionNumber`,
   `nTSecurityDescriptor`, `gPCMachineExtensionNames`) พร้อม domain controller ที่ทำการเปลี่ยนแปลงแต่ละครั้ง
4. ใน `Permissions` ให้มองหาแถว `UnexpectedEditor` ซึ่งเป็นบัญชีที่แก้ไข GPO ได้แต่ไม่ใช่ผู้แก้ไขตามค่าเริ่มต้น
5. ใน `Settings` ให้กรองด้วยแท็ก `ImmediateTask`, `ScheduledTask`, `Script`, `LocalAdminChange`,
   `cpassword`, `UserRight`, `Autostart` และ `DefenderPolicy` แล้วเปรียบเทียบ `Changed` กับเวลาใน
   `Changes`
6. ใน `Orphans` และ `TransactionLogHits` ให้มองหา GPO ที่มีเพียง SYSVOL คอมพิวเตอร์ หรือบันทึกธุรกรรมเท่านั้นที่รู้จัก
7. ใน `Affected` ให้ดูว่า GPO มีผลกับใคร แล้วยืนยันด้วย `HostEvidence` และ `AppliedOnHosts` รวมถึง event log
   ของนโยบายกลุ่มบนคอมพิวเตอร์ (วิเคราะห์ด้วย [Hayabusa](https://github.com/Yamato-Security/hayabusa))
8. สร้าง[ซุปเปอร์ไทม์ไลน์](super-timeline.md) เพื่อวางการสร้าง GPO การเปลี่ยนแปลงลิงก์
   และการเปลี่ยนแปลงการกำหนดลักษณะไว้ท่ามกลางหลักฐานอื่น

## ข้อจำกัดในการตีความ { #interpretation-limits }

- การเป็นสมาชิกกลุ่ม สถานะบัญชี และลิงก์เป็นข้อมูล ณ เวลาของสำเนาฐานข้อมูล ไม่ใช่ ณ เวลาที่ GPO ถูกนำไปใช้
- เมทาดาทาการจำลองแบบให้เฉพาะการเปลี่ยนแปลงครั้งล่าสุดของแต่ละแอตทริบิวต์ พร้อมเวอร์ชัน
  (จำนวนครั้งที่แอตทริบิวต์นั้นเปลี่ยนแปลง)
- ไซต์ของคอมพิวเตอร์ไม่ได้ถูกบันทึกไว้ในพาร์ติชันโดเมน (domain partition)
  ลิงก์ของไซต์จึงถูกแสดงรายการไว้แต่ไม่ได้ถูกแปลงเป็นบัญชีที่ได้รับผล GPO ที่ลิงก์กับไซต์จึงไม่มีแถวใน `Affected`
- ไม่มีการวิเคราะห์การประมวลผลแบบลูปแบ็ค (loopback processing) การตั้งค่าลูปแบ็คจะติดแท็ก `Loopback` ใน
  `Settings`
- ตัวกรอง WMI จะถูกประมาณจากอ็อบเจกต์คอมพิวเตอร์เฉพาะคิวรีอย่างง่ายบน `Win32_OperatingSystem` และ
  `Win32_ComputerSystem` โดยผลลัพธ์จะระบุไว้เช่นนั้น และผู้ใช้จะได้ค่า `Unknown` แถวที่มีค่าประมาณเป็น `Fail`
  จะยังคงอยู่
- การกรองความปลอดภัย (security filtering) จำลองบัญชี กลุ่มของบัญชี (รวมกลุ่มซ้อนและ primary group) Everyone,
  Authenticated Users และสำหรับ domain controller จะรวม ENTERPRISE DOMAIN CONTROLLERS และกลุ่ม BUILTIN
  ของโดเมนด้วย SID ของเซสชันการลงชื่อเข้าใช้ (INTERACTIVE, NETWORK, This Organization) ไม่ได้ถูกจำลอง
- โดยปกติไคลเอนต์จะประมวลผลเฉพาะส่วนขยายฝั่งไคลเอนต์ (client-side extension) ที่รายการส่วนขยายใน AD ของ GPO
  ระบุไว้ GPO ที่ SYSVOL มีการตั้งค่าสำหรับส่วนขยายที่ไม่อยู่ในรายการอาจไม่เคยทำงานเลย หลักฐานจากโฮสต์และ event log
  ของนโยบายกลุ่มเป็นตัวตัดสิน
- domain controller ที่เป็นแค็ตตาล็อกส่วนกลาง (global catalog)
  ยังเก็บสำเนาแบบอ่านอย่างเดียวของโดเมนอื่นในฟอเรสต์ไว้ด้วย โดยมีเฉพาะแอตทริบิวต์ในชุดแอตทริบิวต์บางส่วน
  (partial attribute set) GPO คอนเทนเนอร์ และลิงก์ของโดเมนเหล่านั้นจะถูกแสดงรายการโดยตั้งค่า `PartialReplica` ไว้
  แต่จะไม่ถูกเปรียบเทียบกับ SYSVOL หรือกับคอมพิวเตอร์ และไม่มีการวิเคราะห์ผู้ใช้และคอมพิวเตอร์ของโดเมนเหล่านั้น
  ให้วิเคราะห์แต่ละโดเมนด้วยฐานข้อมูลของ domain controller เครื่องใดเครื่องหนึ่งของโดเมนนั้นเอง
- แต่ละโดเมนมี Default Domain Policy และ Default Domain Controllers Policy ของตัวเอง ซึ่งมี GUID เดียวกันในทุกโดเมน
  โฟลเดอร์ GPO และรายการของคอมพิวเตอร์จึงถูกจับคู่ตามโดเมนและ GUID `SYSVOL\domain\Policies`
  จะถือเป็นโดเมนของ domain controller เอง ส่วน `SYSVOL\<domain>\Policies` และ `sysvol\<domain>\Policies`
  ของแคชจะระบุชื่อโดเมน รายการของคอมพิวเตอร์จะได้โดเมนจาก `DSPath` ของ GPO จากพาธ SYSVOL หรือจากลิงก์ของรายการนั้น
  หากไม่มีจะใช้ DN ของคอมพิวเตอร์เอง รายการของโดเมนที่ฐานข้อมูลมีไม่ครบถ้วนจะแสดงใน `AppliedOnHosts` เป็น
  `Other domain (not analyzed)` โดยไม่ถูกนับและไม่ถือเป็น orphan

## ฐานข้อมูลที่อยู่ในสถานะ dirty { #a-dirty-database }

การเปลี่ยนแปลงนโยบายกลุ่มล่าสุดอาจอยู่ในบันทึกเท่านั้น Juntei ตรวจสอบโฟลเดอร์ที่ระบุในรีจิสทรีของตัวควบคุมโดเมน (`NTDS\Parameters`) ก่อน แล้วจึงตรวจสอบโฟลเดอร์ที่เก็บ `ntds.dit` (โดยปกติคือ `Windows\NTDS`) หากไม่พบการตั้งค่ารีจิสทรีที่ตรงกัน ก็อาจใช้ `Windows\Logs` ได้ด้วย และเล่นซ้ำในหน่วยความจำโดยไม่แก้ไขหลักฐาน หากเล่นซ้ำอย่างปลอดภัยไม่ได้หรือใช้ `--no-log-replay` โปรแกรมจะอ่านหน้าข้อมูลเดิมและยังคงค้นหา GUID ของ GPO ในบันทึก การพบ GUID เพียงอย่างเดียวไม่ได้ยืนยันว่าธุรกรรมถูกคอมมิตแล้ว

หากต้องการสำเนาที่สอดคล้องกัน ให้กู้คืน (recover) สำเนาของทั้งโฟลเดอร์บนคอมพิวเตอร์ Windows
ห้ามรันขั้นตอนนี้กับหลักฐานต้นฉบับโดยเด็ดขาด

```bat
:: a copy of the NTDS folder: ntds.dit, every edb*.log and edb.chk
esentutl /mh C:\Case\NTDS\ntds.dit
esentutl /r edb /l C:\Case\NTDS /s C:\Case\NTDS /d C:\Case\NTDS
esentutl /mh C:\Case\NTDS\ntds.dit
```

การดัมพ์ส่วนหัวครั้งที่สองต้องแสดง `State: Clean Shutdown` จากนั้นจึงรัน `gpo-analysis` กับสำเนาที่กู้คืนแล้ว
หากไม่ได้เก็บรวบรวมล็อกไว้ การเปลี่ยนแปลงที่มีอยู่เฉพาะในล็อกเหล่านั้นจะไม่สามารถกู้คืนได้ด้วยวิธีนี้

## ใน auto-parse และ super-timeline { #in-auto-parse-and-super-timeline }

[`auto-parse`](auto-parse.md) รัน `gpo-analysis` กับคอมพิวเตอร์ทุกเครื่องที่เก็บรวบรวมมาซึ่งมี `ntds.dit` โดยตั้ง
`--hosts` เป็นหลักฐานทั้งหมด เพื่อให้คอมพิวเตอร์ทุกเครื่องที่เก็บรวบรวมมายืนยันสิ่งที่นำไปใช้ ตารางจะอยู่ใน
`LateralMovement` เป็น `GPO-<Table>.csv` (JSON อยู่ใน `LateralMovement/GPO/`) พร้อม `GPO-logs.txt` ส่วน
[`super-timeline`](super-timeline.md) ติดป้ายกำกับการสร้างและการเปลี่ยนแปลง GPO และตัวกรอง WMI
และการเปลี่ยนแปลงครั้งล่าสุดของแต่ละแอตทริบิวต์
ส่วนการแก้ไขการกำหนดลักษณะและการประมวลผลนโยบายกลุ่มของคอมพิวเตอร์แต่ละเครื่องมาจากไฟล์นโยบายกลุ่มและสถานะนโยบายกลุ่มในรีจิสทรีที่
`auto-parse` แยกวิเคราะห์สำหรับคอมพิวเตอร์ทุกเครื่องด้วย
