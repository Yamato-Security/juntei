# ทรานสคริปต์ PowerShell { #powershell-transcripts }

## สิ่งที่ทรานสคริปต์บันทึกไว้ { #what-the-transcripts-record }

PowerShell เขียนทรานสคริปต์เมื่อผู้ใช้รัน `Start-Transcript` และเขียนให้ทุกเซสชันเมื่อเปิดการทำทรานสคริปต์ (transcription) ผ่านนโยบาย (การตั้งค่านโยบายกลุ่ม **Turn on PowerShell Transcription** หรือ `powershell.config.json` สำหรับ PowerShell 7) ทรานสคริปต์เป็นไฟล์ข้อความที่มี:

- ส่วนหัว (header) ของแต่ละเซสชัน ได้แก่ เวลาเริ่ม ผู้ใช้และผู้ใช้ที่รันในนาม (run-as user) การกำหนดค่าเซสชัน คอมพิวเตอร์และเวอร์ชัน OS แอปพลิเคชันโฮสต์พร้อมบรรทัดคำสั่งทั้งหมด ID ของโปรเซส และตารางเวอร์ชันของ PowerShell
- แต่ละคำสั่งในรูปของพรอมต์ตามด้วยข้อความคำสั่ง และเอาต์พุตของคำสั่งตามที่คอนโซลแสดง รวมถึงข้อผิดพลาด
- เมื่อมีส่วนหัวการเรียกใช้ (invocation header) (`Start-Transcript -IncludeInvocationHeader` หรือ **Include invocation headers** ในนโยบาย) จะมีเวลาที่แต่ละคำสั่งเริ่มทำงาน
- ส่วนท้าย (footer) พร้อมเวลาสิ้นสุดเมื่อหยุดทรานสคริปต์

<span class="evidence-strength">ข้อสรุปที่ดีที่สุด:</span> ผู้ใช้ในส่วนหัวรันเซสชัน PowerShell บนคอมพิวเตอร์เครื่องนั้นตั้งแต่เวลาเริ่ม และคำสั่งที่บันทึกไว้ถูกรันในเซสชันนั้นโดยให้เอาต์พุตตามที่แสดง เมื่อมีส่วนหัวการเรียกใช้ แต่ละคำสั่งเริ่มทำงาน ณ เวลาที่บันทึกไว้

## ตำแหน่งและการเก็บรวบรวม { #locations-and-collection }

```text
C:\Users\<user>\Documents\PowerShell_transcript.<computer>.<id>.<time>.txt
C:\Users\<user>\Documents\<yyyyMMdd>\PowerShell_transcript.<computer>.<id>.<time>.txt
<OutputDirectory>\<yyyyMMdd>\PowerShell_transcript.<computer>.<id>.<time>.txt
```

`Start-Transcript` ที่ไม่มี `-Path` จะเขียนลงโฟลเดอร์ Documents ของผู้ใช้ (`$HOME` บน Linux และ macOS) การทำทรานสคริปต์ผ่านนโยบายจะเขียนลงโฟลเดอร์รายวัน (`yyyyMMdd`) ใต้ไดเรกทอรีเอาต์พุตของนโยบาย หากไม่ได้กำหนดไดเรกทอรีนี้ จะเขียนลงโฟลเดอร์ Documents ของผู้ใช้ โดยตรงหรือในโฟลเดอร์รายวัน ไดเรกทอรีเอาต์พุตมักเป็นการแชร์ผ่านเครือข่าย ให้อ่านตำแหน่งจาก `OutputDirectory` ใต้ `HKLM\SOFTWARE\Policies\Microsoft\Windows\PowerShell\Transcription` (`PowerShellCore` สำหรับ PowerShell 7) และเก็บรวบรวมไดเรกทอรีนั้นด้วย Windows PowerShell 2.0 ถึง 4.0 ตั้งชื่อไฟล์เป็น `PowerShell_transcript.<time>.txt`

อินพุตแบบไดเรกทอรีและ `auto-parse` ค้นหาไฟล์ที่ชื่อ `PowerShell_transcript.*.txt` ในทุกโฟลเดอร์ โดยไม่แยกตัวพิมพ์ใหญ่เล็ก ทรานสคริปต์ที่บันทึกด้วย `-Path` อาจมีชื่อใดก็ได้ ให้วิเคราะห์ด้วย `-f` ซึ่งอ่านไฟล์ใดก็ได้ที่มีส่วนหัว ส่วนท้าย หรือเวลาเริ่มคำสั่งของทรานสคริปต์ Kumade เก็บรวบรวมทรานสคริปต์ด้วย `--command-output`

