# บันทึกการป้องกันของ Microsoft Defender { #microsoft-defender-protection-logs }

## สิ่งที่ล็อกบันทึกไว้ { #what-the-logs-record }

Microsoft Defender เขียนล็อกแบบข้อความของตัวเองไว้สำหรับการแก้ไขปัญหา แยกต่างหากจาก event log ล็อกเหล่านี้มักยังเก็บข้อมูลว่ามีอะไรทำงานและพบอะไรบ้าง แม้ event log จะถูกเขียนวนทับหรือถูกล้างไปแล้ว `parse-file defender-logs` อ่าน:

- **ล็อกการป้องกัน** (`MPLog-<date>-<time>.log`):
  - โปรแกรมที่ Defender สแกนไฟล์ให้ พร้อม ID ของโปรเซสของแต่ละโปรแกรมและไฟล์ที่ใช้เวลาสแกนนานที่สุด (`EstimatedImpact`) และจำนวนนับของการสแกนโปรเซส (`ProcessCounts`)
  - การตรวจจับ (`DetectionAdd`, `DetectionEvent`) สิ่งที่ดำเนินการกับการตรวจจับเหล่านั้น (`DetectionClean`, `ThreatAction`) และการสแกนที่พบการตรวจจับเหล่านั้น (`ResourceScan`)
  - บรรทัดคำสั่งที่ Defender รายงาน (`Threat`, `Lowfi`) และการสแกนและการตรวจจับในหน่วยความจำของโปรเซส (`EmsScan`, `EmsDetection`)
  - ไฟล์ที่ถูกค้นหาบนคลาวด์ พร้อม SHA-1 และ SHA-256 (`SdnQuery`) ไฟล์ที่ตัวกรองระบบไฟล์ (file system filter) บล็อกหรือสแกนไม่ได้ (`BlockedFile`, `UnsuccessfulScan`) ไฟล์ที่ Defender หยุดแคชคำตัดสินไว้ (`FilterCachingDisabled`) และชื่อเดิมของไฟล์ (`OriginalFileName`)
  - เทเลเมทรีของการตรวจสอบพฤติกรรม ได้แก่ โปรเซสพร้อม ID พาธอิมเมจ SHA-256 และ signature พฤติกรรมที่โปรเซสนั้นตรงกัน (`BmTelemetry`)
  - ข้อยกเว้นของพาธและโปรเซส (`Exclusion`, `ProcessExclusion`) การตั้งค่าและการเปลี่ยนแปลงของการป้องกันแบบเรียลไทม์ (`RtpPerf`, `RtpConfigChange`) และส่วนหัวของล็อกบริการ (`LogHeader`)
- **ล็อกการตรวจจับ** (`MPDetection-<date>-<time>.log`): การเริ่มและการหยุดของบริการ และเวอร์ชันของผลิตภัณฑ์ เอนจิน และ signature (`ServiceStarted`, `ServiceStopped`, `Version`)

บรรทัดส่วนใหญ่ในล็อกเหล่านี้เป็นข้อความสำหรับแก้ไขปัญหาของ Defender เอง Juntei ส่งออกรายการที่แสดงไว้ข้างต้น

<span class="evidence-strength">ข้อสรุปที่ดีที่สุด:</span> Defender บันทึกรายการนั้นไว้ ณ เวลาที่บันทึก โปรแกรมในรายการ `EstimatedImpact` หรือ `BmTelemetry` กำลังทำงานอยู่ในขณะที่ Defender สแกนให้ การตรวจจับเป็นคำตัดสินของผลิตภัณฑ์ ไม่ได้แสดงว่าภัยคุกคามเคยทำงาน และรายการการแก้ไข (remediation) ก็ไม่ได้แสดงว่าภัยคุกคามถูกลบออกไปอย่างสมบูรณ์

## ตำแหน่งและการเก็บรวบรวม { #location-and-collection }

```text
C:\ProgramData\Microsoft\Windows Defender\Support\MPLog-<date>-<time>.log
C:\ProgramData\Microsoft\Windows Defender\Support\MPDetection-<date>-<time>.log
```

