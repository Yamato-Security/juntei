# CryptnetUrlCache { #cryptneturlcache }

## สิ่งที่แคชบันทึกไว้ { #what-the-cache-records }

CryptoAPI เก็บแคชบนดิสก์ของสิ่งที่ดาวน์โหลดผ่าน URL ได้แก่ รายการเพิกถอนใบรับรอง (CRL) การตอบกลับ OCSP
ใบรับรองของผู้ออกใบรับรอง และรายการความเชื่อถือใบรับรอง (certificate trust list) ของ Windows Update แต่ละบัญชี
มีแคชของตนเอง `certutil -urlcache` ใช้แคชเดียวกันนี้ ดังนั้นไฟล์ที่ผู้โจมตีดาวน์โหลดด้วย
`certutil -urlcache -f <URL> <file>` จะยังคงอยู่ในแคชภายใต้ URL ต้นทาง นอกเหนือจากสำเนาที่บันทึกไว้ที่พาธปลายทาง

แต่ละรายการประกอบด้วยไฟล์สองไฟล์ที่มีชื่อเดียวกัน:

- **`MetaData\<name>`**: ส่วนหัวขนาด 116 ไบต์ ตามด้วย URL และ ETag ของเซิร์ฟเวอร์ในรูปแบบ UTF-16LE ส่วนหัว
  เก็บเวลาซิงก์ครั้งล่าสุด ขนาดของเนื้อหา และโครงสร้างสามโครงสร้างที่ Microsoft อธิบายไว้ใน
  `wincrypt.h` ได้แก่ `CRYPTNET_URL_CACHE_PRE_FETCH_INFO` (ชนิดอ็อบเจ็กต์ สถานะ pre-fetch และเวลา
  this-update และ next-update ของ CRL หรือการตอบกลับ OCSP),
  `CRYPTNET_URL_CACHE_FLUSH_INFO` (เวลาที่ลบรายการออกได้) และ
  `CRYPTNET_URL_CACHE_RESPONSE_INFO` (เวลา Last-Modified ของ HTTP, max-age และ ETag)
- **`Content\<name>`**: ไบต์ที่ดาวน์โหลดมา โดยไม่มีการเปลี่ยนแปลง

ชื่อไฟล์คือ MD5 แบบตัวพิมพ์ใหญ่ของ URL ในรูปแบบ UTF-16LE ส่วนชื่อของการตอบกลับ OCSP จะมีแฮชที่สองนำหน้า
ในรูปแบบ `<hash>_<MD5 of the URL>`

<span class="evidence-strength">ข้อสรุปที่ดีที่สุด:</span> โปรเซสที่ทำงานภายใต้บัญชีเจ้าของแคชได้ดาวน์โหลด URL
นั้น หรือตรวจสอบว่าสำเนาในแคชยังเป็นปัจจุบันอยู่ ณ เวลาซิงก์ครั้งล่าสุด ไฟล์ Content คือสิ่งที่เซิร์ฟเวอร์
ส่งกลับมา แคชไม่ได้บันทึกว่าโปรแกรมใดเป็นผู้ส่งคำขอ

## ตำแหน่งและการเก็บรวบรวม { #location-and-collection }

```text
C:\Users\<user>\AppData\LocalLow\Microsoft\CryptnetUrlCache\{MetaData,Content}
C:\Users\<user>\AppData\Local\Packages\<package>\AC\Microsoft\CryptnetUrlCache\{MetaData,Content}
C:\Windows\System32\config\systemprofile\AppData\LocalLow\Microsoft\CryptnetUrlCache\{MetaData,Content}
C:\Windows\SysWOW64\config\systemprofile\AppData\LocalLow\Microsoft\CryptnetUrlCache\{MetaData,Content}
C:\Windows\ServiceProfiles\LocalService\AppData\LocalLow\Microsoft\CryptnetUrlCache\{MetaData,Content}
C:\Windows\ServiceProfiles\NetworkService\AppData\LocalLow\Microsoft\CryptnetUrlCache\{MetaData,Content}
```

