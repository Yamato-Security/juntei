# บันทึกของเครื่องมือเข้าถึงระยะไกล { #remote-access-tool-logs }

## สิ่งที่ล็อกบันทึกไว้ { #what-the-logs-record }

เครื่องมือเข้าถึงระยะไกลเขียนล็อกของตัวเองไว้บนคอมพิวเตอร์ที่เครื่องมือนั้นทำงานอยู่ ผู้โจมตีติดตั้ง
เครื่องมือเหล่านี้เพื่อควบคุมเครื่องแบบโต้ตอบและถ่ายโอนไฟล์ เพราะเครื่องมือมีการลงลายมือชื่อดิจิทัล
(signed) และมักได้รับอนุญาตให้ใช้งาน ล็อกของเครื่องมือเหล่านี้บันทึก ID ชื่อ และที่อยู่ (address) ของอีกฝั่ง
วิธีที่การเชื่อมต่อได้รับการอนุมัติ เวลาที่การเชื่อมต่อเริ่มและสิ้นสุด ไฟล์ที่ถูกส่ง และคำสั่งที่ถูกรัน
`parse-file remote-access` อ่าน:

- **AnyDesk:**
  - `connection_trace.txt`: หนึ่งบรรทัดต่อคำขอเชื่อมต่อแต่ละครั้ง พร้อมทิศทาง วิธีที่คำขอนั้นจบลง
    (`User` สำหรับคำขอที่ผู้ใช้ภายในเครื่องยอมรับ, `Passwd` สำหรับรหัสผ่าน, `Token` สำหรับการเข้าสู่ระบบ
    ที่บันทึกไว้ และ `REJECTED`) และ AnyDesk ID ของอีกฝั่ง
  - `file_transfer_trace.txt`: การเริ่มต้นและการเสร็จสิ้นของการถ่ายโอนไฟล์แต่ละครั้ง พร้อมชื่อไฟล์
  - trace log (`ad.trace`, `ad_svc.trace` และล็อกของบิลด์แบบกำหนดเอง): คำขอเซสชัน ID ที่อยู่
    ระบบปฏิบัติการ และเวอร์ชันของอีกฝั่ง ผลการยืนยันตัวตน การสิ้นสุดของแต่ละเซสชัน โฟลเดอร์ที่ไฟล์
    ถูกส่งออกไป และบรรทัดคำสั่งที่ใช้เริ่ม AnyDesk
- **TeamViewer:**
  - `Connections_incoming.txt`: การเชื่อมต่อขาเข้าแต่ละครั้งที่สิ้นสุดแล้ว พร้อม ID และชื่อของอีกฝั่ง
    เวลาเริ่มและสิ้นสุด ผู้ใช้ภายในเครื่อง และชนิดการเชื่อมต่อ
  - `Connections.txt`: การเชื่อมต่อขาออกแต่ละครั้ง โดยมีฟิลด์เหมือนกันยกเว้นชื่อ
  - `TeamViewer<version>_Logfile.log`: คำขอเซสชันขาเข้าและขาออก ผู้เข้าร่วมของแต่ละเซสชัน
    ที่อยู่ของอีกฝั่ง การถ่ายโอนไฟล์ และการสิ้นสุดของแต่ละเซสชัน
- **Splashtop Streamer:**
  - `SPLog.txt`: ไคลเอนต์ที่เชื่อมต่อเข้ามาพร้อมชื่อและที่อยู่ เซสชัน การถ่ายโอนไฟล์ และ
    การตัดการเชื่อมต่อ
  - `FTCLog.txt`: หนึ่งบรรทัดต่อการถ่ายโอนไฟล์แต่ละครั้ง พร้อมไฟล์ ขนาด ทิศทาง ผลลัพธ์ และ
    ชื่อและที่อยู่ของอีกฝั่ง
- **RustDesk:** ล็อกในโฟลเดอร์ `log` ของ RustDesk: ที่อยู่ที่การเชื่อมต่อแต่ละครั้งมาจาก วิธีที่
  การเชื่อมต่อได้รับการยืนยันตัวตน และเหตุผลที่การเชื่อมต่อปิดลง
