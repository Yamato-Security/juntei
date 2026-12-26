# บันทึกการเข้าถึงเว็บ { #web-access-logs }

## สิ่งที่ล็อกบันทึกไว้ { #what-the-logs-record }

Apache httpd, Nginx และ Apache Tomcat เขียนหนึ่งบรรทัดต่อหนึ่งคำขอลงในล็อกการเข้าถึง (access log) บน Windows
เซิร์ฟเวอร์เหล่านี้ถูกติดตั้งมากับ XAMPP หรือ WampServer ติดตั้งจากบิลด์ของ Apache Lounge และ nginx.org หรือมาเป็นส่วนหนึ่ง
ของแอปพลิเคชัน Java ที่รวม Tomcat มาด้วย การติดตั้งส่วนใหญ่ใช้รูปแบบเริ่มต้น ซึ่งทั้งหมดเป็นรูปแบบย่อยของ
Common Log Format:

```text
203.0.113.10 - analyst [26/Dec/2026:23:06:35 +0900] "GET /private/ HTTP/1.1" 200 42
host ident user [time] "request line" status bytes
```

- **Common** (`common` ใน Apache และ Tomcat): ที่อยู่ของไคลเอนต์ ident (แทบทุกครั้งเป็น `-`) ผู้ใช้จากการยืนยันตัวตน
  HTTP เวลาพร้อมออฟเซ็ต UTC ของเซิร์ฟเวอร์ บรรทัดคำขอ (request line) สถานะ และขนาดของเนื้อหาการตอบกลับ
- **Combined** (`combined` ในเซิร์ฟเวอร์ทั้งสาม): เหมือนกับ Common แล้วตามด้วยเฮดเดอร์ `Referer` และ `User-Agent`
  ในเครื่องหมายคำพูด
- **Virtual host**: `vhost_common` ของ Apache และ `vhost_combined` ของ Debian ใส่ชื่อไซต์หรือ `name:port`
  ไว้ข้างหน้า
- **ฟิลด์เพิ่มเติม**: ทุกอย่างที่รูปแบบแบบกำหนดเองเพิ่มต่อท้ายฟิลด์เหล่านี้ เช่น เวลาที่ใช้ จำนวนไบต์ของ mod_logio
  และที่อยู่ที่ถูกส่งต่อ (`"$http_x_forwarded_for"`) ซึ่งรูปแบบ `main` ใน `nginx.conf` ของ Nginx บน Windows เพิ่มเข้ามา

<span class="evidence-strength">ข้อสรุปที่ดีที่สุด:</span> ไคลเอนต์ที่ใช้ที่อยู่ตามที่บันทึกไว้ได้ส่งบรรทัดคำขอตามที่บันทึกไว้
ไปยังเซิร์ฟเวอร์ ณ เวลาที่บันทึก และเซิร์ฟเวอร์ตอบกลับด้วยสถานะและขนาดตามที่บันทึกไว้ ล็อกไม่ได้แสดงเนื้อหาของคำขอ
(request body) หรือสิ่งที่แอปพลิเคชันทำกับคำขอนั้น

## ตำแหน่งและการเก็บรวบรวม { #location-and-collection }

```text
C:\xampp\apache\logs\access.log
C:\xampp\tomcat\logs\localhost_access_log.<date>.txt
C:\wamp64\logs\access.log
C:\Apache24\logs\access.log
C:\Program Files\Apache Software Foundation\Apache2.4\logs\access.log
C:\nginx-<version>\logs\access.log
C:\Program Files\Apache Software Foundation\Tomcat <version>\logs\localhost_access_log.<date>.txt
```

ผู้ดูแลระบบมักย้ายล็อกไปไว้ในไดรฟ์อื่นหรือตั้งชื่อตามไซต์ Juntei จึงจดจำล็อกการเข้าถึงจากเนื้อหาของไฟล์ อินพุตแบบ
ไดเรกทอรีและ `auto-parse` จะอ่าน 16 KiB แรกของทุกไฟล์ที่ชื่อดูเหมือนล็อก ได้แก่ ไฟล์ `.log` และสำเนาที่ถูกหมุนเวียน
(`access.log.1`, `access.log.2.gz`) หรือไฟล์ที่มีคำว่า `access` ในชื่อ และไม่มีนามสกุล มีนามสกุล `.txt` หรือมีหมายเลข
หรือวันที่ของการหมุนเวียน (`access_log`, `ssl_access_log-20261226`, `localhost_access_log.2026-12-26.txt`)
ไฟล์จะถูกอ่านเมื่อ 16 บรรทัดแรกมีบรรทัดของล็อกการเข้าถึงอย่างน้อยหนึ่งบรรทัด และอย่างน้อยครึ่งหนึ่งของบรรทัดเหล่านั้น
เป็นบรรทัดของล็อกการเข้าถึง ล็อกข้อผิดพลาด ล็อก IIS และไฟล์ `.log` อื่น ๆ จึงไม่ถูกแตะต้อง สำเนาที่บีบอัดด้วย gzip
ก็ถูกอ่านด้วยวิธีเดียวกัน ใช้ `-f` สำหรับล็อกที่มีชื่ออื่น

