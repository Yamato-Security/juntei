# บัญชี Active Directory { #active-directory-accounts }

## สิ่งที่ฐานข้อมูลบันทึกไว้ { #what-the-database-records }

domain controller เก็บสำเนา Active Directory ของตนไว้ใน `ntds.dit` ซึ่งเป็นฐานข้อมูล ESE อ็อบเจกต์ทุกรายการ
ของโดเมนคือแถวหนึ่งใน `datatable` ของฐานข้อมูลนี้ ได้แก่ ผู้ใช้ คอมพิวเตอร์ กลุ่ม บัญชีบริการที่มีการจัดการ
(managed service account) บัญชีความเชื่อถือ (trust account) และ foreign security principal ซึ่งใช้แทนบัญชีของ
โดเมนอื่นและตัวตนที่รู้จักกันทั่วไป (well-known identity) แค็ตตาล็อกส่วนกลาง (global catalog) ยังเก็บสำเนาบางส่วน
แบบอ่านอย่างเดียวของโดเมนอื่น ๆ ในฟอเรสต์ไว้ด้วย การเป็นสมาชิกกลุ่มคือแถวใน `link_table` หนึ่งแถวต่อหนึ่งค่า
ในแอตทริบิวต์ `member` ของแต่ละกลุ่ม

`parse-ese ntds` แสดงรายการ security principal ทุกรายการในฐานข้อมูล รวมถึงรายการที่ถูกลบแล้ว พร้อมข้อมูลต่อไปนี้

- ตัวตน: ชื่อบัญชี UPN, SID, RID, distinguished name และ object GUID
- สถานะของบัญชี: แฟล็ก `userAccountControl` ตามชื่อ `adminCount` กลุ่มหลัก (primary group) ขอบเขตและชนิด
  ของกลุ่ม SPN และ delegation
- คำอธิบาย ชื่อโฮสต์ และระบบปฏิบัติการ
- เวลา: เวลาที่สร้าง เวลาที่เปลี่ยนแปลง เวลาที่ตั้งรหัสผ่าน การเข้าสู่ระบบครั้งล่าสุดทั้งสองแบบ การใส่รหัสผ่านผิด
  ครั้งล่าสุด วันหมดอายุ และเวลาที่ถูกลบ
- การเป็นสมาชิกกลุ่มโดยตรงตามชื่อและ SID พร้อมเวลาที่เพิ่มแต่ละรายการ รวมถึงการเป็นสมาชิกที่ถูกนำออกไปแล้ว
  พร้อมเวลาที่นำออก

ข้อมูลนี้ช่วยตอบคำถาม เช่น บัญชีใดถูกสร้างหรือถูกลบในช่วงที่มีการบุกรุก บัญชีใดได้รับอนุญาตให้ทำ delegation
บัญชีใดถูกทำเครื่องหมายว่าได้รับการป้องกันด้วย `adminCount` บัญชีใดเข้าสู่ระบบผ่าน domain controller
เครื่องนี้และเมื่อใด และใครถูกเพิ่มเข้ากลุ่มที่มีสิทธิ์สูงเมื่อใด