พาธ `Packages` คือแคชของ app container ซึ่งเป็นของแอปจาก Microsoft Store หรือแอปที่มาพร้อมกับ Windows
ให้เก็บรวบรวมโฟลเดอร์ย่อยทั้งสองของทุกแคช ไฟล์ MetaData เพียงอย่างเดียวให้ URL และเวลา แต่ไม่มีเนื้อหาที่
ดาวน์โหลดมา อินพุตแบบไดเรกทอรีและ `auto-parse` ค้นหาโฟลเดอร์
`CryptnetUrlCache` ทุกโฟลเดอร์ และโฟลเดอร์ที่ถูกคัดลอกมาภายใต้ชื่ออื่นก็จะถูกอ่านเช่นกันหากมีโฟลเดอร์ย่อย `MetaData`
หรือ `Content` Kumade เก็บรวบรวมแคชใน `AppData\LocalLow` ของทุกโปรไฟล์โดยค่าเริ่มต้น
รวมถึงแคชของ SYSTEM และของบัญชีบริการ

## ข้อควรระวังสำหรับนักวิเคราะห์ { #analyst-cautions }

- **รายการส่วนใหญ่เป็นการตรวจสอบใบรับรองของ Windows เอง** CRL การตอบกลับ OCSP ใบรับรองของผู้ออกใบรับรอง
  และไฟล์ CAB ของรายการความเชื่อถือจาก `ctldl.windowsupdate.com` พบได้บนทุกคอมพิวเตอร์ ให้ดูการดาวน์โหลด
  ที่เนื้อหาไม่ใช่ข้อมูลใบรับรองก่อน สรุปจะแสดงรายการเหล่านี้ไว้ คือทุกอย่างยกเว้นเนื้อหาที่เป็น
  ASN.1 (DER), PEM หรือเนื้อหาว่าง และยกเว้นไฟล์ CAB ที่มีชนิดอ็อบเจ็กต์เป็นรายการความเชื่อถือ
- **เก็บไว้เฉพาะการซิงก์ครั้งล่าสุด** การดาวน์โหลด URL เดิมอีกครั้งจะแทนที่รายการเดิม เวลาซิงก์ครั้งล่าสุดจึงเป็น
  การดาวน์โหลดหรือการตรวจสอบซ้ำ (revalidation) ครั้งล่าสุด ไม่ใช่ครั้งแรก query string ที่ต่างกันถือเป็น URL
  ที่ต่างกันและเป็นคนละรายการ
- **บัญชีบอกว่าเป็นแคชของใคร ไม่ได้บอกว่าผู้ใช้เป็นผู้กระทำ** `certutil` ที่ผู้ใช้รันจะเขียนลงแคชของผู้ใช้นั้น
  หากรันในฐานะ SYSTEM เช่น จากบริการหรืองานตามกำหนดเวลา จะเขียนลง
  `systemprofile` บริการที่ทำงานในฐานะ LocalService หรือ NetworkService จะเขียนลงแคชของบัญชีนั้น Juntei
  ใส่บัญชีไว้ใน `Profile` และใส่แพ็กเกจของ app container ไว้ใน `Package`
- **รายการอาจถูกลบได้** `certutil -urlcache <URL> delete` ลบรายการหนึ่งรายการ และ
  `certutil -urlcache * delete` ลบทั้งหมด Windows เขียนไฟล์ Content ของทุกรายการ แม้รายการนั้นจะว่างเปล่า
  ดังนั้นไฟล์ MetaData ที่ไม่มีไฟล์ Content คู่กันแสดงว่าเนื้อหาถูกลบในภายหลัง (ด้วยมือ หรือโดยแอนติไวรัส
  ที่กักกันไฟล์นั้น) Juntei เก็บรายการเหล่านี้ไว้และระบุไว้ใน `Problems` ไฟล์ Content ที่ไม่มีไฟล์ MetaData
  คู่กันก็จะถูกรายงานเช่นกัน พร้อมแฮชของไฟล์
- **เวลาของเซิร์ฟเวอร์อธิบายไฟล์บนเซิร์ฟเวอร์** `LastModified`, ETag, `ThisUpdate`,
  `NextUpdate` และ `PublishTime` มาจากเซิร์ฟเวอร์หรือจากอ็อบเจ็กต์ที่ดาวน์โหลดมา ค่าเหล่านี้ช่วยเชื่อมโยง
  เพย์โหลดเดียวกันที่โฮสต์ไว้ที่อื่นได้ แต่ไม่ใช่กิจกรรมบนคอมพิวเตอร์