เซิร์ฟเวอร์ระบุได้จากชื่อไฟล์ (`nginx_access.log`, `tomcat_access.log`, `<prefix>_access_log.<date>.txt` ของ Tomcat)
หรือจากโฟลเดอร์ที่ใกล้ที่สุดในสี่ระดับเหนือไฟล์ที่มีชื่อบอกเซิร์ฟเวอร์ (`xampp\apache`, `Apache24`, `nginx-1.30.6`,
`Tomcat 10.1`, `apache-tomcat-10.1.63`, `wamp64`, `/var/log/nginx`, `/var/log/httpd`) ล็อกที่มีชื่ออื่นใน
โฟลเดอร์อื่นยังคงถูกอ่าน โดยมี `Server` ว่างเปล่า

ให้เก็บรวบรวมทั้งโฟลเดอร์ `logs` รวมถึงสำเนาที่ถูกหมุนเวียนและบีบอัด การเตรียมข้อมูลจากดิสก์อิมเมจ (staging) จะคัดลอก
ไฟล์ที่มี `access` ในชื่อจากโฟลเดอร์ของเซิร์ฟเวอร์ และไฟล์อื่นใดที่มีชื่อตามรูปแบบข้างต้นซึ่งส่วนต้นของไฟล์เป็นล็อกการเข้าถึง

## ข้อควรระวังสำหรับนักวิเคราะห์ { #analyst-cautions }

- **ที่อยู่ของไคลเอนต์คือที่อยู่ของการเชื่อมต่อ** หากอยู่หลัง reverse proxy หรือ load balancer ที่อยู่นี้จะเป็นของพร็อกซี
  เว้นแต่เซิร์ฟเวอร์ถูกตั้งค่าให้บันทึกที่อยู่ที่ถูกส่งต่อ (mod_remoteip, โมดูล realip ของ Nginx หรือ `RemoteIpValve`
  ของ Tomcat) ที่อยู่ที่ถูกส่งต่อมาจากเฮดเดอร์ที่ไคลเอนต์ใดก็ส่งได้
- **เวลาเป็นเวลาของคำขอ ไม่ใช่เวลาที่เขียน** Apache และ Tomcat บันทึกเวลาที่คำขอมาถึง ส่วน Nginx บันทึกเวลาที่คำขอ
  เสร็จสิ้น แต่ละบรรทัดถูกเขียนเมื่อคำขอเสร็จสิ้น คำขอที่ใช้เวลานานจึงอาจอยู่หลังคำขอที่ตามมาทีหลังทั้งที่มีเวลาก่อนกว่า
  เมื่อเรียงลำดับเหตุการณ์ ให้เรียงตาม `Timestamp` ไม่ใช่ตามบรรทัด
- **ชื่อผู้ใช้คือสิ่งที่ไคลเอนต์ส่งมา** `User` คือผู้ใช้จากการยืนยันตัวตน HTTP เมื่อสถานะเป็น `401` ชื่อนี้คือชื่อที่
  ไคลเอนต์ลองใช้ ไม่ใช่บัญชีที่ผ่านการตรวจสอบแล้ว
- **ล็อกไม่มีเนื้อหาของคำขอ** คำขอ POST ไปยังเว็บเชลล์จะแสดงเพียงพาธและคิวรี ให้ค้นหาตัวไฟล์เอง และการสร้างโปรเซส
  โดยบัญชีของเซิร์ฟเวอร์
- **สถานะและขนาดอธิบายการตอบกลับ** `404` หรือ `400` หมายความว่าการโจมตีไปไม่ถึงหน้าเว็บ ไม่ได้หมายความว่าไม่มีอะไร
  เกิดขึ้น `BytesSent` คือขนาดของเนื้อหาใน `common` และ `combined` (`-` เมื่อไม่มีเนื้อหา) และเป็นขนาดที่รวมเฮดเดอร์
  เมื่อรูปแบบบันทึก `%O`