อินพุตแบบไดเรกทอรีและ `auto-parse` ค้นหาล็อกเหล่านี้จากชื่อไฟล์ ไม่ว่าจะอยู่ในโฟลเดอร์ใด ไฟล์อื่นของ Defender ใน `Support` เช่น `MpCmdRun.log` อยู่ในรูปแบบอื่นและจะไม่ถูกอ่าน Defender เริ่มล็อกใหม่เมื่อเวลาผ่านไปและเก็บไว้เพียงบางส่วน ล็อกจึงย้อนหลังไปได้ไกลไม่เท่ากัน ให้เก็บรวบรวมโฟลเดอร์ `Support` ทั้งหมด Kumade เก็บรวบรวมโฟลเดอร์นี้โดยค่าเริ่มต้นพร้อมกับส่วนที่เหลือของโฟลเดอร์ Defender

ประวัติการตรวจจับและพื้นที่กักกันเป็นอาร์ติแฟกต์แยกต่างหาก ดู [ประวัติการตรวจจับของ Defender](defender-history.md) และ [ข้อมูลที่ Defender กักกัน](defender-quarantine.md)

## ข้อควรระวังสำหรับนักวิเคราะห์ { #analyst-cautions }

- **เวลา** `TimeZone` บอกว่า `Time` แต่ละค่าถูกเขียนไว้อย่างไร:
  - `UTC`: บรรทัดนั้นเขียนเวลาที่ลงท้ายด้วย `Z` หรือมีออฟเซ็ต ซึ่ง Juntei แปลงเป็น UTC ล็อกรุ่นใหม่ยังเขียนเวลาโดยไม่มี `Z` ด้วย เวลาเหล่านี้จะถูกอ่านเป็น UTC เมื่ออยู่ในล็อกบริการที่ส่วนหัว (`Current time: … UTC`) ห่างจากบรรทัดแรกที่มีเวลาไม่เกิน 60 วินาที
  - `Local`: บล็อกการสแกนทรัพยากรและบล็อกการดำเนินการกับภัยคุกคามเขียนเวลาท้องถิ่นของคอมพิวเตอร์ โดยขึ้นต้นด้วยเดือน (`03-10-2022 14:49:22`) ในกรณีนี้ `Time` ไม่มีออฟเซ็ต และ `super-timeline` จะใช้ค่านี้เฉพาะเมื่อมี `--assume-offset`
  - `Unknown`: เวลาอื่นที่เขียนโดยไม่มีโซนเวลา เช่น เวลาในล็อกการตรวจจับ หรือบรรทัดในล็อกที่ส่วนหัวไม่ได้แสดงว่าเป็น UTC

  Juntei ไม่เคยนำเวลามาจากเวลาของตัวไฟล์เอง
- **รายการการตรวจสอบพฤติกรรมระบุวันที่ตามเวลาที่โปรเซสถูกสร้าง** โดยใช้ FILETIME ที่ Defender เขียนไว้ (`ProcessCreationTime`) บล็อกนี้ยังเก็บเวลาท้องถิ่นที่ Defender เขียนไว้ด้วย (`CreationTime` ใน `Details`)
- **จำนวนนับของการสแกนโปรเซสไม่มีเวลาของตัวเอง** `ProcessCounts` ใช้เวลาของบรรทัดที่มีเวลาก่อนหน้า ซึ่งคือเวลาเริ่มการสแกน
- **บรรทัดข้อยกเว้นแสดงข้อยกเว้นของ Defender เองด้วย** ทุกครั้งที่การป้องกันแบบเรียลไทม์เริ่มทำงาน Defender จะเขียนข้อยกเว้นของตน รวมถึงข้อยกเว้นในตัวสำหรับโปรแกรมของ Defender เองและสำหรับ Windows Error Reporting เวลาของบรรทัดข้อยกเว้นคือเวลาที่ Defender เขียนบรรทัดนั้น ไม่ใช่เวลาที่มีการเพิ่มข้อยกเว้น
- **พาธเป็นไปตามที่ Defender เขียนไว้** ได้แก่ พาธที่ขึ้นต้นด้วยอักษรไดรฟ์ พาธ `\Device\HarddiskVolume<n>` หรือพาธ `\\?\` บางครั้งมีสมาชิกในไฟล์บีบอัดต่อท้าย (`->`)

## วิเคราะห์ด้วย Juntei { #parse-with-juntei }

```text
Usage: juntei parse-file defender-logs <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find MPLog-*.log and MPDetection-*.log
  -f, --file <FILE>      Parse one log

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json, or jsonl
  -C, --clobber             Overwrite an existing output