Juntei ไม่อ่านแฮชรหัสผ่าน ประวัติรหัสผ่าน คีย์ Kerberos รหัสผ่านของ trust และความลับอื่น ๆ เลย
ดู [ความลับ](#secrets)

## ตำแหน่งและการเก็บรวบรวม { #location-and-collection }

```text
C:\Windows\NTDS\ntds.dit, edb.log, edbNNNNN.log, edb.chk
C:\Windows\Logs\edb*.log
C:\Windows\System32\config\SYSTEM
```

โฟลเดอร์ของฐานข้อมูลอาจแตกต่างออกไป ไฮฟ์ `SYSTEM` ของ domain controller ระบุโฟลเดอร์นี้ไว้ใน
`Services\NTDS\Parameters` พร้อมโฟลเดอร์ของบันทึกธุรกรรมและเช็กพอยต์ ซึ่งอาจอยู่บนวอลุ่มอื่น
ให้เก็บรวบรวมทั้งโฟลเดอร์พร้อมบันทึก ฐานข้อมูลถูกเปิดค้างไว้ขณะที่ domain controller ทำงาน สำเนาที่ได้จาก
volume shadow copy จึงมักอยู่ในสถานะ dirty กล่าวคือการเปลี่ยนแปลงล่าสุดยังอยู่เฉพาะในบันทึก Juntei
เล่นซ้ำบันทึกเหล่านี้ในหน่วยความจำตามที่อธิบายไว้ใน [การเล่นซ้ำล็อก ESE](../commands/ese-recover.md)
ส่วนสำเนาแบบ install-from-media (`ntdsutil ifm`) อยู่ในสถานะสอดคล้อง (consistent) อยู่แล้ว

ฐานข้อมูลเก็บแฮชรหัสผ่านทุกรายการของโดเมนไว้ โดยเข้ารหัสด้วยคีย์ที่เก็บอยู่ในไฮฟ์ `SYSTEM` แม้ Juntei
จะไม่อ่านแฮชเหล่านี้เลย แต่ไฟล์ก็ยังมีแฮชอยู่ ให้จัดเก็บและแบ่งปันไฟล์นี้โดยถือว่าเป็นส่วนที่อ่อนไหวที่สุดของหลักฐาน

domain controller แต่ละเครื่องมีสำเนาของตนเอง แอตทริบิวต์ที่ถูกจำลองแบบ (replicate) จะตรงกันในทุกเครื่อง
เมื่อการจำลองแบบตามทันแล้ว แต่แอตทริบิวต์ที่ไม่ถูกจำลองแบบ เช่น `lastLogon` และ `badPasswordTime`
จะแตกต่างกัน ดังนั้นหากการเข้าสู่ระบบมีความสำคัญ ให้เก็บรวบรวมจาก domain controller ทุกเครื่อง

อินสแตนซ์ AD LDS (ADAM) เก็บไดเรกทอรีของตนไว้ใน `adamntds.dit` สคีมาของอินสแตนซ์นี้ไม่มีแอตทริบิวต์
ของบัญชี `parse-ese ntds` จึงรายงานว่าไม่ได้อ่านฐานข้อมูลนี้ แทนที่จะแสดงรายการอ็อบเจกต์ในฐานข้อมูล

## ข้อควรระวังสำหรับนักวิเคราะห์ { #analyst-cautions }

- **เวลาแต่ละค่ามีความหมายต่างกัน** `Created`, `PasswordLastSet`, `LastLogonTimestamp`,
  `AccountExpiration` และ `DeletionTime` ถูกจำลองแบบ domain controller ทุกเครื่องจึงมีค่าเดียวกัน ส่วน
  `LastLogon` และ `BadPasswordTime` เป็นค่าของ domain controller เครื่องนี้เท่านั้น และ `Changed`
  คือเวลาที่ domain controller เครื่องนี้เขียนอ็อบเจกต์ครั้งล่าสุด ซึ่งรวมถึงกรณีที่เป็นการเปลี่ยนแปลงที่ได้รับมา
  จากการจำลองแบบด้วย
- **`LastLogonTimestamp` ช้ากว่าจริง** Windows จะอัปเดตค่านี้ก็ต่อเมื่อค่าที่เก็บไว้เก่ากว่า
  `msDS-LogonTimeSyncInterval` (ค่าเริ่มต้น 14 วัน ลบด้วยส่วนที่สุ่มได้สูงสุด 5 วัน) ค่านี้จึงอาจช้ากว่า
  การเข้าสู่ระบบครั้งล่าสุดได้ถึง 14 วัน ใช้ค่านี้ค้นหาบัญชีที่ไม่ได้ใช้งานแล้ว ไม่ใช่ใช้ระบุเวลาของการเข้าสู่ระบบ
- **เวลาที่ว่างอาจหมายถึง 0** Windows เขียน 0 สำหรับการเข้าสู่ระบบหรือการใส่รหัสผ่านผิดที่ไม่เคยเกิดขึ้น
  และสำหรับ `accountExpires` ที่ไม่มีวันหมดอายุ ซึ่งค่า 0x7FFFFFFFFFFFFFFF ก็มีความหมายเดียวกัน Juntei
  ปล่อยค่าเหล่านี้ว่างไว้แทนการเขียนเป็นปี 1601 หรือ 30828 `PasswordLastSet` ที่เป็น 0 หมายความว่า
  ยังไม่เคยตั้งรหัสผ่าน หรือต้องเปลี่ยนรหัสผ่านเมื่อเข้าสู่ระบบครั้งถัดไป
- **อ็อบเจกต์ที่ถูกลบจะสูญเสียแอตทริบิวต์** หากไม่ได้เปิดใช้ AD Recycle Bin อ็อบเจกต์ที่ถูกลบจะกลายเป็น
  tombstone ซึ่งเก็บไว้เพียงบางแอตทริบิวต์ (รวมถึง SID ชื่อบัญชี และคอนเทนเนอร์แม่ล่าสุด) และสูญเสีย
  การเป็นสมาชิกกลุ่ม หากเปิดใช้ Recycle Bin อ็อบเจกต์ที่ถูกลบจะเก็บแอตทริบิวต์ไว้ตลอด deleted object lifetime
  (ค่าเริ่มต้น 180 วัน) แล้วจึงกลายเป็น tombstone และ tombstone จะถูกลบออกเมื่อพ้น tombstone lifetime
  (ค่าเริ่มต้น 180 วัน) `Deleted` เป็น `true` ในทั้งสองกรณี
- **สำเนาบางส่วนมีข้อมูลไม่ครบ** สำเนาของโดเมนอื่นในแค็ตตาล็อกส่วนกลางเก็บเฉพาะแอตทริบิวต์ใน partial
  attribute set ตามค่าเริ่มต้นจึงไม่มี `PasswordLastSet`, `LastLogon`, `BadPasswordTime`, `AdminCount`
  และระบบปฏิบัติการ และมีเพียงกลุ่มแบบ universal ที่ยังเก็บสมาชิกไว้ `PartialReplica` ทำเครื่องหมาย principal
  เหล่านี้ไว้ ให้อ่านข้อมูลส่วนที่เหลือจาก domain controller ของโดเมนนั้นเอง
- **เวลาของการเป็นสมาชิกต้องอาศัย linked value replication** การเป็นสมาชิกที่ถูกเพิ่มก่อนที่ฟอเรสต์จะใช้
  linked value replication (forest functional level ของ Windows Server 2003) จะไม่มีเวลา การเป็นสมาชิก
  ที่ถูกนำออกจะยังอยู่ในฐานข้อมูลจนกว่าจะพ้น tombstone lifetime
- **`adminCount` ไม่ถูกล้างออก** ค่านี้ถูกตั้งเป็น 1 เมื่อบัญชีเคยอยู่ในกลุ่มที่ได้รับการป้องกัน (protected group)
  และ Windows จะไม่ล้างค่านี้เมื่อบัญชีออกจากกลุ่ม ค่านี้จึงเป็นเพียงเบาะแส ไม่ใช่การเป็นสมาชิกในปัจจุบัน
- **การตั้งค่า delegation เป็นเพียงการกำหนดค่า** การตั้งค่านี้บอกว่า Kerberos อนุญาตอะไรให้บัญชีบ้าง
  ไม่ได้บอกว่ามีการใช้ delegation จริง ให้ตรวจสอบการใช้งานใน Security event log ของ domain controller
  (เหตุการณ์ 4769 และ 4624)
- **การเป็นสมาชิกกลุ่มเป็นแบบโดยตรง** Juntei ไม่ขยายการเป็นสมาชิกผ่านกลุ่มซ้อน (nested group) และกลุ่มหลัก
  ให้ตาม `MemberOf` ไปยังเรคคอร์ดของกลุ่มเหล่านั้น และอ่าน `PrimaryGroup`

## วิเคราะห์ด้วย Juntei { #parse-with-juntei }

```text
Usage: juntei parse-ese ntds <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find ntds.dit
  -f, --file <FILE>      Parse one ntds.dit
      --no-log-replay    Read the database without replaying its transaction logs

Output:
  -o, --output <FILE>       Save every security principal
  -t, --output-type <TYPE>  csv, json or jsonl
  -C, --clobber             Overwrite an existing output
```

```bash
juntei parse-ese ntds -f NTDS/ntds.dit -o accounts.csv
juntei parse-ese ntds -d evidence/ -o accounts.jsonl -t jsonl
juntei parse-ese ntds -f NTDS/ntds.dit -t jsonl | jq 'select(.Delegation | index("unconstrained"))'
```

CSV เป็นรูปแบบไฟล์เริ่มต้น เมื่อใช้ `-t json` หรือ `-t jsonl` โดยไม่มี `-o` จะเขียนเรคคอร์ดไปยัง stdout
หากไม่มีทั้งสองตัวเลือกจะแสดงเพียงสรุป:

```text
Databases read: 1
Domain controllers: KINGSLANDING
Domains: sevenkingdoms.local, north.sevenkingdoms.local (partial replica)
Security principals: 183 (31 users, 1 computer, 2 domain controllers, 3 trust accounts, 102 groups, 44 foreign security principals)
Deleted: 3
From global catalog partial replicas: 72
Group memberships: 48 in effect, 1 removed
Problems: 0
```

สรุปยังบอกด้วยว่ามีการเล่นซ้ำบันทึกหรือไม่ และแสดงรายการฐานข้อมูล AD LDS ไฟล์ที่ไม่ใช่ฐานข้อมูล
Active Directory และปัญหาที่พบ เพิ่ม `-C` เพื่อเขียนทับเอาต์พุตที่มีอยู่ เอาต์พุตจะไม่ถูกเขียนทับไฟล์อินพุต
ใด ๆ เลย แม้จะใช้ `-C`

Juntei เขียนหนึ่งเรคคอร์ดต่อหนึ่ง security principal ตามลำดับในฐานข้อมูล ทีละฐานข้อมูล ชนิดของ principal
มาจากคลาสของอ็อบเจกต์ และสำหรับบัญชีจะดูจาก `userAccountControl` ด้วย คอมพิวเตอร์ที่มี
`server_trust_account` คือ domain controller คอมพิวเตอร์ที่มี `partial_secrets_account` คือ read-only
domain controller และผู้ใช้ที่มี `interdomain_trust_account` คือบัญชีความเชื่อถือ อ็อบเจกต์ของคลาสอื่น เช่น
contact และอ็อบเจกต์ `trustedDomain` ไม่ใช่ security principal จึงไม่ถูกรวมไว้

ฐานข้อมูลที่อ่านได้ไม่ครบจะยังคงได้ส่วนที่อ่านได้ ไฟล์ที่ถูกตัดท้ายหรือเสียหายจะให้ principal จากหน้าที่อ่านได้
หรือให้ข้อความที่บอกว่าเหตุใดไฟล์นั้นจึงไม่ใช่ฐานข้อมูล Active Directory ความเสียหายไม่ทำให้ Juntei หยุดทำงาน

## ฟิลด์เอาต์พุต { #output-fields }

รายการจะถูกคั่นด้วย `|` ใน CSV และเป็นอาร์เรย์ใน JSON และ JSONL เวลาเป็น UTC ในรูปแบบ RFC 3339

| ฟิลด์ | การตีความ |
|---|---|
| `Domain` | ชื่อ DNS ของโดเมนที่ principal สังกัด ว่างเปล่าสำหรับ well-known security principal ของ configuration partition |
| `AccountName` | `sAMAccountName` บัญชีคอมพิวเตอร์ บัญชีบริการที่มีการจัดการ และบัญชีความเชื่อถือลงท้ายด้วย `$` ว่างเปล่าสำหรับ foreign security principal |
| `UserPrincipalName` | `userPrincipalName` เมื่อมีการตั้งค่าไว้ |
| `ObjectType` | `User`, `Computer`, `Domain controller`, `Read-only domain controller`, `Managed service account`, `Group managed service account`, `Delegated managed service account`, `Trust account`, `Group` หรือ `Foreign security principal` |
| `ObjectClass` | คลาสที่เจาะจงที่สุดของอ็อบเจกต์ เช่น `user`, `inetOrgPerson`, `computer` หรือ `msDS-GroupManagedServiceAccount` |
| `SID` | `objectSid` |
| `RID` | relative identifier ของ SID สำหรับ SID ที่มี subauthority ตั้งแต่สองค่าขึ้นไป |
| `DistinguishedName` | DN ของอ็อบเจกต์ ซึ่งสร้างจากโครงสร้างต้นไม้ของฐานข้อมูล โดย escape เครื่องหมายจุลภาคและอักขระพิเศษอื่น ๆ DN ของอ็อบเจกต์ที่ถูกลบจะอยู่ภายใต้ `CN=Deleted Objects` และมี `\0ADEL:<GUID>` อยู่ในชื่อ |
| `ObjectGUID` | `objectGUID` |
| `Deleted` | `true` สำหรับอ็อบเจกต์ที่ถูกลบ (`isDeleted`) ไม่ว่าจะเป็น tombstone หรืออยู่ใน Recycle Bin |
| `Enabled` | `false` เมื่อ `userAccountControl` มี `disabled` ว่างเปล่าสำหรับกลุ่มและ foreign security principal |
| `UserAccountControlFlags` | แฟล็กของ `userAccountControl` ตามชื่อ ได้แก่ `script`, `disabled`, `home_directory_required`, `locked_out`, `password_not_required`, `password_cant_change`, `encrypted_text_password_allowed`, `temporary_duplicate_account`, `normal_account`, `interdomain_trust_account`, `workstation_trust_account`, `server_trust_account`, `dont_expire_password`, `mns_logon_account`, `smartcard_required`, `trusted_for_delegation`, `not_delegated`, `use_des_key_only`, `dont_require_preauth`, `password_expired`, `trusted_to_auth_for_delegation`, `no_auth_data_required`, `partial_secrets_account` และ `use_aes_keys` บิตอื่น ๆ เขียนเป็นเลขฐานสิบหก Windows คำนวณ `locked_out` และ `password_expired` เมื่อมีการขอค่า และไม่ได้อัปเดตแฟล็กทั้งสองในค่าที่จัดเก็บไว้ให้เป็นปัจจุบัน |
| `UserAccountControl` | ค่าที่จัดเก็บไว้ในรูปตัวเลข |
| `AdminCount` | `adminCount`: 1 เมื่อบัญชีอยู่หรือเคยอยู่ในกลุ่มที่ได้รับการป้องกัน |
| `PrimaryGroupID` | `primaryGroupID`: RID ของกลุ่มหลักของบัญชี (513 Domain Users, 515 Domain Computers, 516 Domain Controllers) |
| `PrimaryGroup` | ชื่อของกลุ่มหลัก เมื่อฐานข้อมูลมีกลุ่มนั้น |
| `GroupType` | ขอบเขตและชนิดของกลุ่ม: `builtin`, `global`, `domain_local` หรือ `universal` (และ `app_basic` หรือ `app_query`) ตามด้วย `security` หรือ `distribution` |
| `ServicePrincipalNames` | `servicePrincipalName` ผู้ใช้โดเมนทุกคนสามารถขอ service ticket สำหรับบัญชีผู้ใช้ที่มี SPN ได้ |
| `Delegation` | `unconstrained` (`trusted_for_delegation`), `protocol_transition` (`trusted_to_auth_for_delegation`), `constrained` (มีการตั้งค่า `msDS-AllowedToDelegateTo`) และ `resource_based` (มีการตั้งค่า `msDS-AllowedToActOnBehalfOfOtherIdentity`) |
| `AllowedToDelegateTo` | บริการของ constrained delegation จาก `msDS-AllowedToDelegateTo` |
| `AllowedToActOnBehalfOf` | ผู้ที่อาจได้รับการมอบสิทธิ์ตามทรัพยากรโดยตรงใน `msDS-AllowedToActOnBehalfOfOtherIdentity` แสดงเป็น `name (SID)` หรือ SID โดย Juntei ตรวจสอบสิทธิ์การเข้าถึงเพื่อควบคุมและรายการปฏิเสธโดยตรงที่มีผล สมาชิกภาพกลุ่มและสิทธิ์แบบมีเงื่อนไขอาจเปลี่ยนสิทธิ์ที่ใช้ได้จริง |
| `Description` | `description` |
| `HostName` | `dNSHostName` ของคอมพิวเตอร์ |
| `OperatingSystem`, `OperatingSystemVersion` | `operatingSystem` และ `operatingSystemVersion` ของคอมพิวเตอร์ ตามที่คอมพิวเตอร์เขียนไว้ครั้งล่าสุด |
| `Created` | `whenCreated`: เวลาที่สร้างอ็อบเจกต์ บน domain controller ที่สร้างอ็อบเจกต์นั้น (ละเอียดถึงวินาที) |
| `Changed` | `whenChanged`: เวลาที่ domain controller เครื่องนี้เขียนอ็อบเจกต์ครั้งล่าสุด (ละเอียดถึงวินาที) |
| `PasswordLastSet` | `pwdLastSet` ว่างเปล่าเมื่อเป็น 0 ซึ่งหมายถึงยังไม่เคยตั้งรหัสผ่าน หรือต้องเปลี่ยนรหัสผ่านเมื่อเข้าสู่ระบบครั้งถัดไป |
| `LastLogon` | `lastLogon`: การเข้าสู่ระบบครั้งล่าสุดที่ domain controller เครื่องนี้จัดการ ไม่ถูกจำลองแบบ |
| `LastLogonTimestamp` | `lastLogonTimestamp`: การเข้าสู่ระบบครั้งล่าสุดที่ถูกจำลองแบบ ช้ากว่าจริงได้ถึง 14 วัน |
| `BadPasswordTime` | `badPasswordTime`: ครั้งล่าสุดที่มีการลองใช้รหัสผ่านผิดกับ domain controller เครื่องนี้ ไม่ถูกจำลองแบบ |
| `AccountExpiration` | `accountExpires` เมื่อเป็นวันที่ ว่างเปล่าเมื่อเป็น 0 และเมื่อเป็น "ไม่มีวันหมดอายุ" (0x7FFFFFFFFFFFFFFF) |
| `DeletionTime` | เวลาที่อ็อบเจกต์ถูกลบ: เวลาในเมทาดาทาการจำลองแบบของแอตทริบิวต์ `isDeleted` ของอ็อบเจกต์ จาก domain controller ที่ทำการลบ (ละเอียดถึงวินาที) |
| `LastKnownParent` | คอนเทนเนอร์ที่อ็อบเจกต์ที่ถูกลบเคยอยู่ก่อนการลบ |
| `MemberOf`, `MemberOfSID` | กลุ่มที่ principal เป็นสมาชิกโดยตรงในปัจจุบัน ตามชื่อและ SID ชื่ออยู่ในรูปแบบ `DOMAIN\name` สำหรับ principal ของโดเมน `BUILTIN\name` สำหรับกลุ่มในตัว และใช้ชื่อตามที่ Windows แสดงสำหรับตัวตนที่รู้จักกันทั่วไป |
| `MemberOfAddedTime` | เวลาที่การเป็นสมาชิกถูกเพิ่มครั้งล่าสุดของแต่ละกลุ่มใน `MemberOf` (เมทาดาทาการจำลองแบบของค่า `member`) ว่างเปล่าสำหรับการเป็นสมาชิกที่ถูกเพิ่มก่อนมี linked value replication |
| `RemovedFrom`, `RemovedFromSID` | กลุ่มที่ principal ถูกนำออก ซึ่งฐานข้อมูลยังเก็บค่าที่ถูกนำออกไว้ ค่าที่ถูกปิดการใช้งาน (`link_deactivetime`) ซึ่งไม่มีในตัวอย่างสาธารณะใดเลย ก็แสดงไว้ที่นี่ด้วย |
| `RemovedFromAddedTime` | เวลาที่การเป็นสมาชิกถูกเพิ่มเป็นครั้งแรกของแต่ละกลุ่มใน `RemovedFrom` |
| `RemovedFromTime` | เวลาที่การเป็นสมาชิกถูกนำออกของแต่ละกลุ่มใน `RemovedFrom` ว่างเปล่าสำหรับค่าที่ถูกปิดการใช้งาน |
| `Members`, `MemberSID` | สมาชิกโดยตรงของกลุ่มในปัจจุบัน ตามชื่อและ SID สมาชิกจากโดเมนอื่นหรือตัวตนที่รู้จักกันทั่วไปจะถูกเก็บเป็น foreign security principal ซึ่ง Juntei ตั้งชื่อให้ตามบัญชีที่มี SID เดียวกันเมื่อฐานข้อมูลมีบัญชีนั้น (ในสำเนาบางส่วนของแค็ตตาล็อกส่วนกลาง) หรือตามชื่อที่รู้จักกันทั่วไป หากไม่มีทั้งสองอย่างจะใช้ SID |
| `PartialReplica` | `true` สำหรับ principal จากสำเนาบางส่วนแบบอ่านอย่างเดียวของโดเมนอื่นในแค็ตตาล็อกส่วนกลาง |
| `SourceDC` | domain controller ที่เป็นเจ้าของฐานข้อมูลนี้ |
| `SourceFile` | ฐานข้อมูล เป็นพาธสัมพัทธ์จากไดเรกทอรีอินพุต |
| `Problems` | ค่าที่อ่านไม่ได้ เช่น ตัวบอกความปลอดภัยของ delegation หรือเมทาดาทาการจำลองแบบที่เสียหาย ห้ามซ่อนไว้ |

JSON และ JSONL มีฟิลด์เดียวกัน โดย `RID`, `UserAccountControl`, `AdminCount` และ `PrimaryGroupID`
เป็นตัวเลข `Deleted`, `Enabled` และ `PartialReplica` เป็นค่า Boolean รายการเป็นอาร์เรย์ และค่าว่างเป็น `null`

## ความลับ { #secrets }

Juntei ตัดคอลัมน์ของแอตทริบิวต์ต่อไปนี้ออกจากทุกตารางที่อ่าน และล้างค่าให้ว่างในทุกแถว ก่อนที่จะถอดรหัส
ค่าใด ๆ ได้แก่ `unicodePwd`, `dBCSPwd`, `ntPwdHistory`, `lmPwdHistory`,
`supplementalCredentials`, `currentValue`, `priorValue`, `trustAuthIncoming`,
`trustAuthOutgoing`, `initialAuthIncoming`, `initialAuthOutgoing`, `pekList`,
`msDS-ExecuteScriptPassword`, `msDS-ManagedPassword`, `msFVE-RecoveryPassword`,
`msFVE-KeyPackage`, `msTPM-OwnerInformation`, `msTPM-OwnerInformationTemp`,
`msPKIDPAPIMasterKeys`, `msPKIAccountCredentials`, `userPassword`, `unixUserPassword` และรหัสผ่าน LAPS
(`ms-Mcs-AdmPwd`, `msLAPS-Password`, `msLAPS-EncryptedPassword`,
`msLAPS-EncryptedPasswordHistory`, `msLAPS-EncryptedDSRMPassword` และ
`msLAPS-EncryptedDSRMPasswordHistory`) การทดสอบตรวจสอบว่าไม่มีค่าใดของแอตทริบิวต์เหล่านี้ไปถึงเอาต์พุต
CSV, JSON หรือ JSONL หรือในสรุป

## การวิเคราะห์อัตโนมัติ { #automatic-parsing }

`auto-parse` เรียกใช้ `parse-ese ntds` กับคอมพิวเตอร์ทุกเครื่องที่เก็บรวบรวมมาซึ่งมี `ntds.dit` และบันทึก
เรคคอร์ดเป็น `LateralMovement/NTDS.csv` (หรือ `.json`/`.jsonl`) ข้างตาราง `GPO-<Table>` ของ
[`gpo-analysis`](../commands/gpo-analysis.md) เมื่อไฮฟ์ `SYSTEM` ของคอมพิวเตอร์ระบุฐานข้อมูลที่อยู่บนวอลุ่มอื่น
ในชุดข้อมูลที่เก็บรวบรวม Juntei จะอ่านฐานข้อมูลนั้น อิมเมจ VHDX และ E01 จะจัดเตรียม (stage)
ฐานข้อมูลพร้อมบันทึกของฐานข้อมูลไว้ให้

## พฤติกรรมในไทม์ไลน์ { #timeline-behavior }

`super-timeline` สร้างเหตุการณ์ต่อไปนี้สำหรับแต่ละ principal โดยใช้ชื่อบัญชีเป็นผู้ใช้ (สำหรับบัญชี) ใช้ DN
เป็นพาธ และใส่ชนิด โดเมน SID แฟล็ก และ delegation ไว้ในรายละเอียด

| เหตุการณ์ | ที่มา |
|---|---|
| `<kind> created (whenCreated)` | `Created` |
| `Password last set (pwdLastSet)` | `PasswordLastSet` |
| `Last logon on this domain controller (lastLogon)` | `LastLogon` |
| `Last logon, replicated (lastLogonTimestamp, up to 14 days behind)` | `LastLogonTimestamp` |
| `Account expires (accountExpires)` | `AccountExpiration` เฉพาะเมื่อเป็นวันที่ |
| `<kind> deleted (isDeleted replication metadata)` | `DeletionTime` |
| `Added to group <group> (member value metadata)` | `MemberOfAddedTime` |
| `First added to group <group> (member value metadata)` | `RemovedFromAddedTime` |
| `Removed from group <group> (member value metadata)` | `RemovedFromTime` |

`Changed` และ `BadPasswordTime` ไม่ถูกสร้างเป็นเหตุการณ์ แต่ยังคงอยู่ในเรคคอร์ด วันหมดอายุเป็นกำหนดเวลา
ที่ตั้งค่าไว้ ไม่ใช่เหตุการณ์ที่เกิดขึ้นแล้ว

## กลยุทธ์การตรวจสอบ { #investigation-strategy }

1. เรียงตาม `Created` และ `DeletionTime` รอบช่วงเวลาที่เกิดเหตุ เพื่อหาบัญชีที่ผู้บุกรุกสร้างและลบ
   และบัญชีคอมพิวเตอร์ที่ไม่คาดคิด (ตามค่าเริ่มต้น ผู้ใช้โดเมนทุกคนเพิ่มบัญชีคอมพิวเตอร์ได้สิบบัญชี)
2. อ่านเวลาของการเป็นสมาชิกในกลุ่มที่มีสิทธิ์สูง (Domain Admins, Enterprise Admins, Administrators,
   Backup Operators, DnsAdmins และกลุ่มในลักษณะเดียวกัน) ทั้ง `MemberOfAddedTime` และคอลัมน์ `RemovedFrom`
   เพราะการเป็นสมาชิกเพียงช่วงสั้น ๆ จะเหลือไว้เพียงค่าที่ถูกนำออก
3. ตรวจสอบ delegation ได้แก่ `unconstrained` บนเครื่องที่ไม่ใช่ domain controller, `protocol_transition`
   และ `AllowedToActOnBehalfOf` บนคอมพิวเตอร์ ซึ่งผู้บุกรุกสามารถตั้งค่าเพื่อยึดครองคอมพิวเตอร์ได้
4. ตรวจสอบบัญชีผู้ใช้ที่มี `ServicePrincipalNames` (เป้าหมายของ Kerberoasting), `dont_require_preauth`
   (AS-REP roasting), `password_not_required` และ `dont_expire_password`
5. เปรียบเทียบ `LastLogon` ระหว่างฐานข้อมูลของ domain controller แต่ละเครื่อง และยืนยันการเข้าสู่ระบบด้วย
   Security event log ของเครื่องเหล่านั้น (4624, 4768 และ 4769)
6. เชื่อมโยงการเปลี่ยนแปลงบัญชีกับเหตุการณ์ 4720, 4726, 4728, 4732, 4756 และ 4738 บน domain controller
   และกับ [นโยบายกลุ่มใน Active Directory](group-policy-ad.md) สำหรับการเปลี่ยนแปลงนโยบายที่เกิดขึ้น
   ในเวลาเดียวกัน

## เวอร์ชันที่ทดสอบ { #tested-versions }

การทดสอบใช้ฐานข้อมูลสาธารณะสองชุด ได้แก่ domain controller ที่เป็น Windows Server 2012 R2 ของ DFIR Artifact
Museum (อยู่ในสถานะ dirty พร้อมบันทึกธุรกรรม) และ domain controller ในแล็บ GOAD จากชุดทดสอบของ
dissect.database (Windows Server 2019 ซึ่งเป็นแค็ตตาล็อกส่วนกลางที่มีสำเนาบางส่วนของโดเมนลูก มี trust
สามรายการ อ็อบเจกต์ที่ถูกลบ และการเป็นสมาชิกกลุ่มที่ถูกนำออก) ทุกคอลัมน์ของ principal ทุกรายการในฐานข้อมูล
ทั้งสองชุด และในตัวอย่าง `large` และ `fve` ของ dissect.database (อีก 41,439 principal) ตรงกับการอ่าน
โดยอิสระด้วย dissect.database โดยมีตัวอ่าน ESE ของ impacket ตรวจสอบแถวของ `link_table` ซ้ำอีกชั้นหนึ่ง
ฐานข้อมูล AD LDS และสำเนาที่เสียหายก็ได้รับการทดสอบด้วย ดู
[การตรวจสอบความถูกต้องของพาร์เซอร์](../resources/validation.md#active-directory-accounts)

ไม่มีฐานข้อมูลสาธารณะใดที่มี constrained delegation หรือ resource-based delegation, group managed service
account หรือบัญชีที่มีวันหมดอายุ การทดสอบหน่วย (unit test) ครอบคลุมกรณีเหล่านี้ด้วยค่าสังเคราะห์

## รายละเอียดเพิ่มเติม { #further-details }

- [นโยบายกลุ่มใน Active Directory](group-policy-ad.md): GPO ในฐานข้อมูลเดียวกัน
- [การเล่นซ้ำล็อก ESE](../commands/ese-recover.md): วิธีค้นหาและเล่นซ้ำบันทึกธุรกรรม
- [บัญชีภายในเครื่อง SAM](sam.md): บัญชีภายในเครื่องของเซิร์ฟเวอร์สมาชิกและเวิร์กสเตชัน
- [Microsoft: แอตทริบิวต์ User-Account-Control](https://learn.microsoft.com/en-us/windows/win32/adschema/a-useraccountcontrol)
- [Microsoft: \[MS-ADTS\] Active Directory Technical Specification](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-adts/d2435927-0999-4c62-8c6d-13ba31a52e1a)
- [Microsoft: \[MS-DRSR\] VALUE_META_DATA_EXT_V1](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-drsr/5c5dbe7f-a9d6-4f8b-ac41-5cfb5b0bb2a5)
- [Microsoft: Active Directory Recycle Bin](https://learn.microsoft.com/en-us/windows-server/identity/ad-ds/get-started/adac/active-directory-recycle-bin)
- [dissect.database](https://github.com/fox-it/dissect.database)
