# นโยบายกลุ่มใน Active Directory { #group-policy-in-active-directory }

## วิธีจัดเก็บนโยบายกลุ่ม { #how-group-policy-is-stored }

อ็อบเจกต์นโยบายกลุ่ม (Group Policy object หรือ GPO) มีสองส่วน ได้แก่

- **คอนเทนเนอร์นโยบายกลุ่ม** (Group Policy container หรือ GPC) ซึ่งเป็นอ็อบเจกต์ `groupPolicyContainer` ใน
  domain partition ของ Active Directory ภายใต้ `CN=Policies,CN=System,<domain>` โดยเก็บชื่อของ GPO (ซึ่งคือ
  GUID) ชื่อที่แสดง (display name) สถานะ (`flags`: 1 ปิดใช้งานการตั้งค่าผู้ใช้ 2 ปิดใช้งานการตั้งค่าคอมพิวเตอร์) เวอร์ชัน
  (`versionNumber`: เวอร์ชันผู้ใช้อยู่ใน 16 บิตบน และเวอร์ชันคอมพิวเตอร์อยู่ใน 16 บิตล่าง) ส่วนขยายฝั่งไคลเอนต์
  (client-side extension) ที่แต่ละส่วนต้องใช้ (`gPCMachineExtensionNames`, `gPCUserExtensionNames`) ตัวกรอง
  WMI (`gPCWQLFilter`) และสิทธิ์ของ GPO