- **Atera:** `log.txt` ของแพ็กเกจเอเจนต์แต่ละตัว เทอร์มินัลของคอนโซล
  (`AgentPackageRunCommandInteractive`) เขียนคำสั่งแต่ละคำสั่งที่ช่างเทคนิครัน โฟลเดอร์ที่คำสั่งนั้น
  ทำงาน และเอาต์พุตของคำสั่ง
- **ScreenConnect:** `user.config` ของไคลเอนต์: โฮสต์ relay ที่ไคลเอนต์เชื่อมต่อไป พร้อมที่อยู่ที่
  แต่ละโฮสต์ resolve ได้ (`HostToAddressMap`) และโฟลเดอร์ที่ไฟล์ถูกส่งออกไปครั้งล่าสุด
  (`SendFilesDirectory`) ไฟล์นี้ไม่มีเวลาใด ๆ

<span class="evidence-strength">ข้อสรุปที่ดีที่สุด:</span> เครื่องมือได้บันทึกการเชื่อมต่อกับ ID หรือ
ที่อยู่ที่ระบุไว้ ณ เวลาที่บันทึก รวมถึงการถ่ายโอนที่เครื่องมือบันทึกไว้ เรคคอร์ดการเชื่อมต่อไม่ได้แสดงว่า
ใครอยู่ที่อีกฝั่ง หรือทำอะไรระหว่างเซสชัน ให้ยืนยันร่วมกับการเข้าสู่ระบบ การสร้างโปรเซส และหลักฐาน
จากระบบไฟล์

## ตำแหน่งและการเก็บรวบรวม { #location-and-collection }

```text
C:\ProgramData\AnyDesk\connection_trace.txt
C:\ProgramData\AnyDesk\file_transfer_trace.txt
C:\ProgramData\AnyDesk\ad_svc.trace
C:\Users\<user>\AppData\Roaming\AnyDesk\ad.trace
C:\Users\<user>\AppData\Roaming\AnyDesk\connection_trace.txt
C:\Program Files\TeamViewer\Connections_incoming.txt
C:\Program Files\TeamViewer\TeamViewer15_Logfile.log
C:\Users\<user>\AppData\Roaming\TeamViewer\Connections.txt
C:\Program Files (x86)\Splashtop\Splashtop Remote\Server\log\SPLog.txt
C:\Program Files (x86)\Splashtop\Splashtop Remote\Server\log\FTCLog.txt
C:\Windows\ServiceProfiles\LocalService\AppData\Roaming\RustDesk\log\server\
C:\Users\<user>\AppData\Roaming\RustDesk\log\
C:\Program Files\ATERA Networks\AteraAgent\Packages\AgentPackageRunCommandInteractive\log.txt
C:\ProgramData\ScreenConnect Client (<id>)\user.config
C:\Windows\SysWOW64\config\systemprofile\AppData\Local\ScreenConnect Client (<id>)\user.config
```

AnyDesk ที่ติดตั้งแล้วจะเขียนไฟล์ของบริการไว้ใน `ProgramData` ส่วนสำเนาแบบพกพา (portable) จะเขียนไว้ใน
`AppData` ของผู้ใช้ บิลด์ AnyDesk แบบกำหนดเองใช้โฟลเดอร์ย่อย `ad_<name>` TeamViewer เขียน
`TeamViewer<version>_Logfile.log` ไว้ข้างตัวโปรแกรม และเขียนไว้ใน `AppData` ของผู้ใช้ด้วยเมื่อทำงาน
โดยไม่ได้ติดตั้ง อินพุตแบบไดเรกทอรีและ `auto-parse` ค้นหาล็อกเหล่านี้จากชื่อไฟล์ โดยอ่าน
`Connections.txt` เฉพาะในโฟลเดอร์ `TeamViewer` และอ่านล็อกของ RustDesk เฉพาะในโฟลเดอร์ `RustDesk`
เพราะโปรแกรมอื่นก็ใช้ชื่อเดียวกัน `log.txt` ของ Atera จะถูกอ่านเฉพาะในโฟลเดอร์ `AgentPackage<name>`
และ `user.config` เฉพาะในโฟลเดอร์ `ScreenConnect Client` ใช้ `-f` สำหรับไฟล์เดียว ซึ่งชื่อไฟล์และ
โฟลเดอร์ที่อยู่ยังคงเป็นตัวกำหนดวิธีอ่าน