- **เวลาเป็น UTC** เวลาทั้งหมดเป็น FILETIME แบบ UTC
- **ชื่อที่ไม่ใช่ MD5 ของ URL** แสดงว่าไฟล์ถูกเปลี่ยนชื่อ หรือถูกวางไว้โดยสิ่งอื่นที่ไม่ใช่ CryptoAPI
  `NameMatchesURL` จะเป็น `false` และ `Problems` จะระบุไว้

## วิเคราะห์ด้วย Juntei { #parse-with-juntei }

```text
Usage: juntei parse-file cryptnet-url-cache <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find CryptnetUrlCache folders
  -f, --file <FILE>      Parse one MetaData file (and its Content file)

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json, or jsonl
  -C, --clobber             Overwrite an existing output
```

```bash
juntei parse-file cryptnet-url-cache -d evidence/ -o cryptnet-url-cache.csv
juntei parse-file cryptnet-url-cache -d evidence/ -t jsonl | jq 'select(.ContentKind == "PE")'
juntei parse-file cryptnet-url-cache -f CryptnetUrlCache/MetaData/42144B09D3FB4C625C8B9515846C4CD0
```

CSV เป็นรูปแบบไฟล์เริ่มต้น เมื่อใช้ `-t csv`, `-t json` หรือ `-t jsonl` โดยไม่มี `-o` จะเขียนเรคคอร์ด
ไปยัง stdout หากไม่มีทั้งสองตัวเลือกจะแสดงเพียงสรุป ได้แก่ จำนวนแคชและรายการแยกตามบัญชี ชนิดอ็อบเจ็กต์
และชนิดเนื้อหา การดาวน์โหลดที่ไม่ใช่ข้อมูลใบรับรอง และรายการที่ไฟล์ Content หายไป เพิ่ม `-C` เพื่อเขียนทับ
เอาต์พุตที่มีอยู่ เอาต์พุตจะไม่ถูกเขียนทับไฟล์อินพุตใด ๆ เลย แม้จะใช้ `-C`

Juntei เขียนหนึ่งเรคคอร์ดต่อหนึ่งรายการ ทีละแคชตามลำดับพาธ แล้วเรียงตามชื่อไฟล์ เมื่อใช้ `-f` ไฟล์ Content
จะถูกอ่านจากโฟลเดอร์ `Content` ที่อยู่ข้างโฟลเดอร์ MetaData ความเสียหายไม่ทำให้การทำงานหยุดลง ไฟล์ MetaData
ที่สั้นเกินกว่าจะมีส่วนหัวครบ URL หรือ ETag ที่ยาวเลยท้ายไฟล์ หรือส่วนหัวที่มีโครงสร้างแบบอื่น จะยังคงได้
ส่วนที่อ่านได้ และ `Problems` จะบอกว่ามีอะไรผิดปกติ

## ฟิลด์เอาต์พุต { #output-fields }

