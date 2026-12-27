# ฐานข้อมูลผู้ออกใบรับรองของ AD CS { #ad-cs-certification-authority-database }

## สิ่งที่ฐานข้อมูลบันทึกไว้ { #what-the-database-records }

ผู้ออกใบรับรอง (certification authority หรือ CA) ของ Active Directory Certificate Services (AD CS) เก็บคำขอใบรับรอง
ทุกรายการที่ได้รับไว้ในฐานข้อมูล ESE ซึ่งตั้งชื่อตาม CA ตารางสี่ตารางในฐานข้อมูลนี้บอกว่าใครขอใบรับรองใด และคำขอนั้น
ลงเอยอย่างไร:

- `Requests`: หนึ่งแถวต่อหนึ่งคำขอ ประกอบด้วยบัญชีที่จะได้รับใบรับรอง (`$RequesterName`) บัญชีที่ส่งคำขอ
  (`$CallerName`) เวลาที่ CA ได้รับคำขอและเวลาที่พิจารณาเสร็จ ผลการพิจารณา (disposition) ได้แก่ ออกให้แล้ว รอดำเนินการ
  ถูกปฏิเสธ ล้มเหลว หรือถูกเพิกถอน รหัสสถานะและข้อความ ตลอดจนเวลาและเหตุผลของการเพิกถอน
- `Certificates`: ใบรับรองที่ออกให้ และสำเนาฟิลด์ของใบรับรองที่ CA เก็บไว้ (หมายเลขซีเรียล ช่วงเวลาที่ใช้ได้ subject
  แม่แบบ ความยาวคีย์ และแฮช SHA-1)
- `RequestAttributes`: คู่ชื่อกับค่าที่มาพร้อมกับคำขอ เช่น แม่แบบ คอมพิวเตอร์ที่ส่งคำขอ และแอตทริบิวต์ `SAN`
- `CertificateExtensions`: ส่วนขยายของใบรับรอง หรือของคำขอที่ไม่ได้รับใบรับรอง พร้อมผู้ที่เพิ่มส่วนขยายแต่ละรายการ
  (คำขอ โมดูลนโยบาย หรือผู้ดูแลระบบ)

Juntei เขียนหนึ่งเรคคอร์ดต่อหนึ่งคำขอ โดยรวมข้อมูลจากอีกสามตารางเข้าด้วยกัน และถอดรหัสใบรับรองที่ออกให้เพื่ออ่าน
หมายเลขซีเรียล ช่วงเวลาที่ใช้ได้ subject และผู้ออก ชื่อทางเลือกของ subject (subject alternative name หรือ SAN เช่น UPN
ชื่อ DNS ที่อยู่อีเมล URL และอื่น ๆ) การใช้คีย์แบบขยาย (enhanced key usage) และนโยบายแอปพลิเคชัน แม่แบบ และส่วนขยาย
SID (`szOID_NTDS_CA_SECURITY_EXT`, 1.3.6.1.4.1.311.25.2) Juntei บันทึกหมายเหตุเมื่อคำขอหรือใบรับรองระบุตัวตนอื่นที่
ไม่ใช่ผู้ขอ และระบุว่าใบรับรองใช้ยืนยันตัวตนของไคลเอนต์ได้หรือไม่ ในการสืบสวน ESC1 ผู้ใช้อาจได้รับใบรับรองที่ระบุชื่อของผู้ดูแลระบบโดเมน ให้ตรวจนโยบายการจับคู่ใบรับรองบนตัวควบคุมโดเมนและหาหลักฐานการยืนยันตัวตนจากแหล่งอื่น

<span class="evidence-strength">ข้อสรุปที่ดีที่สุด:</span> CA ได้รับคำขอจากบัญชีผู้ขอ ณ เวลาที่บันทึกไว้ และออกใบรับรอง
ปฏิเสธ หรือดำเนินการไม่สำเร็จตามที่บันทึกไว้ ใบรับรองที่ออกให้ระบุตัวตนตามที่บันทึกไว้ และใช้ได้ตามวัตถุประสงค์ที่บันทึกไว้

## ตำแหน่งและการเก็บรวบรวม { #location-and-collection }

```text
C:\Windows\System32\CertLog\<CA name>.edb
C:\Windows\System32\CertLog\edb.chk, edb*.log, edbres*.jrs   (transaction logs)
```