เครื่องมือเหล่านี้หมุนเวียนล็อก (`ad.trace.old`, `TeamViewer15_Logfile_OLD.log`) และเก็บไว้เฉพาะล็อก
ล่าสุด ให้เก็บรวบรวมทั้งโฟลเดอร์พร้อมสำเนาที่ถูกหมุนเวียน Kumade เก็บรวบรวมล็อกของ AnyDesk,
TeamViewer, Splashtop และ RustDesk โดยค่าเริ่มต้น กลุ่ม `--remote-logs` ที่เลือกเปิดได้จะเพิ่มล็อกแพ็กเกจของ Atera
และ `--remote-profiles` จะเพิ่ม `user.config` ของ ScreenConnect โดยเก็บจากโปรไฟล์ผู้ใช้และโปรไฟล์ระบบด้วย

ไคลเอนต์ของ ScreenConnect เขียนการเชื่อมต่อ คำสั่ง และการถ่ายโอนไฟล์ลงในล็อกเหตุการณ์ Application
ไม่ได้เขียนลงไฟล์ ให้อ่านเหตุการณ์เหล่านั้นด้วย Hayabusa เซิร์ฟเวอร์ ScreenConnect ที่โฮสต์เอง
(self-hosted) เก็บเซสชันไว้ใน `App_Data\Session.db` ซึ่งคำสั่งนี้ยังไม่อ่าน

## ข้อควรระวังสำหรับนักวิเคราะห์ { #analyst-cautions }

- **นาฬิกาของแต่ละเครื่องมือและแต่ละล็อกไม่เหมือนกัน** `TimeZone` บอกว่า `Time` แต่ละค่าได้มาอย่างไร:
  - `UTC`: เครื่องมือเขียนเวลาเป็น UTC trace log ของ AnyDesk เป็นแบบนี้ และบน Windows รายการทั้งสอง
    ของ AnyDesk ก็เช่นกัน รายการการเชื่อมต่อทั้งสองของ TeamViewer ก็เขียนเป็น UTC เช่นกัน
  - ออฟเซ็ต (offset) เช่น `+09:00`: ล็อกเขียนออฟเซ็ตไว้ RustDesk เขียนไว้ทุกบรรทัด TeamViewer
    เขียนออฟเซ็ตของคอมพิวเตอร์ไว้ในบรรทัด `Start:` ของล็อก แต่ละบรรทัดใช้ออฟเซ็ตของบรรทัด `Start:`
    ที่อยู่ก่อนหน้า ส่วนบรรทัดที่อยู่เหนือบรรทัดเหล่านั้นทั้งหมดใช้ออฟเซ็ตของบรรทัดแรก การเปลี่ยนนาฬิกา
    ระหว่างการทำงาน (เวลาออมแสง) จะทำให้เวลาคลาดไปหนึ่งชั่วโมงจนถึงบรรทัด `Start:` ถัดไป
  - `Local`: เวลาท้องถิ่นของคอมพิวเตอร์ โดยไม่มีการเขียนออฟเซ็ต (`FTCLog.txt` ของ Splashtop,
    ล็อกของ Atera, รายการของ AnyDesk บน Linux และ macOS, ล็อกของ TeamViewer ที่ไม่มีบรรทัด
    `Start:`) ในกรณีนี้ `Time` ก็ไม่มีออฟเซ็ตเช่นกัน และ `super-timeline` จะใช้ค่านี้เฉพาะเมื่อมี
    `--assume-offset`
  - `Local (no year)`: `SPLog.txt` ของ Splashtop เขียนเดือนและวันโดยไม่มีปี `Time` จึงว่างเปล่า
    ส่วน `TimeWritten` เก็บเวลาไว้ตามที่เขียน

  Juntei ไม่เคยนำเวลามาจากเวลาของตัวไฟล์เอง
