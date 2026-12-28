# คลังข้อมูล WMI { #wmi-repository }

**เหตุการณ์ใดจะทำให้คำสั่งหรือสคริปต์ที่บันทึกไว้ทำงาน และจะเรียกใช้อะไร**

Windows Management Instrumentation (WMI) ให้ผู้ดูแลระบบกำหนดการกระทำเมื่อเกิดเงื่อนไข เช่น บันทึกข้อความเมื่อบริการเปลี่ยนแปลง Windows อาจเก็บรายการสมัครรับเหตุการณ์ไว้หลังรีสตาร์ต ให้พิจารณาเงื่อนไข การกระทำ และบัญชีร่วมกันก่อนตัดสินว่าเป็นพฤติกรรมปกติหรือไม่

**การพบรายการสมัครรับเหตุการณ์ในดัชนีไม่ได้ยืนยันว่ารายการนั้นเปิดใช้หรือเคยทำงาน**

## เก็บสำเนาที่สอดคล้องกัน { #collection }

เก็บไฟล์ข้อมูล ดัชนี และไฟล์แมปทั้งหมดจากเครื่องและสแนปช็อตเดียวกันไว้ด้วยกัน ต้องมีไฟล์แมปที่ใช้งานได้อย่างน้อยหนึ่งไฟล์ สำเนาจากต่างเวลาอาจชี้ไปคนละหน้า ให้ทำงานบนสำเนาโดยไม่สร้างคลังใหม่

```text
Windows\System32\wbem\Repository\
├── OBJECTS.DATA
├── INDEX.BTR
├── MAPPING1.MAP
├── MAPPING2.MAP
└── MAPPING3.MAP
```

## อ่านข้อมูลด้วย Juntei { #parsing }

ใช้ `-d` เพื่อค้นหาในโฟลเดอร์ย่อยหรือ `-f` สำหรับไฟล์ข้อมูลเดียว ระบุ `--computer` เฉพาะเมื่อรู้ว่าข้อมูลมาจากเครื่องเดียว หากใช้ `-t` โดยไม่มี `-o` ระบบจะส่งระเบียนไปยัง stdout ค่าเริ่มต้นสำหรับไฟล์เป็น CSV ส่วน JSONL เหมาะกับสคริปต์หลายบรรทัด

```bash
juntei parse-file wmi-repository -d evidence/ -o wmi.csv
juntei parse-file wmi-repository -f Repository/OBJECTS.DATA --computer LAB01 -o wmi.jsonl -t jsonl
juntei auto-parse -d evidence/ -o parsed/ -j combined.jsonl
```

`auto-parse` → `parsed/<host>/Persistence/WMIRepository.csv` · `WMIRepository-logs.txt`

## ติดตามรายการสมัครรับเหตุการณ์ { #subscriptions }

เริ่มจากแถว `Binding` ภายในเครื่องและไฟล์ต้นทางเดียวกัน จับคู่ `FilterRecordID` และ `ConsumerRecordID` กับ `RecordID` ตัวกรองระบุสิ่งที่ Windows จะเฝ้าดู ส่วนตัวรับระบุการกระทำ เนมสเปซที่เฝ้าดูอาจต่างจากเนมสเปซที่เก็บรายการ

```bash
jq -c 'select(.RecordType == "Binding") | {SourceFile, RecordID, FilterRecordID, ConsumerRecordID}' wmi.jsonl
```

`tests/wmi_repository_cli.rs` · `LAB01` · `root\Lab`

| `RecordType` | `RecordID` | ฟิลด์ |
| --- | --- | --- |
| `Binding` | `9.108` | `FilterRecordID = 6.106` · `ConsumerRecordID = 7.107` |
| `Filter` | `6.106` | `EventNamespace = root\Other` · `Query = SELECT * FROM Example` |
| `Consumer` | `7.107` | `Name = Viewer` · `ScriptingEngine = Demo` |

`Resolved` · `Unresolved` · `Ambiguous` · `MissingReference` · `UnsupportedReference`

การอ้างอิงที่ขาดหาย อยู่บนเครื่องอื่น กำกวม หรือไม่รองรับจะเก็บข้อความเดิมไว้ การไม่พบเป้าหมายอาจเกิดจากเก็บข้อมูลไม่ครบ อย่าจับคู่ด้วยชื่อคล้ายกันหรือข้ามสำเนา

ระบบอาจบันทึกกลุ่มผู้ดูแลแทนตัวบุคคล ผู้สร้าง บัญชีที่จะทำงาน และผู้ที่เข้าสู่ระบบอาจเป็นคนละบัญชีกัน

เปรียบเทียบการกระทำกับซอฟต์แวร์ที่ควรติดตั้ง ตรวจการลงทะเบียนในบันทึก WMI Activity หรือ Sysmon 19–21 หากต้องการยืนยันการทำงาน ให้หาหลักฐานการสร้างโพรเซสแยกต่างหาก เช่น Security 4688 หรือ Sysmon 1 ถือว่าข้อความสคริปต์ทั้งหมดไม่น่าเชื่อถือ

## ฟิลด์ผลลัพธ์ { #fields }

