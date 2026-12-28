# คู่มืออาร์ติแฟกต์ { #artifact-guide }

[**อาร์ติแฟกต์ 295 ชนิดใน 72 กลุ่ม**](../overview/supported-evidence.md#individual-artifacts)

Windows เก็บรักษาร่องรอยที่ซ้อนทับกันไว้ในระบบไฟล์ รีจิสทรี ฐานข้อมูลความเข้ากันได้
ประวัติของส่วนติดต่อผู้ใช้ การบันทึกการใช้ทรัพยากร และผลิตภัณฑ์ความปลอดภัย Juntei วิเคราะห์แหล่งข้อมูลเหล่านี้
แต่ผู้ตรวจสอบยังคงต้องตีความว่าแหล่งข้อมูลแต่ละแหล่งมีความหมายอย่างไร

## เลือกอาร์ติแฟกต์ตามคำถาม { #choose-an-artifact-by-question }

| คำถามในการตรวจสอบ | เริ่มต้นที่ | ยืนยันด้วย |
|---|---|---|
| นโยบายใดอาจส่งสคริปต์เริ่มต้นระบบมายังคอมพิวเตอร์เครื่องนี้ | [สถานะนโยบายกลุ่มในรีจิสทรี](group-policy.md#registry) | [ไฟล์นโยบายกลุ่ม](group-policy.md#files), [Prefetch](prefetch.md) |
| บันทึกบรรทัดคำสั่ง PowerShell ใดไว้บ้าง? | [ประวัติ PowerShell](powershell-history.md) | ล็อกเหตุการณ์ PowerShell, เทเลเมทรีของโปรเซส, Prefetch |
| เซสชัน PowerShell รันอะไรไปบ้าง และแสดงผลอะไร | [ทรานสคริปต์ PowerShell](powershell-transcripts.md) | [ประวัติ PowerShell](powershell-history.md), ล็อกเหตุการณ์ PowerShell, เทเลเมทรีของโปรเซส |
| มีการพิมพ์อะไรใน Git Bash ดิสทริบิวชัน WSL หรือพรอมต์ของ Python และ Node.js | [ประวัติเชลล์ Unix และ REPL](shell-history.md) | [ประวัติ PowerShell](powershell-history.md), เหตุการณ์การสร้างโปรเซส, [Prefetch](prefetch.md), `$MFT` และ USN Journal |
| ไฟล์ปฏิบัติการนี้เคยทำงานหรือไม่ | [Prefetch](prefetch.md) | [ShimCache](shimcache.md), [SRUM](srum.md), event log |
| ผู้ใช้เปิดใช้โปรแกรมบน Windows 11 ครั้งล่าสุดเมื่อใด และโปรแกรมแครชหรือไม่ | [บันทึกของตัวช่วยความเข้ากันได้ของโปรแกรม](pca.md) | [Amcache](amcache.md), [Prefetch](prefetch.md), [BAM](bam.md) |
| โปรแกรม .NET Framework ใดบ้างที่ทำงานภายใต้แต่ละบัญชี และโปรแกรมเหล่านั้นโหลดไลบรารีใด | [บันทึกการใช้งาน .NET CLR](clr-usage-logs.md) | [Prefetch](prefetch.md), [Amcache](amcache.md), เหตุการณ์การสร้างโปรเซส, `$MFT` และ USN Journal |
| ไฟล์นี้เคยมีอยู่หรือไม่ | [Amcache](amcache.md), [$MFT](mft.md) | [USN Journal](usn-journal.md), [$I30](i30.md), [ดัชนี Windows Search](windows-search.md), ShimCache |
| ไฟล์ อีเมล และหน้าเว็บใดบ้างที่เคยอยู่บนคอมพิวเตอร์เครื่องนี้ และเอกสารมีเนื้อหาว่าอย่างไร | [ดัชนี Windows Search](windows-search.md) | [$MFT](mft.md), [USN Journal](usn-journal.md), [Outlook](outlook.md), [เว็บเบราว์เซอร์](browser.md) |
| รูปภาพ วิดีโอ และเอกสารที่ผู้ใช้เปิดดูมีหน้าตาอย่างไร แม้จะถูกลบไปแล้ว | [แคชรูปขนาดย่อ](thumbcache.md) | [ดัชนี Windows Search](windows-search.md), [ถังรีไซเคิล](recycle-bin.md), [$MFT](mft.md), [USN Journal](usn-journal.md) |
| ไฟล์ถูกสร้าง เปลี่ยนชื่อ หรือลบเมื่อใด | [USN Journal](usn-journal.md) | [$MFT](mft.md), [$I30](i30.md), ข้อมูลที่ Defender กักกัน |
| ผู้ใช้ลบอะไรลงถังรีไซเคิล และลบเมื่อใด | [ถังรีไซเคิล](recycle-bin.md) | [USN Journal](usn-journal.md), [$MFT](mft.md), [LNK](lnk.md), [Jump Lists](jump-lists.md) |
| ชื่อหรือ timestamp ใดมีอยู่ก่อนเมทาดาทาจะเปลี่ยนแปลง | [$LogFile](logfile.md) | [$MFT](mft.md), [USN Journal](usn-journal.md), [$I30](i30.md) |
| ใครเป็นเจ้าของไฟล์ และใครสามารถเปลี่ยนแปลงไฟล์ได้ | [$Secure:$SDS](secure-sds.md) ร่วมกับ [$MFT](mft.md) | [SAM](sam.md), Security event log |
| เป้าหมายของทางลัดหรือไฟล์ Prefetch อยู่บนวอลุ่มใด | [$Boot](boot.md) | [LNK](lnk.md), [Prefetch](prefetch.md), [อุปกรณ์ USB](usb.md) |
| ผู้ใช้เปิดอะไรบ้าง | [Jump Lists](jump-lists.md), [LNK](lnk.md), [RecentDocs](recentdocs.md) | [ไทม์ไลน์ของ Windows](activities-cache.md), SRUM, Prefetch |
| มีการพิมพ์อะไรใน Notepad โดยไม่เคยบันทึก และไฟล์ใดเปิดอยู่ใน Notepad | [แท็บของ Notepad](notepad-tabs.md) | [Jump Lists](jump-lists.md), [LNK](lnk.md), [RecentDocs](recentdocs.md), `$MFT` และ USN Journal |
| ผู้ใช้เปิดโปรแกรมและไฟล์ใดบ้าง และใช้งานโปรแกรมเหล่านั้นนานเท่าใด | [ไทม์ไลน์ของ Windows](activities-cache.md) | [Prefetch](prefetch.md), [UserAssist](userassist.md), [Jump Lists](jump-lists.md), [LNK](lnk.md) |
| โปรแกรมใดใช้กล้อง ไมโครโฟน หรือตำแหน่งที่ตั้ง และใช้เมื่อใด | [Capability Access Manager](capability-access.md) | [Prefetch](prefetch.md), [Amcache](amcache.md), [BAM](bam.md), เหตุการณ์การสร้างโปรเซส |
| ข้อมูลการวินิจฉัยของ Windows บันทึกอะไรไว้เกี่ยวกับแอป อุปกรณ์ และหน้าเว็บที่ใช้งาน | [ข้อมูลการวินิจฉัย](event-transcript.md) | [เว็บเบราว์เซอร์](browser.md), [ไทม์ไลน์ของ Windows](activities-cache.md), [SRUM](srum.md), event log |
| โปรแกรมถ่ายโอนข้อมูลปริมาณมากหรือไม่ | [SRUM](srum.md) | telemetry จากไฟร์วอลล์ พร็อกซี DNS แพ็กเก็ต หรือ EDR |
| ผู้ใช้เข้าชมเว็บไซต์ใดบ้าง และดาวน์โหลดอะไร | [เว็บเบราว์เซอร์](browser.md), [Internet Explorer และ Edge รุ่นเก่า](webcache.md) | บันทึกของพร็อกซีและ DNS, `$MFT` และ USN Journal, Defender, SRUM |
| ไฟร์วอลล์อนุญาตหรือบล็อกการเชื่อมต่อใดบ้าง จากที่อยู่ใด และไปยังพอร์ตใด | [บันทึกของไฟร์วอลล์ Windows](firewall.md) | เหตุการณ์ Security 5156 และ 5157, [SRUM](srum.md), [เครือข่าย](networks.md), บันทึกของพร็อกซี DNS และคอมพิวเตอร์ระยะไกล |
| `certutil` หรือ Windows ดาวน์โหลดอะไรผ่าน URL และไฟล์ยังอยู่ในแคชหรือไม่ | [CryptnetUrlCache](cryptnet-url-cache.md) | [Prefetch](prefetch.md), เหตุการณ์การสร้างโปรเซส, บันทึกของพร็อกซีและ DNS, `$MFT` และ USN Journal |
| โปรแกรมเข้าคิวอะไรไว้ให้ BITS ดาวน์โหลดหรืออัปโหลด และอะไรจะทำงานเมื่องานสิ้นสุด | [งาน BITS](bits.md) | event log ของ BITS-Client, เหตุการณ์การสร้างโปรเซส, [Prefetch](prefetch.md), `$MFT` และ USN Journal, บันทึกของพร็อกซี |
| ผู้ใช้รับส่งอีเมลกับใคร และมีอะไรแนบมาบ้าง | [Outlook](outlook.md) | บันทึกของเมลเซิร์ฟเวอร์และเกตเวย์, `$MFT` และ USN Journal, Defender, LNK และ Jump Lists |
| แอปใดแสดงการแจ้งเตือน และข้อความ การแจ้งเตือนภัย และการเตือนความจำเหล่านั้นว่าอย่างไร | [การแจ้งเตือนของ Windows](notifications.md) | ข้อมูลของแอปเอง, [SRUM](srum.md), [Outlook](outlook.md), [เว็บเบราว์เซอร์](browser.md) |
| คำขอเว็บใดถึง IIS และคำขอใดถูก HTTP.sys ปฏิเสธ | [ล็อก IIS W3C และ HTTPERR](../commands/execution.md#parse-file-iis) | ล็อกเว็บแอปพลิเคชันและเหตุการณ์สร้างโปรเซส |
| คำขอใดถึงเซิร์ฟเวอร์ Apache, Nginx หรือ Tomcat และมีคำขอใดที่ดูเหมือนการโจมตีหรือไม่ | [บันทึกการเข้าถึงเว็บ](web-access-logs.md) | ล็อกเว็บแอปพลิเคชัน, ไฟล์ในเว็บรูท (`$MFT` และ USN Journal), เหตุการณ์สร้างโปรเซส |
| ไคลเอนต์และบัญชีใดใช้งานเซิร์ฟเวอร์นี้ และในวันใดบ้าง | [การบันทึกการเข้าถึงของผู้ใช้ (UAL)](ual.md) | Security event log, บันทึกของ SMB และ RDP, บันทึกของไฟร์วอลล์ |
| ใครเชื่อมต่อด้วย AnyDesk, TeamViewer, Splashtop, RustDesk, Atera หรือ ScreenConnect จากที่ใด และถ่ายโอนหรือรันอะไรบ้าง | [บันทึกของเครื่องมือเข้าถึงระยะไกล](remote-access-logs.md) | เหตุการณ์การสร้างบริการและการเข้าสู่ระบบ, [Prefetch](prefetch.md), [Amcache](amcache.md), บันทึกของไฟร์วอลล์และพร็อกซี |
| ผู้ใช้เห็นอะไรบนคอมพิวเตอร์ที่เชื่อมต่อด้วย Remote Desktop | [แคชบิตแมปของ RDP](rdp-cache.md) | [การเข้าถึงระยะไกล (ฝั่งผู้ใช้)](remote-access.md), [Jump Lists](jump-lists.md), เหตุการณ์การเข้าสู่ระบบบนคอมพิวเตอร์ระยะไกล และ [UAL](ual.md) |
| บัญชีโดเมนใดถูกสร้าง ถูกลบ หรือถูกเพิ่มเข้ากลุ่มที่มีสิทธิ์สูง และบัญชีใดได้รับอนุญาตให้ทำ delegation | [บัญชี Active Directory](ntds.md) | Security event log ของ domain controller (4720, 4726, 4728, 4732, 4756), [นโยบายกลุ่มใน Active Directory](group-policy-ad.md) |
| GPO ได้ส่งงานตามกำหนดเวลา สคริปต์ หรือผู้ดูแลระบบไปยังคอมพิวเตอร์จำนวนมากหรือไม่ และส่งไปยังเครื่องใดบ้าง | [นโยบายกลุ่มใน Active Directory](group-policy-ad.md) | event log ของนโยบายกลุ่มบนคอมพิวเตอร์เหล่านั้น, [แคช Task Scheduler](taskcache.md), [บริการ](services.md), [SAM](sam.md) |
| มีการกำหนดค่าการคงอยู่ (persistence) หรือไม่ | [บริการ](services.md), [TaskCache](taskcache.md), [รีจิสทรี](registry.md) | Event log, Prefetch, `$MFT` |
| มีงานตามกำหนดเวลาใดลงทะเบียนไว้บ้าง งานเหล่านั้นรันอะไร ด้วยบัญชีใด และเริ่มทำงานเมื่อใด งาน `.job` ทำงานครั้งล่าสุดเมื่อใด | [ไฟล์งานตามกำหนดเวลา](scheduled-tasks.md) | [TaskCache](taskcache.md), event log ของ Task Scheduler และ Security, [Prefetch](prefetch.md) |
| เหตุการณ์ใดจะทำให้คำสั่งหรือสคริปต์ที่บันทึกไว้ทำงาน และจะเรียกใช้อะไร | [คลังข้อมูล WMI](wmi-repository.md) | WMI-Activity, Sysmon 19–21, Security 4688 |
| Defender ตรวจจับอะไรได้ และจัดการกับสิ่งนั้นอย่างไร | [ประวัติการตรวจจับของ Defender](defender-history.md) | [ข้อมูลที่ Defender กักกัน](defender-quarantine.md), Event log |
| Defender สแกนโปรแกรมใดบ้าง และรายงานบรรทัดคำสั่งและไฟล์ใดบ้าง | [บันทึกการป้องกันของ Defender](defender-logs.md) | [ประวัติการตรวจจับของ Defender](defender-history.md), [Prefetch](prefetch.md), Event log |
| Defender ลบอะไรออกไปบ้าง | [ข้อมูลที่ Defender กักกัน](defender-quarantine.md) | Event log, `$MFT`, USN Journal |
| มีการเพิ่มหรือเปลี่ยนแปลงบัญชีภายในเครื่องหรือไม่ | [SAM](sam.md) | Security event log และประวัติ transaction ของรีจิสทรี |
| ผู้ใช้บันทึกข้อมูลรับรองไว้สำหรับเซิร์ฟเวอร์และเว็บไซต์ใดบ้าง และคอมพิวเตอร์รู้จักเครือข่าย Wi-Fi ใดบ้าง | [ข้อมูลรับรองและคีย์ของ DPAPI](dpapi.md) | เหตุการณ์การเข้าสู่ระบบ (4624 และ 4648 ที่ใช้ข้อมูลรับรองที่ระบุโดยตรง), [การเข้าถึงระยะไกล (ฝั่งผู้ใช้)](remote-access.md), [เครือข่าย](networks.md), [ความลับ LSA](lsa-secrets.md) |
| ใครได้รับใบรับรองจาก CA และในนามของตัวตนใด ใบรับรองนั้นใช้เข้าสู่ระบบในฐานะบุคคลอื่นได้หรือไม่ | [ฐานข้อมูลผู้ออกใบรับรองของ AD CS](certlog.md) | Security event log ของ domain controller (เหตุการณ์ 4768 ที่มีฟิลด์ใบรับรอง), เหตุการณ์การตรวจสอบ (audit) ของ CA, [UAL](ual.md) |

## อ่านคำเตือนก่อนอ่านฟิลด์ { #read-warnings-before-fields }

หน้าอาร์ติแฟกต์ทุกหน้ามีลำดับเนื้อหาเหมือนกัน:

1. **อาร์ติแฟกต์คืออะไร** และตอบคำถามใดได้บ้าง
2. **พบได้ที่ใด** และการเก็บรวบรวมส่งผลต่ออาร์ติแฟกต์อย่างไร
3. **พิสูจน์อะไรได้ และพิสูจน์อะไรไม่ได้**
4. **วิธีวิเคราะห์** ด้วย Juntei
5. **วิธีอ่านฟิลด์เอาต์พุตทุกฟิลด์**
6. **วิธีเชื่อมโยง** กับหลักฐานอิสระ
7. **รายละเอียดเพิ่มเติม** สำหรับการศึกษาเชิงลึก

!!! danger "อย่าถือว่าระเบียนที่ผิดปกติเป็นหลักฐานของกิจกรรมอันตราย"
    Juntei แยกวิเคราะห์หลักฐานเพื่อให้นักวิเคราะห์ตีความ การตรวจสอบของ Persistence Hunter ยังคงใช้งานได้ แต่รายการเริ่มต้นระบบที่ตั้งค่าไว้อาจเป็นส่วนหนึ่งของการดูแลระบบที่ถูกต้อง ก่อนตัดสินว่าเป็นกิจกรรมอันตราย ให้เชื่อมโยงสิ่งที่พบกับบริบทและหลักฐานอิสระ