- **Atera เขียนวันที่ตามรูปแบบภูมิภาคของคอมพิวเตอร์** เช่น `2022/12/27` บนคอมพิวเตอร์ภาษาญี่ปุ่น
  และ `01/09/2022` บนคอมพิวเตอร์ภาษาฝรั่งเศส Juntei หาลำดับของวันและเดือนจากทั้งไฟล์ เพราะค่าวัน
  ที่เกิน 12 จะบอกลำดับนั้นได้ เมื่อไม่มีวันที่ใดบอกได้ `Time` จะว่างเปล่าและ `Problems` จะบอกสาเหตุ
  ให้อ่าน `TimeWritten` ตามการตั้งค่าภูมิภาคของคอมพิวเตอร์เครื่องนั้น
- **รายการของ AnyDesk ละเอียดถึงระดับนาทีและไม่รวมความพยายามที่ล้มเหลว** บน Windows
  ความพยายามใส่รหัสผ่านที่ไม่ได้รับการยอมรับจะไม่มีบรรทัดของตัวเอง ให้อ่าน trace log เพื่อดูความพยายาม
  เหล่านั้น (`AuthenticationFailed`) และวินาทีที่แต่ละเซสชันเริ่มต้นและสิ้นสุด
- **ที่อยู่นี้เป็นของใคร** บรรทัด `Logged in from` ของ AnyDesk (`RemoteAddress` ที่มี `relay` ใน
  `Detail`) ให้ที่อยู่ที่อีกฝั่งใช้เชื่อมต่อผ่าน relay ของ AnyDesk เมื่อคอมพิวเตอร์ทั้งสองเครื่องใช้ที่อยู่
  สาธารณะเดียวกัน ที่อยู่นี้จะเหมือนกันทั้งสองฝั่ง `External address` (`LocalAddress`) คือที่อยู่สาธารณะ
  ของคอมพิวเตอร์เครื่องนี้เอง `[address] Incoming connection` คือที่อยู่ของอีกฝั่งในการเชื่อมต่อโดยตรง
  ซึ่งมักเป็นที่อยู่ส่วนตัว (private)
- **ทิศทางนับจากฝั่งที่เขียนล็อก** ใน `file_transfer_trace.txt` ไฟล์ที่ส่งมายังคอมพิวเตอร์เครื่องนี้คือ
  `download` และไฟล์ที่ส่งออกจากเครื่องนี้คือ `upload` `Send file` ของ TeamViewer ส่งไฟล์ออกจาก
  คอมพิวเตอร์เครื่องนี้ ส่วน `Write file` เขียนไฟล์ที่ได้รับลงที่เครื่องนี้
- **ID ของอีกฝั่งไม่ใช่ตัวบุคคล** ID ระบุการติดตั้งหนึ่งชุด ผู้โจมตีสามารถติดตั้งเครื่องมือบน
  คอมพิวเตอร์เครื่องใดก็ได้ และบางเวอร์ชันให้ผู้ใช้ตั้งชื่อแทน (alias) ได้
- **ผู้เข้าร่วมใน TeamViewer รวมถึงคอมพิวเตอร์เครื่องนี้ด้วย** `Participant` ที่มี ID เดียวกับที่
  TeamViewer ใช้ลงชื่อเข้าใช้ จะมี ID นั้นอยู่ใน `LocalID` ไม่ใช่ใน `RemoteID`
- **การเชื่อมต่อของ Splashtop จาก `127.0.0.1`** มาจากโปรเซสของ Splashtop เอง และถูกตัดออกจาก
  เหตุการณ์ ทุกบรรทัดยังคงอยู่เมื่อใช้ `--all-lines`
- **ไม่ใช่ทุกข้อความที่เป็นเหตุการณ์** Juntei รายงานข้อความที่แสดงไว้ใน `EventType` เครื่องมือเหล่านี้
  เปลี่ยนข้อความระหว่างเวอร์ชัน ให้เพิ่ม `--all-lines` เพื่อเก็บทุกบรรทัด แล้วค้นหาใน `Message`

## วิเคราะห์ด้วย Juntei { #parse-with-juntei }

```text
Usage: juntei parse-file remote-access <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find AnyDesk, TeamViewer, Splashtop and RustDesk logs
  -f, --file <FILE>      Parse one log
  -a, --all-lines        Keep every log line, not only the events

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json, or jsonl
  -C, --clobber             Overwrite an existing output
```

