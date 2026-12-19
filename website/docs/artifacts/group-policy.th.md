# นโยบายกลุ่ม { #group-policy }

**นโยบายใดอาจส่งสคริปต์เริ่มต้นระบบมายังคอมพิวเตอร์เครื่องนี้**

Windows อาจเก็บลิงก์ไว้แม้แคชในเครื่องจะไม่ครบ การลงทะเบียนสคริปต์เพียงอย่างเดียวไม่ได้ยืนยันว่ามีการเรียกใช้

## ตำแหน่งที่ควรตรวจสอบ { #sources }

รักษาโครงสร้างไดเรกทอรีเพื่อระบุนโยบายและขอบเขต เก็บบันทึกธุรกรรมที่อยู่ข้างไฟล์ไฮฟ์เพื่อให้เล่นซ้ำได้โดยอัตโนมัติ ตัวควบคุมโดเมนอาจมีแม่แบบอยู่ใน SYSVOL ด้วย

- `%SystemRoot%\System32\GroupPolicy` · `%SystemRoot%\System32\GroupPolicyUsers\<SID>`
- `%SystemRoot%\System32\GroupPolicy\DataStore\0\sysvol\<domain>\Policies\{GUID}`
- `%ProgramData%\Microsoft\Group Policy\History` · `%LOCALAPPDATA%\Microsoft\Group Policy\History`
- `%SystemRoot%\SYSVOL\domain\Policies\{GUID}`
- `SOFTWARE\Microsoft\Windows\CurrentVersion\Group Policy`
- `NTUSER.DAT\Software\Microsoft\Windows\CurrentVersion\Group Policy`

## อ่านข้อมูลจากทั้งสองแหล่ง { #commands }

```shell
juntei parse-file group-policy -d evidence/ -o policies.csv
juntei parse-registry group-policy -d evidence/ -o policy-state.csv
juntei parse-file group-policy -f Registry.pol -t jsonl
juntei parse-registry group-policy -f SOFTWARE -t jsonl
```

[`auto-parse`](../commands/auto-parse.md) → `<host>/SystemInformation/`

- `GroupPolicy.csv` (`group-policy`) — นโยบายภายในเครื่อง แม่แบบในแคช การตั้งค่ารีจิสทรี แม่แบบความปลอดภัย การกำหนดลักษณะ และการลงทะเบียนสคริปต์
- `Registry-GroupPolicy.csv` (`registry-group-policy`) — ลิงก์ รายการและประวัตินโยบายของเครื่องและผู้ใช้ ตัวควบคุมโดเมน และเวลาประมวลผล

## การอ่านผลลัพธ์ { #interpretation }

`GPO-GUID` · `Domain` · `Host` · `Scope` · `User` · `UserSID` · `ItemUID` · `ExtensionGUID`

เทียบ GUID ของนโยบายและโดเมนจากทั้งสองแหล่ง แล้วแยกระเบียนของเครื่องออกจากผู้ใช้ รายการกำหนดลักษณะและส่วนขยายมีรหัสของตนเอง ช่องว่างหมายถึงไม่มีข้อมูลนั้นในแหล่งที่มา

### ไฟล์นโยบายกลุ่ม { #files }

- `scripts.ini` · `psscripts.ini` → `Section`, `Order`, `Command`, `Parameters`. ตรวจสอบคำสั่งพร้อมพารามิเตอร์ ลำดับหมายถึงหมายเลขสคริปต์ ดัชนีรายการนโยบาย หรือเลขบรรทัดใน INI โดย Juntei จะไม่เรียกใช้คำสั่ง
- `Registry.pol` · `GptTmpl.inf` · `Preferences\*.xml` → `Name`, `Action`, `KeyPath`, `ValueName`, `ValueType`, `ValueData`. ตรวจสอบการตั้งค่าและการดำเนินการ นโยบายอาจลบค่าได้ ตรวจสอบตัวกรองเป้าหมายของรายการต้นฉบับก่อนระบุผู้รับ
- `GPT.ini` → `Version`, `UserVersion`, `MachineVersion`. เวอร์ชันแม่แบบใช้ 16 บิตบนเพื่อนับการเปลี่ยนแปลงฝั่งผู้ใช้และ 16 บิตล่างสำหรับฝั่งคอมพิวเตอร์
- `GPO.cmt` · `comment.cmtx` → `PolicyComment` (`ValueData`, `Raw`).

### สถานะนโยบายกลุ่มในรีจิสทรี { #registry }

