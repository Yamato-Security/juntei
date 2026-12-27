# บันทึกการใช้งาน .NET CLR { #net-clr-usage-logs }

## สิ่งที่ล็อกบันทึกไว้ { #what-the-log-records }

runtime ของ .NET Framework 4 (CLR) เก็บล็อกข้อความขนาดเล็กไว้หนึ่งไฟล์สำหรับแต่ละโปรแกรมที่รัน เพื่อให้ Auto NGen
ซึ่งก็คือ [native image task](https://learn.microsoft.com/en-us/dotnet/framework/tools/ngen-exe-native-image-generator#native-image-task)
คอมไพล์ native image ของไลบรารีที่โปรแกรมใช้ได้ ล็อกตั้งชื่อตามไฟล์อิมเมจของโปรแกรม และเก็บไว้ในโปรไฟล์ของบัญชี
ที่รันโปรแกรมนั้น:

```text
C:\Users\analyst\AppData\Local\Microsoft\CLR_v4.0\UsageLogs\QuillSorter.exe.log
```

บรรทัดในล็อกแสดง binding context และ assembly จาก global assembly cache (GAC) ที่โปรแกรมโหลด:

```text
1,"fusion","GAC",0
1,"WinRT","NotApp",1
3,"System, Version=4.0.0.0, Culture=neutral, PublicKeyToken=b77a5c561934e089","C:\WINDOWS\assembly\NativeImages_v4.0.30319_64\System\d973369fb896a5260fd1c55d1660e08d\System.ni.dll",0
2,"Microsoft.Activities.Build, Version=4.0.0.0, Culture=neutral, PublicKeyToken=31bf3856ad364e35",0
2,"C:\WINDOWS\system32\WinMetadata\Windows.Data.winmd",1
```

- **`1`** ประกาศ binding context และหมายเลขที่บรรทัดอื่นใช้อ้างถึง context นั้น ล็อกของโปรแกรมเดสก์ท็อปขึ้นต้นด้วย
  `fusion`/`GAC` (0) และ `WinRT`/`NotApp` (1)
- **`3`** คือ assembly ที่ runtime โหลดจาก native image ของ assembly นั้น พร้อมพาธของอิมเมจ
- **`2`** คือ assembly ที่โหลดโดยไม่มี native image ใน context `WinRT` บรรทัดนี้คือพาธของไฟล์เมทาดาทาของ
  Windows Runtime

ล็อกตั้งชื่อตามโปรเซส ไม่ใช่ตามโค้ด .NET โปรแกรมเนทีฟที่โฮสต์ runtime เช่น `powershell.exe` จะได้ล็อกตามชื่อของ
ตัวเอง ล็อกไม่แสดงตัวโปรแกรมเอง `mscorlib` DLL ส่วนตัวที่โหลดจากโฟลเดอร์ของโปรแกรมหรือด้วย `Assembly.LoadFrom`
assembly ที่โหลดจากไบต์ และ resource assembly เฉพาะภาษาและวัฒนธรรม (culture)

<span class="evidence-strength">ข้อสรุปที่ดีที่สุด:</span> โปรแกรม .NET Framework ที่มีชื่อไฟล์อิมเมจนี้เคยทำงานภายใต้
บัญชีของโปรไฟล์นี้ และ runtime ของโปรแกรมปิดตัวตามปกติอย่างน้อยหนึ่งครั้ง บรรทัดต่าง ๆ แสดง assembly ใน GAC ของ
การรันครั้งที่เขียนไฟล์เป็นครั้งล่าสุด ล็อกไม่มีพาธ บรรทัดคำสั่ง แฮช หรือเวลา

## เมื่อใดที่ runtime เขียนและลบล็อก { #when-the-runtime-writes-and-deletes-a-log }

กฎเหล่านี้มาจากการทดสอบบน Windows 11 (เวอร์ชัน 26H2, ARM64) กับ `clr.dll` 4.8.10011.0 ของ runtime ทั้ง build
แบบ x64, x86 และ ARM64 และจากโค้ดของ build นั้น

- **เขียนเฉพาะเมื่อ runtime ปิดตัวตามปกติ** ล็อกถูกเขียนหนึ่งครั้งเมื่อ `Main` คืนค่า หรือเมื่อโปรแกรมเรียก
  `Environment.Exit` โปรแกรมที่จบด้วย exception ที่ไม่ได้จัดการหรือด้วย `Environment.FailFast` หรือถูก kill
  จะไม่เขียนล็อก และล็อกของโปรแกรมที่กำลังทำงานอยู่จะปรากฏเมื่อโปรแกรมออกแล้วเท่านั้น
- **ไม่เกินหนึ่งครั้งทุก 24 ชั่วโมง** runtime อ่านเวลาเขียนล่าสุดของล็อกที่มีอยู่ตอนเริ่มทำงาน และอ่านอีกครั้งก่อนเขียน
  หากล็อกถูกเขียนไปเมื่อไม่ถึง 24 ชั่วโมงก่อน การรันครั้งนั้นจะไม่เปลี่ยนแปลงล็อก
- **เขียนแทนที่ทั้งไฟล์** การรันครั้งหลังเขียนล็อกใหม่ทับล็อกเดิม ไฟล์ยังคงเวลาสร้างเดิมไว้ และบรรทัดในไฟล์เป็นของ
  การรันครั้งล่าสุดเท่านั้น
- **ไม่มีล็อกที่เกิน 32 KiB** บรรทัดต่าง ๆ ถูกเก็บไว้ในบัฟเฟอร์ขนาด 32 KiB การรันที่บรรทัดใส่ไม่พอจะไม่เขียนล็อกเลย
  ในการทดสอบ โปรแกรมที่โหลด assembly ใน GAC 440 รายการเขียนล็อกขนาด 28,985 ไบต์ ส่วนโปรแกรมที่โหลด 500 รายการ
  ไม่ได้เขียนล็อก
- **ใน build นี้จะเขียนเฉพาะเมื่อมีค่าในรีจิสทรี** build ที่ทดสอบเขียนล็อกเฉพาะเมื่อค่า DWORD
  `AllowPotentiallyInsecureAutoNgenBehaviors` เป็น 1 ใน `HKLM\SOFTWARE\Microsoft\.NETFramework`
  (`HKLM\SOFTWARE\WOW6432Node\Microsoft\.NETFramework` สำหรับโปรแกรม 32 บิต) หากไม่มีค่านี้ก็ไม่มีล็อกถูกเขียน
  งานวิจัยสาธารณะจากปี 2021 อธิบายถึงล็อกบนคอมพิวเตอร์ที่ใช้การตั้งค่าเริ่มต้น แสดงว่า build ก่อนหน้านี้เขียนล็อกโดย
  ไม่ต้องมีค่านี้ ล็อกที่เขียนไว้ก่อนการอัปเดตจะคงอยู่จนกว่าจะถูกลบ ไม่ได้ทดสอบว่า runtime เริ่มต้องการค่านี้ตั้งแต่เมื่อใด
- **การตั้งค่าอื่น ๆ** การตั้งค่า runtime `NGenAssemblyUsageLog` (ค่าสตริงใน `HKLM\SOFTWARE\Microsoft\.NETFramework`
  หรือ `HKCU\SOFTWARE\Microsoft\.NETFramework` หรือตัวแปรสภาพแวดล้อม `COMPlus_NGenAssemblyUsageLog`)
  ใช้แทนโฟลเดอร์โปรไฟล์ เมื่อตั้งเป็น `C:\Temp\ulog` ล็อกถูกเขียนลงใน `C:\Temp\ulog\Microsoft\CLR_v4.0\UsageLogs`
  งานวิจัยสาธารณะรายงานว่าโฟลเดอร์ที่ไม่มีอยู่จริงหมายถึงไม่มีล็อกเลย ตามโค้ดของ runtime ค่านโยบาย
  `OptimizeUsedBinaries` ที่ตั้งเป็น 0 ใน `HKLM\SOFTWARE\Microsoft\.NETFramework\NGen\Policy\v4.0` และการตั้งค่า
  runtime `UseLegacyJit` ที่ตั้งเป็น 1 ก็ปิดการเขียนล็อกเช่นกัน (ไม่ได้ทดสอบ)
- **ถูกลบหลัง 30 วัน** ตามโค้ดของ `NGenTask.exe` ซึ่งงานตามกำหนดเวลา `.NET Framework NGEN v4.0.30319` เรียกใช้
  งานนี้อ่านล็อกแล้วลบล็อกที่มีเวลาเขียนล่าสุดเก่ากว่า 30 วัน หรือเก่ากว่าจำนวนวันในค่านโยบาย `MinDaysInDisuse`
  ใต้ `HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\SpaceManagement` งานนี้ประมวลผลโปรไฟล์ของบัญชี
  ที่งานทำงานภายใต้ หรือทุกโปรไฟล์บนคอมพิวเตอร์ ส่วนนี้ไม่ได้ทดสอบ ล็อกที่เก่ากว่านั้นจะยังคงอยู่หากงานยังไม่ได้
  ประมวลผลโปรไฟล์ของล็อกนั้น

## ตำแหน่งและการเก็บรวบรวม { #location-and-collection }

```text
C:\Users\<user>\AppData\Local\Microsoft\CLR_v4.0\UsageLogs\<program>.log
C:\Users\<user>\AppData\Local\Microsoft\CLR_v4.0_32\UsageLogs\<program>.log
C:\Users\<user>\AppData\Local\Microsoft\CLR_v4.0_ARM64\UsageLogs\<program>.log
C:\Users\<user>\AppData\Local\Packages\<package>\AC\Microsoft\CLR_v4.0\UsageLogs\<program>.log
C:\Windows\System32\config\systemprofile\AppData\Local\Microsoft\CLR_v4.0\UsageLogs\<program>.log
C:\Windows\SysWOW64\config\systemprofile\AppData\Local\Microsoft\CLR_v4.0_32\UsageLogs\<program>.log
C:\Windows\ServiceProfiles\LocalService\AppData\Local\Microsoft\CLR_v4.0\UsageLogs\<program>.log
C:\Windows\ServiceProfiles\NetworkService\AppData\Local\Microsoft\CLR_v4.0_32\UsageLogs\<program>.log
```

runtime เขียนลงใต้โฟลเดอร์ `LOCALAPPDATA` ของโปรเซส ดังนั้นโปรไฟล์จึงเป็นของบัญชีที่โปรแกรมทำงานภายใต้
ชื่อโฟลเดอร์บอก runtime ได้แก่ `CLR_v4.0` สำหรับ x64, `CLR_v4.0_32` สำหรับ x86 และ `CLR_v4.0_ARM64` สำหรับ ARM64
บน Windows แบบ ARM64 โปรแกรมแบบ AnyCPU หรือ x64 ทำงานใน runtime แบบ x64 ผ่านการจำลองและเขียนลงใน `CLR_v4.0`
ส่วน Windows PowerShell แบบ ARM64 เนทีฟเขียนลงใน `CLR_v4.0_ARM64` โปรแกรม 32 บิตที่ทำงานในฐานะ SYSTEM
เขียนลงในสำเนา `SysWOW64` ของโปรไฟล์ระบบ เพราะ Windows เปลี่ยนเส้นทางการเข้าถึงไฟล์ของโปรแกรมนั้น แอปแบบแพ็กเกจ
เก็บล็อกไว้ใต้โฟลเดอร์ `AC` ของแพ็กเกจ (ไม่ได้ทดสอบ)

ให้เก็บรวบรวมโฟลเดอร์ `AppData\Local\Microsoft\CLR_*` ของทุกโปรไฟล์ รวมถึงโปรไฟล์ระบบและโปรไฟล์ของบริการ
อินพุตแบบไดเรกทอรีและ `auto-parse` อ่านไฟล์ `.log` ทุกไฟล์ในโฟลเดอร์ `UsageLogs` ของโฟลเดอร์ `CLR_*`
ไม่ว่าจะอยู่ในโปรไฟล์หรือโฟลเดอร์ใด `ngen.log` ที่อยู่ข้าง `UsageLogs` เป็นล็อกของ NGen task เองและไม่ถูกอ่าน

## การอ่านเวลา { #reading-the-times }

ล็อกไม่มีเวลา และ Juntei ไม่ได้นำเวลาใดมาจากระบบไฟล์ ให้อ่านเวลาของไฟล์ล็อกจาก `$MFT` (`parse-ntfs mft`)
และ USN Journal (`parse-ntfs usn-journal`):

- **เวลาสร้าง:** การปิดตัวตามปกติครั้งแรกที่บันทึกไว้สำหรับชื่อโปรแกรมนี้ในโฟลเดอร์นี้ หากล็อกถูกลบแล้วเขียนใหม่
  เช่น หลังจาก NGen task ลบล็อก เวลานี้คือการรันครั้งแรกหลังจากนั้น
- **เวลาแก้ไขล่าสุด:** การรันที่เขียนบรรทัดปัจจุบัน ซึ่งอยู่หลังการเขียนครั้งก่อนอย่างน้อย 24 ชั่วโมง
- **การรันในระหว่างนั้น:** การรันภายใน 24 ชั่วโมงหลังการเขียน การรันที่จบอย่างผิดปกติ และการรันที่โหลด assembly
  มากเกินไป จะไม่ทิ้งร่องรอยไว้ในไฟล์ เวลาสร้างและเวลาแก้ไขที่ห่างกันไม่ถึงหนึ่งวินาทีหมายความว่ามีการรันที่ถูกบันทึก
  เพียงครั้งเดียวที่เขียนไฟล์นี้
- **เวลาคือตอนสิ้นสุดการรัน** runtime เขียนล็อกเมื่อโปรแกรมปิดตัว ดังนั้นโปรแกรมจึงเริ่มทำงานก่อนหน้านั้น อาจเป็น
  ไม่กี่วินาทีหรือหลายวัน
- **เรคคอร์ด USN Journal** ของไฟล์แสดงว่าไฟล์ถูกสร้างและเขียนใหม่เมื่อใด ตราบที่ journal ยังเก็บเรคคอร์ดเหล่านั้นไว้
  รวมถึงการเขียนที่เวลาปัจจุบันของไฟล์ไม่แสดงแล้ว

เวลาเข้าถึงไม่ใช่เวลาที่รัน

## ข้อควรระวังสำหรับนักวิเคราะห์ { #analyst-cautions }

- **ชื่อเป็นเพียงชื่อไฟล์อิมเมจ** สำเนาที่เปลี่ยนชื่อจะได้ล็อกตามชื่อใหม่ และโปรแกรมชื่อเดียวกันจากโฟลเดอร์ต่างกัน
  ใช้ล็อกร่วมกันหนึ่งไฟล์ ล็อกไม่มีพาธหรือแฮช
- **โปรไฟล์คือบัญชี ไม่ใช่ตัวบุคคล** บริการและงานตามกำหนดเวลาที่ทำงานในฐานะ SYSTEM, LocalService หรือ
  NetworkService เขียนลงในโปรไฟล์ของบัญชีเหล่านั้น โปรแกรมที่เริ่มในฐานะผู้ใช้อื่นเขียนลงในโปรไฟล์ของผู้ใช้นั้น
- **การไม่มีล็อกพิสูจน์ได้น้อยมาก** โปรแกรมอาจไม่ได้ใช้ .NET Framework อาจถูก kill หรือแครช อาจทำงานภายใน
  24 ชั่วโมงหลังการรันครั้งก่อนที่ถูกบันทึก อาจโหลด assembly มากเกินไป หรืออาจทำงานบน build ที่เขียนล็อกเฉพาะเมื่อมี
  `AllowPotentiallyInsecureAutoNgenBehaviors` นอกจากนี้ NGen task ผู้ใช้ หรือเครื่องมือล้างข้อมูลอาจลบล็อกไปแล้ว
  และการตั้งค่า runtime ข้างต้นก็ปิดการเขียนล็อกได้
- **บรรทัดมาจากการรันครั้งล่าสุดที่ถูกบันทึก** การรันครั้งก่อน ๆ อาจโหลด assembly อื่น
- **โปรแกรมของ Windows เองก็เขียนล็อก** ล็อกของโปรแกรมและโฮสต์ .NET ที่มากับ Windows เช่น `powershell.exe.log`
  พบได้บ่อย
- **ล็อกถูกแก้ไขได้** ล็อกแต่ละไฟล์เป็นไฟล์ข้อความในโปรไฟล์ของบัญชีนั้นเอง

## วิเคราะห์ด้วย Juntei { #parse-with-juntei }

```text
Usage: juntei parse-file clr-usage-logs <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find CLR usage logs
  -f, --file <FILE>      Parse one log

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json or jsonl
  -C, --clobber             Overwrite an existing output
```

```bash
juntei parse-file clr-usage-logs -d evidence/ -o clr-usage-logs.csv
juntei parse-file clr-usage-logs -d evidence/ -t jsonl | jq 'select(.User == "SYSTEM")'
juntei parse-file clr-usage-logs -f Users/analyst/AppData/Local/Microsoft/CLR_v4.0/UsageLogs/powershell.exe.log -t json
```

CSV เป็นรูปแบบไฟล์เริ่มต้น เมื่อใช้ `-t csv`, `-t json` หรือ `-t jsonl` โดยไม่มี `-o` จะเขียนเรคคอร์ดไปยัง stdout
หากไม่มีทั้งสองตัวเลือกจะแสดงเพียงสรุป ได้แก่ ล็อก บรรทัด assembly โฟลเดอร์ runtime ผู้ใช้ และโปรแกรม เพิ่ม `-C`
เพื่อเขียนทับเอาต์พุตที่มีอยู่ เอาต์พุตจะไม่ถูกเขียนทับไฟล์อินพุตใด ๆ เลย แม้จะใช้ `-C`

Juntei เขียนหนึ่งเรคคอร์ดต่อหนึ่งล็อก ตามลำดับพาธ ล็อกหนึ่งไฟล์คือหนึ่งเรคคอร์ดของการรันที่เขียนล็อกนั้นเป็นครั้งล่าสุด
ชื่อไฟล์บอกโปรแกรม และโฟลเดอร์บอกผู้ใช้และ runtime บรรทัดในล็อกกลายเป็นรายการ หากใช้หนึ่งเรคคอร์ดต่อหนึ่งบรรทัด
โปรแกรมและผู้ใช้จะซ้ำกันในทุกแถว และโปรแกรมที่โหลด assembly จำนวนมากจะดูเหมือนเหตุการณ์จำนวนมาก

เมื่อใช้ `-f` ไฟล์ใดก็ตามจะถูกอ่านเป็นล็อกการใช้งาน ผู้ใช้อ่านจากโฟลเดอร์ที่อยู่เหนือไฟล์ในพาธแบบสัมบูรณ์ ดังนั้นล็อก
ที่ระบุด้วย `-f` จึงยังคงมีผู้ใช้ ความเสียหายไม่ทำให้การทำงานหยุดลง ไฟล์ว่าง ไฟล์ที่มีแต่ไบต์ NUL บรรทัดสุดท้ายที่
ถูกตัด ส่วนเติม NUL ข้อความ UTF-16 หรือ byte order mark (ซึ่ง runtime ไม่ได้เขียน) การขึ้นบรรทัดแบบ LF ไบต์ที่ไม่ใช่
UTF-8 ชนิดบรรทัดที่ไม่รู้จัก บรรทัดที่ผิดรูปแบบ และการอ้างถึง context ที่ไม่ได้ประกาศ ยังคงเก็บส่วนที่อ่านได้ไว้ และ
`Problems` จะบอกว่ามีอะไรผิดปกติ ไฟล์ถูกอ่านได้สูงสุด 1 MiB

## ฟิลด์เอาต์พุต { #output-fields }

| ฟิลด์ | การตีความ |
|---|---|
| `ExecutableName` | ชื่อไฟล์ของล็อกโดยตัด `.log` ออก คือชื่อไฟล์อิมเมจของโปรแกรม เช่น `powershell.exe` |
| `User` | บัญชีที่โปรไฟล์เก็บล็อกนี้ไว้ ได้แก่ ชื่อโฟลเดอร์ใต้ `Users` หรือ `ServiceProfiles` หรือ `SYSTEM` สำหรับโปรไฟล์ระบบ (`SYSTEM (SysWOW64)` สำหรับสำเนา 32 บิต) ว่างเปล่าเมื่อล็อกไม่ได้อยู่ใต้ `AppData\Local` ของโปรไฟล์ |
| `UserSource` | `ProfilePath` เมื่ออ่าน `User` จากโฟลเดอร์ นอกนั้นว่างเปล่า |
| `Package` | โฟลเดอร์แพ็กเกจของล็อกของแอปแบบแพ็กเกจ (`Packages\<package>\AC`) |
| `Architecture` | `x64`, `x86` หรือ `ARM64` คือ runtime ที่เขียนลงในโฟลเดอร์นั้น |
| `RuntimeFolder` | `CLR_v4.0`, `CLR_v4.0_32`, `CLR_v4.0_ARM64` หรือชื่อโฟลเดอร์ `CLR_` อื่น |
| `AssemblyCount` | จำนวนบรรทัด assembly (`2` และ `3`) |
| `NativeImageCount` | จำนวน assembly ที่โหลดจาก native image (บรรทัด `3`) |
| `AssemblyNames` | ชื่ออย่างง่ายของ assembly (หรือชื่อไฟล์เมทาดาทา) ตามลำดับในล็อก |
| `Assemblies` | ชื่อที่แสดงของ assembly (หรือพาธไฟล์เมทาดาทา) ตามที่เขียนไว้ |
| `NativeImages` | พาธของ native image ในบรรทัด `3` |
| `Contexts` | binding context: `0: fusion, GAC; 1: WinRT, NotApp` |
| `SourceFile` | ล็อก เป็นพาธสัมพัทธ์จากไดเรกทอรีอินพุต |
| `Problems` | ไฟล์ว่างหรือเสียหาย การเข้ารหัสอื่น บรรทัดที่ผิดรูปแบบ context ที่ไม่ได้ประกาศ หรือ native image ของสถาปัตยกรรมที่ต่างจากของโฟลเดอร์ ห้ามซ่อนไว้ |

CSV รวมรายการเข้าด้วยกันด้วย `; ` ใน JSON และ JSONL `AssemblyNames`, `NativeImages` และ `Problems` เป็นรายการ
ของสตริง `Assemblies` เป็นรายการของออบเจ็กต์ที่มี `Line`, `Assembly`, `Name`, `Version`, `Culture`,
`PublicKeyToken`, `NativeImage` และ `Context` (หมายเลข context) และ `Contexts` เป็นรายการของออบเจ็กต์ที่มี
`Line`, `ID`, `Binder` และ `Scope` ค่าว่างเป็น `null`

## พฤติกรรมในไทม์ไลน์ { #timeline-behavior }

`auto-parse` บันทึกเรคคอร์ดเป็น `ProcessExecution/CLRUsageLogs.csv` (หรือ `.json`/`.jsonl`) และเพิ่มลงในไทม์ไลน์
แบบรวม `-j` `super-timeline` ไม่สร้างเหตุการณ์จากเรคคอร์ดเหล่านี้ เพราะล็อกไม่มีเวลา เรคคอร์ดยังคงอยู่ในอินพุต
ที่พาร์สแล้ว หากต้องการวางล็อกบนไทม์ไลน์ ให้ใช้เรคคอร์ด `$MFT` และ USN Journal ของไฟล์ล็อก

## กลยุทธ์การตรวจสอบ { #investigation-strategy }

1. แสดงรายการโปรแกรมตามผู้ใช้ และมองหาชื่อที่ไม่ใช่โปรแกรม .NET ของ Windows เอง หรือที่ทำงานภายใต้บัญชีที่
   ไม่คาดคิด
2. อ่านชื่อ assembly ซึ่งบอกว่าโปรแกรมใช้ไลบรารี .NET ใด เช่น `System.Management.Automation` (เอนจินของ
   PowerShell), `System.DirectoryServices` หรือ `System.Net.Http`
3. หาเวลาสร้างและเวลาแก้ไขของล็อกแต่ละไฟล์ รวมถึงเรคคอร์ด USN Journal ด้วย `parse-ntfs mft` และ
   `parse-ntfs usn-journal`
4. เปรียบเทียบชื่อกับ [Prefetch](prefetch.md), [Amcache](amcache.md), [BAM](bam.md) และเหตุการณ์การสร้างโปรเซส
   (Security 4688 หรือ Sysmon 1) เพื่อหาพาธของโปรแกรมและเวลารันอื่น ๆ

## เวอร์ชันที่ทดสอบ { #tested-versions }

การทดสอบใช้ล็อกที่ runtime เขียนบน VM ในห้องแล็บที่ใช้ Windows 11 เวอร์ชัน 26H2 (build 26300, ARM64) กับ
`clr.dll` 4.8.10011.0 จากโปรแกรมทดสอบขนาดเล็กที่ตั้งชื่อขึ้นเอง และจาก Windows PowerShell โปรแกรมเหล่านี้รันจาก
เซสชัน WinRM เซสชันของผู้ใช้ที่ล็อกออนอยู่ การแชร์ผ่านเครือข่าย และ `%TEMP%` ในฐานะ SYSTEM, LocalService และ
NetworkService และใน runtime แบบ x64, x86 และ ARM64 โปรแกรมจบทั้งแบบปกติและผิดปกติ รันซ้ำทั้งภายในและหลัง 24 ชั่วโมง
และโหลด assembly ใน GAC ตั้งแต่ 3 ถึงมากกว่า 500 รายการ ล็อกสังเคราะห์ครอบคลุมไฟล์ที่เสียหายและไฟล์ที่ถูกแปลง
รวมถึงโฟลเดอร์ของแอปแบบแพ็กเกจ ตัวอ่านแยกต่างหากที่เขียนด้วย Python ให้ค่าเดียวกันในทุกฟิลด์ของทุกล็อก ดู
[การตรวจสอบความถูกต้องของพาร์เซอร์](../resources/validation.md#net-clr-usage-logs)

## รายละเอียดเพิ่มเติม { #further-details }

- [Prefetch](prefetch.md), [Amcache](amcache.md) และ [BAM](bam.md): ร่องรอยอื่นของการรันโปรแกรม
- [ตารางไฟล์หลัก ($MFT)](mft.md) และ [USN Journal](usn-journal.md): เวลาของไฟล์ล็อก
- [Microsoft: Ngen.exe และ native image task](https://learn.microsoft.com/en-us/dotnet/framework/tools/ngen-exe-native-image-generator#native-image-task)
- [bohops: Investigating .NET CLR Usage Log Tampering Techniques For EDR Evasion](https://bohops.com/2021/03/16/investigating-net-clr-usage-log-tampering-techniques-for-edr-evasion/)