```bash
juntei parse-file remote-access -d evidence/ -o remote-access-logs.csv
juntei parse-file remote-access -d evidence/ -t jsonl \
  | jq 'select(.EventType == "Connection" or .EventType == "FileTransfer")'
juntei parse-file remote-access -f TeamViewer15_Logfile.log --all-lines -o teamviewer.csv
```

CSV เป็นรูปแบบไฟล์เริ่มต้น เมื่อใช้ `-t csv`, `-t json` หรือ `-t jsonl` โดยไม่มี `-o` จะเขียนเรคคอร์ด
ไปยัง stdout หากไม่มีทั้งสองตัวเลือกจะแสดงเพียงสรุป ได้แก่ จำนวนล็อกและเหตุการณ์ และ ID ระยะไกล
ที่อยู่ระยะไกล และไฟล์ที่พบบ่อยที่สุด เพิ่ม `-C` เพื่อเขียนทับเอาต์พุตที่มีอยู่ เอาต์พุตจะไม่ถูกเขียนทับ
ไฟล์อินพุตใด ๆ เลย แม้จะใช้ `-C`

Juntei เขียนหนึ่งเรคคอร์ดต่อหนึ่งเหตุการณ์ ตามลำดับไฟล์และบรรทัด เมื่อใช้ `--all-lines` บรรทัดอื่น
ทุกบรรทัดก็เป็นเรคคอร์ดด้วย โดยมี `EventType` เป็น `Line` บรรทัดที่ไม่มีเวลาของตัวเอง เช่น บล็อกที่
TeamViewer เขียนต่อจากบรรทัด `Start:` แต่ละบรรทัด หรือส่วนที่เหลือของข้อความที่ยาวหลายบรรทัด
จะถูกต่อท้าย `Message` ของบรรทัดก่อนหน้า

ความเสียหายไม่ทำให้การทำงานหยุดลง ไฟล์ที่ไม่มีบรรทัดใดในรูปแบบของล็อกนั้นเลย เช่น ล็อกว่าง
จะถูกรายงานและข้ามไป บรรทัดที่มีวันที่ซึ่งไม่มีอยู่จริงยังคงได้เรคคอร์ดแต่ไม่มี `Time` และ `Problems`
จะบอกสาเหตุ ไฟล์ที่ไม่ใช่ UTF-8 หรือ UTF-16 ที่ถูกต้องจะถูกอ่านโดยแทนที่ไบต์ที่ไม่ถูกต้อง และ
`Problems` จะระบุไว้

## ฟิลด์เอาต์พุต { #output-fields }