ค่ารีจิสทรี `DBDirectory` และ `DBLogDirectory` ภายใต้
`HKLM\SYSTEM\CurrentControlSet\Services\CertSvc\Configuration` สามารถย้ายฐานข้อมูลและบันทึกธุรกรรมไปไว้ในโฟลเดอร์อื่นได้
บริการ Certificate Services เปิดฐานข้อมูลค้างไว้ตลอดเวลาที่ทำงาน ให้เก็บรวบรวมโฟลเดอร์ `CertLog` ทั้งโฟลเดอร์ด้วยเครื่องมือ
เก็บรวบรวมทางนิติวิทยาศาสตร์หรือจาก Volume Shadow Copy หรือใช้ข้อมูลสำรองที่สร้างด้วย `certutil -backupDB` ซึ่งมีทั้ง
ฐานข้อมูลและบันทึกธุรกรรม

!!! warning "ฐานข้อมูลที่อยู่ในสถานะ dirty"
    ฐานข้อมูลที่คัดลอกจาก CA ที่กำลังทำงานมักอยู่ในสถานะ dirty คำขอและการเปลี่ยนแปลงล่าสุดอาจยังมีอยู่เฉพาะใน
    บันทึกธุรกรรม Juntei จะเล่นซ้ำบันทึกที่อยู่ข้างฐานข้อมูลในหน่วยความจำโดยไม่เปลี่ยนแปลงไฟล์ใด ๆ และแจ้งว่าได้เล่นซ้ำแล้ว
    ส่วน `--no-log-replay` จะอ่านฐานข้อมูลตามที่เก็บรวบรวมมา ดู
    [การเล่นซ้ำล็อก ESE](../commands/ese-recover.md)

`-d` ตรวจไฟล์ `.edb` ใน `CertLog` และระบุฐานข้อมูล CA ในตำแหน่งอื่นจากตาราง `Requests` หากย้ายฐานข้อมูล ให้ระบุหลักฐานทั้งเครื่องพร้อมไฮฟ์ `SYSTEM` ที่เก็บมา `auto-parse` ใช้ `DBDirectory`, `DBLogDirectory` และ `DBSystemDirectory` ค้นหาฐานข้อมูล ล็อก และจุดตรวจสอบในไดรฟ์ที่เก็บจากเครื่องเดียวกัน หากระบุไดรฟ์เดียวจะค้นหาเฉพาะในนั้น สำหรับข้อมูลสำรองที่ไม่ได้ลงทะเบียนในอิมเมจ จะตรวจ 4 MiB แรกของไฟล์ ESE ใช้ `-f` เพื่อระบุไฟล์ที่ทราบตำแหน่งแต่ค้นหาไม่พบ

## ข้อควรระวังสำหรับนักวิเคราะห์ { #analyst-cautions }

- **หมายเหตุเป็นเพียงเบาะแส ไม่ใช่ข้อสรุป** ใบรับรองของเว็บเซิร์ฟเวอร์ระบุชื่อโฮสต์ ตัวแทนการลงทะเบียน (enrollment
  agent) ขอใบรับรองแทนผู้ใช้คนอื่น และบัญชีที่ถูกเปลี่ยนชื่อยังคงมีใบรับรองเดิม ให้อ่านแม่แบบ ผู้ส่งคำขอ และแอตทริบิวต์
  ของคำขอก่อนตัดสิน
- **ผู้ขอและผู้ส่งคำขอ** `Requester` คือบัญชีที่จะได้รับใบรับรอง ส่วน `Caller` คือบัญชีที่ส่งคำขอ ทั้งสองจะต่างกันเมื่อ
  ตัวแทนการลงทะเบียนลงทะเบียนในนามของผู้ใช้คนอื่น (ESC3 ใช้จุดนี้ในทางที่ผิด)
