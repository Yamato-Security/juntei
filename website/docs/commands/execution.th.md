# คำสั่งสำหรับไฟล์ { #file-commands }

`parse-file` จัดการไฟล์เฉพาะของแต่ละอาร์ติแฟกต์ ได้แก่ Prefetch, ทางลัด, Jump Lists, ล็อกการใช้งานของ .NET Framework, แคช URL ของ CryptoAPI, ประวัติการตรวจจับของ Defender ล็อกของ Defender และข้อมูลที่ Defender
กักกัน ล็อกของไฟร์วอลล์ Windows แท็บที่ Notepad ของ Windows 11 เก็บไว้ ประวัติและทรานสคริปต์ของ PowerShell ไฟล์ PST, OST, MSG และ OFT ของ Outlook ไฟล์ดัชนีของถังรีไซเคิล ไฟล์งานของ Task Scheduler ล็อกของ AnyDesk, TeamViewer, Splashtop, RustDesk, Atera และ ScreenConnect ล็อกการเข้าถึงของ IIS, Apache, Nginx และ Tomcat ประวัติของเชลล์ Unix และของพรอมต์ Python และ Node.js และแคชรูปขนาดย่อของ Explorer Automatic Jump Lists ใช้คอนเทนเนอร์แบบ compound file
ส่วน custom Jump Lists ใช้โครงสร้างไบนารีที่ต่างออกไป ทั้งสองแบบอยู่ภายใต้คำสั่งอาร์ติแฟกต์เดียวกัน

Windows 11 22H2+ · [บันทึกของตัวช่วยความเข้ากันได้ของโปรแกรม](../artifacts/pca.md) · `PcaAppLaunchDic.txt` · `PcaGeneralDb*.txt`

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file <COMMAND> [OPTIONS]

Commands:
  clr-usage-logs         Parse the .NET Framework's assembly usage logs (CLR_v4.0\UsageLogs\<program>.log)
  cryptnet-url-cache     Parse CryptoAPI's URL cache (certutil -urlcache downloads, CRLs and OCSP responses)
  defender-history       Parse Defender detection history
  defender-logs          Parse Defender MPLog and MPDetection logs
  defender-quarantine    Parse Defender quarantine
  firewall               Parse Windows Firewall logs (pfirewall.log and pfirewall.log.old)
  group-policy           Read cached, local and SYSVOL Group Policy files
  help                   Print this message or the help of the given subcommand(s)
  iis                    Parse IIS W3C and HTTPERR logs and optionally evaluate Sigma rules
  jump-lists             Parse Jump Lists
  lnk                    Parse shortcuts
  notepad-tabs           Parse Windows 11 Notepad's saved tabs and windows (TabState and WindowState)
  outlook                Parse Outlook PST, OST, MSG and OFT files
  pca                    Parse Windows 11 Program Compatibility Assistant logs
  powershell-history     Parse PowerShell command history (PSReadLine)
  powershell-transcript  Parse PowerShell transcripts (Start-Transcript and transcription policy)
  prefetch               Parse Prefetch files
  rdp-cache              Parse RDP bitmap caches (Cache????.bin and bcache*.bmc) and save their screen tiles as images
  recycle-bin            Parse Recycle Bin index files ($I files)
  remote-access          Parse AnyDesk, TeamViewer, Splashtop, RustDesk, Atera and ScreenConnect logs
  scheduled-tasks        Parse scheduled task definitions (Windows\System32\Tasks XML, Windows\Tasks .job files and exports)
  shell-history          Parse Unix shell, Python and Node.js command histories (Git Bash and WSL)
  thumbcache             Parse Windows thumbnail caches (thumbcache_*.db) and save their images
  web-access-logs        Parse Apache, Nginx and Tomcat access logs and optionally evaluate Sigma rules
  wmi-repository         Inventory WMI repository classes, instances and permanent event subscriptions

Options:
  -h, --help  Print help
```

## `parse-file clr-usage-logs` { #parse-file-clr-usage-logs }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file clr-usage-logs <INPUT> [OPTIONS]

Read the logs the .NET Framework 4 runtime writes for Auto NGen: UsageLogs\<program>.log in the
CLR_v4.0, CLR_v4.0_32 and CLR_v4.0_ARM64 folders of each profile's AppData\Local\Microsoft. One row
per log, with the program it is named after, the user from the profile path and the GAC assemblies
and native images the program loaded. The logs hold no times.

Input:
  -d, --directory <DIR>  Directory to search recursively for CLR usage logs (.log files in Microsoft\CLR_*\UsageLogs folders)
  -f, --file <FILE>      File path to one CLR usage log

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
  -C, --clobber             Overwrite files when saving

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file clr-usage-logs -d evidence/ -o clr-usage-logs.csv
juntei parse-file clr-usage-logs -f Users/analyst/AppData/Local/Microsoft/CLR_v4.0/UsageLogs/powershell.exe.log -t json
```

หนึ่งเรคคอร์ดต่อหนึ่งล็อก พร้อมโปรแกรมที่เป็นที่มาของชื่อล็อก ผู้ใช้จากพาธของโปรไฟล์ สถาปัตยกรรมของ runtime
และ binding context, assembly ใน GAC และ native image จากบรรทัดในล็อก ล็อกไม่มีเวลา ให้อ่านเวลาจาก `$MFT`
ของไฟล์แทน สรุปจะแสดงรายชื่อผู้ใช้และโปรแกรม ดู [บันทึกการใช้งาน .NET CLR](../artifacts/clr-usage-logs.md)