| ฟิลด์ | วิธีตีความ |
| --- | --- |
| `RecordType`, `State` | ประเภทแถวและสถานะการถอดข้อมูล คลาสอธิบายโครงสร้าง อินสแตนซ์เก็บค่า |
| `Comp`, `CompSource` | ชื่อเครื่องและที่มาของชื่อ การอ่านอัตโนมัติบันทึกวิธีระบุเครื่อง ถ้าไม่ทราบจะเว้นว่าง |
| `User`, `UserSource`, `CreatorSID` | SID ของผู้สร้างและชื่อมาตรฐานถ้ามี ถ้าระบุชื่อไม่ได้จะคง SID แบบตัวเลขไว้ |
| `Namespace`, `NamespaceSource`, `ChildNamespace` | เนมสเปซ วิธีค้นหา และพาธเต็มของเนมสเปซลูก |
| `NamespaceOwnerSID`, `NamespaceDACL` | เจ้าของและสิทธิ์ตามดุลพินิจในตัวบอกความปลอดภัยของเนมสเปซตามลำดับเดิม มาสก์การเข้าถึงเป็นตัวเลขสิทธิ์ WMI ไบต์ต้นฉบับอยู่ในคุณสมบัติ |
| `Class`, `SuperClass`, `Name` | คลาส คลาสแม่ และชื่ออินสแตนซ์ถ้ามี |
| `EventNamespace`, `QueryLanguage`, `Query`, `EventAccess` | ที่มาของเหตุการณ์ ภาษาคิวรี เงื่อนไข และข้อจำกัดการเข้าถึงจากตัวกรอง |
| `ExecutablePath`, `CommandLineTemplate` | โปรแกรมและแม่แบบคำสั่งตามที่บันทึก อาร์กิวเมนต์อาจมีตัวแปรแทนค่า |
| `ScriptingEngine`, `ScriptFileName`, `ScriptText` | กลไกสคริปต์ ไฟล์ที่อ้างถึง และเนื้อหาที่ฝังอยู่ การมีเพียงชื่อไฟล์ไม่ได้ให้เนื้อหาของไฟล์ |
| `Filter`, `Consumer`, `MaintainSecurityContext` | พาธต้นฉบับของตัวกรองและตัวรับ และระบุว่าจะรักษาบริบทความปลอดภัยหรือไม่ |
| `FilterStatus`, `FilterRecordID`, `ConsumerStatus`, `ConsumerRecordID` | สถานะการจับคู่ของแต่ละด้านและ ID ระเบียนในเครื่องเมื่อพบเพียงรายการเดียว |
| `ClassTimeUTC`, `InstanceTime1UTC`, `InstanceTime2UTC` | เวลาส่วนหัวใน UTC ไม่ใช่เวลาสร้าง ดู[การแสดงในเส้นเวลา](#timeline-behavior) |
| `Properties` | ชนิดคุณสมบัติที่ประกาศของคลาสหรือค่าพร้อมชนิดของอินสแตนซ์ CSV เก็บวัตถุเดียวกันเป็น JSON ในเซลล์เดียว `CIMObjectOffset` ชี้ไปยังบริเวณข้อมูล ไม่มีการถอดวัตถุที่ฝังอยู่แบบเรียกซ้ำ |
| `SourceFile`, `IndexFile`, `MappingFile`, `MappingGeneration` | พาธต้นทางสัมพัทธ์และชื่อไฟล์ประกอบในโฟลเดอร์เดียวกัน เลือกรุ่นการแมปล่าสุดที่ใช้ได้ |
| `IndexKey`, `IndexPage`, `RecordID` | พาธดัชนี หน้าดัชนีเชิงตรรกะ และตัวระบุวัตถุ (หน้าวัตถุเชิงตรรกะและ ID รายการ) ใช้ไฟล์ต้นทางเป็นส่วนหนึ่งของตัวระบุ |
| `LogicalPage`, `Offset`, `Size` | หน้าวัตถุเชิงตรรกะ ตำแหน่งไบต์จริงของส่วนแรก และขนาดในดัชนีเป็นไบต์ หน้าถัดไปอาจไม่อยู่ติดกัน |
| `Problems` | ข้อผิดพลาดในการอ่านหรือถอดข้อมูล ตรวจจุดนี้ก่อนสรุปว่าไม่มีค่า |

## การแสดงในเส้นเวลา { #timeline-behavior }

เวลาส่วนหัวไม่ได้บอกว่าออบเจ็กต์ถูกสร้างหรือเปลี่ยนแปลงเมื่อใด ในการทดสอบบน Windows 11 คลาสและอินสแตนซ์ทุกรายการที่เขียนขณะบริการ WMI ทำงานอยู่ได้รับเวลาที่บริการเปิดคลังข้อมูล บวก 100 นาโนวินาทีต่อการเขียนแต่ละครั้ง ออบเจ็กต์ที่สร้างหลังบริการเริ่มทำงานหลายวันก็ยังแสดงเวลาเริ่มทำงาน `InstanceTime2UTC` ซ้ำกับ `ClassTimeUTC` ของคลาสของอินสแตนซ์

`ClassTimeUTC` และ `InstanceTime1UTC` บอกได้เพียงว่า Windows เขียนออบเจ็กต์ครั้งล่าสุด ณ เวลานั้นหรือหลังจากนั้น ดังนั้น `super-timeline` จึงไม่วางแถว WMI ในเส้นเวลาและนับว่าไม่มีเวลา หากต้องการทราบเวลาที่ลงทะเบียน ให้ตรวจบันทึก WMI Activity หรือ Sysmon 19–21

## ขอบเขตและข้อจำกัด { #limits }

Juntei ใช้ตารางแมปออบเจ็กต์และตารางแมปดัชนีจากไฟล์เดียวกันเป็นคู่เสมอ หากสำเนารุ่นเดียวกันแตกต่างกัน จะเลือกคู่ที่สมบูรณ์ก่อน แล้วจึงเลือกคู่ที่ถอดรหัสระเบียนได้มากที่สุด ระบบจะลองรุ่นเก่าก็ต่อเมื่อถอดรหัสออบเจ็กต์ในรุ่นใหม่กว่าไม่ได้เลย หากมีไฟล์แมปที่อ่านไม่ได้ ผลลัพธ์ก็ถือว่าไม่สมบูรณ์เช่นกัน เพราะไม่ทราบรุ่นของไฟล์นั้นและอาจเป็นรุ่นใหม่ล่าสุด ดูสำเนาที่เลือกและเหตุผลได้ใน `MappingFile` และ `Problems`

เมื่อเปรียบเทียบสำเนา Juntei จะตรวจสอบประทับเวลา SID ของผู้สร้าง และสิทธิ์ของเนมสเปซ หากจำนวนระเบียนและจำนวนปัญหาเท่ากัน Juntei จะเลือกสำเนาที่ระบุปลายทางทั้งสองด้านของการผูกได้ครบมากกว่าก่อน แล้วจึงเปรียบเทียบจำนวนปลายทางทั้งหมดที่ระบุได้ หากยังเท่ากัน ระบบจะเลือกไฟล์แรกตามลำดับชื่อไฟล์และแจ้งว่าคะแนนเท่ากัน

`Indexed` หมายถึงเข้าถึงได้จากดัชนีที่เลือก `IndexWithWarnings` แจ้งปัญหาคลังข้อมูล `Partial` เก็บฟิลด์ที่อ่านได้ `Undecoded` ระบุปัญหาของข้อมูลเข้าหรือวัตถุ สถานะเหล่านี้ไม่แยกรายการที่ยังทำงานออกจากรายการที่ลบแล้ว

[Persistence Hunter](../persistence-hunter/index.md#wmi_event_subscription) ค้นหาข้อความบางส่วนที่อาจเหลือหลังการลบในข้อมูลดิบแยกต่างหาก การสร้างคลังใหม่หรือนำหน้ามาใช้ซ้ำอาจทำให้หลักฐานเก่าหายไป ทั้งสองวิธีไม่แสดงรายการผู้ให้บริการ WMI ที่กำลังทำงาน

ตัวอ่านรองรับรูปแบบ 2.2 ตั้งแต่ยุค Vista ที่ใช้ตัวระบุ 64 อักขระ ไม่รองรับรูปแบบ XP เดิม ขีดจำกัดในการไล่ดัชนีและปริมาณข้อมูลที่ถอดจะเพิ่มตามขนาดไฟล์คลังข้อมูล จึงอ่านคลังข้อมูลขนาดใหญ่ของเซิร์ฟเวอร์ได้ครบ ความลึกของการสืบทอดก็มีขีดจำกัดเช่นกัน และจะรายงานในผลลัพธ์เมื่อถึงขีดจำกัดใดก็ตาม

ทดสอบกับ Windows 7, Windows 10 22H2, Windows 11 และ Windows Server 2016 และ 2019

## รายละเอียดเพิ่มเติม { #further-details }

- [`parse-file wmi-repository`](../commands/execution.md#parse-file-wmi-repository) · [คลังข้อมูล WMI](../resources/validation.md#wmi-repository)
- Microsoft Learn · [WMI](https://learn.microsoft.com/en-us/windows/win32/wmisdk/receiving-events-at-all-times) · [`__EventFilter`](https://learn.microsoft.com/en-us/windows/win32/wmisdk/--eventfilter) · [`__FilterToConsumerBinding`](https://learn.microsoft.com/en-us/windows/win32/wmisdk/--filtertoconsumerbinding)
- [Sysmon 1, 19–21](https://learn.microsoft.com/en-us/sysinternals/downloads/sysmon) · [Security 4688](https://learn.microsoft.com/en-us/windows/security/threat-protection/auditing/event-4688)
- [Joachim Metz, dtformats](https://github.com/libyal/dtformats/blob/main/documentation/WMI%20repository%20file%20format.asciidoc) · [Mandiant FLARE, python-cim](https://github.com/mandiant/flare-wmi/tree/master/python-cim) · [Sootmark WMI](https://github.com/Sootmark/wmi/tree/68c85870619a2a081d96857ab4da584858ddf360/tests/oracle)