- **อักขระหลีกถูกถอดรหัส** เซิร์ฟเวอร์เขียนเครื่องหมายคำพูด แบ็กสแลช และไบต์ที่ไม่ใช่ ASCII ที่พิมพ์ได้ในรูปอักขระหลีก
  (escape): Apache ใช้ `\"`, `\\` และ `\xhh` Nginx ใช้ `\xHH` (`\x22` สำหรับเครื่องหมายคำพูด) Tomcat ใช้ `\"`,
  `\\` และ `\uXXXX` Juntei ถอดรหัสอักขระเหล่านี้ ไบต์ที่ถูกหลีกซึ่งประกอบกันเป็น UTF-8 จะกลายเป็นอักขระ ส่วนอักขระ
  ควบคุมและไบต์ที่ไม่ใช่ UTF-8 จะถูกเขียนเป็น `\xhh` ด้วยเหตุนี้ `\x41` ในค่าใดค่าหนึ่งอาจเป็นข้อความที่ไคลเอนต์ส่งมา
  หรือเป็นไบต์ที่ถอดรหัสแล้วก็ได้ `Raw` เก็บบรรทัดไว้ตามที่บันทึก
- **บรรทัดคำขอแบบไบนารีไม่ใช่ HTTP** บรรทัดคำขออย่าง `\x16\x03\x01...` คือ TLS handshake ที่ส่งไปยังพอร์ต HTTP
  ธรรมดา ซึ่งมาจากเครื่องมือสแกนหรือไคลเอนต์ที่ตั้งค่าผิด
- **ชื่อเซิร์ฟเวอร์มาจากชื่อไฟล์และโฟลเดอร์** ชื่อนี้เป็นตัวกำหนดว่ากฎ Sigma เฉพาะเซิร์ฟเวอร์ข้อใดจะถูกใช้ ให้ตรวจสอบ
  `Server` สำหรับล็อกที่ถูกเปลี่ยนชื่อหรือย้ายที่

## วิเคราะห์ด้วย Juntei { #parse-with-juntei }

```text
Usage: juntei parse-file web-access-logs <INPUT> -o <DIR> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find access logs
  -f, --file <FILE>      Parse one access log (plain text or gzip)
      --computer <NAME>  Computer name for the Comp column

Output:
  -o, --output <DIR>        Save the result tables
  -t, --output-type <TYPE>  csv, json or jsonl
  -C, --clobber             Replace existing result tables

Sigma:
      --sigma               Scan the requests with the bundled webserver rules
      --sigma-rules <PATH>  Also load webserver rules
      --rule-notices        Print the bundled rules' credits and licenses
```

```bash
juntei parse-file web-access-logs -d evidence/ -o web-logs --sigma
juntei parse-file web-access-logs -f access.log.2.gz -o web-logs -t jsonl
juntei parse-file web-access-logs -d C/nginx/logs -o web-logs --sigma-rules local-rules
```

Juntei เขียน `WebAccessLogs-Requests` และเมื่อใช้ `--sigma` หรือ `--sigma-rules` จะเขียน `WebAccessLogs-SigmaAlerts` ด้วย
ลงในไดเรกทอรีเอาต์พุต เป็น CSV โดยค่าเริ่มต้น หรือเป็น JSON หรือ JSONL เมื่อใช้ `-t` เพิ่ม `-C` เพื่อแทนที่ตารางที่มีอยู่
เอาต์พุตจะไม่ถูกเขียนทับไฟล์อินพุตใด ๆ เลย แม้จะใช้ `-C` สรุปจะแสดงจำนวนล็อกแยกตามเซิร์ฟเวอร์ จำนวนคำขอ จำนวน
บรรทัดที่ไม่ใช่บรรทัดของล็อกการเข้าถึง และเมื่อมีการสแกน จะแสดงจำนวนกฎและรายการที่ตรงกับกฎด้วย