## ข้อควรระวังสำหรับนักวิเคราะห์ { #analyst-cautions }

- **เวลาเป็นเวลาท้องถิ่นและไม่มีออฟเซ็ต** PowerShell เขียนเวลาท้องถิ่นของคอมพิวเตอร์ละเอียดถึงวินาที ให้หาเขตเวลาของคอมพิวเตอร์ (`TimeZoneInformation` ในไฮฟ์ `SYSTEM`) ก่อนเปรียบเทียบกับอาร์ติแฟกต์ที่เป็น UTC
- **หากไม่มีส่วนหัวการเรียกใช้ คำสั่งจะไม่มีเวลา** มีเพียงเวลาเริ่มและเวลาสิ้นสุดของเซสชัน และคำสั่งเรียงตามลำดับที่ทำงาน
- **ไม่ใช่ทุกคำสั่งที่ถูกเขียนไว้** สคริปต์ที่รันด้วย `-Command`, `-File` หรือ `-EncodedCommand` จะเขียนเอาต์พุต แต่ไม่เขียนคำสั่ง สำหรับ `-Command` สคริปต์อยู่ใน `HostApplication` ส่วนสำหรับ `-EncodedCommand` สคริปต์อยู่ในรูปข้อความ UTF-16LE ที่เข้ารหัส base64 คำสั่งที่พิมพ์ใน `Enter-PSSession` จะถูกเขียนพร้อมพรอมต์ระยะไกล (`[SRV01]: PS C:\>`) แต่สิ่งที่ `Invoke-Command` รันบนคอมพิวเตอร์อีกเครื่องจะไม่ถูกเขียน
- **เซสชันอาจจบโดยไม่มีส่วนท้าย** การปิดหน้าต่างหรือการจบโปรเซสจะไม่ทิ้งเวลาสิ้นสุดไว้ และเอาต์พุตของคำสั่งสุดท้ายอาจไม่ครบ
- **ทรานสคริปต์อาจถูกแก้ไขหรือลบ** ทรานสคริปต์เป็นข้อความธรรมดาในโฟลเดอร์ที่ผู้ใช้เขียนได้ เว้นแต่ไดเรกทอรีเอาต์พุตจะได้รับการป้องกัน Windows PowerShell 2.0 (`powershell.exe -Version 2` ในเครื่องที่ติดตั้งไว้) ไม่สนใจนโยบาย การไม่มีทรานสคริปต์ไม่ได้แสดงว่า PowerShell ไม่ได้ทำงาน
- **Juntei รู้จักพรอมต์เริ่มต้นของ PowerShell** (`PS <location>>`) หลังเวลาเริ่มคำสั่ง บรรทัดถัดไปคือคำสั่ง ไม่ว่าพรอมต์จะเป็นแบบใด หากไม่มีส่วนหัวการเรียกใช้ คำสั่งที่อยู่หลังพรอมต์แบบกำหนดเองจะค้างอยู่ในเอาต์พุต และเอาต์พุตที่ขึ้นต้นด้วยพรอมต์เริ่มต้น (เช่น ตัวอย่างในเอาต์พุตของ `Get-Help`) จะถูกอ่านเป็นคำสั่ง

## วิเคราะห์ด้วย Juntei { #parse-with-juntei }

```text
Usage: juntei parse-file powershell-transcript <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find PowerShell_transcript.*.txt
  -f, --file <FILE>      Parse one transcript, with any name

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json, or jsonl
  -C, --clobber             Overwrite an existing output
```

```bash
juntei parse-file powershell-transcript -d evidence/ -o transcripts.csv
juntei parse-file powershell-transcript -d evidence/ -t jsonl | jq -r 'select(.EntryType == "Command") | .Command'
juntei parse-file powershell-transcript -f transcript-copy.txt -o transcript.csv
```

CSV เป็นรูปแบบไฟล์เริ่มต้น เมื่อใช้ `-t csv`, `-t json` หรือ `-t jsonl` โดยไม่มี `-o` จะเขียนเรคคอร์ดไปยัง stdout หากไม่มีทั้งสองตัวเลือกจะแสดงเพียงสรุป ได้แก่ จำนวนไฟล์ เซสชัน และเรคคอร์ด เซสชันที่ไม่มีจุดสิ้นสุด รวมถึงผู้ใช้ คอมพิวเตอร์ และแอปพลิเคชันโฮสต์ เพิ่ม `-C` เพื่อเขียนทับเอาต์พุตที่มีอยู่ เอาต์พุตจะไม่ถูกเขียนทับไฟล์อินพุตใด ๆ เลย แม้จะใช้ `-C`