- `GPLink-List` → `PolicyLink`. `GPO-List` → `PolicyList`. `History` · `DataStore` · `Shadow` · `ExtensionState`.
- `DisplayName` · `DSPath` · `FileSysPath` · `Link` · `Enabled` · `NoOverride` · `Disabled` · `AccessDenied` · `WQLFilterPass` · `Status` · `DCName`. ลิงก์ระบุนโยบายที่อาจเกี่ยวข้อง ตรวจสอบรายการ ประวัติการประมวลผล สถานะปิดใช้งาน สิทธิ์เข้าถึง และผลตัวกรอง WMI แยกกัน ระบุตัวควบคุมโดเมนเมื่อมีการบันทึกชื่อเท่านั้น
- `Version` → `ContainerVersion`, `FileSystemVersion`. รายการในรีจิสทรีเปรียบเทียบเวอร์ชันในไดเรกทอรีและระบบไฟล์ของขอบเขตเดียวกัน หากต่างกันควรตรวจสอบสาเหตุ

### [`super-timeline`](../commands/super-timeline.md) { #timeline }

`Changed` · `KeyLastWritten` · `StartTime` · `EndTime` · `RefreshDateTimeRaw`

ไทม์ไลน์แยกเวลาแก้ไขการกำหนดลักษณะใน UTC เวลาเขียนคีย์ล่าสุด และเวลาเริ่มและสิ้นสุดการประมวลผล ไม่นำข้อความเวลารีเฟรชที่ไม่ทราบส่วนต่างเวลาแน่ชัดและรายการสคริปต์ที่ไม่มีเวลามาลงไทม์ไลน์

`RecordType` · `PolicySource` · `SourcePath` · `HiveType` · `TransactionLogStatus` · `LogsApplied` · `Problems` · `Raw`

ตรวจสอบเส้นทางต้นทาง สถานะบันทึกธุรกรรม และข้อผิดพลาดในการอ่าน ข้อมูลดิบเก็บการตั้งค่าอื่นไว้ แม้จะปิดบังแอตทริบิวต์รหัสผ่านใน XML แต่พารามิเตอร์และค่ารีจิสทรีอาจมีข้อมูลลับ

```text
SystemInformation/Registry-GroupPolicy.csv
PolicyLink   Machine   11111111-2222-3333-4444-555555555555   Enabled=1

SystemInformation/GroupPolicy.csv
Script       Machine   11111111-2222-3333-4444-555555555555   Startup   example.cmd
```

หากพบร่องรอยในรีจิสทรีแต่ไม่พบไฟล์ อาจเกิดจากเก็บข้อมูลไม่ครบหรือแคชถูกรีเฟรช ตรวจสอบเหตุการณ์สร้างโพรเซสในเครื่องนั้นก่อนรายงานว่ามีการเรียกใช้

รองรับข้อความ UTF-8 และ UTF-16 รายงานไฟล์ที่ใหญ่กว่า 32 MiB และปฏิเสธ XML ที่มี DTD มุมมองรีจิสทรีครอบคลุมคีย์ที่ยังอยู่ ใช้คำสั่งอ่านไฮฟ์ทั่วไปสำหรับรายการที่ลบไปแล้ว

```shell
juntei parse-registry read -f SOFTWARE --recover-deleted --key-regex 'Group Policy' -o keys.csv
```

## รายละเอียดเพิ่มเติม { #further-details }

- [Microsoft Learn · Group Policy processing](https://learn.microsoft.com/en-us/windows-server/identity/ad-ds/manage/group-policy/group-policy-processing)
- [MS-GPOL · GPO list](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-gpol/78591ad0-0aac-40fe-befd-5249191f9b66) · [GPT.ini](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-gpol/59bb540a-64f4-4c52-9c55-5ca2fd2c0270)
- [MS-GPREG · Registry.pol](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-gpreg/5c092c22-bf6b-4e7f-b180-b20743d368f5) · [MS-GPSB · GptTmpl.inf](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-gpsb/fa15485d-ae9f-456e-a08f-81f2e5725a7e)
- [MS-GPSCR · Scripts](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-gpscr/ff1fd13e-1e18-4160-9b50-0263e108e5e1) · [MS-GPPREF · XML](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-gppref/55d49337-d652-4268-95b2-cfdf21e99ca4)
- [Microsoft Learn · Group Policy Preferences history](https://learn.microsoft.com/en-us/troubleshoot/windows-server/group-policy/remove-this-item-if-it-is-no-longer-applied-option)
