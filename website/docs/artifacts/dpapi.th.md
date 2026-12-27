# ข้อมูลรับรองและคีย์ของ DPAPI { #dpapi-credentials-and-keys }

## สิ่งที่ DPAPI ปกป้อง { #what-dpapi-protects }

Data Protection API (DPAPI) คือวิธีที่ Windows และโปรแกรมจำนวนมากใช้เก็บความลับไว้บนดิสก์ ได้แก่ รหัสผ่านที่บันทึกไว้ใน Credential Manager และ vault คีย์ Wi-Fi รหัสผ่านของงานตามกำหนดเวลา และคีย์ที่เบราว์เซอร์ Chromium ใช้เข้ารหัสรหัสผ่านและคุกกี้ที่บันทึกไว้ ความลับแต่ละรายการเป็น "blob" ของ DPAPI ที่เข้ารหัสด้วยมาสเตอร์คีย์ และมาสเตอร์คีย์แต่ละตัวก็ถูกเก็บไว้โดยเข้ารหัสด้วยสิ่งที่มีเพียงเจ้าของเท่านั้นที่มี ได้แก่ รหัสผ่านของผู้ใช้ หรือสำหรับความลับของคอมพิวเตอร์เอง คือความลับ LSA ชื่อ `DPAPI_SYSTEM`

`juntei parse-dpapi` อ่านไฟล์เหล่านี้ไปพร้อมกัน เพราะ blob แทบไม่มีความหมายหากไม่มีมาสเตอร์คีย์ที่ blob นั้นระบุไว้:

- **หากไม่มีคีย์ใดเลย** คำสั่งนี้จะรายงานสิ่งที่เก็บไว้โดยไม่ได้เข้ารหัส ได้แก่ เวอร์ชัน อัลกอริทึม จำนวนรอบ และส่วนต่าง ๆ (section) ของมาสเตอร์คีย์แต่ละตัว และมาสเตอร์คีย์นั้นเป็นคีย์ที่ใช้อยู่ (preferred) หรือไม่ (พร้อมเวลาหมดอายุ) อัลกอริทึมของรายการ CREDHIST แต่ละรายการ schema ชื่อที่แสดง (friendly name) และเวลาเขียนล่าสุดของข้อมูลรับรองใน vault แต่ละรายการ ชื่อเครือข่ายและการรักษาความปลอดภัยของโปรไฟล์ Wi-Fi แต่ละโปรไฟล์ ชนิดคีย์ของเบราว์เซอร์แต่ละตัว และสำหรับรายการที่ได้รับการป้องกันทุกรายการ ว่าต้องใช้มาสเตอร์คีย์ใดและมาสเตอร์คีย์นั้นเป็นของใคร
- **หากมีรหัสผ่าน แฮช NT คีย์สำรองของโดเมน มาสเตอร์คีย์ หรือ `DPAPI_SYSTEM`** คำสั่งนี้จะเปิดมาสเตอร์คีย์ ไล่ตามห่วงโซ่ CREDHIST ไปยังคีย์ที่สร้างภายใต้รหัสผ่านที่เก่ากว่า และอ่านรายการที่ได้รับการป้องกัน ได้แก่ เป้าหมาย ชื่อผู้ใช้ ชนิด การคงอยู่ (persistence) และเวลาเขียนล่าสุดของข้อมูลรับรองแต่ละรายการ และเป้าหมายกับชื่อผู้ใช้ของข้อมูลรับรองใน vault แต่ละรายการ
- **ตัวความลับเอง** (รหัสผ่าน คีย์ Wi-Fi คีย์เบราว์เซอร์ มาสเตอร์คีย์) จะถูกเขียนลงเอาต์พุตเฉพาะเมื่อใช้ `--reveal` เท่านั้น มิฉะนั้นเอาต์พุตจะแสดงเพียงความยาวของความลับแต่ละรายการ ดู [ความลับและ `--reveal`](#reveal)

<span class="evidence-strength">ข้อสรุปที่ดีที่สุด:</span> บัญชีนี้บันทึกข้อมูลรับรองสำหรับเป้าหมายนี้ด้วยชื่อผู้ใช้นี้ และเขียนครั้งล่าสุด ณ เวลานี้ หรือคอมพิวเตอร์เก็บคีย์สำหรับเครือข่าย Wi-Fi นี้ไว้ ข้อมูลรับรองที่บันทึกไว้แสดงว่ามีคนบันทึกไว้ในโปรไฟล์นั้น ไม่ได้แสดงว่ามีการใช้งาน และไม่ได้แสดงว่าใช้งานเมื่อใด

## ไฟล์และสิ่งที่แต่ละไฟล์พิสูจน์ได้ { #files-and-what-each-proves }

| เรคคอร์ด | ไฟล์ | สิ่งที่พิสูจน์ได้ |
|---|---|---|
| `MasterKey` | `Protect\<SID>\<GUID>` | บัญชีมีคีย์ DPAPI และคีย์ใดเป็นคีย์ที่ใช้อยู่จนถึงเมื่อใด อัลกอริทึมของคีย์บอกรุ่นของ Windows ที่สร้างคีย์นั้น (SHA-512 และ AES-256 ตั้งแต่ Windows 7 ส่วนก่อนหน้านั้นเป็น HMAC แบบ SHA-1 และ 3DES) ส่วน `DomainKey` แสดงว่าเป็นบัญชีโดเมน เวลาหมดอายุใน `Preferred` ลบด้วย 90 วันคือเวลาโดยประมาณที่สร้างคีย์ปัจจุบัน |
| `MasterKey` | `Preferred` | มาสเตอร์คีย์ใดเป็นคีย์ปัจจุบัน และ Windows จะสร้างคีย์ใหม่เมื่อใด เวลาหมดอายุจะรายงานไว้ในแถวของคีย์นั้น เมื่อใช้ `-f` มาสเตอร์คีย์ที่ไฟล์นี้ระบุจะถูกอ่านจากโฟลเดอร์เดียวกัน |
| `CredHist` | `Protect\CREDHIST` | รหัสผ่านของบัญชีเคยถูกเปลี่ยน โดยมีหนึ่งรายการต่อรหัสผ่านก่อนหน้าหนึ่งรหัส เมื่อเปิดได้แล้ว แต่ละรายการจะให้แฮชของรหัสผ่านก่อนหน้านั้น ซึ่งใช้เปิดมาสเตอร์คีย์ที่ยังเข้ารหัสด้วยรหัสผ่านนั้นอยู่ได้ |
| `Credential` | `Microsoft\Credentials\<32 hex digits>` | รายการใน Credential Manager ได้แก่ ข้อมูลรับรองของ Remote Desktop แชร์เครือข่าย และข้อมูลรับรองอื่น ๆ ของ Windows ที่บันทึกไว้ (`cmdkey`, "Remember my credentials") และในโปรไฟล์ของ SYSTEM คือรหัสผ่านของงานตามกำหนดเวลาที่ตั้งค่าให้ทำงานในฐานะบัญชีอื่น หากไม่มีคีย์ จะอ่านได้เพียงมาสเตอร์คีย์ที่ต้องใช้และคำอธิบาย |
| `VaultPolicy` | `Vault\<GUID>\Policy.vpol` | vault (`Web Credentials` หรือ `Windows Credentials`) และมาสเตอร์คีย์ที่ใช้เปิดคีย์สองตัวของ vault นั้น |
| `VaultCredential` | `Vault\<GUID>\<GUID>.vcrd` | รายการใน vault ได้แก่ รหัสผ่านเว็บของ Internet Explorer และ Edge รุ่นเก่า และรหัสผ่านที่แอปบันทึกไว้ด้วย `PasswordVault` ของ Windows ส่วน schema ชื่อที่แสดง และเวลาเขียนล่าสุดไม่ได้เข้ารหัส ส่วนเป้าหมาย ชื่อผู้ใช้ และความลับต้องใช้คีย์ของ vault |
| `WifiProfile` | `Wlansvc\Profiles\Interfaces\<interface>\<profile>.xml` | คอมพิวเตอร์รู้จักเครือข่ายไร้สายนี้ ได้แก่ ชื่อ การยืนยันตัวตน และการเข้ารหัส คีย์ของเครือข่ายป้องกันด้วยคีย์ของเครื่อง (machine key) ของ SYSTEM |
| `BrowserKey` | `User Data\Local State` | เบราว์เซอร์ Chromium (Chrome, Edge, Brave, Opera, Vivaldi และอื่น ๆ) มีโปรไฟล์สำหรับผู้ใช้นี้ และคีย์ที่เบราว์เซอร์ใช้เข้ารหัสรหัสผ่านและคุกกี้ที่บันทึกไว้ (`encrypted_key` และตั้งแต่ Chrome 127 มี `app_bound_encrypted_key` แบบ app-bound ด้วย) |

`parse-dpapi` อ่านเฉพาะคีย์ของเบราว์เซอร์ ไม่ได้ถอดรหัส `Login Data` หรือ `Cookies` ส่วนหน้า [เว็บเบราว์เซอร์](browser.md) อ่านฟิลด์ที่ไม่ได้เข้ารหัสของไฟล์เหล่านั้น

## ตำแหน่งและการเก็บรวบรวม { #location-and-collection }

```text
%APPDATA%\Microsoft\Protect\<SID>\<GUID>, Preferred       each user's master keys
%APPDATA%\Microsoft\Protect\CREDHIST                       each user's password history
%APPDATA%\Microsoft\Credentials\                           roaming credentials (Enterprise)
%LOCALAPPDATA%\Microsoft\Credentials\                      local credentials (Local machine)
%LOCALAPPDATA%\Microsoft\Vault\<GUID>\, %APPDATA%\Microsoft\Vault\<GUID>\
%LOCALAPPDATA%\<vendor>\<browser>\User Data\Local State   (Opera: %APPDATA%\Opera Software\Opera Stable\Local State)
C:\Windows\System32\Microsoft\Protect\S-1-5-18\            machine keys
C:\Windows\System32\Microsoft\Protect\S-1-5-18\User\       SYSTEM's user keys
C:\Windows\System32\config\systemprofile\AppData\...       SYSTEM's credentials and vaults
C:\Windows\ServiceProfiles\LocalService\..., NetworkService\...
C:\ProgramData\Microsoft\Vault\
C:\ProgramData\Microsoft\Wlansvc\Profiles\Interfaces\<interface GUID>\<profile GUID>.xml
C:\Windows\System32\config\SYSTEM, SECURITY                DPAPI_SYSTEM (with their logs)
```

ให้เก็บรวบรวมโฟลเดอร์ `Protect` ของผู้ใช้ทั้งโฟลเดอร์พร้อมกับข้อมูลรับรองและ vault เพราะ blob จะเปิดไม่ได้หากไม่มีมาสเตอร์คีย์ของตน และมาสเตอร์คีย์ที่สร้างภายใต้รหัสผ่านที่เก่ากว่าต้องใช้ `CREDHIST` โฟลเดอร์ `Protect` เป็นโฟลเดอร์ซ่อน และคีย์ของเครื่องอ่านได้เฉพาะ SYSTEM อินพุตแบบไดเรกทอรีค้นหาไฟล์เหล่านี้จากตำแหน่งที่ Windows เก็บไว้ ไม่ว่าจะอยู่ลึกเพียงใด จึงระบุโฟลเดอร์ของชุดข้อมูลที่เก็บรวบรวมหรืออิมเมจที่เมานต์ไว้ได้ตามสภาพเดิม `DPAPI_SYSTEM` จะถูกอ่านจากไฮฟ์ `SYSTEM` และไฮฟ์ `SECURITY` ที่อยู่ในโฟลเดอร์เดียวกัน หรือจากไฮฟ์ `SYSTEM` และไฮฟ์ `SECURITY` ที่พบเพียงไฟล์เดียวของแต่ละชนิด โดยเล่นซ้ำ transaction log ของไฮฟ์เหล่านั้นด้วย `-f` อ่านไฟล์หนึ่งไฟล์ที่ใช้ชื่อใดก็ได้ โดยจดจำจากชื่อหรือเนื้อหาของไฟล์ และ `--master-keys <DIR>` จะเพิ่มโฟลเดอร์ของมาสเตอร์คีย์ที่เก็บรวบรวมมาจากที่อื่น

## ข้อมูลคีย์ { #key-material }

คีย์ใดเปิดอะไรได้:

| ข้อมูลคีย์ | สิ่งที่เปิดได้ |
|---|---|
| `--password [USER=]PASSWORD` | มาสเตอร์คีย์ของผู้ใช้นั้น บัญชีภายในเครื่องป้องกันมาสเตอร์คีย์ด้วย SHA-1 ของรหัสผ่าน ส่วนบัญชีโดเมนใช้แฮช NT และตั้งแต่ Windows 10 เวอร์ชัน 1607 ใช้คีย์ PBKDF2 ที่ได้มาจากแฮช NT Juntei ลองทั้งสามรูปแบบ |
| `--ntlm-hash [USER=]HASH` | มาสเตอร์คีย์ของบัญชีโดเมน ทั้งสองรูปแบบของแฮช NT ตัวเลือกนี้เปิดคีย์ของบัญชีภายในเครื่องไม่ได้ เพราะต้องใช้ตัวรหัสผ่านเอง |
| `--pvk FILE` | มาสเตอร์คีย์ของผู้ใช้โดเมนทุกคน ไม่ว่ารหัสผ่านจะเป็นอะไร ผ่านส่วน `DomainKey` ของมาสเตอร์คีย์ ไฟล์นี้คือคีย์สำรอง DPAPI ของโดเมนในรูปไฟล์ `.pvk` ที่ไม่ได้เข้ารหัส (คีย์ส่วนตัว RSA) ซึ่งเป็นรูปแบบที่เครื่องมือทั่วไปใช้ส่งออก |
| `--dpapi-system HEX` | คีย์ของเครื่องและคีย์ผู้ใช้ของ SYSTEM และคีย์ของ LOCAL SERVICE และ NETWORK SERVICE ได้แก่ คีย์ Wi-Fi ข้อมูลรับรองของ SYSTEM (รหัสผ่านของงานตามกำหนดเวลา) และชั้น SYSTEM ของคีย์เบราว์เซอร์แบบ app-bound ค่านี้จะถูกลองเฉพาะกับมาสเตอร์คีย์ในโฟลเดอร์ `Protect` ของ SYSTEM (`Windows\System32\Microsoft\Protect\S-1-5-18` และโฟลเดอร์ `User` ภายในนั้น) และในโปรไฟล์ของ LOCAL SERVICE และ NETWORK SERVICE ที่อยู่นอกโฟลเดอร์ `Users` ใด ๆ ของชุดข้อมูลที่เก็บรวบรวม รวมถึงกับมาสเตอร์คีย์ที่ระบุด้วย `-f` ซึ่งไม่ทราบ SID หรือมี SID ของบริการ ให้ระบุคีย์ของเครื่องตามด้วยคีย์ผู้ใช้ (รวมกัน 40 ไบต์ เป็นเลขฐานสิบหก โดยจะละเว้น `0x`, `:` และช่องว่าง และจะใช้ความลับขนาด 44 ไบต์ที่มีเวอร์ชันอยู่ด้วยก็ได้) หากไม่ใช้ตัวเลือกนี้ ค่าจะถูกอ่านจากไฮฟ์ `SYSTEM` และ `SECURITY` ที่ `-d` พบ ทั้งค่าปัจจุบันและค่าเดิม |
| `--master-key GUID:HEX` | รายการที่ป้องกันด้วยมาสเตอร์คีย์นั้น โดยระบุเป็นคีย์ขนาด 64 ไบต์หรือ SHA-1 ขนาด 20 ไบต์ของคีย์ เช่น จากอิมเมจหน่วยความจำ แต่ละรายการจะถูกตรวจสอบกับลายเซ็นด้วยคีย์ คีย์ที่ผิดจึงให้ผลเป็น `Wrong password or key` แถวของมาสเตอร์คีย์นั้นเองจะระบุว่า `GivenKey` และไม่แสดงคีย์ซ้ำ |
| `CREDHIST` (พบด้วย `-d`) | เมื่อเปิดด้วยรหัสผ่านหรือแฮชปัจจุบัน รายการล่าสุดจะให้แฮชของรหัสผ่านก่อนหน้า แฮชเหล่านั้นเปิดรายการถัดไป และต่อไปเรื่อย ๆ จากนั้นมาสเตอร์คีย์ที่ยังเข้ารหัสด้วยรหัสผ่านใดในนั้นก็จะเปิดได้ด้วย (`KeySource` เป็น `CredHist`) |

รหัสผ่านหรือแฮชจะผูกกับผู้ใช้ด้วย `USER=` โดย `USER` คือชื่อโฟลเดอร์โปรไฟล์ เช่น `--password analyst=...` หรือ SID เช่น `--ntlm-hash S-1-5-21-...-1105=...` ค่าที่ไม่มี `USER=` จะถูกลองกับผู้ใช้ทุกคน ชื่อผู้ใช้ของ Windows มี `=` ไม่ได้ ดังนั้น `=` ตัวแรกจึงเป็นจุดสิ้นสุดของชื่อผู้ใช้ หากรหัสผ่านมี `=` ให้ระบุเป็น `*=PASSWORD` เพื่อลองกับผู้ใช้ทุกคน แต่ละตัวเลือกระบุซ้ำได้ มาสเตอร์คีย์ที่อยู่นอกโฟลเดอร์ `Protect\<SID>` จะถูกลองเฉพาะกับค่าที่ระบุไว้สำหรับ SID เท่านั้น เพราะ SID เป็นส่วนหนึ่งของคีย์

Windows สร้างมาสเตอร์คีย์ใหม่ทุก 90 วันและเก็บคีย์เก่าไว้ blob เก่าจึงยังเปิดได้ เมื่อผู้ใช้เปลี่ยนรหัสผ่าน Windows จะเข้ารหัสมาสเตอร์คีย์ที่มีอยู่ใหม่ด้วยรหัสผ่านใหม่ และเพิ่มรหัสผ่านเดิมลงใน CREDHIST ไฟล์มาสเตอร์คีย์จากก่อนการเปลี่ยนรหัสผ่าน เช่น ไฟล์ใน shadow copy หรือในการเก็บรวบรวมครั้งก่อน ยังคงเข้ารหัสด้วยรหัสผ่านเดิม และ CREDHIST เปิดไฟล์นั้นได้ เมื่อผู้ดูแลระบบรีเซ็ตรหัสผ่าน รหัสผ่านเดิมจะไม่ถูกเพิ่มลงใน CREDHIST เพราะ Windows ไม่รู้รหัสผ่านนั้น คีย์ที่เข้ารหัสด้วยรหัสผ่านเดิมจึงเปิดได้ด้วยตัวรหัสผ่านเดิมเองหรือคีย์สำรองของโดเมนเท่านั้น

## ความลับและ `--reveal` { #reveal }

เมื่อใช้ `-o` ให้เลือกโฟลเดอร์ที่จำกัดสิทธิ์การเข้าถึงไว้นอกโครงสร้างโฟลเดอร์หลักฐาน Juntei ไม่ยอมรับลิงก์สัญลักษณ์เป็นไฟล์ปลายทางของรายงาน เมื่อใช้ `-C` โปรแกรมจะแทนที่รายงานเดิมหลังจากเขียนไฟล์ใหม่สำเร็จแล้วเท่านั้น ใน Linux และ macOS ค่าเริ่มต้นอนุญาตให้เฉพาะเจ้าของเข้าถึงไฟล์ได้ ส่วน Windows ให้ตรวจสอบสิทธิ์ของโฟลเดอร์ปลายทาง หากเปลี่ยนเส้นทางเอาต์พุตมาตรฐาน เชลล์จะควบคุมการสร้างไฟล์

หากไม่ใช้ `--reveal` เอาต์พุตจะมีคอลัมน์เดียวกัน แต่ `Secret` และ `SecretFormat` จะว่างเปล่า และ `SecretLength` จะให้ความยาวของความลับเป็นไบต์ จะไม่มีการเขียนแฮชหรือค่าอื่นใดที่ได้มาจากความลับ เมื่อใช้ `--reveal` Juntei จะพิมพ์คำเตือนหนึ่งบรรทัดทาง stderr ว่าเอาต์พุตมีรหัสผ่านและคีย์ที่ถอดรหัสแล้ว และ `Secret` จะมี:

- ความลับของข้อมูลรับรองหรือของข้อมูลรับรองใน vault เป็นข้อความ เมื่อเป็นข้อความที่ถูกต้องและไม่มีอักขระควบคุม มิฉะนั้นจะเป็นเลขฐานสิบหก (`Hex`) รหัสผ่านโดเมน (`CredentialType` เป็น `Domain password` และ `Domain visible password`) และข้อมูลรับรองใน vault จะถูกอ่านเป็น UTF-16LE (`SecretFormat` เป็น `UTF-16LE`) ข้อมูลรับรองอื่น ๆ มีเนื้อหาตามที่โปรแกรมที่บันทึกข้อมูลรับรองนั้นเขียนไว้ เครื่องมือของ Windows เองเขียนเป็น UTF-16LE ส่วนโปรแกรมอื่นมักเขียนเป็น UTF-8 เช่น Git credential helper Juntei จะแสดงเป็น UTF-8 เมื่อเป็นข้อความ UTF-8 ที่ถูกต้อง มิฉะนั้นจะแสดงเป็น UTF-16LE ไบต์บางชุดอ่านเป็นข้อความได้ทั้งสองแบบ (ข้อความ UTF-16LE `東山` คือข้อความ UTF-8 `qgq\`) ในกรณีนั้น `Problems` จะระบุว่าความลับนี้อ่านเป็นข้อความ UTF-16LE ได้ด้วย
- คีย์ Wi-Fi ตามที่เขียนไว้ในโปรไฟล์ (passphrase เป็นข้อความ คีย์ดิบเป็นเลขฐานสิบหก)
- ค่าต่อไปนี้เป็นเลขฐานสิบหก ได้แก่ มาสเตอร์คีย์ (64 ไบต์) คีย์สองตัวของนโยบาย vault ต่อกัน คีย์เบราว์เซอร์ (32 ไบต์) และ SHA-1 ตามด้วยแฮช NT ของรหัสผ่านก่อนหน้าจากรายการ CREDHIST (36 ไบต์)

รหัสผ่าน แฮช และคีย์ที่ระบุในบรรทัดคำสั่งจะไม่ถูกเขียนลงในเอาต์พุต ล็อก `Problems` หรือข้อความแสดงข้อผิดพลาดเลย ตัวเลือกที่มีค่ารูปแบบไม่ถูกต้องจะแจ้งชื่อตัวเลือก ไม่ใช่ค่า อย่างไรก็ตาม ค่าเหล่านี้อาจยังคงค้างอยู่ในประวัติของเชลล์และในล็อกโปรเซสของคอมพิวเตอร์ที่ใช้วิเคราะห์ ให้เก็บรักษาเอาต์พุตที่เปิดเผยความลับอย่างระมัดระวังไม่น้อยกว่าหลักฐานต้นทาง `auto-parse` ไม่เปิดเผยความลับเลยและไม่รับรหัสผ่าน

## การใช้งานอย่างถูกกฎหมายและมีจริยธรรม { #legal-and-ethical-use }

การถอดรหัสข้อมูลรับรองอาจต้องมีอำนาจตามกฎหมาย เช่น หมายศาล ความยินยอมของเจ้าของ หรือนโยบายขององค์กรของคุณ แม้ว่าคุณจะครอบครองหลักฐานอยู่แล้วก็ตาม ใช้เฉพาะรหัสผ่าน แฮช และคีย์ที่คุณได้รับอนุญาตให้ใช้ เปิดเฉพาะสิ่งที่การสืบสวนจำเป็นต้องใช้ และปฏิบัติต่อสิ่งที่คุณเปิดเผยในฐานะหลักฐาน อย่าใช้ข้อมูลรับรองที่กู้คืนได้เพื่อเข้าสู่ระบบหรือบริการใด ๆ เว้นแต่จะได้รับอนุญาตอย่างชัดแจ้งให้ทำเช่นนั้น

## ข้อควรระวังสำหรับนักวิเคราะห์ { #analyst-cautions }

- **เวลามาจากเนื้อหาของไฟล์เท่านั้น** มาสเตอร์คีย์และรายการ CREDHIST ไม่มีเวลา และเวลาเขียนล่าสุดของไฟล์ Credential Manager อยู่ในส่วนที่ถูกเข้ารหัส จึงแสดงได้เฉพาะเมื่อเปิดไฟล์ได้แล้ว เวลาเขียนล่าสุดของข้อมูลรับรองใน vault ไม่ได้เข้ารหัส ไม่มีการใช้เวลาของระบบไฟล์เลย
- **ข้อมูลรับรองไม่ใช่การเข้าสู่ระบบ** ข้อมูลรับรองที่บันทึกไว้พิสูจน์ได้เพียงว่าโปรไฟล์นั้นบันทึกไว้ ให้ตรวจสอบเหตุการณ์การเข้าสู่ระบบ และล็อก RDP และ SMB ทั้งสองฝั่งก่อนจะสรุปว่ามีการใช้งาน
- **`Wrong password or key` ครอบคลุมสาเหตุหลายอย่าง:** รหัสผ่านผิด รหัสผ่านของบัญชีอื่น บัญชีภายในเครื่องที่ได้รับแฮช NT คีย์ที่สร้างภายใต้รหัสผ่านที่เก่ากว่าโดยไม่มี CREDHIST ของคีย์นั้น หรือมาสเตอร์คีย์จากคอมพิวเตอร์เครื่องอื่น `Master key missing` หมายความว่ารายการระบุมาสเตอร์คีย์ที่ค้นหาไม่พบ ให้เก็บรวบรวมโฟลเดอร์ `Protect` ของเจ้าของ หรือระบุด้วย `--master-keys`
- **ผู้ใช้** มาจากโฟลเดอร์โปรไฟล์และโฟลเดอร์ `Protect\<SID>` ในโปรไฟล์เดียวกัน (`UserSource`) รายการที่พบมาสเตอร์คีย์ของตนจะใช้เจ้าของของคีย์นั้น (`Master key`) เมื่อโปรไฟล์ไม่ได้ระบุเจ้าของหรือระบุเจ้าของคนอื่น ได้แก่ คีย์ Wi-Fi ซึ่งเปิดด้วยคีย์ของ SYSTEM หรือรายการในโฟลเดอร์โปรไฟล์ที่มีคีย์ของ SID สองค่า รายการ CREDHIST ระบุ SID ที่รายการนั้นเป็นของ
- **คีย์เบราว์เซอร์แบบ app-bound** Chrome 127 ขึ้นไปเข้ารหัสคีย์เป็นสามชั้น ได้แก่ ขั้นตอนของ elevation service ของ Chrome ซึ่งระบุด้วยแฟล็ก ตามด้วยคีย์ DPAPI ของผู้ใช้ แล้วจึงเป็นคีย์ผู้ใช้ของ SYSTEM ส่วน Juntei จะเปิดชั้นเหล่านี้ในลำดับย้อนกลับ แฟล็ก `1` (AES-256-GCM) และ `2` (ChaCha20-Poly1305) เปิดได้ ส่วนแฟล็ก `3` เข้ารหัสคีย์ด้วยคีย์จากที่เก็บคีย์ CNG ของ Windows ซึ่ง Juntei ไม่ได้อ่าน จึงรายงานเป็น `Not supported` พร้อมแฟล็กใน `Flags` คีย์ที่เก็บไว้โดยไม่มีขั้นตอนของแฟล็ก (32 ไบต์) จะถูกอ่านตามสภาพเดิม
- **ความเสียหาย** จะถูกรายงาน แต่ไม่ทำให้การทำงานหยุด ไฟล์ที่ถูกตัดสั้นหรือเสียหายจะยังคงได้ส่วนที่อ่านได้ และ `Problems` จะบอกว่ามีอะไรผิดปกติ รายการ CREDHIST ที่เสียหายจะทำให้ห่วงโซ่หยุดที่รายการนั้น จึงเข้าถึงรหัสผ่านที่เก่ากว่าไม่ได้ มาสเตอร์คีย์และรายการ CREDHIST ที่มีจำนวนรอบ PBKDF2 มากกว่า 100,000 รอบ (Windows 10 และ 11 เขียน 8,000 รอบ) จะไม่ถูกลอง และการรันแต่ละครั้งจะหยุดลองคีย์เมื่อครบ 100,000,000 รอบของ PBKDF2 (ประมาณหนึ่งนาที) เพื่อไม่ให้ไฟล์ที่ถูกวางไว้โดยเจตนาทำให้การทำงานค้าง ทั้งสองกรณีจะรายงานเป็น `Not tried` หากการรันถึงขีดจำกัดนั้น ให้ระบุรหัสผ่านหรือแฮชแต่ละค่าสำหรับผู้ใช้ของค่านั้นเท่านั้น (`USER=`) หรือวิเคราะห์ไฟล์ให้น้อยลง

## วิเคราะห์ด้วย Juntei { #parse-with-juntei }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-dpapi <-d <DIR>|-f <FILE>> [OPTIONS]

Input:
  -d, --directory <DIR>    Directory to search recursively for master keys, CREDHIST, credentials, vaults, Wi-Fi profiles, Chromium Local State files and SYSTEM and SECURITY hives
  -f, --file <FILE>        File path to one master key, Preferred, CREDHIST, credential, vault (.vpol, .vcrd), Wi-Fi profile (.xml) or Local State file
      --master-keys <DIR>  Directory to search for master keys as well (repeatable)

Keys:
      --password <[USER=]PASSWORD>  A user's password: [USER=]PASSWORD, USER a profile folder name or SID; without USER= it is tried for every user, and *=PASSWORD tries a password containing = for every user (repeatable)
      --ntlm-hash <[USER=]HASH>     A user's NT hash: [USER=]HASH, 32 hexadecimal digits (repeatable)
      --pvk <FILE>                  Domain backup key: an unencrypted .pvk file, for domain users' master keys (repeatable)
      --master-key <GUID:HEX>       A decrypted master key: GUID:HEX, the 64-byte key or its 20-byte SHA-1 (repeatable)
      --dpapi-system <HEX>          DPAPI_SYSTEM: the machine key then the user key in hexadecimal (repeatable). Read from SYSTEM and SECURITY hives that -d finds

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
  -C, --clobber             Overwrite files when saving
      --reveal              Write decrypted passwords and keys to the Secret column (otherwise only their length)

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
# What is there, without keys (and what the collected hives' DPAPI_SYSTEM opens)
juntei parse-dpapi -d evidence/HOST1 -o dpapi.csv
# A user's password, with the secrets
juntei parse-dpapi -d evidence/HOST1 --password 'analyst=<password>' --reveal -o dpapi-revealed.csv
# Every domain user, with the domain backup key
juntei parse-dpapi -d evidence/ --pvk backupkey.pvk -t jsonl
# One credential file, with its owner's Protect folder collected elsewhere
juntei parse-dpapi -f Credentials/<FILE> --master-keys Protect/ --ntlm-hash '<SID>=<hash>'
```

หากไม่มี `-o` หรือ `-t` จะแสดงเพียงสรุป ได้แก่ ไฟล์ที่พบ มาสเตอร์คีย์ จำนวนค่า `DPAPI_SYSTEM` ที่ได้จากไฮฟ์ และเรคคอร์ดแต่ละชนิดพร้อมจำนวนที่ถอดรหัสได้ เมื่อใช้ `-t csv`, `-t json` หรือ `-t jsonl` โดยไม่มี `-o` เรคคอร์ดจะถูกเขียนไปยัง stdout เพิ่ม `-C` เพื่อเขียนทับเอาต์พุตที่มีอยู่ เมื่อไม่พบไฟล์ใดเลย Juntei จะพิมพ์ `No DPAPI files (...) were found in <DIR>` ไฟล์ที่ใหญ่กว่า 16 MiB (64 MiB สำหรับ `Local State`) จะถูกรายงานและไม่ถูกอ่าน

## ฟิลด์เอาต์พุต { #output-fields }

| ฟิลด์ | การตีความ |
|---|---|
| `RecordType` | `MasterKey`, `CredHist`, `Credential`, `VaultPolicy`, `VaultCredential`, `WifiProfile` หรือ `BrowserKey` |
| `Decrypted` | `Yes` เมื่อเปิดส่วนที่ได้รับการป้องกันได้ (หรือคีย์ Wi-Fi ไม่ได้เข้ารหัส) มิฉะนั้นเป็น `No` |
| `KeySource` | สิ่งที่ใช้เปิด ได้แก่ `Password`, `NTLMHash`, `CredHist` (รหัสผ่านก่อนหน้าจาก CREDHIST), `DomainBackupKey`, `DPAPISystem`, `GivenKey` หรือ `Unprotected` (คีย์ Wi-Fi ที่ไม่ได้เข้ารหัส) คีย์เบราว์เซอร์แบบ app-bound จะแสดงแหล่งที่มาของแต่ละชั้น |
| `Reason` | เหตุผลที่เปิดไม่ได้ ได้แก่ `No key given`, `Wrong password or key`, `Master key missing`, `Master key damaged`, `Vault policy missing`, `Damaged`, `Not supported`, `Not tried` หรือ `No secret stored` |
| `MasterKeyGUID` | GUID ของมาสเตอร์คีย์ หรือของมาสเตอร์คีย์ที่รายการต้องใช้ (สองค่าสำหรับคีย์แบบ app-bound คือของ SYSTEM แล้วตามด้วยของผู้ใช้) |
| `User`, `UserSID`, `UserSource` | เจ้าของ และสิ่งที่ระบุว่าเป็นเจ้าของ ได้แก่ `Profile folder`, `Protect folder`, `System profile`, `Master key` หรือ `CREDHIST entry` |
| `LastWritten` | เวลาเขียนล่าสุดของข้อมูลรับรอง (เมื่อเปิดได้แล้ว) หรือของข้อมูลรับรองใน vault เป็น UTC |
| `PreferredExpiryTime`, `Preferred` | สำหรับมาสเตอร์คีย์: เวลาหมดอายุที่ไฟล์ `Preferred` กำหนดให้คีย์นี้ (UTC) และไฟล์นั้นระบุคีย์นี้หรือไม่ |
| `Version`, `Flags` | เวอร์ชันของมาสเตอร์คีย์หรือรายการ CREDHIST และแฟล็กของมาสเตอร์คีย์ แฟล็กของข้อมูลรับรอง และแฟล็กของคีย์แบบ app-bound |
| `HashAlgorithm`, `CipherAlgorithm`, `Rounds` | วิธีที่มาสเตอร์คีย์หรือรายการ CREDHIST ได้รับการป้องกัน เช่น `SHA-512`, `AES-256` และ `8000` |
| `Sections` | ส่วนต่าง ๆ ของไฟล์มาสเตอร์คีย์ ได้แก่ `MasterKey`, `BackupKey`, `CredHist` และ `DomainKey` |
| `CredHistGUID`, `DomainKeyGUID` | รายการ CREDHIST ที่มาสเตอร์คีย์หรือรายการนั้นเชื่อมโยงถึง และ GUID ของคีย์สำรองของโดเมน |
| `Description` | คำอธิบายของ blob เช่น `Local Credential Data`, `Enterprise Credential Data` หรือ `Google Chrome` |
| `Name` | ชื่อของ vault ชื่อที่แสดงของข้อมูลรับรองใน vault หรือชื่อของโปรไฟล์ Wi-Fi |
| `Target`, `TargetAlias`, `Identity` | ข้อมูลรับรองใช้สำหรับอะไร (เช่น `Domain:target=TERMSRV/rdp.example.test` หรือ `LegacyGeneric:target=...`) ชื่อแทน (alias) และชื่อผู้ใช้ที่บันทึกไว้พร้อมกัน สำหรับข้อมูลรับรองใน vault คือทรัพยากรและชื่อผู้ใช้ |
| `CredentialType`, `Persist` | `Generic`, `Domain password`, `Domain certificate`, `Domain visible password` และอื่น ๆ และ `Session`, `Local machine` หรือ `Enterprise` (ย้ายตามโปรไฟล์แบบ roaming) |
| `Comment`, `CredentialAttributes` | ความคิดเห็นของข้อมูลรับรองและชื่อของแอตทริบิวต์ จะไม่เขียนค่าของแอตทริบิวต์ เพราะอาจมีความลับอยู่ |
| `Schema` | ชื่อ schema ของข้อมูลรับรองใน vault จากไฟล์ `.vsch` หรือจาก schema ที่ Windows รู้จัก มิฉะนั้นจะเป็น GUID ของ schema |
| `SSID`, `Authentication`, `Encryption`, `KeyType` | ชื่อและการรักษาความปลอดภัยของเครือข่าย Wi-Fi และชนิดของคีย์ (`passPhrase` หรือ `networkKey`) สำหรับคีย์เบราว์เซอร์คือ `encrypted_key` หรือ `app_bound_encrypted_key` |
| `Browser`, `ProfilePath` | เบราว์เซอร์ ซึ่งได้จากพาธของ `Local State` และโฟลเดอร์ `User Data` ของเบราว์เซอร์นั้น |
| `Secret`, `SecretLength`, `SecretFormat` | ดู [ความลับและ `--reveal`](#reveal) |
| `SourceFile` | ไฟล์ เป็นพาธสัมพัทธ์จากไดเรกทอรีอินพุต |
| `Problems` | ไฟล์ที่ถูกตัดสั้นหรือเสียหาย blob ที่ลายเซ็นไม่ตรงกับมาสเตอร์คีย์ของตน โครงสร้างที่ไม่รู้จัก และหมายเหตุอื่น ๆ ในทำนองเดียวกัน ห้ามซ่อนไว้ |

JSON และ JSONL มีฟิลด์เดียวกัน โดยตัวเลขยังคงเป็นตัวเลข `Problems` เป็นรายการ (list) และค่าว่างเป็น `null`

## การวิเคราะห์อัตโนมัติ { #automatic-parsing }

`auto-parse` รัน `parse-dpapi -d` กับคอมพิวเตอร์แต่ละเครื่องที่เก็บรวบรวมมา และบันทึกเรคคอร์ดเป็น `Accounts/DPAPI.csv` (หรือ `.json`/`.jsonl`) พร้อม `DPAPI-logs.txt` คำสั่งนี้ไม่ใช้รหัสผ่านใด ๆ และไม่เปิดเผยความลับเลย เรคคอร์ดจะมีเมทาดาทาข้างต้นและสิ่งที่ `DPAPI_SYSTEM` ของคอมพิวเตอร์เครื่องนั้นเองเปิดได้ (โปรไฟล์ Wi-Fi ข้อมูลรับรองของ SYSTEM และคีย์ของเครื่อง) โดยแสดงเพียงความยาวของความลับ สำหรับส่วนที่เหลือ ให้รัน `parse-dpapi` เองพร้อมข้อมูลคีย์ อิมเมจ VHDX และ E01 จะจัดเตรียม (stage) ไฟล์ DPAPI, schema ของ vault และไฮฟ์ `SYSTEM` และ `SECURITY` ไว้ให้

## พฤติกรรมในไทม์ไลน์ { #timeline-behavior }

`super-timeline` สร้างเหตุการณ์สามชนิด โดยมีผู้ใช้ มาสเตอร์คีย์ แหล่งที่มาของคีย์ และเป้าหมาย ชื่อผู้ใช้ ชนิด และความคิดเห็นของข้อมูลรับรองอยู่ในรายละเอียด ไม่มีเหตุการณ์ใดเก็บความลับไว้ แม้จะมาจากเอาต์พุตที่สร้างด้วย `--reveal` ก็ตาม

| เหตุการณ์ | ที่มา | พาธ |
|---|---|---|
| `Credential Manager credential last written` | `LastWritten` ของข้อมูลรับรองที่เปิดได้แล้ว | เป้าหมาย หากไม่มีจะใช้ไฟล์ |
| `Vault credential last written` | `LastWritten` | เป้าหมาย หากไม่มีจะใช้ไฟล์ |
| `DPAPI preferred master key expires` | `PreferredExpiryTime` | GUID ของมาสเตอร์คีย์ |

เวลาหมดอายุเป็นกำหนดเส้นตาย ไม่ใช่สิ่งที่เกิดขึ้นแล้ว แต่ใช้ระบุอายุของคีย์ปัจจุบันได้ Windows ตั้งเวลานี้ไว้ที่ 90 วันหลังจากสร้างคีย์ จึงแสดงว่ามีการใช้ DPAPI ในโปรไฟล์นั้นในช่วงประมาณ 90 วันก่อนเวลาหมดอายุ

## กลยุทธ์การตรวจสอบ { #investigation-strategy }

1. รัน `parse-dpapi` โดยไม่ใช้คีย์ก่อน หรืออ่าน `Accounts/DPAPI.csv` ซึ่งจะแสดงว่าโปรไฟล์ใดมีข้อมูลรับรองและ vault คอมพิวเตอร์รู้จักเครือข่าย Wi-Fi ใดบ้าง และคีย์ของคอมพิวเตอร์เองเปิดอะไรได้ โดยไม่ต้องแตะต้องความลับใด ๆ
2. อ่านข้อมูลรับรองของ SYSTEM ที่เปิดได้แล้ว เป้าหมาย `Domain:batch=TaskScheduler:Task:{GUID}` คืองานตามกำหนดเวลาที่เก็บไว้พร้อมรหัสผ่าน และชื่อผู้ใช้แสดงบัญชีที่งานนั้นใช้ทำงาน ให้เปรียบเทียบกับ [ไฟล์งานตามกำหนดเวลา](scheduled-tasks.md) และ [TaskCache](taskcache.md)
3. เมื่อได้รับอนุญาตและมีข้อมูลคีย์ ให้เปิดข้อมูลรับรองของผู้ใช้ เป้าหมาย `TERMSRV/<host>` คือการเข้าสู่ระบบ Remote Desktop ที่บันทึกไว้ ส่วน `Domain:target=<host>` คือแชร์เครือข่ายและการเข้าสู่ระบบ Windows อื่น ๆ ให้เปรียบเทียบกับ [การเข้าถึงระยะไกล (ฝั่งผู้ใช้)](remote-access.md), [แคชบิตแมปของ RDP](rdp-cache.md) และเหตุการณ์การเข้าสู่ระบบบนคอมพิวเตอร์ระยะไกล
4. ใช้ `LastWritten` และเวลาหมดอายุของคีย์ที่ใช้อยู่เพื่อระบุว่ามีการบันทึกข้อมูลรับรองเมื่อใดในไทม์ไลน์ และใช้รายการ CREDHIST เพื่อนับจำนวนครั้งที่เปลี่ยนรหัสผ่าน

## เวอร์ชันที่ทดสอบ { #tested-versions }

การทดสอบใช้ชุดข้อมูลสังเคราะห์ที่ตัวสร้างของ Juntei เองเขียนขึ้น (`test_files/dpapi/`) ได้แก่ บัญชีภายในเครื่องที่มีรหัสผ่านสามรหัส มาสเตอร์คีย์แบบ HMAC-SHA-1 และ 3DES ตามรูปแบบของ Vista ห่วงโซ่ CREDHIST ไฟล์ Credential Manager แปดไฟล์ vault ที่มีข้อมูลรับรองเว็บหนึ่งรายการและข้อมูลรับรองของแอปหนึ่งรายการ คีย์ของ Chrome, Edge, Brave และ Chromium ที่มีแฟล็ก app-bound 1, 2 และ 3 บัญชีโดเมนสองบัญชีพร้อมคีย์สำรองของโดเมน ไฮฟ์ SYSTEM และ SECURITY ที่มี `DPAPI_SYSTEM` คีย์ของเครื่องและคีย์ผู้ใช้ของ SYSTEM ข้อมูลรับรองของงานตามกำหนดเวลา โปรไฟล์ Wi-Fi และไฟล์ที่เสียหาย 16 ไฟล์ ไฟล์ที่ Windows 11 เวอร์ชัน 26H2 (build 26300) เขียนสำหรับบัญชีภายในเครื่องชั่วคราวครอบคลุมการเปลี่ยนรหัสผ่านจริง ได้แก่ มาสเตอร์คีย์ก่อนและหลังการเปลี่ยน CREDHIST ข้อมูลรับรองหกรายการ vault ที่มีข้อมูลรับรองสองรายการ และคีย์ของ Edge 159 และ Brave 1.101 (Chromium 159) โมดูล `dpapi` และ `secretsdump` ของ Impacket เปิดความลับเหล่านี้ได้ตรงกันทุกรายการ ดู [การตรวจสอบความถูกต้อง](../resources/validation.md#dpapi) Edge และ Brave บนคอมพิวเตอร์ในแล็บไม่ได้เขียนคีย์แบบ app-bound ขั้นตอนของแฟล็กจึงทดสอบกับเนื้อหาที่สร้างขึ้นเพื่อการทดสอบ ทั้งในไฟล์สังเคราะห์ และบนคอมพิวเตอร์ในแล็บ ภายในชั้น DPAPI สองชั้นที่ Windows เขียน ไม่มีคีย์ที่ Chrome เขียนเองให้ใช้ทดสอบ

## รายละเอียดเพิ่มเติม { #further-details }

- [ความลับ LSA](lsa-secrets.md): คอมพิวเตอร์มี `DPAPI_SYSTEM` หรือไม่ และตั้งค่าไว้เมื่อใด
- [บัญชีภายในเครื่อง SAM](sam.md) และ [บัญชี Active Directory](ntds.md): บัญชีที่อยู่เบื้องหลัง SID
- [เว็บเบราว์เซอร์](browser.md): ประวัติ การดาวน์โหลด และคุกกี้ของเบราว์เซอร์
- [เครือข่าย](networks.md): เวลาที่คอมพิวเตอร์เชื่อมต่อกับเครือข่าย Wi-Fi
- [Microsoft: CryptProtectData](https://learn.microsoft.com/en-us/windows/win32/api/dpapi/nf-dpapi-cryptprotectdata)
- [Microsoft: วิธีแก้ไขปัญหา Data Protection API](https://learn.microsoft.com/en-us/troubleshoot/windows-server/certificates-and-public-key-infrastructure-pki/troubleshoot-dpapi)
- [Microsoft: โครงสร้าง CREDENTIALW](https://learn.microsoft.com/en-us/windows/win32/api/wincred/ns-wincred-credentialw)
- [โมดูล DPAPI ของ impacket](https://github.com/fortra/impacket/blob/master/impacket/dpapi.py)