Juntei เขียนหนึ่งเรคคอร์ดต่อการเริ่มเซสชัน คำสั่ง การสิ้นสุดเซสชัน และบล็อกข้อความนอกเซสชันแต่ละรายการ ตามลำดับในไฟล์:

- **อ่านส่วนหัวตามตำแหน่ง** Windows PowerShell 5.1 เขียนชื่อเรื่องและป้ายกำกับเป็นภาษาของระบบ (ภาษาเยอรมันเขียนเป็น `Startzeit` และ `Befehlsstartzeit`) จึงดึงค่าตามตำแหน่งในส่วนหัว ส่วนหัวแบบสั้นของ Windows PowerShell 2.0 ถึง 4.0 และ `-UseMinimalHeader` ก็อ่านได้เช่นกัน
- **คำสั่งถูกเก็บไว้พร้อมบรรทัดต่อเนื่อง** เมื่อข้อความคำสั่งยังไม่สมบูรณ์ (มีวงเล็บ สตริง here-string หรือคอมเมนต์ที่ยังเปิดค้างอยู่ หรือบรรทัดที่ลงท้ายด้วยแบ็กทิกหรือไปป์) บรรทัดถัดไปจะเป็นส่วนหนึ่งของคำสั่งจนกว่าคำสั่งจะสมบูรณ์ ข้อความที่ไม่สมบูรณ์จนจบจะเก็บไว้เพียงบรรทัดแรก บรรทัดที่ขึ้นต้นด้วย `>> ` หลังคำสั่ง ซึ่ง PowerShell เขียนสำหรับคำสั่งเพิ่มเติมก่อนเอาต์พุต ก็เป็นส่วนหนึ่งของคำสั่งด้วย
- **เอาต์พุตก่อนคำสั่งแรกเป็นของการเริ่มเซสชัน** ได้แก่ บรรทัดที่ระบุชื่อไฟล์ทรานสคริปต์ หรือเอาต์พุตทั้งหมดของสคริปต์
- **ไฟล์หนึ่งอาจมีส่วนหัวหลายชุด** การต่อท้ายด้วย `-Append` จะเพิ่มเซสชันลงในไฟล์เดิม และโปรเซสอาจเขียนส่วนหัวของตนซ้ำ (PowerShell 7 ทำเช่นนี้ในการทดสอบที่ใช้การทำทรานสคริปต์ผ่านนโยบาย) ส่วนหัวแต่ละชุดจะเริ่มหมายเลขเซสชันใหม่

ความเสียหายไม่ทำให้การทำงานหยุดลง ไฟล์ว่าง หรือไฟล์ที่ไม่มีส่วนหัว ส่วนท้าย หรือเวลาเริ่มคำสั่งของทรานสคริปต์ จะถูกรายงานและข้ามไป ไฟล์ที่ใหญ่กว่า 256 MiB จะไม่ถูกอ่าน

## การเข้ารหัส { #encoding }

PowerShell เขียนเป็น UTF-8 (Windows PowerShell ใส่เครื่องหมายลำดับไบต์) หรือคงการเข้ารหัสของไฟล์ที่เขียนต่อท้าย Juntei อ่าน UTF-8 ทั้งที่มีและไม่มีเครื่องหมายลำดับไบต์ UTF-16LE และ UTF-16BE ที่มีเครื่องหมายลำดับไบต์ และ UTF-16LE ที่ไม่มีเครื่องหมายนี้ ไบต์ที่ไม่ถูกต้องจะกลายเป็น U+FFFD และ `Problems` จะระบุไว้ ตัวจบบรรทัด CRLF และ LF จะถูกลบออก

## ฟิลด์เอาต์พุต { #output-fields }