## `parse-file cryptnet-url-cache` { #parse-file-cryptnet-url-cache }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file cryptnet-url-cache <INPUT> [OPTIONS]

Read the MetaData and Content files of each CryptnetUrlCache folder: the URL, last sync time and HTTP
response details of everything CryptoAPI and certutil -urlcache downloaded, with the content's hashes.

Input:
  -d, --directory <DIR>  Directory to search recursively for CryptnetUrlCache folders
  -f, --file <FILE>      File path to one MetaData file (its Content file is read from ..\Content)

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
  -C, --clobber             Overwrite files when saving

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file cryptnet-url-cache -d evidence/ -o cryptnet-url-cache.csv
juntei parse-file cryptnet-url-cache -f CryptnetUrlCache/MetaData/42144B09D3FB4C625C8B9515846C4CD0 -t jsonl
```

หนึ่งเรคคอร์ดต่อหนึ่งรายการในแคช พร้อม URL เวลาซิงก์ครั้งล่าสุด (UTC) รายละเอียดการตอบกลับของเซิร์ฟเวอร์
และชนิดกับแฮชของเนื้อหา สรุปจะแสดงการดาวน์โหลดที่ไม่ใช่ข้อมูลใบรับรอง เช่น ไฟล์ที่ดึงมาด้วย
`certutil -urlcache` ดู [CryptnetUrlCache](../artifacts/cryptnet-url-cache.md)

## `parse-file defender-history` { #parse-file-defender-history }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file defender-history <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Directory to search recursively for detection history files (Scans\History\Service\DetectionHistory\<nn>\<GUID>)
  -f, --file <FILE>      File path to one detection history file (DetectionHistory\<nn>\<GUID>)

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
  -C, --clobber             Overwrite files when saving

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file defender-history -d evidence/ -o defender-history.csv
juntei parse-file defender-history -f DetectionHistory/02/6AFE33A0-19BA-4FFF-892F-B700539D7D63 -t jsonl
```

หนึ่งระเบียนต่อหนึ่งทรัพยากรของการตรวจจับแต่ละครั้ง รวมถึงภัยคุกคามที่ Defender ไม่เคยกักกัน ดู
[ประวัติการตรวจจับของ Defender](../artifacts/defender-history.md)

## `parse-file defender-logs` { #parse-file-defender-logs }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file defender-logs <INPUT> [OPTIONS]

Read the protection logs (MPLog-*.log) and detection logs (MPDetection-*.log) in
ProgramData\Microsoft\Windows Defender\Support.

Input:
  -d, --directory <DIR>  Directory to search recursively for Defender logs (MPLog-*.log and MPDetection-*.log)
  -f, --file <FILE>      File path to one Defender log (MPLog-*.log or MPDetection-*.log)

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
  -C, --clobber             Overwrite files when saving

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file defender-logs -d evidence/ -o defender-logs.csv
juntei parse-file defender-logs -f MPLog-20220310-113238.log -t jsonl
```

หนึ่งเรคคอร์ดต่อหนึ่งรายการที่ล็อกการป้องกันและล็อกการตรวจจับของ Defender เขียนไว้ ได้แก่ โปรแกรมที่ถูกสแกน
การตรวจจับและสิ่งที่ดำเนินการกับการตรวจจับนั้น บรรทัดคำสั่ง การค้นหาบนคลาวด์พร้อมแฮช ไฟล์ที่ถูกบล็อก การตรวจสอบพฤติกรรม
ข้อยกเว้น และการเริ่มทำงานและเวอร์ชันของบริการ ดู
[บันทึกการป้องกันของ Defender](../artifacts/defender-logs.md)

## `parse-file defender-quarantine` { #parse-file-defender-quarantine }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file defender-quarantine <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Directory to search recursively for Defender quarantine folders (a volume, a Quarantine folder, a collection of hosts)
  -f, --file <FILE>      File path to one quarantine entry (Quarantine\Entries\{GUID})

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
      --extract <DIR>       Write quarantined files (likely malware, never run) with a .quarantined extension
  -C, --clobber             Overwrite files when saving or extracting

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file defender-quarantine -d evidence/ -o quarantine.csv
juntei parse-file defender-quarantine -d evidence/ -o quarantine.csv --extract isolated-output/
```

การแยกไฟล์ออกมา (extraction) จะเก็บรักษาสตรีมความปลอดภัยแบบไบนารีไว้ และยังสร้างรายงาน `.security_descriptor.txt` ที่อ่านได้
ซึ่งแสดงความเป็นเจ้าของ สิทธิ์ และ SDDL ดู [ข้อมูลที่ Defender กักกัน](../artifacts/defender-quarantine.md)

## `parse-file firewall` { #parse-file-firewall }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file firewall <INPUT> [OPTIONS]

Read Windows Firewall's text logs: pfirewall.log and pfirewall.log.old in
Windows\System32\LogFiles\Firewall, or a log at another path. One row per allowed connection,
dropped packet or lost-events line, each read by the log's #Fields header. Times stay as written, in
the computer's local time.