แต่ละบรรทัดกลายเป็นหนึ่งแถว เรียงทีละไฟล์ตามลำดับพาธ และทีละบรรทัด 64 บรรทัดแรกของไฟล์เป็นตัวตัดสินว่าบรรทัดใน
ไฟล์นั้นขึ้นต้นด้วย virtual host หรือไม่ เมื่อดูจากบรรทัดเดียวแล้วบอกไม่ได้ เช่น เมื่อทั้งไซต์และไคลเอนต์เป็นชื่อโฮสต์
บรรทัดที่ไม่ใช่บรรทัดของล็อกการเข้าถึงยังคงได้แถวของตัวเอง โดยมีเวลาว่างเปล่า มี `Raw` และมีเหตุผลใน `Problems`
บรรทัดที่อ่านได้แต่มีปัญหา เช่น คำขอที่มีเครื่องหมายคำพูดซึ่งเซิร์ฟเวอร์ไม่ได้หลีก หรือ user agent ที่ไม่มีเครื่องหมายคำพูด
ปิดท้าย จะเก็บสิ่งที่อ่านได้และระบุว่าผิดพลาดตรงไหน บรรทัดที่ยาวกว่า 1 MiB จะถูกรายงานแต่ไม่ถูกอ่าน ไฟล์ gzip
ที่เสียหายจะเก็บบรรทัดที่อยู่ก่อนส่วนที่เสียหาย และการทำงานจะจบลงด้วยข้อผิดพลาด

## กฎ Sigma { #sigma-rules }