```

```bash
juntei parse-file defender-logs -d evidence/ -o defender-logs.csv
juntei parse-file defender-logs -d evidence/ -t jsonl \
  | jq 'select(.EntryType == "DetectionAdd" or .EntryType == "Threat")'
juntei parse-file defender-logs -f MPLog-20220310-113238.log -o mplog.csv
```

CSV เป็นรูปแบบไฟล์เริ่มต้น เมื่อใช้ `-t csv`, `-t json` หรือ `-t jsonl` โดยไม่มี `-o` จะเขียนเรคคอร์ดไปยัง stdout หากไม่มีทั้งสองตัวเลือกจะแสดงเพียงสรุป ได้แก่ จำนวนล็อกและรายการที่นับได้ ภัยคุกคามที่ถูกระบุชื่อบ่อยที่สุด และข้อยกเว้นที่บันทึกไว้ในล็อก เพิ่ม `-C` เพื่อเขียนทับเอาต์พุตที่มีอยู่ เอาต์พุตจะไม่ถูกเขียนทับไฟล์อินพุตใด ๆ เลย แม้จะใช้ `-C`

Juntei เขียนหนึ่งเรคคอร์ดต่อหนึ่งรายการ ตามลำดับไฟล์และบรรทัด ความเสียหายไม่ทำให้การทำงานหยุดลง ล็อกว่าง เช่น ล็อกการตรวจจับที่มีเพียง byte order mark จะถูกรายงานและข้ามไป บล็อกที่ถูกตัดสั้น หรือข้อความที่ไม่ใช่ UTF-16 หรือ UTF-8 ที่ถูกต้อง ยังคงเก็บเรคคอร์ดไว้ และ `Problems` จะบอกว่ามีอะไรผิดปกติ

## ฟิลด์เอาต์พุต { #output-fields }

| ฟิลด์ | การตีความ |
|---|---|
| `Time` | เวลาของรายการ: เป็น UTC (RFC 3339 ลงท้ายด้วย `Z`) หรือเป็นเวลาที่ไม่มีออฟเซ็ต (`YYYY-MM-DD HH:MM:SS`) เมื่อล็อกไม่ได้เขียนโซนเวลาไว้ ความละเอียดเป็นไปตามที่เขียนไว้ ว่างเปล่าเมื่อรายการไม่มีเวลา เช่น ล็อกการป้องกันแบบเรียลไทม์ที่เขียนก่อนการป้องกันเริ่มทำงาน (`RTP Start:N/A`) |
| `TimeZone` | `UTC`, `Local` หรือ `Unknown` ดูข้อควรระวังด้านบน |
| `Log` | `MPLog` หรือ `MPDetection` |
| `EntryType` | `EstimatedImpact`, `ProcessCounts`, `DetectionAdd`, `DetectionEvent`, `DetectionClean`, `ThreatAction`, `ResourceScan`, `Threat`, `Lowfi`, `EmsScan`, `EmsDetection`, `SdnQuery`, `BlockedFile`, `UnsuccessfulScan`, `FilterCachingDisabled`, `OriginalFileName`, `BmTelemetry`, `Exclusion`, `ProcessExclusion`, `RtpPerf`, `RtpConfigChange`, `LogHeader`, `ServiceStarted`, `ServiceStopped` หรือ `Version` |
| `ThreatName` | ชื่อภัยคุกคามหรือชื่อ signature เช่น `Trojan:BAT/Vigorf.A` |
| `Process` | โปรเซส ได้แก่ โปรแกรมที่ Defender สแกนไฟล์ให้ โปรเซสที่เปิดไฟล์ที่ถูกบล็อก โปรเซสที่ถูกสแกนในหน่วยความจำ หรือพาธอิมเมจของรายการการตรวจสอบพฤติกรรม |
| `ProcessID` | ID ของโปรเซสที่ Defender เขียนไว้ |
| `Path` | ไฟล์ที่รายการนั้นเกี่ยวข้อง ได้แก่ ไฟล์ที่ถูกตรวจจับ สแกน บล็อก ค้นหา หรือยกเว้น |
| `CommandLine` | บรรทัดคำสั่งของรายการ `Threat` หรือ `Lowfi` หากเป้าหมายที่ตรวจพบขึ้นต้นด้วย `CmdLine:` ช่องนี้จะแสดงคำสั่งจนถึงเครื่องหมาย `;internalCmdLine:` หากมี โดยยังเก็บเป้าหมายทั้งหมดไว้ใน `Details` |
| `SHA1` | SHA-1 ของไฟล์ ได้แก่ ไฟล์ของการค้นหาบนคลาวด์ หรือไฟล์ที่การดำเนินการกับภัยคุกคามกระทำต่อ |
| `SHA256` | SHA-256 ของไฟล์ ได้แก่ ไฟล์ของการค้นหาบนคลาวด์ หรืออิมเมจของรายการการตรวจสอบพฤติกรรม |
| `Action` | สิ่งที่ดำเนินการ เช่น `MP_THREAT_ACTION_QUARANTINE` หรือ `quarantine` |
| `Details` | ค่าอื่นทั้งหมด ภายใต้ป้ายกำกับที่ Defender เขียนไว้ ตามลำดับที่เขียน (`Label: value; …` ใน CSV) ใน JSON เป็นออบเจกต์ของค่าเหล่านั้น ป้ายกำกับที่เขียนมากกว่าหนึ่งครั้ง เช่น ทรัพยากรของบล็อก จะมีค่าทั้งหมดอยู่ในลิสต์เดียว |
| `SourceFile` | ไฟล์ที่อ่าน เป็นพาธสัมพัทธ์จากไดเรกทอรีอินพุต หรือชื่อไฟล์เมื่อใช้ `-f` |
| `Line` | บรรทัดที่รายการเริ่มต้น |
| `Problems` | บล็อกที่ถูกตัดสั้น ข้อความที่ไม่ถูกต้อง หรือพาธที่ไม่ใช่ Unicode ห้ามซ่อนไว้ |

ค่าที่มีคอลัมน์ของตัวเองจะไม่ถูกเขียนซ้ำใน `Details` เมื่อรายการหนึ่งเขียนป้ายกำกับเดียวกันมากกว่าหนึ่งครั้ง ค่าแรกจะอยู่ในคอลัมน์ ส่วนค่าอื่นจะยังอยู่ใน `Details` JSON และ JSONL มีฟิลด์เดียวกัน โดย `Line` เป็นตัวเลข `Problems` เป็นลิสต์ และค่าว่างเป็น `null`

## พฤติกรรมในไทม์ไลน์ { #timeline-behavior }

`auto-parse` บันทึกเรคคอร์ดเป็น `SecurityProducts/DefenderLogs.csv` (หรือ `.json`/`.jsonl`) และเพิ่มลงในไทม์ไลน์แบบรวม `-j` เมื่อใช้ `-Z` เวลา UTC จะแสดงตามออฟเซ็ตที่ระบุ ส่วนเวลาท้องถิ่นและเวลาที่ไม่ทราบโซนเวลาจะคงไว้ตามเดิม `super-timeline` สร้างหนึ่งเหตุการณ์จาก `Time` ของแต่ละเรคคอร์ด โดยติดป้ายกำกับตามสิ่งที่ Defender บันทึกไว้ เช่น `Defender detection added`, `Defender scanned files for a process` หรือ `Process created (Defender behavior monitoring)` เวลาที่ไม่มีออฟเซ็ตจะกลายเป็นเหตุการณ์เฉพาะเมื่อใช้ `--assume-offset`

## กลยุทธ์การตรวจสอบ { #investigation-strategy }

1. แสดงรายการการตรวจจับ (`DetectionAdd`, `DetectionEvent`) ภัยคุกคามและพาธของการตรวจจับเหล่านั้น และสิ่งที่ดำเนินการกับการตรวจจับเหล่านั้น (`DetectionClean`, `ThreatAction`) แล้วเปรียบเทียบกับ [ประวัติการตรวจจับ](defender-history.md) เพราะล็อกอาจยังเก็บการตรวจจับที่ไฟล์ประวัติหายไปแล้ว
2. อ่านบรรทัดคำสั่งของ `Threat` และ `Lowfi` Defender รายงานบรรทัดคำสั่งที่น่าสงสัย เช่น การดัมพ์ข้อมูลประจำตัว (credential) หรือการตั้งเวลางาน (scheduled task) รายงานแบบความแม่นยำต่ำ (`Lowfi`) ไม่ได้บล็อกสิ่งใด
3. แสดงรายการโปรแกรมในรายการ `EstimatedImpact` และ `BmTelemetry` แต่ละโปรแกรมกำลังทำงานอยู่ ณ เวลานั้น พร้อม ID ของโปรเซส มองหาเครื่องมือที่ไม่มีร่องรอยอื่น
4. นำค่า SHA-1 และ SHA-256 ของรายการ `SdnQuery` และ `BmTelemetry` มาใช้เป็นตัวบ่งชี้ (indicator) และค้นหาค่าเหล่านั้นในล็อกของคอมพิวเตอร์เครื่องอื่น
5. ตรวจสอบรายการ `Exclusion` และ `ProcessExclusion` เพื่อหาพาธที่ไม่ใช่ของ Defender เอง ข้อยกเว้นที่ผู้โจมตีเพิ่มเข้าไปทำให้เครื่องมือของผู้โจมตีไม่ถูกสแกน
6. ยืนยันร่วมกับ event log ของ Defender, Prefetch, Amcache และ USN Journal

## เวอร์ชันที่ทดสอบ { #tested-versions }

การทดสอบใช้ไฟล์สาธารณะ และนับรายการจากข้อความในตัวล็อกเอง:

- ล็อกการป้องกันของ Windows 10 และ Windows Server 2022 หลังจากรัน APT Simulator และล็อกจาก CTF ของ Belkasoft จาก DFIRArtifactMuseum พาร์เซอร์อ่านทุกแถวที่ `mplog_parser` ของ Intrinsec อ่านได้จากล็อกการป้องกันทั้งสามไฟล์ รวมถึงรายการที่พาร์เซอร์นั้นพลาดไป (บรรทัด `DETECTION_ADD#1` ที่มีหมายเลขกำกับ เหตุการณ์การตรวจจับจากแหล่งอื่น การสแกนที่ไม่สำเร็จและการสแกน EMS เพิ่มเติม)
- ล็อกการตรวจจับจาก CTF เดียวกัน และล็อกการตรวจจับที่ว่างเปล่าหนึ่งไฟล์
- ล็อกการป้องกันที่เขียนขึ้นสำหรับการทดสอบของพาร์เซอร์ ในรูปแบบบรรทัดที่ CrowdStrike, Intrinsec และ artefacts.help อธิบายไว้ พร้อมรายการที่ล็อกสาธารณะไม่มี
- บล็อกที่ถูกตัดสั้น ไบต์สุดท้ายที่เหลือเศษใน UTF-16 และไฟล์อื่นในโฟลเดอร์ `Support`

## รายละเอียดเพิ่มเติม { #further-details }

- [ประวัติการตรวจจับของ Defender](defender-history.md): หนึ่งไฟล์ต่อการตรวจจับแต่ละครั้ง
- [ข้อมูลที่ Defender กักกัน](defender-quarantine.md): ไฟล์ที่ถูกกักกัน
- [CrowdStrike: How to Use Microsoft Protection Logging for Forensic Investigations](https://www.crowdstrike.com/en-us/blog/how-to-use-microsoft-protection-logging-for-forensic-investigations/)
- [Intrinsec mplog_parser](https://github.com/Intrinsec/mplog_parser)
- [ys-defender-history-parser](https://github.com/Yamato-Security/ys-defender-history-parser)