| ฟิลด์ | การตีความ |
|---|---|
| `Time` | เวลาของเหตุการณ์: เป็น UTC (RFC 3339 ลงท้ายด้วย `Z`) เมื่อเครื่องมือเขียนเป็น UTC หรือเขียนออฟเซ็ตไว้ เป็นเวลาท้องถิ่นที่ไม่มีออฟเซ็ตเมื่อไม่ได้เขียนทั้งสองอย่าง หรือว่างเปล่าเมื่อไม่มีวันที่แบบเต็ม (`SPLog.txt` ของ Splashtop) ไม่มีเวลาเลย (`user.config` ของ ScreenConnect) หรือแยกวันออกจากเดือนไม่ได้ (Atera) ความละเอียดเป็นไปตามที่เขียนไว้ |
| `EndTime` | เวลาสิ้นสุดของการเชื่อมต่อ สำหรับรายการการเชื่อมต่อของ TeamViewer (UTC) |
| `TimeWritten` | วันที่และเวลาตรงตามที่ล็อกเขียนไว้ |
| `TimeZone` | `Time` ได้มาอย่างไร: `UTC`, ออฟเซ็ตที่เขียนไว้ เช่น `+09:00`, `Local` หรือ `Local (no year)` หากค่าออฟเซตไม่ถูกต้อง `Time` จะว่าง ดู `Problems` |
| `Tool` | `AnyDesk`, `TeamViewer`, `Splashtop`, `RustDesk`, `Atera` หรือ `ScreenConnect` |
| `EventType` | `Connection`, `ConnectionRequest`, `ConnectionAccepted`, `SessionRequest`, `SessionStart`, `SessionEnd`, `Participant`, `ParticipantRemoved`, `RemoteID`, `RemoteAddress`, `RemoteInfo`, `LocalID`, `LocalAddress`, `Authentication`, `AuthenticationFailed`, `FileTransfer`, `CommandLine`, `Command`, `CommandOutput`, `WorkingDirectory`, `Setting` หรือ `Line` เมื่อใช้ `--all-lines` |
| `Direction` | `Incoming` หรือ `Outgoing` นับจากฝั่งที่เขียนล็อก เมื่อล็อกระบุไว้ |
| `RemoteID` | ID ของ AnyDesk หรือ TeamViewer ฝั่งตรงข้าม สำหรับ `RemoteAddress` ของ AnyDesk นั้น Juntei จะใช้ ID ก่อนหน้าจากโพรเซสและเธรดเดียวกันเพียงครั้งเดียว หากมีการบันทึกไฟเบอร์ไว้ ไฟเบอร์ก็ต้องตรงกันด้วย |
| `RemoteName` | ชื่อของอีกฝั่งตามที่อีกฝั่งให้มา: ชื่อคอมพิวเตอร์ ชื่อบัญชี TeamViewer หรือชื่อที่แสดงของ Splashtop สำหรับ ScreenConnect คือโฮสต์ relay |
| `RemoteAddress` | ที่อยู่และพอร์ตของอีกฝั่ง ตามที่เขียนไว้ |
| `LocalID` | AnyDesk ID หรือ TeamViewer ID ของคอมพิวเตอร์เครื่องนี้ จากบรรทัดก่อนหน้าในล็อกเดียวกัน |
| `LocalAddress` | ที่อยู่สาธารณะของคอมพิวเตอร์เครื่องนี้ตามที่ AnyDesk เห็น (`External address`) |
| `LocalUser` | ผู้ใช้ Windows ที่ TeamViewer บันทึกไว้สำหรับการเชื่อมต่อ |
| `ProfileUser` | โปรไฟล์ที่ล็อกอยู่: โฟลเดอร์ที่อยู่เหนือ `AppData` เช่น `LocalService` สำหรับบริการของ RustDesk ว่างเปล่าสำหรับล็อกที่อยู่นอกโปรไฟล์ |
| `Authentication` | วิธีที่การเชื่อมต่อได้รับการอนุมัติ ตามที่เขียนไว้: `User`, `Passwd`, `Token` หรือ `REJECTED` ของ AnyDesk, `Authenticated by local user`, `Passphrase not accepted`, `ok` ของ Splashtop |
| `ConnectionType` | ชนิดการเชื่อมต่อของ TeamViewer เช่น `RemoteControl` หรือ `FileTransfer` |
| `ConnectionID` | GUID การเชื่อมต่อของ TeamViewer, ID เซสชันของ Splashtop หรือหมายเลขการเชื่อมต่อของ RustDesk (`#7`) |
| `File` | ไฟล์หรือโฟลเดอร์ของการถ่ายโอน โฟลเดอร์ทำงานของ Atera หรือ `SendFilesDirectory` ของ ScreenConnect ตามที่เขียนไว้ |
| `FileAction` | สิ่งที่เกิดขึ้นกับไฟล์นั้น เช่น `download start`, `upload finish`, `prepare`, `send`, `write` หรือ `upload completed` |
| `Detail` | ส่วนที่เหลือของเหตุการณ์: relay, fingerprint, ระบบปฏิบัติการหรือเวอร์ชัน, เหตุผลที่เซสชันปิดลง, วิธีและขนาดของการถ่ายโอน, บรรทัดคำสั่ง, คำสั่งของ Atera หรือเอาต์พุตของคำสั่งนั้น, การตั้งค่าของ ScreenConnect |
| `Message` | รายการเดิมพร้อมบรรทัดต่อเนื่อง หาก ScreenConnect มีรีเลย์หลายตัว `Setting` จะเก็บรายการ XML ฉบับเต็ม ส่วน `RemoteAddress` แต่ละรายการจะเก็บคู่โฮสต์และที่อยู่ของตัวเอง |
| `Log` | ล็อกใดของเครื่องมือ: `connection_trace`, `file_transfer_trace`, `trace`, `Connections_incoming`, `Connections`, `Logfile`, `SPLog`, `FTCLog`, `log`, `package log` หรือ `user.config` |
| `SourceFile` | ไฟล์ที่อ่าน เป็นพาธสัมพัทธ์จากไดเรกทอรีอินพุต หรือชื่อไฟล์เมื่อใช้ `-f` |
| `Line` | หมายเลขบรรทัดในไฟล์ สำหรับ `user.config` คือบรรทัดที่การตั้งค่านั้นเริ่มต้น |
| `Problems` | วันที่ที่ไม่มีอยู่จริง ข้อความที่ไม่ถูกต้อง หรือพาธที่ไม่ใช่ Unicode ห้ามซ่อนไว้ |