Input:
  -d, --directory <DIR>  Directory to search recursively for Windows Firewall logs (pfirewall.log, pfirewall.log.old and .log or .old files with the firewall's header)
  -f, --file <FILE>      File path to one Windows Firewall log

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
  -C, --clobber             Overwrite files when saving

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file firewall -d evidence/ -o firewall.csv
juntei parse-file firewall -f Windows/System32/LogFiles/Firewall/pfirewall.log -t jsonl
```

หนึ่งเรคคอร์ดต่อหนึ่งบรรทัดของล็อก ได้แก่ การเชื่อมต่อแต่ละรายการที่ไฟร์วอลล์อนุญาต แพ็กเก็ตแต่ละรายการที่ไฟร์วอลล์ทิ้ง
และบรรทัด lost-events โดยอ่านตามส่วนหัว `#Fields` ของล็อกนั้นเอง และเก็บเวลาตามที่เขียนไว้เป็นเวลาท้องถิ่นของคอมพิวเตอร์
สรุปจะแสดงแหล่งที่มาของแพ็กเก็ตที่ถูกทิ้ง และการเชื่อมต่อขาเข้าที่ได้รับอนุญาตแยกตามพอร์ตภายในเครื่อง ดู
[บันทึกของไฟร์วอลล์ Windows](../artifacts/firewall.md)

## `parse-file group-policy` { #parse-file-group-policy }

[ไฟล์นโยบายกลุ่ม](../artifacts/group-policy.md#files) — นโยบายภายในเครื่อง แม่แบบในแคช การตั้งค่ารีจิสทรี แม่แบบความปลอดภัย การกำหนดลักษณะ และการลงทะเบียนสคริปต์

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file group-policy <INPUT> [OPTIONS]

Read GPT.ini, Registry.pol, GptTmpl.inf, preference XML, policy comments and script registrations.

Input:
  -d, --directory <DIR>  Directory to search recursively for Group Policy evidence
  -f, --file <FILE>      Path to one input file

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. With -t and without -o, the records are written to stdout
  -C, --clobber             Overwrite files when saving

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```shell
juntei parse-file group-policy -d evidence/ -o GroupPolicy.csv
juntei parse-file group-policy -f Registry.pol -t jsonl
```

## `parse-file iis` { #parse-file-iis }

อ่านคำขอแต่ละรายการในบันทึก IIS W3C ตามหัวฟิลด์ที่ใช้อยู่ในขณะนั้น เวลาเป็น UTC พาธและคิวรีคงรูปแบบการเข้ารหัสเดิม ตรวจสอบหลักฐานได้จากไฟล์ต้นทางและเลขบรรทัด

ใช้ไฟล์ `.log` ของ IIS ที่มี `cs-uri-stem` ในส่วนหัว `#Fields:` โดย Juntei จะข้ามแถวก่อนส่วนหัวแรกที่รองรับ

Juntei อ่านบันทึกข้อผิดพลาดของ HTTP.sys ใน `Windows/System32/LogFiles/HTTPERR` ได้เช่นกัน หากส่วนหัว `#Fields:` ระบุ `cs-uri` และ `s-reason` ให้กรอง `LogType` ด้วยค่า `HTTPERR` แล้วตรวจสอบ `ErrorReason` และ `QueueName` ข้อผิดพลาดอาจเกิดก่อนที่คำขอจะไปถึง IIS หากไม่มีรหัสสถานะ จะสรุปผลไม่ได้ กฎ Sigma ตรวจสอบแต่ละระเบียนแยกกันและไม่นำข้อผิดพลาดเหล่านี้ไปวิเคราะห์ความสัมพันธ์ของคำขอ IIS

`LoggedURI` เก็บค่า `cs-uri` ทั้งหมดตามที่ HTTP.sys บันทึกไว้ HTTP.sys อาจถอดรหัสหรือตัดทอนค่านี้แล้ว การแบ่งเป็น `URIStem` และ `URIQuery` ที่ `?` ตัวแรกจึงเป็นเพียงการประมาณ

หากระเบียน HTTPERR ตรงกับกฎพื้นฐานที่กฎสหสัมพันธ์แบบกำหนดเองอ้างถึง ระบบจะแสดงคำเตือนหนึ่งครั้งต่อการสแกนพร้อมจำนวนการแจ้งเตือนที่ถูกระงับ หากต้องการเก็บการแจ้งเตือนแต่ละรายการ ให้เพิ่ม `generate: true` ในบล็อก `correlation` ของ Sigma ระเบียน HTTPERR จะยังคงถูกแยกออกจากการวิเคราะห์สหสัมพันธ์

กฎ IIS2heal ตรวจหา User-Agent ที่น่าสงสัย ส่วนของเพย์โหลด และเส้นทางที่อาจเป็นเว็บเชลล์ กฎความสัมพันธ์ข้อหนึ่งมองหาการเปลี่ยนเส้นทางหรือการปฏิเสธที่ตามด้วยการตอบกลับ `200` ภายในเวลาไม่ถึง 30 นาทีสำหรับไคลเอนต์และเว็บไซต์เดียวกัน เส้นทางทั้งสองต้องเขียนต่างกันแต่ตรงกันหลังปรับให้อยู่ในรูปมาตรฐาน คำขอที่สองต้องมีค่า `-` ในคอลัมน์ `cs-username` หากไม่มีคอลัมน์นี้จะไม่เข้าเงื่อนไข

```sh
juntei parse-file iis -d evidence -o iis-results --sigma
juntei parse-file iis -f httperr1.log -o http-errors --sigma
juntei parse-file iis -f u_ex261210.log -o json-results -t jsonl --sigma-rules local-rules
juntei auto-parse -d evidence -o parsed --sigma
```

เลือกสแกนด้วย Sigma เพื่อตรวจหาตัวบ่งชี้คำขอ NemesIIS และ IIS2Bleed ได้ การสำรวจระบบหรือความพยายามที่ล้มเหลวอาจทำให้เกิดการแจ้งเตือน ควรตรวจสอบสถานะ HTTP และหลักฐานบนเครื่องเพื่อยืนยันการรันโค้ด `--sigma-rules` โหลดกฎความสัมพันธ์ (correlation) ของ Sigma ได้ด้วย กฎความสัมพันธ์ IIS2Bleed ที่มาพร้อมกันจะแจ้งเตือนเมื่อมีคำขอชื่อสั้นแบบ 8.3 ตามด้วยการตอบกลับแบบช่วงไบต์ไปยังไคลเอนต์เดียวกัน Juntei จับคู่คำขอตามเซิร์ฟเวอร์และเว็บไซต์ หาก IIS ไม่บันทึกข้อมูลเหล่านี้ ให้แยกไดเรกทอรีตามเว็บไซต์และเก็บไฟล์บันทึกทุกช่วงเวลาของเว็บไซต์เดียวกันไว้ด้วยกัน

[กฎ IIS ที่ใช้ร่วมกัน](https://github.com/Yamato-Security/iis-sigma-rules) ตรวจหา SQL injection, cross-site scripting, การแทรกคำสั่งระบบปฏิบัติการ, การข้ามไดเรกทอรี และการปลอมคำขอฝั่งเซิร์ฟเวอร์ใน URI ที่ถอดรหัสแล้ว กฎตรวจเพย์โหลดทั้งหกข้อจะข้ามการตอบกลับ `404` ทั่วไป แต่จะแจ้งเตือนเมื่อเพย์โหลดตรงเงื่อนไขและได้รับ `404.5`, `404.11`, `404.18` หรือ `404.19` เพราะตัวกรองคำขอของ IIS อาจบล็อกความพยายามนั้นไว้ เก็บฟิลด์ `sc-substatus` เมื่อต้องส่งออกบันทึก บันทึก W3C มาตรฐานไม่มีเนื้อหาของคำขอ POST

กฎเหล่านี้ยังตรวจหารูปแบบการกำหนดเส้นทางที่เกี่ยวข้องกับ ProxyShell บน Exchange คำขอ POST ที่ผิดปกติไปยังทรัพยากรแบบคงที่ของ Exchange ร่องรอยของ ToolShell บน SharePoint การค้นหาชื่อไฟล์แบบ 8.3 ด้วยอักขระตัวแทน และคำขอ POST ไปยังปลายทาง Bash ของ F5 iControl จากบันทึก IIS หากมีฟิลด์ `cs-uri-query` และ `cs(Referer)` ให้เก็บไว้ด้วย

กฎอื่น ๆ จะระบุคำขอไปยังพาธที่มีข้อมูลสำคัญ การบังคับเรียกดู สคริปต์ในโฟลเดอร์อัปโหลด และตัวระบุ User-Agent ของเครื่องมือสแกน การตอบกลับ `304` ไม่มีเนื้อหาไฟล์ คำขอ `PUT` ที่สำเร็จไปยังพาธสคริปต์มีลำดับความสำคัญสูงกว่าการใช้ `MOVE` หรือ `COPY` ผ่าน WebDAV ตรวจสอบกิจกรรมของไฟล์เพื่อระบุปลายทาง กฎตรวจการเดารหัสผ่านจะแจ้งเตือนเมื่อไคลเอนต์เดียวเข้าสู่ระบบ IIS บนไซต์เดียวกันไม่สำเร็จอย่างน้อย 20 ครั้งภายในห้านาที

กฎ CVE-2026-105519 ตรวจ `cs-uri-stem` และ `cs-uri-query` ร่วมกันเพื่อหารูปแบบการย้อนขึ้นไปยังไดเรกทอรีระดับบนตรงรอยต่อระหว่างพาธกับคิวรี กฎจะแจ้งเตือนแม้เซิร์ฟเวอร์จะส่งข้อผิดพลาดกลับมา การตอบกลับ `200` เพียงอย่างเดียวยืนยันไม่ได้ว่ามีการข้ามการตรวจสอบสิทธิ์สำเร็จ

Juntei ข้ามทราฟฟิกในบันทึก IIS ที่ระบุได้ว่าเป็น FTP, SMTP หรือ NNTP เนื่องจากเซิร์ฟเวอร์ที่มีผู้ใช้มากอาจบันทึกคำขอได้หลายล้านรายการ [`super-timeline`](super-timeline.md) จึงเพิ่มเฉพาะการแจ้งเตือน Sigma โดยค่าเริ่มต้น ใช้ `--include-iis-requests` เพื่อเพิ่มคำขอทั้งหมด

สำหรับ Apache, Nginx และ Tomcat ให้ใช้ [`parse-file web-access-logs`](#parse-file-web-access-logs) ซึ่งเขียนคอลัมน์คำขอชุดเดียวกันและรันกฎที่ไม่ได้ใช้กับ IIS เท่านั้น

[IIS W3C](https://learn.microsoft.com/en-us/iis/configuration/system.applicationhost/sites/site/logfile/) · [Sigma / NemesIIS](https://github.com/Yamato-Security/juntei/blob/dev/THIRD_PARTY_NOTICES/iis/README.md)

## `parse-file jump-lists` { #parse-file-jump-lists }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file jump-lists <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Directory to search recursively for jump lists (*.automaticDestinations-ms, *.customDestinations-ms)
  -f, --file <FILE>      File path to one jump list
      --code-page <CP>   Code page of text in links that isn't Unicode: the system's ANSI code page (932 for Japanese) [default: 1252]

Output:
  -o, --output <PATH>       Save every entry: a directory of CSV tables, or a file (json, jsonl)
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, json and jsonl are written to stdout
  -C, --clobber             Overwrite files when saving

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file jump-lists -d evidence/ -o jump-lists
juntei parse-file jump-lists -f sample.automaticDestinations-ms -t jsonl | jq .
```

ดู [Jump Lists](../artifacts/jump-lists.md)

## `parse-file lnk` { #parse-file-lnk }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file lnk <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Directory to search recursively for shortcuts (*.lnk)
  -f, --file <FILE>      File path to one shortcut
      --code-page <CP>   Code page of text that isn't Unicode: the system's ANSI code page (932 for Japanese) [default: 1252]

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
  -C, --clobber             Overwrite files when saving

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file lnk -d evidence/ -o lnk.csv
juntei parse-file lnk -f suspicious.lnk -t jsonl | jq .
```

ดู [ทางลัด LNK](../artifacts/lnk.md)

## `parse-file notepad-tabs` { #parse-file-notepad-tabs }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file notepad-tabs <INPUT> [OPTIONS]

Read the files Windows 11 Notepad keeps its session in (LocalState\TabState and WindowState in its
package folder): each tab's file path, encoding, settings and text, with unsaved edits replayed, and
each window's tab order and position.

Input:
  -d, --directory <DIR>  Directory to search recursively for Notepad's TabState and WindowState folders
  -f, --file <FILE>      File path to one tab or WindowState file (the files of the same tab or window beside it are read too)

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
  -C, --clobber             Overwrite files when saving

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file notepad-tabs -d evidence/ -o notepad-tabs.csv
juntei parse-file notepad-tabs -f LocalState/TabState/a5fe7595-b7c3-4a7a-9c86-a14c41a5812d.bin -t jsonl
```

หนึ่งเรคคอร์ดต่อหนึ่งแท็บ และหนึ่งเรคคอร์ดต่อสำเนา WindowState แต่ละชุด แท็บแสดงพาธ การเข้ารหัส และอักขระขึ้นบรรทัดใหม่ของไฟล์ที่บันทึกไว้ การตั้งค่า และข้อความของแท็บ โดยเล่นซ้ำการแก้ไขที่ยังไม่ได้บันทึกซึ่ง Notepad เก็บไว้ต่อท้ายข้อความ หน้าต่างแสดงแท็บของตนตามลำดับ แท็บที่ใช้งานอยู่ และตำแหน่งและขนาดของหน้าต่าง สรุปจะแสดงทุกแท็บที่มีข้อความที่ยังไม่ได้บันทึก ดู [แท็บของ Notepad](../artifacts/notepad-tabs.md)

## `parse-file outlook` { #parse-file-outlook }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file outlook <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Directory to search recursively for Outlook files (*.pst, *.ost, *.msg, *.oft)
  -f, --file <FILE>      File path to one PST, OST, MSG or OFT file (told apart by its contents, whatever its name)
      --code-page <CP>   Code page of text that isn't Unicode, for items that don't give theirs: the system's ANSI code page (932 for Japanese) [default: 1252]

Output:
  -o, --output <PATH>              Save every row: a directory of CSV tables, or a file (json, jsonl)
  -t, --output-type <TYPE>         Output type: csv (default), json, jsonl. Without -o, json and jsonl rows are written to stdout
      --properties                 Also write every property of the stores, folders, items, recipients and attachments (the Properties table)
      --extract-attachments <DIR>  Write each attachment's data once to DIR, named by its SHA-256 (attachments can be malware: never run them)
  -C, --clobber                    Overwrite files when saving or extracting

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file outlook -d Users -o outlook-csv
juntei parse-file outlook -f mailbox.ost -t jsonl | jq 'select(.Table == "Items")'
juntei parse-file outlook -f invoice.msg -o msg-csv --properties --extract-attachments isolated-output/
```

ตารางที่ได้คือ ไฟล์ที่อ่าน โฟลเดอร์ของไฟล์เหล่านั้น รายการทุกรายการ (รวมถึงรายการที่ซ่อนอยู่ของโฟลเดอร์
และรายการที่ฝังอยู่ในสิ่งที่แนบ) ผู้รับ สิ่งที่แนบ ผู้ติดต่อ รายการปฏิทิน และงาน และเมื่อใช้ `--properties`
จะได้คุณสมบัติทุกตัวตามที่จัดเก็บไว้ ดู [Outlook](../artifacts/outlook.md)

## `parse-file pca` { #parse-file-pca }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file pca <INPUT> [OPTIONS]

Read PcaAppLaunchDic.txt (each program's last launch) and PcaGeneralDb0.txt and PcaGeneralDb1.txt
(abnormal exits and other compatibility events) in C:\Windows\appcompat\pca.

Input:
  -d, --directory <DIR>  Directory to search recursively for PcaAppLaunchDic.txt and PcaGeneralDb<n>.txt
  -f, --file <FILE>      File path to one PCA log (PcaAppLaunchDic.txt or PcaGeneralDb<n>.txt)

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
  -C, --clobber             Overwrite files when saving

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file pca -d evidence/ -o pca.csv
juntei parse-file pca -f PcaAppLaunchDic.txt -t jsonl
```

หนึ่งเรคคอร์ดต่อหนึ่งบรรทัดของ launch dictionary (การเปิดใช้ครั้งล่าสุดของแต่ละโปรแกรม) และของฐานข้อมูลทั่วไป
(การออกที่ผิดปกติ ไดรเวอร์ที่ถูกบล็อก ตัวติดตั้งที่ล้มเหลว และการเรียก resolver) พร้อมเวลา UTC ตามที่เขียนไว้ ดู
[บันทึกของตัวช่วยความเข้ากันได้ของโปรแกรม](../artifacts/pca.md)

## `parse-file powershell-history` { #parse-file-powershell-history }

```text
Usage: juntei parse-file powershell-history <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find PSReadLine history files (PSReadLine\*_history.txt)
  -f, --file <FILE>      Parse one history file, including a renamed copy

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  csv (default), json, jsonl
  -C, --clobber             Overwrite files when saving

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file powershell-history -d evidence/ -o powershell-history.csv
juntei parse-file powershell-history -f copied-history.txt -t jsonl
```

เมื่อไม่มี `-o` ให้ระบุ `-t` เพื่อเขียนระเบียนไปยัง stdout หากไม่มีทั้งสองตัวเลือก คำสั่งจะแสดงสรุป `json` เขียนอ็อบเจ็กต์แยกกันที่จัดรูปแบบให้อ่านง่าย ส่วน `jsonl` เขียนหนึ่งอ็อบเจ็กต์ต่อบรรทัด คำสั่งเดี่ยวไม่มีตัวเลือก `-Z` ดูการเข้ารหัสและการตีความได้ที่ [ประวัติ PowerShell](../artifacts/powershell-history.md)

## `parse-file powershell-transcript` { #parse-file-powershell-transcript }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file powershell-transcript <INPUT> [OPTIONS]

Read the transcripts that Start-Transcript and transcription policy write
(PowerShell_transcript.<computer>.<id>.<time>.txt): each session's header, commands, output and end.

Input:
  -d, --directory <DIR>  Directory to search recursively for PowerShell_transcript.*.txt
  -f, --file <FILE>      File path to one PowerShell transcript (any name)

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
  -C, --clobber             Overwrite files when saving

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file powershell-transcript -d evidence/ -o transcripts.csv
juntei parse-file powershell-transcript -f transcript-copy.txt -t jsonl
```

หนึ่งเรคคอร์ดต่อการเริ่มเซสชัน คำสั่ง (พร้อมเอาต์พุต) และการสิ้นสุดเซสชัน พร้อมเวลาที่ PowerShell
เขียนไว้ตามเวลาท้องถิ่นของคอมพิวเตอร์ คำสั่งจะมีเวลาก็ต่อเมื่อมีส่วนหัวการเรียกใช้ (invocation header) เท่านั้น ดู
[ทรานสคริปต์ PowerShell](../artifacts/powershell-transcripts.md)

## `parse-file prefetch` { #parse-file-prefetch }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file prefetch <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Directory to search recursively for prefetch files (*.pf)
  -f, --file <FILE>      File path to one prefetch file

Records:
  -T, --timeline  One record per execution (the last 8 run times of every file), sorted by time

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. With -t and without -o, records are written to stdout
  -C, --clobber             Overwrite files when saving

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file prefetch -d evidence/ -o prefetch.csv
juntei parse-file prefetch -d evidence/ -T -o prefetch-timeline.csv
```

ดู [Prefetch](../artifacts/prefetch.md)

## `parse-file rdp-cache` { #parse-file-rdp-cache }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file rdp-cache <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Directory to search recursively for RDP bitmap caches (Cache????.bin, bcache*.bmc)
  -f, --file <FILE>      File path to one RDP bitmap cache file

Output:
  -o, --output <FILE>       Save every tile's record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
  -x, --extract <DIR>       Save each cache file's tiles as BMP images (for RdpCacheStitcher) and a PNG collage, a folder per cache file
      --collage-only        With --extract, save only the collages
      --collage-width <N>   Tiles per row of the collages [default: 64]
  -C, --clobber             Overwrite files when saving or extracting

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file rdp-cache -d evidence/ -o rdp-cache.csv --extract rdp-cache/
juntei parse-file rdp-cache -f Cache0000.bin --extract rdp-cache/ --collage-only
```

ดู [แคชบิตแมปของ RDP](../artifacts/rdp-cache.md)

## `parse-file recycle-bin` { #parse-file-recycle-bin }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file recycle-bin <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Directory to search recursively for Recycle Bin index files ($I files)
  -f, --file <FILE>      File path to one $I file

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
  -C, --clobber             Overwrite files when saving

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file recycle-bin -d evidence/ -o recycle-bin.csv
juntei parse-file recycle-bin -f '$IABC123.docx' -t jsonl | jq .
```

ดู [ถังรีไซเคิล](../artifacts/recycle-bin.md)

## `parse-file remote-access` { #parse-file-remote-access }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file remote-access <INPUT> [OPTIONS]

Read connection_trace.txt, file_transfer_trace.txt and *.trace (AnyDesk), Connections_incoming.txt,
Connections.txt and TeamViewer*_Logfile.log (TeamViewer), SPLog.txt and FTCLog.txt (Splashtop),
the logs in a RustDesk folder, Atera's package logs (Packages\AgentPackage*\log.txt) and a
ScreenConnect client's user.config.

Input:
  -d, --directory <DIR>  Directory to search recursively for AnyDesk, TeamViewer, Splashtop, RustDesk, Atera and ScreenConnect logs
  -f, --file <FILE>      File path to one log (connection_trace.txt, ad_svc.trace, Connections_incoming.txt, TeamViewer15_Logfile.log, SPLog.txt…)
  -a, --all-lines        Include every log line, not only connections, sessions, addresses and file transfers

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
  -C, --clobber             Overwrite files when saving

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file remote-access -d evidence/ -o remote-access-logs.csv
juntei parse-file remote-access -f "C:/ProgramData/AnyDesk/connection_trace.txt" -t jsonl
```

หนึ่งเรคคอร์ดต่อการเชื่อมต่อ คำขอเซสชัน ID หรือที่อยู่ระยะไกล การยืนยันตัวตน การถ่ายโอนไฟล์ คำสั่ง และ
การสิ้นสุดเซสชันแต่ละรายการ แต่ละเรคคอร์ดมีบรรทัดตามที่เขียนไว้ เวลาตามที่เขียนไว้ และข้อมูลว่าเวลา UTC ได้มาอย่างไร ดู
[บันทึกของเครื่องมือเข้าถึงระยะไกล](../artifacts/remote-access-logs.md)

## `parse-file shell-history` { #parse-file-shell-history }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file shell-history <INPUT> [OPTIONS]

Read .bash_history, .sh_history (bash or ksh93), .zsh_history, .zhistory, fish_history (in
.local\share\fish), .python_history and .node_repl_history in user profiles and WSL home folders:
one row per command, with the time the shell wrote for it (bash time stamps, zsh EXTENDED_HISTORY,
fish).

Input:
  -d, --directory <DIR>  Directory to search recursively for history files in user profiles and WSL home folders
  -f, --file <FILE>      File path to one history file (another name is recognized by its content)

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
  -C, --clobber             Overwrite files when saving

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file shell-history -d evidence/ -o shell-history.csv
juntei parse-file shell-history -f copied/.zsh_history -t jsonl
```

หนึ่งเรคคอร์ดต่อรายการประวัติหนึ่งรายการ ตามลำดับในไฟล์ พร้อมผู้ใช้ ดิสทริบิวชัน WSL และเวลาที่เชลล์เขียนไว้
สำหรับรายการนั้น (เวลาประทับของ bash, `EXTENDED_HISTORY` ของ zsh และ fish) เป็น UTC รายการส่วนใหญ่ไม่มีเวลา
ดู [ประวัติเชลล์ Unix และ REPL](../artifacts/shell-history.md)

## `parse-file scheduled-tasks` { #parse-file-scheduled-tasks }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file scheduled-tasks <INPUT> [OPTIONS]

Read the Task Scheduler's task definitions (the XML files in Windows\System32\Tasks), Task Scheduler 1.0's
.job files (Windows\Tasks) and exported task XML: one record per action, with the task's registration details,
principal, settings and triggers, and a .job file's last run time, exit code and status.

Input:
  -d, --directory <DIR>  Directory to search recursively for Windows\System32\Tasks folders and Windows\Tasks\*.job files (or a copied Tasks folder)
  -f, --file <FILE>      File path to one task file, .job file or exported task XML

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
  -C, --clobber             Overwrite files when saving

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file scheduled-tasks -d evidence/ -o scheduled-tasks.csv
juntei parse-file scheduled-tasks -f exported-task.xml -t jsonl
juntei parse-file scheduled-tasks -f At1.job -t json
```

หนึ่งเรคคอร์ดต่อ action หนึ่งรายการของแต่ละงาน (งานที่ไม่มี action ได้หนึ่งเรคคอร์ด) พร้อมคำสั่งหรือ COM
handler บัญชีที่ใช้รัน ทริกเกอร์ที่เขียนเป็นคำอธิบาย การตั้งค่าทุกรายการ และรายละเอียดการลงทะเบียน
ไฟล์ `.job` ของ Task Scheduler 1.0 (`Windows\Tasks\*.job`) ใช้คอลัมน์เดียวกัน และเพิ่มเวลาที่ทำงานครั้งล่าสุด
(เวลาท้องถิ่น) รหัสการออก (exit code) และสถานะ แต่ไม่ได้บันทึกบัญชีไว้ เวลาคงไว้ตามที่เขียน
พร้อมระบุเขตเวลาที่ใช้อ้างอิง สรุปจะแสดงรายการคำสั่งที่งานนอก `\Microsoft\` รัน
ดู [ไฟล์งานตามกำหนดเวลา](../artifacts/scheduled-tasks.md)

## `parse-file thumbcache` { #parse-file-thumbcache }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file thumbcache <INPUT> [OPTIONS]

Read Explorer's thumbnail caches (thumbcache_16.db to thumbcache_2560.db, thumbcache_sr.db, thumbcache_wide.db,
thumbcache_exif.db, thumbcache_wide_alternate.db, thumbcache_custom_stream.db) and thumbcache_idx.db from
Windows Vista to Windows 11: one row per cached entry with its cache ID, image type, size, SHA-256 and checksum
results. Windows Search keeps the same cache ID for each indexed file (System.ThumbnailCacheId).

Input:
  -d, --directory <DIR>  Directory to search recursively for thumbnail caches (thumbcache_*.db)
  -f, --file <FILE>      File path to one thumbnail cache file or thumbcache_idx.db (a cache file is read with the thumbcache_idx.db beside it)

Output:
  -o, --output <FILE>       Save every entry's record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
  -x, --extract <DIR>       Save each cached image as Windows stored it (BMP, JPEG or PNG), a folder per cache file
  -C, --clobber             Overwrite files when saving or extracting

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file thumbcache -d evidence/ -o thumbcache.csv --extract thumbnails/
juntei parse-file thumbcache -f Explorer/thumbcache_256.db -t jsonl
```

หนึ่งเรคคอร์ดต่อรูปขนาดย่อที่แคชไว้หนึ่งรูป พร้อม ID แคช ตัวระบุ ชนิดและขนาดของภาพ SHA-256 และผลว่าเช็กซัมของ
Windows ตรงกันหรือไม่ รวมถึงแคชที่เก็บ ID แคชเดียวกันซึ่งได้จาก `thumbcache_idx.db` `--extract` บันทึกภาพแต่ละภาพ
ตามที่ Windows จัดเก็บไว้ โดยแยกโฟลเดอร์ตามไฟล์แคช ID แคชคือ `System.ThumbnailCacheId` ของ Windows Search
ซึ่งเชื่อมโยงรูปขนาดย่อกับพาธของไฟล์ ดู [แคชรูปขนาดย่อ](../artifacts/thumbcache.md)

## `parse-file web-access-logs` { #parse-file-web-access-logs }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file web-access-logs <INPUT> -o <DIR> [OPTIONS]

Read the access logs of Apache httpd (including XAMPP), Nginx and Apache Tomcat in the Common and
Combined Log Formats, with or without a virtual host and extra fields, plain or gzip-compressed: one
request per line with its time in UTC and the logged UTC offset, in the request model of parse-file iis.

Input:
  -d, --directory <DIR>  Directory to search recursively for access logs (recognized by their content)
  -f, --file <FILE>      File path to one access log (plain text or gzip)
      --computer <NAME>  Computer name for the Comp column

Output:
  -o, --output <DIR>        Directory to save WebAccessLogs-Requests and WebAccessLogs-SigmaAlerts in
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl
  -C, --clobber             Replace existing result tables

Sigma:
      --sigma               Scan the requests with the bundled webserver Sigma rules that are not IIS-only
      --sigma-rules <PATH>  Also load webserver rules from a YAML file or directory (enables the scan)
      --rule-notices        Print source credits and license texts for the bundled rules

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file web-access-logs -d evidence/ -o web-logs --sigma
juntei parse-file web-access-logs -f access.log.2.gz -o web-logs -t jsonl
```

หนึ่งแถวต่อหนึ่งคำขอในรูปแบบ Common Log Format และ Combined Log Format ทั้งที่มีและไม่มี virtual host
และฟิลด์เพิ่มเติม ทั้งไฟล์ข้อความธรรมดาและไฟล์ที่บีบอัดด้วย gzip โดยใช้คอลัมน์คำขอเดียวกับ `parse-file iis` ได้แก่
เวลาเป็น UTC พร้อมออฟเซ็ตที่บันทึกไว้ ไคลเอนต์ คำขอที่แยกเป็นเมธอด พาธ และคิวรี สถานะ ขนาด ผู้ใช้ user agent
และ referer อักขระหลีก (escape) จะถูกถอดรหัส และ `Raw` เก็บบรรทัดไว้ตามที่บันทึก บรรทัดที่ไม่ใช่บรรทัดของล็อกการเข้าถึง
ยังคงได้แถวของตัวเองพร้อมเหตุผลใน `Problems` อินพุตแบบไดเรกทอรีจะจดจำล็อกจากเนื้อหาของไฟล์ `--sigma` สแกนคำขอ
ด้วยกฎเว็บเซิร์ฟเวอร์ที่มาพร้อมกัน 21 ข้อที่ไม่ได้ใช้กับ IIS เท่านั้น ดู [บันทึกการเข้าถึงเว็บ](../artifacts/web-access-logs.md)

## `parse-file wmi-repository` { #parse-file-wmi-repository }

[คลังข้อมูล WMI](../artifacts/wmi-repository.md) · เนมสเปซ คลาส อินสแตนซ์ และความเชื่อมโยงระหว่างตัวกรองเหตุการณ์กับตัวรับเหตุการณ์

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file wmi-repository <INPUT> [OPTIONS]

Read offline WMI repository files together. Keep OBJECTS.DATA, INDEX.BTR and MAPPING1.MAP to
MAPPING3.MAP in the same directory. Each binding links to its filter and consumer by record ID
when both can be identified. A subscription record does not establish execution.

Input:
  -d, --directory <DIR>  Directory to search recursively for WMI repositories
  -f, --file <FILE>      One OBJECTS.DATA file beside its index and mapping files
      --computer <NAME>  Attribute these repositories to a known computer

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, write the records to stdout
  -C, --clobber             Overwrite the output file

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file wmi-repository -d evidence/ -o wmi.csv
juntei parse-file wmi-repository -f Repository/OBJECTS.DATA --computer LAB01 -o wmi.jsonl -t jsonl
```