| ฟิลด์ | การตีความ |
|---|---|
| `LastSyncTime` | เวลาที่ Windows ดาวน์โหลด URL หรือตรวจสอบสำเนาในแคชครั้งล่าสุด (UTC, RFC 3339) ว่างเปล่าสำหรับไฟล์ Content ที่ไม่มีไฟล์ MetaData |
| `URL` | URL ตามที่ร้องขอ พร้อม query string |
| `Host` | ชื่อโฮสต์หรือแอดเดรสของ URL |
| `Profile` | บัญชีเจ้าของแคช ได้แก่ โฟลเดอร์ภายใต้ `Users` หรือ `ServiceProfiles`, `SYSTEM` หรือ `SYSTEM (SysWOW64)` ว่างเปล่าเมื่อพาธไม่ได้บอกบัญชี |
| `Package` | แพ็กเกจของ app container สำหรับแคชที่อยู่ภายใต้ `Packages\<package>\AC` |
| `ObjectType` | `None` (การดาวน์โหลดทั่วไป เช่น จาก `certutil -urlcache`), `Blob`, `CRL`, `OCSP`, `AutoRootCab`, `DisallowedCertCab` หรือ `PinRulesCab` (รายการความเชื่อถือของ Windows Update) หรือ `Unknown (n)` |
| `ContentKind` | สิ่งที่ไบต์แรก ๆ ของไฟล์ Content บ่งบอก ได้แก่ `PE`, `ELF`, `CAB`, `ZIP`, `7z`, `RAR`, `GZIP`, `OLE`, `PDF`, `PEM`, `ASN.1` (โครงสร้าง DER หนึ่งโครงสร้างที่มีขนาดเท่ากับไฟล์), `Text`, `Data` หรือ `Empty` ว่างเปล่าเมื่อไม่มีไฟล์ Content |
| `ContentSize` | ขนาดเนื้อหาที่ระบุในไฟล์ MetaData หรือขนาดของไฟล์ Content เมื่อไม่มีไฟล์ MetaData |
| `MD5`, `SHA1`, `SHA256` | แฮชของไฟล์ Content |
| `ETag` | ETag ของเซิร์ฟเวอร์ตามที่ส่งมา รวมเครื่องหมายอัญประกาศ |
| `LastModified` | เฮดเดอร์ `Last-Modified` ของเซิร์ฟเวอร์ (UTC) |
| `MaxAge` | `Cache-Control: max-age` ของเซิร์ฟเวอร์ หน่วยเป็นวินาที |
| `ResponseType` | `HTTP` หรือ `None` เมื่อไม่ได้เก็บรายละเอียดการตอบกลับ HTTP ไว้ |
| `ResponseFlags` | `Validated` เมื่อสำเนาในแคชได้รับการตรวจสอบกับเซิร์ฟเวอร์แล้ว และแฟล็กอื่น ๆ เป็นเลขฐานสิบหก |
| `ThisUpdate`, `NextUpdate` | เวลา this-update และ next-update ของ CRL การตอบกลับ OCSP หรือรายการความเชื่อถือ (UTC) |
| `PublishTime` | เวลาเผยแพร่ของรายการความเชื่อถือ (UTC) |
| `PreFetchStatus` | การรีเฟรชเบื้องหลังของ Windows สำหรับ CRL การตอบกลับ OCSP หรือรายการความเชื่อถือ ได้แก่ `Pending`, `OCSP offline` (ข้อผิดพลาด 4304), `Unchanged` (ข้อผิดพลาด 4350), `Invalid content` (ข้อผิดพลาด 13) หรือ `Error n` ว่างเปล่าสำหรับการดาวน์โหลดทั่วไป |
| `ExpireTime` | เวลาที่ Windows ลบรายการออกได้ (UTC) |
| `FlushExemptSeconds` | `Default` (ค่ารีจิสทรี `CryptnetDefaultFlushExemptSeconds` ซึ่งเป็น 28 วันหากไม่ได้เปลี่ยน), `Disabled` (ไม่ถูกลบเลย) หรือจำนวนวินาที |
| `ProxyID` | ส่วนหนึ่งของแฮช MD5 ที่ Windows คำนวณจากเฮดเดอร์ `Via`, ETag และ `Last-Modified` ของการตอบกลับ เป็นเลขฐานสิบหก ว่างเปล่าเมื่อเป็นศูนย์ |
| `NameMatchesURL` | ชื่อไฟล์ (หลังส่วน `<hash>_` ถ้ามี) เป็น MD5 ของ URL หรือไม่ |
| `SourceFile` | ไฟล์ MetaData เป็นพาธสัมพัทธ์จากไดเรกทอรีอินพุต |
| `ContentFile` | ไฟล์ Content เป็นพาธสัมพัทธ์จากไดเรกทอรีอินพุต |
| `Problems` | ไฟล์ที่หายไปหรือเสียหาย ขนาดหรือชื่อที่ไม่ตรงกัน หรือข้อความที่ไม่ใช่ UTF-16 ที่ถูกต้อง ห้ามซ่อนไว้ |

JSON และ JSONL มีฟิลด์เดียวกัน โดย `ContentSize` และ `MaxAge` เป็นตัวเลข `NameMatchesURL` เป็นค่า
Boolean `Problems` เป็นรายการ และค่าว่างเป็น `null`