JSON และ JSONL มีฟิลด์เดียวกัน โดย `Line` เป็นตัวเลข `Problems` เป็นรายการ และค่าว่างเป็น `null`

## พฤติกรรมในไทม์ไลน์ { #timeline-behavior }

`auto-parse` บันทึกเรคคอร์ดเป็น `LateralMovement/RemoteAccessLogs.csv` (หรือ `.json`/`.jsonl`)
และเพิ่มลงในไทม์ไลน์แบบรวม `-j` เมื่อใช้ `-Z` เวลา UTC จะแสดงตามออฟเซ็ตที่ระบุ ส่วน `TimeWritten`
และเวลาท้องถิ่นจะคงไว้ตามเดิม `super-timeline` สร้างหนึ่งเหตุการณ์จาก `Time` ของแต่ละเรคคอร์ด
โดยติดป้ายกำกับด้วยชื่อเครื่องมือและเหตุการณ์ เช่น `AnyDesk session request` และสร้างเหตุการณ์ที่สอง
จาก `EndTime` ของการเชื่อมต่อ เวลาท้องถิ่นที่ไม่มีออฟเซ็ตจะกลายเป็นเหตุการณ์เฉพาะเมื่อใช้
`--assume-offset` และเรคคอร์ดที่ไม่มีวันที่แบบเต็มจะนับเป็นเรคคอร์ดที่ไม่มีเวลา

## กลยุทธ์การตรวจสอบ { #investigation-strategy }

1. แสดงรายการเรคคอร์ด `Connection`: ID ของอีกฝั่ง วิธีที่คำขอแต่ละครั้งได้รับการอนุมัติ
   (`Authentication`) และเวลา การเชื่อมต่อแบบ `Passwd` หรือ `Token` ไม่จำเป็นต้องมีใครอยู่ที่หน้าเครื่อง
2. ค้นหา ID เหล่านั้นใน trace log และล็อกของ TeamViewer เพื่อหาที่อยู่ที่ใช้เชื่อมต่อ (`RemoteAddress`)
   และเวลาเริ่มและสิ้นสุดที่แน่นอนของเซสชัน
3. แสดงรายการเรคคอร์ด `FileTransfer` เพื่อหาเครื่องมือที่ถูกนำเข้ามาหรือข้อมูลที่ถูกนำออกไป และนำ
   ชื่อไฟล์ไปค้นต่อใน `$MFT`, USN Journal และ Defender
4. ตรวจสอบเรคคอร์ด `CommandLine` ว่ามี `--install`, `--set-password` หรือ `--start-with-win` หรือไม่
   ซึ่งบ่งชี้การติดตั้งแบบไม่ต้องมีคนดูแล (unattended) อ่านเรคคอร์ด `Command` และ `CommandOutput`
   ของ Atera เพื่อดูว่ามีการรันอะไรและได้ผลลัพธ์อะไรกลับมา
5. ใช้โฮสต์ relay และที่อยู่ของ ScreenConnect เป็นตัวบ่งชี้ (indicator) หากพบอินสแตนซ์เดียวกันบน
   คอมพิวเตอร์เครื่องอื่น ก็ชี้ไปยังผู้ควบคุมรายเดียวกัน
6. ยืนยันร่วมกับเหตุการณ์การสร้างบริการและการเข้าสู่ระบบ, Prefetch และ Amcache สำหรับการทำงาน
   ครั้งแรกของเครื่องมือ และกับล็อกของไฟร์วอลล์หรือพร็อกซีสำหรับที่อยู่เหล่านั้น