| ฟิลด์ | การตีความ |
|---|---|
| `Time` | เวลาที่เขียนไว้ ได้แก่ เวลาเริ่มเซสชัน เวลาเริ่มคำสั่ง (เมื่อมีส่วนหัวการเรียกใช้) หรือเวลาสิ้นสุด ในรูปแบบ `YYYY-MM-DD HH:MM:SS` ตามเวลาท้องถิ่นของคอมพิวเตอร์ ว่างเปล่าสำหรับคำสั่งที่ไม่มีเวลาเริ่มและข้อความนอกเซสชัน |
| `TimeZone` | `Local` เมื่อมี `Time` ทรานสคริปต์ไม่ได้ระบุออฟเซ็ต |
| `EntryType` | `TranscriptStart`, `Command`, `TranscriptEnd` หรือ `Output` สำหรับข้อความที่อยู่นอกเซสชันใด ๆ หากมีเวลาเริ่มต้นแต่ไม่มีข้อความคำสั่ง จะแสดงเป็น `InvocationHeader` |
| `Session` | หมายเลขของเซสชันในไฟล์ เริ่มจาก 1 ว่างเปล่าเมื่ออยู่นอกเซสชัน |
| `SessionStart` | เวลาเริ่มของเซสชัน |
| `Prompt` | พรอมต์ก่อนคำสั่งตามที่เขียนไว้ เช่น `PS C:\Users\alice>`, `PS>`, `PS C:\>>` (พรอมต์ซ้อน) หรือ `[SRV01]: PS C:\>` |
| `Location` | โฟลเดอร์ปัจจุบันในพรอมต์ |
| `RemoteComputer` | คอมพิวเตอร์ของเซสชันระยะไกล จากพรอมต์ |
| `Command` | คำสั่งตามที่เขียนไว้ พร้อมบรรทัดต่อเนื่องและบรรทัด `>> ` |
| `Output` | เอาต์พุตที่ตามมาจนถึงคำสั่ง ส่วนหัว หรือส่วนท้ายถัดไป โดยไม่รวมบรรทัดว่างก่อนและหลัง สำหรับ `TranscriptStart` คือเอาต์พุตก่อนคำสั่งแรก |
| `User` | ผู้ใช้ในส่วนหัว (`Username`) |
| `RunAsUser` | ผู้ใช้ที่รันในนาม (run-as user) ในส่วนหัว |
| `ConfigurationName` | การกำหนดค่าเซสชัน เช่น JEA endpoint โดยปกติว่างเปล่า |
| `Machine` | ชื่อคอมพิวเตอร์ |
| `OperatingSystem` | เวอร์ชัน OS ที่อยู่ถัดจากชื่อคอมพิวเตอร์ เช่น `Microsoft Windows NT 10.0.19045.0` |
| `HostApplication` | โปรแกรมและบรรทัดคำสั่งของโปรแกรม ตามจำนวนบรรทัดที่มีจริง |
| `ProcessID` | ID ของโปรเซสของเซสชัน |
| `PowerShellVersion` | `PSVersion` ในส่วนหัว |
| `PowerShellEdition` | `Desktop` (Windows PowerShell) หรือ `Core` (PowerShell 7) |
| `Details` | สำหรับ `TranscriptStart` คือชื่อเรื่องและค่าเวอร์ชันอื่น (`BuildVersion`, `CLRVersion`, `GitCommitId`, `OS`, `Platform` และอื่น ๆ) สำหรับ `TranscriptEnd` คือชื่อเรื่อง เป็นคู่ `Label: value` ที่คั่นด้วย `; ` ใน CSV และเป็นอ็อบเจ็กต์ใน JSON |
| `SourceFile` | ไฟล์ที่อ่าน เป็นพาธสัมพัทธ์จากไดเรกทอรีอินพุต หรือชื่อไฟล์เมื่อใช้ `-f` |
| `FirstLine`, `LastLine` | บรรทัดแรกและบรรทัดสุดท้ายของเรคคอร์ดในไฟล์ |
| `Problems` | เวลาที่ไม่ใช่วันที่ที่ถูกต้อง ส่วนหัวที่ถูกตัดสั้น ข้อความก่อนส่วนหัวแรกของไฟล์ เวลาเริ่มคำสั่งที่ไม่มีคำสั่งตามมา ข้อความที่ไม่ถูกต้อง หรือพาธที่ไม่ใช่ Unicode ห้ามซ่อนไว้ |

ทุกเรคคอร์ดของเซสชันมีค่าจากส่วนหัวของเซสชันนั้นซ้ำ ตั้งแต่ `User` ถึง `PowerShellEdition` JSON และ JSONL มีฟิลด์เดียวกัน โดย `Session`, `FirstLine` และ `LastLine` เป็นตัวเลข `Problems` เป็นรายการ `Details` เป็นอ็อบเจ็กต์ และค่าว่างเป็น `null`

## พฤติกรรมในไทม์ไลน์ { #timeline-behavior }

`auto-parse` บันทึกเรคคอร์ดเป็น `ShellHistory/PowerShellTranscripts.csv` (หรือ `.json`/`.jsonl`) และเพิ่มลงในไทม์ไลน์แบบรวม `-j` ตัวเลือก `-Z` ไม่เปลี่ยนเวลาเหล่านี้ เพราะไม่มีออฟเซ็ตให้แปลง `super-timeline` ที่ใช้ `--assume-offset` จะสร้างหนึ่งเหตุการณ์จาก `Time` แต่ละค่า ได้แก่ `PowerShell transcript start`, `PowerShell command (transcript)` และ `PowerShell transcript end` คำสั่งที่ไม่มีเวลาเริ่มจะไม่สร้างเหตุการณ์ และถูกนับเป็นเรคคอร์ดที่ไม่มีเวลา