`--sigma` สแกนแต่ละคำขอด้วย [กฎเว็บเซิร์ฟเวอร์](https://github.com/Yamato-Security/iis-sigma-rules) ที่มาพร้อมกัน
ซึ่งไม่ได้ใช้กับ IIS เท่านั้น ได้แก่ กฎที่ไม่มี `service` หรือกฎที่มี service เป็น `apache`, `nginx` หรือ `tomcat`
สำหรับล็อกของเซิร์ฟเวอร์นั้น กฎที่มาพร้อมกันใช้ได้ 21 ข้อ (กฎตรวจจับ 20 ข้อและกฎความสัมพันธ์ (correlation) หนึ่งข้อ)
ได้แก่ กฎเว็บเซิร์ฟเวอร์ทั่วไปของ SigmaHQ (SQL injection, cross-site scripting, template injection, path traversal,
เพย์โหลด Java และ JNDI, สตริงของเว็บเชลล์และ ReGeorg, พาธของ Windows, การไล่หาซอร์สโค้ดและชื่อแบบสั้น,
user agent ของเครื่องมือสำรวจ และปลายทาง F5 iControl) และกฎพาธ NemesIIS และ IIS2Bleed ของชุมชน ส่วนกฎสำหรับ
service IIS เช่น กฎ path traversal, forced browsing และการเดารหัสผ่านสำหรับ IIS ของ Yamato Security จะไม่ถูกใช้
กฎสามข้ออ่าน `sc-win32-status` ซึ่งล็อกการเข้าถึงไม่มี กฎเหล่านี้จึงไม่มีวันตรงกับคำขอในที่นี้ และกฎความสัมพันธ์
IIS2Bleed ที่สร้างขึ้นบนหนึ่งในกฎเหล่านั้นก็จะไม่มีวันทำงาน

แต่ละคำขอจะถูกจับคู่ภายใต้ชื่อฟิลด์ของ IIS W3C ที่กฎใช้ ได้แก่ `c-ip`, `cs-username`, `cs-method`, `cs-uri-stem`,
`cs-uri-query`, `cs-version`, `sc-status` และ `sc-bytes` บรรทัดที่มี virtual host จะเพิ่ม `s-sitename` และ
`s-port` ส่วนบรรทัดแบบ combined จะเพิ่ม `cs(Referer)` และ `cs(User-Agent)` ค่า `-` ที่บันทึกไว้คือค่า null
ส่วนฟิลด์ที่รูปแบบไม่มีจะถือว่าไม่มีอยู่ (missing) มุมมอง URI ที่ถอดรหัสแล้วของ `parse-file iis` ก็ถูกเพิ่มเข้ามาด้วย
กฎจึงเห็นค่าเดียวกันสำหรับคำขอเดียวกัน ไม่ว่าจะอยู่ในล็อกแบบใด `--sigma-rules` เพิ่มกฎและกฎความสัมพันธ์ของคุณเอง
กฎสำหรับเซิร์ฟเวอร์อื่นจะไม่ถูกใช้ และกฎสำหรับ IIS เท่านั้นจะทำให้เกิดข้อผิดพลาด กฎความสัมพันธ์จัดกลุ่มคำขอตาม
คอมพิวเตอร์ เซิร์ฟเวอร์ virtual host และพอร์ต หรือตามโฟลเดอร์ของล็อกเมื่อไม่มี virtual host

`--rule-notices` แสดงเครดิตและข้อความสัญญาอนุญาตของกฎที่มาพร้อมกัน เช่นเดียวกับใน `parse-file iis`

## ฟิลด์เอาต์พุต { #output-fields }

`WebAccessLogs-Requests`:

| ฟิลด์ | การตีความ |
|---|---|
| `Comp` | ชื่อคอมพิวเตอร์ที่ระบุด้วย `--computer` (`auto-parse` ตั้งค่านี้ให้) |
| `Timestamp` | เวลาที่บันทึกไว้ซึ่งแปลงเป็น UTC (RFC 3339) ว่างเปล่าสำหรับบรรทัดที่ไม่ใช่บรรทัดของล็อกการเข้าถึง |
| `TimeZoneOffset` | ออฟเซ็ต UTC ของเซิร์ฟเวอร์ตามที่บันทึก เช่น `+09:00` |
| `SourceFile`, `SourceLine` | ล็อก เป็นพาธสัมพัทธ์จากไดเรกทอรีอินพุต และหมายเลขบรรทัดในล็อกนั้น (หลังคลายการบีบอัด) |
| `Server` | `Apache`, `Nginx` หรือ `Tomcat` จากชื่อไฟล์หรือโฟลเดอร์ ว่างเปล่าเมื่อชื่อไม่ได้บอกไว้ |
| `Site` | virtual host โดยไม่มีพอร์ต |
| `ClientIP` | ที่อยู่หรือชื่อโฮสต์ของไคลเอนต์ตามที่บันทึก |
| `Method`, `URIStem`, `URIQuery` | เมธอด พาธ และคิวรี (ส่วนหลัง `?` ตัวแรก) ของบรรทัดคำขอ โดยคงการเข้ารหัส URL ไว้ตามที่บันทึก ว่างเปล่าเมื่อแยกบรรทัดคำขอไม่ได้ |
| `Status` | สถานะ HTTP |
| `ServerPort` | พอร์ตจาก `name:port` ที่อยู่หน้าบรรทัด |
| `BytesSent` | ขนาดที่บันทึกไว้ ว่างเปล่าสำหรับ `-` |
| `User`, `Ident` | ผู้ใช้จากการยืนยันตัวตน HTTP และฟิลด์ ident |
| `UserAgent`, `Referer` | เฮดเดอร์ของบรรทัดแบบ combined |
| `HTTPVersion` | โปรโตคอล เช่น `HTTP/1.1` ว่างเปล่าสำหรับคำขอ HTTP/0.9 |
| `RequestLine` | บรรทัดคำขอทั้งบรรทัด ที่ถอดรหัสแล้ว |
| `LogFormat` | `common`, `combined`, `vhost_common` หรือ `vhost_combined` |
| `ExtraFields` | ฟิลด์ที่อยู่ต่อจากฟิลด์ของ common หรือ combined ที่ถอดรหัสแล้วและไม่มีเครื่องหมายคำพูด |
| `Problems` | เหตุผลที่บรรทัดไม่ใช่บรรทัดของล็อกการเข้าถึง หรือสิ่งที่ผิดปกติในบรรทัดที่อ่านได้ ห้ามซ่อนไว้ |
| `Raw` | บรรทัดตามที่บันทึก |

`WebAccessLogs-SigmaAlerts` มีหนึ่งแถวต่อการตรงกับกฎหนึ่งครั้ง: `Comp`, `Timestamp`, `TimeZoneOffset`,
`SourceFile`, `SourceLine`, `Server`, `Site`, `ClientIP`, `Method`, `URIStem`, `URIQuery` และ `Status`
ของคำขอ ตามด้วย `RuleTitle`, `RuleID`, `Level`, `RuleAuthor` และ `RuleSource`

JSON และ JSONL มีฟิลด์เดียวกัน โดย `SourceLine` เป็นตัวเลข `ExtraFields` และ `Problems` เป็นรายการ และค่าว่าง
เป็น `null` ใน CSV `Problems` จะถูกต่อกันด้วย `; ` และ `ExtraFields` จะถูกเขียนเป็นรายการ JSON เพราะฟิลด์
เหล่านี้อาจมีข้อความใดก็ได้

## พฤติกรรมในไทม์ไลน์ { #timeline-behavior }

`auto-parse` บันทึกตารางเป็น `NetworkActivity/WebAccessLogs-Requests.csv` และ
`NetworkActivity/WebAccessLogs-SigmaAlerts.csv` (หรือ `.json`/`.jsonl`) และเพิ่มลงในไทม์ไลน์แบบรวม `-j`
ตัวเลือก `--sigma` และ `--sigma-rules` ของคำสั่งนี้สแกนล็อกเหล่านี้ด้วย นอกเหนือจากล็อก IIS `super-timeline`
เพิ่มแต่ละรายการที่ตรงกับกฎ Sigma ตามเวลาของคำขอ โดยใช้ชื่อกฎเป็นประเภทของ timestamp เนื่องจากเซิร์ฟเวอร์ที่มี
ผู้ใช้มากบันทึกคำขอได้หลายล้านรายการ ตัวคำขอเองจะถูกเพิ่มเฉพาะเมื่อใช้ `--include-web-requests` โดยมีป้ายกำกับเป็น
`Apache HTTP request`, `Nginx HTTP request` หรือ `Tomcat HTTP request`

## กลยุทธ์การตรวจสอบ { #investigation-strategy }

1. รันด้วย `--sigma` และเริ่มจากการแจ้งเตือน: จัดกลุ่มตาม `ClientIP` และกฎ แล้วอ่านทุกคำขอจากที่อยู่เหล่านั้น
   ในช่วงเวลารอบการแจ้งเตือนครั้งแรก
2. มองหาคำขอที่สำเร็จ (`200`) ไปยังไฟล์สคริปต์ในโฟลเดอร์อัปโหลดและไปยังหน้าที่ไม่คุ้นเคย และพาธเดียวที่ถูกเรียกซ้ำแล้วซ้ำเล่า
   โดยมีคิวรีต่างกันในแต่ละครั้ง ซึ่งเป็นสัญญาณว่ามีการใช้งานเว็บเชลล์
3. กรอง `Problems` และบรรทัดคำขอที่ไม่ใช่ HTTP เพราะเครื่องมือสแกนและเอ็กซ์พลอยต์มักส่งบรรทัดที่เซิร์ฟเวอร์อ่านไม่ได้
4. เปรียบเทียบเวลากับการสร้างไฟล์ในเว็บรูท (`$MFT` และ USN Journal) และกับโปรเซสที่เริ่มโดยบัญชีของเซิร์ฟเวอร์

## เวอร์ชันที่ทดสอบ { #tested-versions }

การทดสอบใช้ล็อกของ Apache httpd 2.4.71, Nginx 1.30.6 และ Apache Tomcat 10.1.63 ที่เขียนขึ้นสำหรับการทดสอบเหล่านี้
ในทุกรูปแบบเริ่มต้น `vhost_common` ของ Apache, `vhost_combined` ของ Debian และล็อกที่มีฟิลด์เพิ่มเติม ล็อกทดสอบ Apache
สาธารณะของ plaso ล็อก Nginx สาธารณะจาก DFIR Artifact Museum และล็อกสังเคราะห์ที่มีรูปแบบย่อยที่พบได้ยาก บรรทัดที่
เสียหาย สำเนาที่ถูกหมุนเวียนและบีบอัด และไฟล์ที่ไม่ใช่ล็อกการเข้าถึง การอ่านแยกต่างหากด้วย Python และค่าที่ plaso
คาดหวังให้ผลตรงกับ Juntei และคำขอชุดเดียวกันที่เขียนเป็นล็อก IIS W3C ให้การแจ้งเตือนเดียวกันใน
`parse-file iis --sigma` ดู [การตรวจสอบความถูกต้องของพาร์เซอร์](../resources/validation.md)

## รายละเอียดเพิ่มเติม { #further-details }

- [ล็อก IIS W3C และ HTTPERR](../commands/execution.md#parse-file-iis): คอลัมน์คำขอและกฎชุดเดียวกันสำหรับ IIS
- [ซุปเปอร์ไทม์ไลน์](../commands/super-timeline.md): การเพิ่มคำขอด้วย `--include-web-requests`
- [Apache httpd: Log Files](https://httpd.apache.org/docs/2.4/logs.html) และ
  [mod_log_config](https://httpd.apache.org/docs/2.4/mod/mod_log_config.html)
- [Nginx: ngx_http_log_module](https://nginx.org/en/docs/http/ngx_http_log_module.html)
- [Apache Tomcat: Access Log Valve](https://tomcat.apache.org/tomcat-10.1-doc/config/valve.html#Access_Log_Valve)