## พฤติกรรมในไทม์ไลน์ { #timeline-behavior }

`auto-parse` บันทึกเรคคอร์ดเป็น `NetworkActivity/CryptnetUrlCache.csv` (หรือ `.json`/`.jsonl`)
และเพิ่มลงในไทม์ไลน์แบบรวม `-j` `super-timeline` สร้างหนึ่งเหตุการณ์ต่อหนึ่งรายการ ณ
`LastSyncTime` ของรายการนั้น ได้แก่ `CryptnetUrlCache download or revalidation` โดยใช้ URL เป็นพาธ และใช้
บัญชีเจ้าของแคชเป็นผู้ใช้ เวลาของเซิร์ฟเวอร์ยังคงอยู่ในรายละเอียด

## กลยุทธ์การตรวจสอบ { #investigation-strategy }

1. อ่านรายการการดาวน์โหลดที่ไม่ใช่ข้อมูลใบรับรองในสรุป ได้แก่ ไฟล์ปฏิบัติการ สคริปต์
   ไฟล์บีบอัด และเอกสารที่ดึงมาผ่าน URL
2. มองหาการดาวน์โหลดทั่วไป (`ObjectType` `None`) จาก IP address หรือโฮสต์ที่ไม่คุ้นเคย และรายการ
   ในแคชของ SYSTEM และของบัญชีบริการ
3. ค้นหาแฮชในข้อมูล threat intelligence และบนดิสก์ เพราะสำเนาที่บันทึกไว้อาจถูกเปลี่ยนชื่อหรือ
   ลบไปแล้ว ในขณะที่แคชยังเก็บไว้อยู่
4. เปรียบเทียบเวลาซิงก์ครั้งล่าสุดกับเหตุการณ์การสร้างโปรเซส (Security 4688 หรือ Sysmon 1) ของ
   `certutil.exe` และกับ Prefetch และตรวจสอบรายการที่ไฟล์ Content หายไป

## เวอร์ชันที่ทดสอบ { #tested-versions }

ไม่มีชุดข้อมูลสาธารณะใดที่มีไฟล์ CryptnetUrlCache การทดสอบจึงใช้แคชสังเคราะห์ที่เขียนตามโครงสร้างที่
Windows ใช้ ได้แก่ แคชของผู้ใช้ ของ app container ของ SYSTEM และของ NetworkService การดาวน์โหลดแบบ
`certutil` CRL การตอบกลับ OCSP ไฟล์ CAB ของรายการความเชื่อถือ รายการที่ไม่มีไฟล์ Content ไฟล์ Content
ที่ไม่มีไฟล์ MetaData และไฟล์ MetaData ที่เสียหาย CryptnetURLCacheParser ของ AbdulRhman Alfaifi
อ่าน URL เวลา ขนาด ETag และ MD5 จากแคชเหล่านี้ได้ตรงกัน นอกจากนี้ยังได้ตรวจสอบโครงสร้างเทียบกับ
แคชจริงที่ไม่เปิดเผยต่อสาธารณะด้วย

## รายละเอียดเพิ่มเติม { #further-details }

- [เครือข่าย](networks.md): โปรไฟล์และอินเทอร์เฟซเครือข่าย
- [Prefetch](prefetch.md): เวลาที่ `certutil.exe` ทำงาน
- [Microsoft: CRYPTNET_URL_CACHE_PRE_FETCH_INFO](https://learn.microsoft.com/en-us/windows/win32/api/wincrypt/ns-wincrypt-cryptnet_url_cache_pre_fetch_info)
- [Microsoft: CRYPTNET_URL_CACHE_FLUSH_INFO](https://learn.microsoft.com/en-us/windows/win32/api/wincrypt/ns-wincrypt-cryptnet_url_cache_flush_info)
- [Microsoft: CRYPTNET_URL_CACHE_RESPONSE_INFO](https://learn.microsoft.com/en-us/windows/win32/api/wincrypt/ns-wincrypt-cryptnet_url_cache_response_info)
- [Microsoft: certutil](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/certutil)
- [CryptnetURLCacheParser](https://github.com/AbdulRhmanAlfaifi/CryptnetURLCacheParser)