หากเหลือเพียงส่วนหัวการเรียกใช้ `PowerShell invocation header (command missing)` จะเก็บเวลานั้นไว้ ข้อมูลนี้เพียงอย่างเดียวไม่สามารถบอกได้ว่าเรียกใช้คำสั่งใดหรือสำเร็จหรือไม่

## กลยุทธ์การตรวจสอบ { #investigation-strategy }

1. เก็บรวบรวมทรานสคริปต์จากโฟลเดอร์ Documents ของทุกโปรไฟล์ ไดเรกทอรีเอาต์พุตของนโยบาย และโฟลเดอร์ที่ระบุไว้ใน `$Transcript` หรือ `-Path`
2. อ่าน `HostApplication` เพื่อดูสคริปต์ที่รันด้วย `-Command` และถอดรหัส `-EncodedCommand`
3. ค้นหาการดาวน์โหลด คำสั่งที่เข้ารหัส การเปลี่ยนแปลงการตั้งค่าของ Defender และการตั้งค่าความปลอดภัยอื่น การเข้าถึงข้อมูลประจำตัว และเซสชันระยะไกลในคำสั่ง แล้วอ่านเอาต์พุตเพื่อดูว่าอะไรสำเร็จและอะไรล้มเหลว
4. ตรวจสอบร่วมกับล็อกเหตุการณ์ PowerShell (การบันทึกบล็อกสคริปต์ เหตุการณ์ 4104) [ประวัติ PowerShell](powershell-history.md) เหตุการณ์การสร้างโปรเซส และ Prefetch

## เวอร์ชันที่ทดสอบ { #tested-versions }

การทดสอบใช้ไฟล์สาธารณะและทรานสคริปต์ที่เขียนขึ้นสำหรับการทดสอบ:

- ทรานสคริปต์ Windows PowerShell 5.1 ภาษาอังกฤษและภาษาเยอรมันของ plaso ตรวจสอบเทียบกับค่าที่คาดหวังของ plaso เอง ได้แก่ ค่าในส่วนหัว คำสั่ง และเอาต์พุต
- ทรานสคริปต์ที่ PowerShell 7.6.6 เขียนบน Linux ได้แก่ เซสชันแบบโต้ตอบที่มีส่วนหัวการเรียกใช้ การรันด้วย `-Command` ส่วนหัวแบบย่อที่ตามด้วยเซสชันที่ต่อท้าย เซสชันที่จบด้วยการ kill โปรเซส และการทำทรานสคริปต์ผ่านนโยบาย
- ไฟล์ที่เขียนขึ้นสำหรับการทดสอบตามโครงสร้างของ Windows PowerShell ได้แก่ คำสั่งหลายบรรทัด พรอมต์ระยะไกลและพรอมต์ซ้อน เซสชันที่ต่อท้ายซึ่งมีวันที่ที่ไม่มีอยู่จริง ทรานสคริปต์แบบ UTF-16LE ที่สร้างผ่านนโยบายจากสคริปต์ที่รันในนาม SYSTEM ส่วนหัวของ Windows PowerShell 2.0 ถึง 4.0 ไฟล์ที่ไม่มีส่วนต้น และไฟล์ที่ถูกตัดสั้นในส่วนหัว

## รายละเอียดเพิ่มเติม { #further-details }

- [ประวัติ PowerShell](powershell-history.md): ประวัติ PSReadLine ของคำสั่งที่พิมพ์
- [Microsoft — Start-Transcript](https://learn.microsoft.com/en-us/powershell/module/microsoft.powershell.host/start-transcript)
- [Microsoft — about_Group_Policy_Settings: Turn on PowerShell Transcription](https://learn.microsoft.com/en-us/powershell/module/microsoft.powershell.core/about/about_group_policy_settings)
- [Microsoft — about_PowerShell_Config: การทำทรานสคริปต์](https://learn.microsoft.com/en-us/powershell/module/microsoft.powershell.core/about/about_powershell_config)
- [Microsoft — about_Logging_Windows: การบันทึกบล็อกสคริปต์](https://learn.microsoft.com/en-us/powershell/module/microsoft.powershell.core/about/about_logging_windows)
- [พาร์เซอร์ทรานสคริปต์ PowerShell ของ plaso](https://github.com/log2timeline/plaso/blob/main/plaso/parsers/text_plugins/powershell_transcript.py)