- เปรียบเทียบคอลัมน์ `UPN` ของ CA (`$UPN`) กับ SAN ในใบรับรอง CA อาจบันทึกชื่อที่เปลี่ยนก่อนลงทะเบียน แม้ค่าจะตรงกัน ใบรับรองที่ใช้ยืนยันตัวตนไคลเอนต์จะมีหมายเหตุหากคำขอเดิมที่อนุมัติให้บัญชีนี้แตกต่างกัน และจะมีหมายเหตุเช่นกันหาก UPN ต่างจากชื่อบัญชีและไม่มีส่วนโดเมน หรือระบุบัญชีคอมพิวเตอร์ บัญชี Administrator ในตัว หรือบัญชีอื่นที่เคยขอใบรับรองจาก CA นี้ UPN ที่เพียงต่างจากชื่อบัญชี เช่น UPN รูปแบบอีเมล จะไม่มีหมายเหตุ ตรวจการเปลี่ยน `userPrincipalName` ในเหตุการณ์ [5136](https://learn.microsoft.com/en-us/windows/security/threat-protection/auditing/event-5136) บนตัวควบคุมโดเมน ฐานข้อมูลเพียงอย่างเดียวยืนยัน ESC9 หรือ ESC10 ไม่ได้
- **SID ถูกเปรียบเทียบภายในฐานข้อมูล** SID จะจับคู่กับบัญชีได้ผ่านใบรับรองของบัญชีนั้นเองในฐานข้อมูลเดียวกันเท่านั้น
  หากไม่มีใบรับรองดังกล่าว จะรู้จักได้เพียงบัญชี Administrator ในตัวของโดเมน (RID 500)
- **คำขอที่ถูกปฏิเสธหรือล้มเหลวแสดงสิ่งที่ถูกขอ** ชื่อและวัตถุประสงค์ของคำขอนั้นมาจากแถวของคำขอใน
  `CertificateExtensions` (`ExtensionSource` เป็น `CertificateExtensions`) ไม่ได้มาจากใบรับรอง
- **นาฬิกาของ CA** `SubmittedTime`, `ResolvedTime` และ `RevokedTime` เป็นเวลาของ CA แบบ UTC
  `NotBefore` มักเร็วกว่าเวลาส่งคำขอ 10 นาที เพื่อเผื่อความคลาดเคลื่อนของนาฬิกา
  `RevocationEffectiveTime` เป็นค่าที่ผู้ดูแลระบบผู้เพิกถอนใบรับรองเลือกเอง และกำหนดเป็นเวลาในอดีตได้
- การเผยแพร่ไม่ได้ยืนยันว่าตัวควบคุมโดเมนตรวจรายการแล้วหรือเข้าสู่ระบบสำเร็จ
- **ช่องว่างไม่ใช่หลักฐานของการลบ** ผู้ดูแลระบบลบแถวได้ (`certutil -deleterow`) แต่ ESE ก็อาจข้าม `RequestID`
  หลังจาก CA รีสตาร์ทได้เช่นกัน ฐานข้อมูลทดสอบสังเคราะห์ของ Juntei ซึ่งเขียนด้วย ESE ของ Windows เอง ก็มีช่องว่าง
  ลักษณะนี้

## วิเคราะห์ด้วย Juntei { #parse-with-juntei }

```text
Usage: juntei parse-ese certlog <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find CA databases (.edb in CertLog folders, or with the CA tables)
  -f, --file <FILE>      Parse one CA database, whatever its name
      --no-log-replay    Read a dirty database as it is

Output:
  -o, --output <FILE>       Save records
      --crl-output <FILE>   Also save certificate revocation lists in this format
  -t, --output-type <TYPE>  csv, json, or jsonl
  -C, --clobber             Overwrite an existing output
```

```bash
juntei parse-ese certlog -d CertLog -o certlog.csv --crl-output crls.csv
juntei parse-ese certlog -f EXAMPLE-CA.edb -t jsonl | jq 'select(.IdentityNotes | length > 0)'
juntei parse-ese certlog -f EXAMPLE-CA.edb -t jsonl \
  | jq 'select(.ClientAuthentication | length > 0) | {RequestID, Requester, SanUPN, Template}'
```

CSV เป็นรูปแบบไฟล์เริ่มต้น เมื่อใช้ `-t json` หรือ `-t jsonl` โดยไม่มี `-o` เรคคอร์ดจะถูกเขียนไปยัง stdout
ในกรณีอื่นที่ไม่มี `-o` จะแสดงเพียงสรุป ได้แก่ จำนวนคำขอแยกตามผลการพิจารณา จำนวนใบรับรองที่ถอดรหัสได้ คำขอที่มี
หมายเหตุเกี่ยวกับตัวตน และคำขอที่ใบรับรองใช้ยืนยันตัวตนของไคลเอนต์ในนามตัวตนอื่นได้ เพิ่ม `-C` เพื่อเขียนทับเอาต์พุต
ที่มีอยู่ เอาต์พุตจะไม่ถูกเขียนทับไฟล์อินพุตใด ๆ เลย แม้จะใช้ `-C`

คำขอเรียงตามพาธฐานข้อมูลและ `RequestID` ใบรับรองที่ไม่มีคำขอยังคงอยู่ ตรวจข้อมูลที่ขาดและข้อผิดพลาดในการถอดรหัสได้ใน `Problems` และล็อก

## ฟิลด์เอาต์พุต { #output-fields }

| ฟิลด์ | การตีความ |
|---|---|
| `SubmittedTime` | เวลาที่ CA ได้รับคำขอ (`SubmittedWhen`, UTC) |
| `ResolvedTime` | เวลาที่ CA ออกใบรับรอง ปฏิเสธ หรือดำเนินการไม่สำเร็จ (`ResolvedWhen`, UTC) สำหรับคำขอที่ออกให้จากคิวรอดำเนินการ คือเวลาที่ออกใบรับรอง |
| `RevokedTime` | เวลาที่บันทึกการเพิกถอน (`RevokedWhen`, UTC) |
| `RevocationEffectiveTime` | เวลาที่การเพิกถอนเริ่มมีผล (`RevokedEffectiveWhen`, UTC) ตามที่ผู้ดูแลระบบกำหนด |
| `RequestID` | หมายเลขของคำขอในฐานข้อมูล |
| `Disposition`, `DispositionValue` | ผลการพิจารณาคำขอ และตัวเลขที่จัดเก็บไว้ (ดู [ผลการพิจารณาคำขอ](#dispositions)) |
| `Requester` | บัญชีที่จะได้รับใบรับรองตามคำขอ (`DOMAIN\user` โดยบัญชีคอมพิวเตอร์ลงท้ายด้วย `$`) |
| `Caller` | บัญชีที่ส่งคำขอ |
| `RequestMachine` | ชื่อ DNS ของคอมพิวเตอร์ที่ส่งคำขอจากแอตทริบิวต์ `rmd` หรือชื่อของคอมพิวเตอร์จาก `ccm` |
| `Template` | ชื่อแม่แบบ ได้แก่ แอตทริบิวต์ `CertificateTemplate` ส่วนขยายชื่อแม่แบบของใบรับรอง หรือ `$CertificateTemplate` ของ CA เมื่อค่านั้นเป็นชื่อ |
| `TemplateOID` | object identifier ของแม่แบบ สำหรับแม่แบบเวอร์ชัน 2 ขึ้นไป |
| `SubjectDN` | subject ของใบรับรองตามที่ CA บันทึกไว้ หรือตามที่อยู่ในใบรับรอง |
| `RequestSubjectDN` | subject ที่คำขอระบุมา |
| `UPN` | `$UPN` ของ CA (ดูข้อควรระวังด้านบน) |
| `SanUPN`, `SanDNS`, `SanEmail`, `SanURL` | ชื่อทางเลือกของ subject ชนิดเหล่านี้ |
| `SanSID` | SID ใน SAN URL ที่อยู่ในรูปแบบ strong mapping `tag:microsoft.com,2022-09-14:sid:<SID>` |
| `SanOther` | ชื่อทางเลือกของ subject ชนิดอื่น ได้แก่ `GUID={…}` (GUID ของอ็อบเจ็กต์ไดเรกทอรีของคอมพิวเตอร์), `IP=`, `DirName=`, `RID=` และ `<OID>=#<hex>` สำหรับชื่อชนิดอื่น |
| `ExtensionSID` | SID ในส่วนขยาย SID ซึ่ง Windows ใช้สำหรับการแมปใบรับรองแบบเข้มงวด (strong certificate mapping) |
| `ExtensionSource` | แหล่งที่อ่านชื่อ วัตถุประสงค์ และ SID ได้แก่ `Certificate` หรือ `CertificateExtensions` สำหรับคำขอที่ไม่มีใบรับรอง |
| `RequestedSAN` | แอตทริบิวต์ `SAN` ของคำขอตามที่ผู้ขอส่งมา (`upn=…&dns=…`) CA จะใช้ค่านี้เฉพาะเมื่อตั้งค่า `EDITF_ATTRIBUTESUBJECTALTNAME2` ไว้ (ESC6) |
| `EnhancedKeyUsage`, `ApplicationPolicies` | วัตถุประสงค์ในส่วนขยายทั้งสอง แสดงตามชื่อ (object identifier ที่ไม่มีชื่อจะคงไว้ตามเดิม) |
| `ClientAuthentication` | วัตถุประสงค์ที่ทำให้ใบรับรองใช้ยืนยันตัวตนของไคลเอนต์ได้ ได้แก่ `Client Authentication`, `Smart Card Logon`, `PKINIT Client Authentication` หรือ `Any Purpose` หรือ `No EKU (any purpose)` สำหรับใบรับรองที่ไม่มีส่วนขยายทั้งสอง ว่างเปล่าเมื่อไม่ได้ถอดรหัสใบรับรอง |
| `IdentityNotes` | กรณีที่คำขอหรือใบรับรองระบุตัวตนอื่น (ดู [หมายเหตุเกี่ยวกับตัวตน](#identity-notes)) |
| `SerialNumber` | หมายเลขซีเรียลของใบรับรอง เป็นเลขฐานสิบหกตัวพิมพ์เล็ก |
| `NotBefore`, `NotAfter` | ช่วงเวลาที่ใบรับรองใช้ได้ (UTC เป็นวินาทีเต็ม) |
| `CertificateHash` | แฮช SHA-1 (thumbprint) ของใบรับรอง |
| `KeyAlgorithm`, `KeyLength` | อัลกอริทึมของคีย์สาธารณะ และความยาวคีย์เป็นบิต |
| `IssuerDN` | ผู้ออก (issuer) ของใบรับรอง |
| `RequestType`, `RequestTypeValue` | รูปแบบของคำขอและช่องทางที่คำขอมาถึง (`PKCS10, Full Response`) และตัวเลขที่จัดเก็บไว้ |
| `RequestFlags`, `RequestFlagsValue` | แฟล็กของคำขอตามชื่อ (`Force UTF-8`, `Enroll on behalf of`, `Renewal`, `Publish error` และอื่น ๆ) และตัวเลขที่จัดเก็บไว้ |
| `StatusCode`, `Status` | ผลลัพธ์ในรูป HRESULT และชื่อของผลลัพธ์นั้น (`CERTSRV_E_TEMPLATE_DENIED`) |
| `DispositionMessage` | ข้อความของ CA เช่น `Denied by Policy Module` พร้อมเหตุผล หรือ `Resubmitted by DOMAIN\admin` |
| `RevocationReason`, `RevocationReasonValue` | เหตุผลที่ใบรับรองถูกเพิกถอน (`Key compromise`, `Superseded`, `Certificate hold` และอื่น ๆ) และตัวเลขที่จัดเก็บไว้ ว่างเปล่าหากใบรับรองไม่ได้ถูกเพิกถอน |
| `RequestAttributes` | แอตทริบิวต์ทุกรายการของคำขอในรูป `name=value` |
| `Extensions` | ทุกแถวของ `CertificateExtensions` สำหรับคำขอนั้น ได้แก่ object identifier ชื่อ ผู้ที่เพิ่ม และเป็น critical หรือถูกปิดใช้งานหรือไม่ |
| `SourceFile` | ฐานข้อมูล เป็นพาธสัมพัทธ์จากไดเรกทอรีอินพุต |
| `Problems` | สิ่งที่อ่านไม่ได้ และคอลัมน์ของ CA ที่ไม่ตรงกับใบรับรอง ห้ามซ่อนไว้ |

JSON และ JSONL มีฟิลด์เดียวกันตามลำดับเดียวกัน โดยตัวเลขยังคงเป็นตัวเลข รายการเป็นอาร์เรย์ และค่าว่างเป็น `null`
ใน CSV รายการแต่ละรายการคั่นด้วย `|`

## ผลการพิจารณาคำขอ { #dispositions }

| ค่า | `Disposition` | ความหมาย |
|---:|---|---|
| 8 | `Active` | กำลังดำเนินการ |
| 9 | `Pending` | รอให้ผู้จัดการใบรับรอง (certificate manager) ออกใบรับรองหรือปฏิเสธ |
| 12 | `Foreign certificate` | ใบรับรองที่นำเข้าจาก CA อื่น |
| 15 | `CA certificate` | ใบรับรองของ CA เอง |
| 16 | `CA certificate chain` | ใบรับรองในห่วงโซ่ของ CA |
| 17 | `KRA certificate` | ใบรับรองของตัวแทนการกู้คืนคีย์ (key recovery agent) |
| 20 | `Issued` | ออกให้แล้ว |
| 21 | `Revoked` | ออกให้แล้ว จากนั้นถูกเพิกถอน |
| 30 | `Failed` | CA ดำเนินการกับคำขอไม่ได้ เช่น คำขอที่ไม่ได้ระบุแม่แบบ |
| 31 | `Denied` | ถูกปฏิเสธโดยโมดูลนโยบายหรือผู้จัดการใบรับรอง |

## หมายเหตุเกี่ยวกับตัวตน { #identity-notes }

หมายเหตุแต่ละรายการบอกว่าพบอะไร โดยเรียงตามลำดับนี้:

| หมายเหตุ | เมื่อใด |
|---|---|
| `Allows client authentication for an identity other than the requester: …` | มีหมายเหตุหนึ่งในหกรายการด้านล่าง ซึ่งไล่ลงไปจนถึงหมายเหตุ RID 500 และใบรับรองใช้ยืนยันตัวตนของไคลเอนต์ได้ (โดยแสดงรายการวัตถุประสงค์) |
| `SAN UPN … does not match the requester …` | ส่วนชื่อผู้ใช้ของ UPN ไม่ใช่ชื่อของบัญชีผู้ขอ และ UPN นั้นไม่ใช่ `$UPN` ของ CA |
| `SAN DNS name … does not match the requesting computer …` | คอมพิวเตอร์ขอใบรับรองสำหรับชื่อโฮสต์ที่ไม่ใช่ชื่อของตนเอง (โดเมนแม่ของชื่อตนเองไม่ถูกบันทึกเป็นหมายเหตุ) |
| `SAN DNS name … is in a client authentication certificate requested by a user account` | ผู้ใช้ขอใบรับรองสำหรับยืนยันตัวตนของไคลเอนต์ที่ระบุชื่อโฮสต์ |
| `SID … is in the SID extension of the certificate that … requested (request …)` | SID ในส่วนขยาย SID หรือใน SAN URL เป็นของบัญชีอื่น โดยดูจากใบรับรองของบัญชีนั้นเองในฐานข้อมูล |
| `SID … differs from SID … in the SID extension of the requester's certificate of request …` | ใบรับรองของผู้ขอเองมี SID อื่น |
| `SID … is a domain's built-in Administrator account (RID 500)` | SID ลงท้ายด้วย `-500` ผู้ขอไม่ใช่บัญชีที่ชื่อ `Administrator` และไม่มีใบรับรองใดในฐานข้อมูลที่บอกว่า SID นี้เป็นของใคร |
| `SAN URL SID … differs from the SID extension …` | ใบรับรองระบุ SID สองค่าที่ต่างกัน |
| `The SAN request attribute asked for … (…)` | แอตทริบิวต์ `SAN` ขอ UPN ชื่อ DNS หรือ SID URL ที่ไม่ใช่ของผู้ขอ และระบุว่าใบรับรองที่ออกให้มีค่านั้นหรือไม่ |
| `Submitted by … on behalf of …` | ผู้ส่งคำขอไม่ใช่ผู้ขอ |
| `SAN UPN … matches the CA record …` | SAN ตรงกับ UPN ที่ CA บันทึกไว้ แต่ต่างจากคำขอก่อนหน้าของบัญชีเดียวกัน หรือต่างจากชื่อบัญชีในลักษณะที่น่าสงสัย (ดูข้อควรระวังด้านบน) ตรวจสอบการเปลี่ยน UPN ก่อนลงทะเบียน |

## รายการเพิกถอนใบรับรอง (CRL) { #crls }

ใช้ `--crl-output` คู่กับ `-o` เพื่อบันทึกตาราง `CRLs` เป็นไฟล์แยกในรูปแบบเดียวกัน หนึ่งแถวต่อหนึ่งรายการรวมถึงรายการว่าง `auto-parse` เขียนไฟล์ `Accounts/CertLog-CRLs.csv` หรือไฟล์ JSON ที่เทียบเท่า `super-timeline` แสดงการเผยแพร่ครั้งแรกและความพยายามครั้งสุดท้ายหากเวลาต่างกัน โดยไม่รวมเวลาตามกำหนด

| ฟิลด์ | การตีความ |
|---|---|
| `IssuerDN`, `CA-KeyID`, `CRL-RowID`, `PartitionIndex`, `CRL-Number`, `Kind`, `MinBase` | ผู้ออกและคีย์ CA แถว พาร์ทิชัน หมายเลขรายการ ประเภท และหมายเลขรายการฐานต่ำสุด |
| `ThisUpdateTime`, `NextUpdateTime`, `EffectiveTime`, `PropagationCompleteTime` | ช่วงเวลาที่ใช้ได้ เวลาเริ่มมีผล และเวลาที่คาดว่าจะเผยแพร่ครบ |
| `ThisPublishTime`, `LastPublishTime`, `NextPublishTime` | การเผยแพร่ครั้งแรก ความพยายามครั้งสุดท้าย และกำหนดการครั้งถัดไป |
| `PublishAttempts`, `PublishFlags`, `PublishFlagsValue`, `PublishStatusCode`, `PublishError` | จำนวนครั้ง แฟล็ก ค่าดิบ สถานะ และรายละเอียด ศูนย์หมายถึง CA รายงานว่าสำเร็จ |
| `EntryCount`, `SerialNumbers`, `RemovedSerialNumbers` | จำนวนที่บันทึก หมายเลขซีเรียลในรายการและส่วนที่ถูกลบออก |
| `SHA256`, `SourceFile`, `Problems` | แฮชของรายการที่เข้ารหัสรูปแบบแล้ว ฐานข้อมูลต้นทาง และข้อผิดพลาดในการอ่าน |

เทียบหมายเลขซีเรียลกับรายการหลักและรายการส่วนเปลี่ยนแปลงที่เกี่ยวข้อง การลบออก (เหตุผล 8) อาจหมายถึงการยกเลิกการระงับ แสดงเฉพาะ 65,536 หมายเลขแรกต่อรายการและแจ้งเตือนเมื่อตัดข้อมูล Juntei ไม่ตรวจสอบลายเซ็น การอ่านค่าขนาดใหญ่จำกัดไว้ที่ 16 MiB ต่อแถว หากไม่พบหมายเลขในรายการขนาดใหญ่ ให้ตรวจข้อผิดพลาดในการอ่านด้วย

## พฤติกรรมในไทม์ไลน์ { #timeline-behavior }

`auto-parse` บันทึกเรคคอร์ดเป็น `Accounts/CertLog.csv` (หรือ `.json`/`.jsonl`) และเพิ่มลงในไทม์ไลน์แบบรวม `-j`
ส่วน `-Z` จะแปลงฟิลด์เวลาทุกฟิลด์ รวมถึง `NotBefore` และ `NotAfter` `super-timeline` สร้างเหตุการณ์ได้สูงสุดสามรายการ
ต่อหนึ่งคำขอ โดยใช้ผู้ขอเป็นผู้ใช้ และใช้ SAN UPN แรกเป็นพาธ หากไม่มีจะใช้ชื่อ DNS แรกใน SAN และหากไม่มีอีกจะใช้ subject:

| ฟิลด์ | เหตุการณ์ |
|---|---|
| `SubmittedTime` | `AD CS certificate request submitted` |
| `ResolvedTime` | `AD CS certificate issued`, `AD CS certificate request denied`, `AD CS certificate request failed` หรือ `AD CS certificate request resolved` สำหรับผลการพิจารณาอื่น |
| `RevokedTime` | `AD CS certificate revoked` |

ช่วงเวลาที่ใช้ได้ เวลาที่การเพิกถอนมีผล และหมายเหตุเกี่ยวกับตัวตนยังคงอยู่ในรายละเอียด

## กลยุทธ์การตรวจสอบ { #investigation-strategy }

1. เริ่มจากจำนวนใบรับรองที่ใช้ยืนยันตัวตนของไคลเอนต์ในนามตัวตนอื่นได้ในสรุป แล้วอ่าน `IdentityNotes`, `Template` และ
   `RequestAttributes` ของเรคคอร์ดเหล่านั้น
2. สำหรับใบรับรองที่น่าสงสัย ให้ค้นหาการยืนยันตัวตน Kerberos ด้วยใบรับรองนั้นใน Security event log ของ domain controller
   (เหตุการณ์ 4768 ที่มีฟิลด์ใบรับรอง) และการเข้าสู่ระบบผ่าน Schannel แล้วค้นหาหมายเลขซีเรียลและ thumbprint
   ในหลักฐานอื่น
3. ตรวจสอบว่าแม่แบบใดถูกใช้ร่วมกับแอตทริบิวต์ `SAN` หรือกับ subject ที่ผู้ลงทะเบียนระบุเอง และบัญชีใดขอใบรับรอง
   จากแม่แบบเหล่านั้น แล้วเปรียบเทียบกับการตั้งค่าของแม่แบบใน Active Directory
4. เปรียบเทียบ `Caller` กับ `Requester` เพื่อหากิจกรรมของตัวแทนการลงทะเบียน และดู `DispositionMessage` เพื่อหาคำขอ
   ที่ผู้จัดการใบรับรองส่งใหม่
5. ตรวจสอบว่าใบรับรองที่น่าสงสัยถูกเพิกถอนแล้วหรือไม่ (`RevokedTime`) และหลังจากนั้นมีการเผยแพร่ CRL ที่มีใบรับรอง
   เหล่านั้นแล้วหรือไม่

## เวอร์ชันที่ทดสอบ { #tested-versions }

การทดสอบใช้ฐานข้อมูลสาธารณะของ CA บน Windows Server 2019 จากชุดทดสอบของ fox-it/dissect.database ซึ่งมีคำขอ
ESC1 สามรายการ และฐานข้อมูลสังเคราะห์ที่เขียนด้วย ESE ของ Windows 11 เองในโครงสร้างเดียวกัน โดยปล่อยไว้ในสถานะ dirty
พร้อมบันทึกธุรกรรม ทุกฟิลด์ของทุกคำขอถูกเปรียบเทียบกับผลการอ่านด้วย dissect.database และแพ็กเกจ `cryptography`
ของ Python ดู [การตรวจสอบความถูกต้องของพาร์เซอร์](../resources/validation.md#ad-cs-certification-authority-database)

## รายละเอียดเพิ่มเติม { #further-details }

- [Microsoft: MS-CSRA, Certificate Services Remote Administration Protocol](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-csra/)
- [Microsoft: KB5014754 การเปลี่ยนแปลงการยืนยันตัวตนด้วยใบรับรองบน domain controller ของ Windows](https://support.microsoft.com/en-us/topic/kb5014754-certificate-based-authentication-changes-on-windows-domain-controllers-ad2c23b0-15d8-4340-a468-4d4f3b188f16)
- [Microsoft: certutil](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/certutil)
- [SpecterOps: Certified Pre-Owned](https://specterops.io/wp-content/uploads/sites/3/2022/06/Certified_Pre-Owned.pdf)
- [fox-it/dissect.database](https://github.com/fox-it/dissect.database)
- [Velociraptor: Windows.ADCS.CertificateAuthority.EDB](https://docs.velociraptor.app/exchange/artifacts/pages/windows.adcs.certificateauthority.edb/)
- [การบันทึกการเข้าถึงของผู้ใช้ (UAL)](ual.md): ไคลเอนต์ของบทบาท CA แยกตามวัน
- [Microsoft MS-CSRA §3.1.1.4.1](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-csra/57f94966-f12a-479b-8ba6-f085704f274e)
- [Microsoft MS-CSRA §3.1.1.4.2](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-csra/814bb512-c0be-4812-867c-c2603a12ac8c)
- [RFC 5280 §5.3.1](https://www.rfc-editor.org/rfc/rfc5280.html#section-5.3.1)
- [Microsoft AD CS · DBDirectory](https://learn.microsoft.com/en-us/troubleshoot/windows-server/certificates-and-public-key-infrastructure-pki/move-certificate-server-database-log-files)