- **เทมเพลตนโยบายกลุ่ม** (Group Policy template หรือ GPT) ซึ่งเป็นโฟลเดอร์ `Policies\{GUID}\` ใน SYSVOL
  ที่ถูกจำลองแบบ (replicate) ไปยัง domain controller ทุกเครื่อง โดยเก็บ `GPT.INI` (เวอร์ชันเดียวกัน) และการตั้งค่า
  ได้แก่ `Registry.pol` สคริปต์ เทมเพลตความปลอดภัย `GptTmpl.inf` ไฟล์ XML ของการกำหนดลักษณะนโยบายกลุ่ม (Group
  Policy Preferences) และแพ็กเกจการติดตั้งซอฟต์แวร์

GPO จะไม่มีผลใด ๆ จนกว่าจะถูกลิงก์ แอตทริบิวต์ `gPLink` ของโดเมน OU หรือไซต์จะแสดงรายการ GPO
ของคอนเทนเนอร์นั้นเป็นรายการ `[LDAP://<GPO DN>;<options>]` โดยตัวเลือก 1 ปิดใช้งานลิงก์ และตัวเลือก 2 บังคับใช้ลิงก์
(enforced) รายการสุดท้ายมีลำดับลิงก์ (link order) เป็น 1 ซึ่งมีลำดับความสำคัญสูงสุด `gPOptions` ที่เป็น 1
บนคอนเทนเนอร์จะบล็อกการสืบทอด (block inheritance) กล่าวคือลิงก์ของคอนเทนเนอร์ที่อยู่เหนือขึ้นไปจะไม่มีผลอีก
ยกเว้นลิงก์ที่บังคับใช้ คอมพิวเตอร์หรือผู้ใช้จะอยู่ในขอบเขตของลิงก์บนโดเมนของตนและบน OU แต่ละระดับที่อยู่เหนือตน
ไคลเอนต์นโยบายกลุ่มไม่อ่านลิงก์บนคอนเทนเนอร์ `CN=` เช่น `CN=Users` และ `CN=Computers`

GPO ที่อยู่ในขอบเขตจะมีผลกับบัญชีก็ต่อเมื่อสิทธิ์ของ GPO ให้บัญชีนั้นทั้งสิทธิ์ **Read** และสิทธิ์เพิ่มเติม (extended right)
**Apply Group Policy** (การกรองความปลอดภัย หรือ security filtering) และเมื่อ GPO มีตัวกรอง WMI
ทุกคิวรีของตัวกรองต้องให้ผลลัพธ์บนคอมพิวเตอร์นั้น ตามค่าเริ่มต้น Authenticated Users มีสิทธิ์ทั้งสอง และ Domain Admins,
Enterprise Admins และ SYSTEM สามารถแก้ไข GPO ได้

<span class="evidence-strength">ข้อสรุปที่ดีที่สุด:</span> ฐานข้อมูลบอกว่ามี GPO ใดอยู่บ้าง ลิงก์ไว้อย่างไร ใครนำไปใช้และแก้ไขได้ และแต่ละแอตทริบิวต์เปลี่ยนแปลงครั้งล่าสุดเมื่อใด ณ เวลาของสำเนา ฐานข้อมูลแสดงว่าบัญชีใดอยู่ในขอบเขตตามกฎเหล่านี้ ส่วนการที่ GPO ทำงานจริงบนคอมพิวเตอร์เครื่องใดนั้นแสดงได้ด้วยหลักฐานของคอมพิวเตอร์เครื่องนั้นเอง

## สิ่งที่คอมพิวเตอร์บันทึกไว้ { #what-the-computers-record }

คอมพิวเตอร์แต่ละเครื่องบันทึกผลของการประมวลผลนโยบายกลุ่มครั้งล่าสุดไว้ในไฮฟ์ `SOFTWARE` ภายใต้
`Microsoft\Windows\CurrentVersion\Group Policy`

| คีย์ | สิ่งที่เก็บไว้ |
|---|---|
| `State\Machine` และ `State\<user SID>` | DN และไซต์ของบัญชีในการประมวลผลครั้งล่าสุด พร้อมเวลาเริ่มต้นและสิ้นสุด (`Extension-List\{00000000-…}`) |
| `State\…\GPO-List\<n>` | GPO ทุกรายการที่ถูกประมวลผล: GUID ชื่อที่แสดง เวอร์ชัน ลิงก์ และถูกปฏิเสธโดยการกรองความปลอดภัย (`AccessDenied`) หรือโดยตัวกรอง WMI (`WQLFilterPass`) หรือไม่ |
| `History\{CSE}\<n>` และ `Shadow\{CSE}\<n>` | GPO ที่ส่วนขยายฝั่งไคลเอนต์แต่ละรายการนำไปใช้กับคอมพิวเตอร์ |
| `NTUSER.DAT`: `Software\Microsoft\Windows\CurrentVersion\Group Policy\History\{CSE}\<n>` | ข้อมูลเดียวกันสำหรับผู้ใช้ |

แคชนโยบายกลุ่ม (`C:\Windows\System32\GroupPolicy\DataStore\<n>\sysvol\<domain>\Policies\{GUID}\`)
เก็บสำเนาของโฟลเดอร์ GPO ที่คอมพิวเตอร์นำไปใช้ และ `C:\Windows\System32\GroupPolicy\` เก็บนโยบายภายในเครื่อง
Juntei อ่านโฟลเดอร์เหล่านี้แบบเดียวกับ SYSVOL
[คู่มือไฟล์นโยบายกลุ่มและสถานะนโยบายกลุ่มในรีจิสทรี](group-policy.md) อธิบายคีย์และไฟล์เหล่านี้ และ `gpo-analysis`
อ่านคีย์และไฟล์เหล่านี้ด้วยพาร์เซอร์ชุดเดียวกัน หลักฐานคู่กันใน event log คือล็อก
`Microsoft-Windows-GroupPolicy/Operational` โดยเหตุการณ์ 5312 และ 5313 แสดงรายการ GPO ที่นำไปใช้และ GPO
ที่ถูกกรองออกพร้อมเหตุผล เช่น `Denied (WMI Filter)` หรือ `Denied (Security)` ให้วิเคราะห์ล็อกนี้ด้วย
[Hayabusa](https://github.com/Yamato-Security/hayabusa) เพราะ `gpo-analysis` ไม่อ่าน event log

## ตำแหน่งและการเก็บรวบรวม { #location-and-collection }

```text
C:\Windows\NTDS\ntds.dit, edb.log, edbNNNNN.log, edb.chk
C:\Windows\Logs\edb*.log
C:\Windows\SYSVOL\domain\Policies\{GUID}\
C:\Windows\SYSVOL_DFSR\domain\Policies\{GUID}\
C:\Windows\System32\config\SOFTWARE
C:\Users\<user>\NTUSER.DAT
C:\Windows\System32\GroupPolicy\
```

โฟลเดอร์ของฐานข้อมูลอาจแตกต่างออกไป (พาธอยู่ในไฮฟ์ `SYSTEM` ของ domain controller ที่
`Services\NTDS\Parameters`) ให้เก็บรวบรวมทั้งโฟลเดอร์ เพราะฐานข้อมูลถูกเปิดค้างไว้ขณะที่ domain controller ทำงาน
และการเปลี่ยนแปลงล่าสุดจะอยู่เฉพาะในบันทึกธุรกรรมจนกว่าจะถูกเขียนลงฐานข้อมูล เก็บรวบรวม SYSVOL จาก domain
controller เครื่องเดียวกัน และจากคอมพิวเตอร์เครื่องอื่นให้เก็บไฮฟ์ `SOFTWARE` และ `NTUSER.DAT` พร้อมบันทึกธุรกรรม
รวมถึงโฟลเดอร์ `System32\GroupPolicy` ดู [ฐานข้อมูลที่อยู่ในสถานะ
dirty](../commands/gpo-analysis.md#a-dirty-database) สำหรับสำเนาที่ยังไม่ได้เล่นซ้ำล็อก

คีย์เดียวกันยังระบุโฟลเดอร์ของบันทึกธุรกรรม (`Database log files path`) และของเช็กพอยต์ (`DSA Working Directory`) ซึ่งอาจอยู่บนวอลุ่มอื่น ให้เก็บรวบรวมโฟลเดอร์เหล่านี้ด้วย หากข้อมูลที่เก็บรวบรวมมีไฮฟ์ `SYSTEM` Juntei จะพบบันทึกจากที่นั่น

## การอ่านตาราง { #reading-the-tables }

### GPOs { #gpos }

- `Domain` คือโดเมนของ GPO ส่วน `PartialReplica`
  ทำเครื่องหมายสำเนาแบบอ่านอย่างเดียวของ GPO ของโดเมนอื่นที่อยู่ในแค็ตตาล็อกส่วนกลาง (global catalog)
  โดย GPO นั้นจะถูกแสดงรายการ แต่จำนวนนับ รวมถึงคอลัมน์ SYSVOL และคอลัมน์โฮสต์ของ GPO นั้นจะว่างเปล่า (ดูข้อจำกัดในการตีความของ [gpo-analysis](../commands/gpo-analysis.md))
- `Status`, `Flags`, `VersionNumber`, `UserVersion` และ `ComputerVersion` ตามที่ AD เก็บไว้ ส่วนของ GPO
  ที่มีเวอร์ชันเป็น 0 ไม่มีการตั้งค่าสำหรับไคลเอนต์ (`HalfEmpty` นับบัญชีที่ถูกตัดออกด้วยเหตุนี้)
- `MachineExtensions` และ `UserExtensions` ระบุส่วนขยายฝั่งไคลเอนต์ที่แต่ละส่วนต้องใช้
  โดยปกติไคลเอนต์จะเรียกใช้เฉพาะส่วนขยายเหล่านี้
- `Created` และ `Changed` คือ `whenCreated` และ `whenChanged` ส่วน `VersionChanged`, `FlagsChanged`,
  `PermissionsChanged`, `MachineExtensionsChanged`, `UserExtensionsChanged`,
  `WMI-FilterLinkChanged`, `FileSysPathChanged` และ `NameChanged`
  คือการเปลี่ยนแปลงครั้งล่าสุดของแต่ละแอตทริบิวต์จากเมทาดาทาการจำลองแบบ และ `LastChangeDC` คือ domain controller
  ที่ทำการเปลี่ยนแปลงล่าสุดในบรรดาการเปลี่ยนแปลงเหล่านั้น
- `Links` นับลิงก์ที่เปิดใช้งาน และ `LinkedTo` แสดงรายการทุกลิงก์ `InScopeUsers` และ `InScopeComputers`
  นับบัญชีที่อยู่ใต้ลิงก์ ส่วน `AffectedUsers` และ `AffectedComputers` นับบัญชีที่ GPO มีผลด้วย
  `DeniedBySecurityFiltering`, `NotGranted`, `HalfDisabled` และ `HalfEmpty` นับบัญชีที่เหลือ และ
  `WMI-FilterPass`, `WMI-FilterFail` และ `WMI-FilterUnknown` นับค่าประมาณของตัวกรอง WMI
- เมื่อมี SYSVOL: `SysvolFolder`, `SysvolVersion` (พร้อมเวอร์ชันของแต่ละส่วน) และ `VersionMismatch` เวอร์ชันใน
  `GPT.INI` ที่ต่างจากของ AD อาจหมายความว่า SYSVOL ถูกแก้ไขโดยไม่ได้ใช้เครื่องมือนโยบายกลุ่ม
  `UnregisteredExtensions` แสดงรายการส่วนขยายที่เนื้อหาใน SYSVOL ต้องใช้แต่ AD ไม่ได้ระบุไว้
- เมื่อมีคอมพิวเตอร์ที่เก็บรวบรวมมา: `CacheVersions` (เวอร์ชันในแคชของคอมพิวเตอร์แต่ละเครื่อง), `HostsApplied`,
  `HostsDenied`, `HostsNotListed` และ `HostVersions` ส่วน `HostVersionDiffers`
  นับคอมพิวเตอร์ที่นำเวอร์ชันอื่นที่ไม่ใช่ของ AD ไปใช้ ซึ่งช่วยระบุช่วงเวลาของการเปลี่ยนแปลงได้
- `Tags`: `VersionMismatch`, `NoSysvolFolder`, `Unlinked`, `UnexpectedEditor`, `Deleted`,
  `HostVersionDiffers`, `InTransactionLog`, `UnregisteredExtension`, `VersionZeroWithSettings`,
  `PartialReplica`

### Links { #links }

หนึ่งแถวต่อหนึ่งรายการ `gPLink` ตามลำดับที่จัดเก็บไว้ (`Position`) `LinkOrder` คือลำดับที่ GPMC แสดง (1 =
ลำดับความสำคัญสูงสุด ซึ่งคือรายการสุดท้าย) จากนั้นคือ `LinkEnabled`, `Enforced`, `BlockInheritance` (`gPOptions`
ของคอนเทนเนอร์) และ `Applies` ซึ่งระบุว่าไคลเอนต์ใช้ลิงก์นั้นหรือไม่ ลิงก์บนคอนเทนเนอร์ที่ถูกลบ ลิงก์บนคอนเทนเนอร์ `CN=`
ลิงก์ที่ปิดใช้งาน และลิงก์ไปยัง GPO ที่ไม่มีอยู่หรือถูกลบจะไม่มีผล ส่วนลิงก์ของไซต์ไม่สามารถตัดสินได้แบบออฟไลน์ `DuplicateLink`
ทำเครื่องหมาย GPO ที่ถูกระบุซ้ำใน `gPLink` เดียวกัน (นับเฉพาะรายการแรก) `PartialReplica`
ทำเครื่องหมายลิงก์บนคอนเทนเนอร์ของสำเนาโดเมนอื่นในแค็ตตาล็อกส่วนกลาง หรือลิงก์ไปยัง GPO ของสำเนาดังกล่าว
ซึ่งไม่ได้ถูกวิเคราะห์ ส่วนลิงก์ไปยัง GPO ของโดเมนที่ฐานข้อมูลไม่มีจะมีเป้าหมายเป็น `GPO of another domain` `LinksChanged`,
`LinksChangedOn` และ `LinksVersion` คือการเปลี่ยนแปลงครั้งล่าสุดของ `gPLink` ของคอนเทนเนอร์ ส่วน `BlockInheritanceChanged`
คือการเปลี่ยนแปลงครั้งล่าสุดของ `gPOptions`

### Permissions { #permissions }

หนึ่งแถวต่อหนึ่งรายการใน DACL ตามลำดับ และอีกหนึ่งแถวสำหรับเจ้าของ `ApplyGroupPolicy` และ `Read`
ระบุว่ารายการนั้นให้สิทธิ์ที่การกรองความปลอดภัยต้องใช้หรือไม่ ส่วน `CanEdit` และ `EditRights` ระบุว่ารายการนั้นอนุญาตให้
trustee เปลี่ยนแปลง GPO ได้หรือไม่ (เขียน สร้าง ลบ เปลี่ยนสิทธิ์ หรือเปลี่ยนเจ้าของ) `UnexpectedEditor`
ทำเครื่องหมายผู้แก้ไขที่ไม่ใช่ Domain Admins, Enterprise Admins, SYSTEM และ CREATOR OWNER
หรือเจ้าของที่ไม่ใช่บัญชีเหล่านี้ กลุ่ม Administrators และกลุ่ม Group Policy Creator Owners กับสมาชิกของกลุ่มนี้
รายการที่ทำเครื่องหมาย `Inherit only` ไม่มีผลกับตัว GPO เอง การแก้ไขการตั้งค่าของ GPO ยังต้องมีสิทธิ์เขียนในโฟลเดอร์
SYSVOL ของ GPO ด้วย ซึ่งฐานข้อมูลไม่ได้บันทึกไว้

### Affected { #affected }

หนึ่งแถวต่อหนึ่งคู่ของส่วนของ GPO กับบัญชี โดยการตั้งค่าคอมพิวเตอร์ใช้กับคอมพิวเตอร์ และการตั้งค่าผู้ใช้ใช้กับผู้ใช้ `Status` เป็น
`Applies` หรือเป็น `Denied (Apply Group Policy)` หรือ `Denied (Read)` เมื่อรายการปฏิเสธ (deny) กันบัญชีนั้นออก
(บัญชีที่เพียงแค่ไม่ได้รับสิทธิ์จะถูกนับไว้เท่านั้น) `Precedence` จัดลำดับ GPO ที่มีผลกับบัญชี (1 ชนะเมื่อการตั้งค่าขัดแย้งกัน)
`Link`, `LinkOrder`, `LinkEnforced`, `Inheritance` และ `AllLinks` ระบุว่า GPO มีผลถึงบัญชีได้อย่างไร ส่วน
`AllowedBy` และ `AllowedChain` ระบุว่า trustee ใดให้สิทธิ์ Apply Group Policy และผ่านกลุ่มใดบ้าง เช่น `alice -> CORP\Helpdesk -> CORP\IT`
ค่า `WMI-FilterResult` เป็น `Pass (estimated from AD)`, `Fail (estimated from AD)`, `Unknown: <reason>`
หรือ `No WMI filter` และ `WMI-FilterBasis` แสดงรายการค่าที่นำมาเปรียบเทียบ ค่า `HostEvidence` เป็น
`Confirmed applied`, `Denied on host (security filtering)`, `Denied on host (WMI filter)`, `Disabled on host`, `Applied earlier (extension history only)`,
`Not in the host's applied list` หรือ `No host evidence` พร้อม `HostVersion` และ `HostVersionStatus`
ที่เทียบกับ `AD-Version`

### Changes { #changes }

หนึ่งแถวต่อหนึ่งแอตทริบิวต์ของ GPO ของคอนเทนเนอร์ที่ลิงก์ GPO (เฉพาะ `gPLink`, `gPOptions`) หรือของตัวกรอง WMI
`Version` นับจำนวนครั้งที่แอตทริบิวต์เปลี่ยนแปลง (1: ไม่เคยเปลี่ยนแปลงเลยตั้งแต่ถูกตั้งค่า) `Changed` และ
`OriginatingDC` ระบุว่าการเปลี่ยนแปลงครั้งล่าสุดเกิดขึ้นเมื่อใดและที่ใด `InvocationState` เป็น `retired` เมื่อ domain
controller ได้รับ invocation ID ใหม่ในภายหลัง (หลังการกู้คืนหรือการย้อนกลับสแนปช็อตของเครื่องเสมือน) พร้อม
`InvocationRetiredTime`

### Settings และ Files { #settings-and-files }

`Settings` เก็บเรคคอร์ดของ `parse-file group-policy` สำหรับทุกโฟลเดอร์ GPO โดยมีคอลัมน์เดียวกัน
(ดู[ไฟล์นโยบายกลุ่ม](group-policy.md#files)) ซึ่งอยู่ต่อจาก `Host` (คอมพิวเตอร์ของแคชหรือนโยบายภายในเครื่อง) และ `GPO`
(ชื่อของ GPO ใน AD) และอยู่ก่อน `Tags` ส่วน `RecordType` ระบุสิ่งที่ถูกอ่าน เช่น `Preference` (พร้อมรายการใน
`Section` รวมถึง `Command` และ `Parameters` ของงาน), `Script`, `RegistryPolicy`, `SecurityTemplate`,
`PolicyMetadata` เป็นต้น `Changed` คือเวลาที่รายการของการกำหนดลักษณะถูกเปลี่ยนแปลงครั้งล่าสุด ซึ่งเป็น UTC
ตาม MS-GPPREF `Tags` ระบุว่าการตั้งค่านั้นคืออะไร (`ImmediateTask`, `ScheduledTask`, `Script`,
`LocalAdminChange`, `LocalAccount`, `LocalGroup`, `cpassword`, `UserRight`, `GroupMembership`, `Service`,
`FileCopy`, `Autostart`, `DefenderPolicy`, `FirewallPolicy`, `CredentialSetting`, `RemoteDesktop`,
`Loopback`, `Shortcut`, `DriveMap`) แท็กเหล่านี้ไม่ได้บอกถึงเจตนา `Files` แสดงรายการทุกไฟล์ในโฟลเดอร์ พร้อม
`Source` (`SYSVOL`, `SYSVOL (DfsrPrivate copy)`, `GP cache on <computer>` หรือ `Local policy on <computer>`)
SHA-256 เวลาของสำเนาที่เก็บรวบรวมมา และแท็ก `ExecutableOrScript` และ `SoftwareInstallation` สำหรับเวลา NTFS
ของตัวไฟล์เอง ให้ใช้ `$MFT` ของวอลุ่ม

### AppliedOnHosts, Orphans และบันทึกธุรกรรม { #appliedonhosts-orphans-and-the-transaction-logs }

`AppliedOnHosts` มีหนึ่งแถวต่อหนึ่ง GPO ในรายการของคอมพิวเตอร์ โดยมาจากเรคคอร์ดของ `parse-registry group-policy`
(`List`: `State`, `History`, `Shadow`, `DataStore`, `User History`)
พร้อม `Domain` ของ GPO เวอร์ชันที่นำไปใช้เทียบกับของ AD ลิงก์ ไซต์ของคอมพิวเตอร์ เวลาเขียนล่าสุดของคีย์
และเวลาการประมวลผลครั้งล่าสุด `InAD` มีค่าเป็น `Yes`, `Deleted`, `No` หรือสำหรับ GPO ของโดเมนที่ฐานข้อมูลมีไม่ครบถ้วน
จะเป็น `Other domain (not analyzed)` `Orphans` แสดงรายการพร้อม `Domain` ของ GPO ได้แก่
`SYSVOL folder without a GPO in ntds.dit`, `SYSVOL folder of a deleted GPO`,
`GPO without a SYSVOL folder`, `Link to a GPO that isn't in ntds.dit`, `Link to a deleted GPO`,
`Applied on a host but not in ntds.dit` และ `In a host's Group Policy cache but not in ntds.dit`
สำหรับ GPO ที่เป็นอันตราย แถวลักษณะนี้อาจเป็นหลักฐานเพียงอย่างเดียวที่มี `TransactionLogHits` นับ GUID ของ GPO
แต่ละรายการในบันทึกธุรกรรมแต่ละไฟล์ ทั้งในรูปแบบ UTF-16 และ ASCII สำหรับ GUID ที่ `ntds.dit` ไม่มี อ็อบเจกต์ของ GPO
อาจมีอยู่เฉพาะในล็อกที่ยังไม่ได้เล่นซ้ำ

## ข้อควรระวังสำหรับนักวิเคราะห์ { #analyst-cautions }

- ตารางสะท้อนสำเนาฐานข้อมูล การเป็นสมาชิกกลุ่มที่ถูกนำออก ลิงก์ก่อนหน้า และค่าก่อนหน้าจะหายไปแล้ว
  เมทาดาทาการจำลองแบบเก็บเฉพาะการเปลี่ยนแปลงครั้งล่าสุดของแต่ละแอตทริบิวต์
- นาฬิกาของ domain controller และความล่าช้าของการจำลองแบบส่งผลต่อเวลาทุกค่าในไดเรกทอรี `OriginatingDC` ระบุ
  domain controller ที่มีการเปลี่ยนแปลง ไม่ใช่บัญชีที่ทำการเปลี่ยนแปลง ซึ่ง Security event log (เหตุการณ์ 5136
  เมื่อเปิดการตรวจสอบ (audit) การเปลี่ยนแปลงของไดเรกทอรีไว้) สามารถระบุได้
- `Affected` ประมาณขอบเขตแบบออฟไลน์ ไซต์ การประมวลผลแบบลูปแบ็ค (loopback processing)
  การกำหนดเป้าหมายระดับรายการ และตัวกรอง WMI ส่วนใหญ่ไม่สามารถตัดสินได้
  และคอมพิวเตอร์ที่ปิดอยู่หรือออฟไลน์จะไม่ได้นำสิ่งใดไปใช้
- ค่า `cpassword` ของ GPP ถูกเข้ารหัสด้วยคีย์ที่ Microsoft เผยแพร่ไว้ (MS14-025) ให้ถือว่าแถว `cpassword`
  ทุกแถวเป็นข้อมูลรับรองที่รั่วไหลแล้ว ไม่ว่าจะเป็นวันที่ใด
- GPO ที่ถูกลบจะยังคงอยู่ใน `CN=Deleted Objects` โดยเหลือแอตทริบิวต์ไม่มากจนกว่าจะถูกล้างออก (purge) และโฟลเดอร์
  SYSVOL ของ GPO มักถูกลบไปพร้อมกัน