## เวอร์ชันที่ทดสอบ { #tested-versions }

การทดสอบใช้ไฟล์สาธารณะที่มีผลลัพธ์ซึ่งเครื่องมืออื่นอ่านได้อย่างอิสระ:

- AnyDesk 9.8.3 บน Windows 11 และ AnyDesk 8.1.0 บน Ubuntu จากข้อมูลแล็บของ DLEAPP ตรวจสอบ
  เทียบกับผลลัพธ์ที่คาดหวังของ DLEAPP
- TeamViewer 15.50.5 บน Windows 10 จากไฟล์ทดสอบของ plaso ตรวจสอบเทียบกับพาร์เซอร์ TeamViewer
  ของ plaso เซสชันในล็อกเมื่อคิดเป็น UTC ตรงกับเวลาเริ่มและสิ้นสุดของการเชื่อมต่อขาเข้า
- ข้อความบางส่วนจากล็อกของ AnyDesk 7.0 และ Splashtop 3.52 ใน DFIRArtifactMuseum ซึ่งมาจาก
  แล็บของ Synacktiv
- ล็อก RustDesk ที่เขียนขึ้นสำหรับการทดสอบในรูปแบบของ RustDesk
- ล็อกคำสั่งของ Atera ที่เขียนขึ้นสำหรับการทดสอบจากบรรทัดที่ Synacktiv (คอมพิวเตอร์ภาษาฝรั่งเศส)
  และ JPCERT/CC กับ Trend Micro (คอมพิวเตอร์ภาษาญี่ปุ่น) เผยแพร่ไว้ อ่านแบบวันขึ้นก่อนและแบบปีขึ้นก่อน
- `user.config` ของ ScreenConnect ที่เขียนขึ้นสำหรับการทดสอบ เนื่องจากไม่พบไฟล์สาธารณะที่ใช้เปรียบเทียบได้
- ไฟล์ว่าง ไฟล์ที่มีเนื้อหาอื่น ข้อความที่ไม่ใช่ UTF-8 หรือ UTF-16 ที่ถูกต้อง และวันที่ที่ไม่มีอยู่จริง

โครงสร้างล็อกแบบใหม่ของ Splashtop และ TeamViewer 10 ได้รับการตรวจสอบด้วยบรรทัดจากบทความสาธารณะ
ยังไม่รองรับการอ่านฐานข้อมูลเซิร์ฟเวอร์ของ ScreenConnect (`Session.db`) เพราะไม่มีตัวอย่างสาธารณะที่แสดงว่า
ฐานข้อมูลนี้เก็บเวลาอย่างไร

## รายละเอียดเพิ่มเติม { #further-details }

- [การเข้าถึงระยะไกล (ฝั่งผู้ใช้)](remote-access.md): การเชื่อมต่อที่ผู้ใช้ทำจากคอมพิวเตอร์เครื่องนี้
- [Synacktiv: Legitimate RATs: a comprehensive forensic analysis of the usual suspects](https://www.synacktiv.com/en/publications/legitimate-rats-a-comprehensive-forensic-analysis-of-the-usual-suspects)
- [AnyDesk: trace file คืออะไร](https://support.anydesk.com/docs/what-are-trace-files)
- [TeamViewer: ค้นหาไฟล์ล็อกของคุณ](https://www.teamviewer.com/en/global/support/knowledge-base/teamviewer-classic/contact-support/find-your-log-files/)
- [อาร์ติแฟกต์ AnyDesk ของ DLEAPP](https://github.com/abrignoni/DLEAPP/blob/main/scripts/artifacts/anyDesk.py)
- [พาร์เซอร์ TeamViewer ของ plaso](https://github.com/log2timeline/plaso/blob/main/plaso/parsers/text_plugins/teamviewer.py)
- [RustDesk](https://github.com/rustdesk/rustdesk)
- [JPCERT/CC และ Trend Micro: Analysis on legit tools abused in human operated ransomware (JSAC 2023)](https://jsac.jpcert.or.jp/archive/2023/pdf/JSAC2023_1_1_yamashige-nakatani-tanaka_en.pdf)
