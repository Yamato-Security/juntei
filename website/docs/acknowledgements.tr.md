# Teşekkürler { #acknowledgements }

Juntei, DFIR ve açık kaynak toplulukları ayrıştırıcılar, biçim araştırmaları, referans çıktılar,
spesifikasyonlar ve test kanıtları yayımladığı için var olabilmiştir. Aşağıdaki projeler uygulamaya,
doğrulamaya, alan adlandırmaya veya beklenen analist çıktısına yön vermiştir. Burada listelenmiş
olmak, bu projelerin kodunun Juntei'ye gömülü olduğu anlamına gelmez; lisansları için her projenin
kendisine başvurun.

## Yamato Security tarafından sürdürülen ayrıştırıcı temelleri { #parser-foundations-maintained-by-yamato-security }

| Juntei alanı | Sürdürülen ayrıştırıcı | Üst kaynak/temel |
|---|---|---|
| Amcache | [ys-amcache-parser](https://github.com/Yamato-Security/ys-amcache-parser) | [Security Ronin amcache-forensic](https://github.com/SecurityRonin/amcache-forensic) |
| `$MFT` | [ys-ntfs-parser](https://github.com/Yamato-Security/ys-ntfs-parser) (`mft` crate'i) | [Omer Ben-Amram mft](https://github.com/omerbenamram/mft) |
| Prefetch | [ys-prefetch-parser](https://github.com/Yamato-Security/ys-prefetch-parser) | [ForensicRS frnsc-prefetch](https://github.com/ForensicRS/frnsc-prefetch) |
| USN Journal | [ys-ntfs-parser](https://github.com/Yamato-Security/ys-ntfs-parser) (`usn` crate'i) | [Sootmark usn](https://github.com/Sootmark/usn) |
| NTFS `$LogFile` | [ys-ntfs-parser](https://github.com/Yamato-Security/ys-ntfs-parser) (`logfile` crate'i) | [Sootmark ntfslog](https://github.com/Sootmark/ntfslog) |
| Dizin indeksleri (`$I30`) | [ys-ntfs-parser](https://github.com/Yamato-Security/ys-ntfs-parser) (`mft` crate'i, `i30` modülü) | Aşağıda teşekkür edilen index slack araştırmaları |
| NTFS `$Boot`, `$Secure:$SDS` | [ys-ntfs-parser](https://github.com/Yamato-Security/ys-ntfs-parser) (`boot` ve `secure` crate'leri) | Microsoft'un MS-DTYP belgesi ve aşağıda teşekkür edilen NTFS araştırmaları |
| SRUM, UAL / ESE | [ys-srum-parser](https://github.com/Yamato-Security/ys-srum-parser) | [Sootmark srum](https://github.com/Sootmark/srum) ve [ese](https://github.com/Sootmark/ese) |
| Web tarayıcıları / SQLite | [ys-browser-parser](https://github.com/Yamato-Security/ys-browser-parser) | [Sootmark browser](https://github.com/Sootmark/browser), [sqlite](https://github.com/Sootmark/sqlite) ve [plist](https://github.com/Sootmark/plist) |
| LNK | [ys-lnk-parser](https://github.com/Yamato-Security/ys-lnk-parser) | [Sootmark shell](https://github.com/Sootmark/shell) |
| Jump Lists | [ys-jump-lists-parser](https://github.com/Yamato-Security/ys-jump-lists-parser) | Sootmark shell'in bileşik dosya ve Jump List çalışmaları |
| ShimCache | [ys-shimcache-parser](https://github.com/Yamato-Security/ys-shimcache-parser) | [Security Ronin shimcache-forensic](https://github.com/SecurityRonin/shimcache-forensic) |
| Defender | [ys-defender-history-parser](https://github.com/Yamato-Security/ys-defender-history-parser) | [Sootmark defender](https://github.com/Sootmark/defender) |
| Outlook | [ys-outlook-parser](https://github.com/Yamato-Security/ys-outlook-parser) | [Microsoft outlook-pst-rs](https://github.com/microsoft/outlook-pst-rs) |
| VHDX disk imajları (`mount`, `auto-parse --vhdx`) | [ys-vhdx-parser](https://github.com/Yamato-Security/ys-vhdx-parser) (Security Ronin `vhdx-core`) ve [ntfs-core](https://github.com/SecurityRonin/ntfs-forensic), [fuser](https://github.com/cberner/fuser) ile sunulur | Microsoft'un MS-VHDX belgesi |
| E01 / Ex01 (`mount`, `auto-parse --e01`) | [ys-e01-parser](https://github.com/Yamato-Security/ys-e01-parser) | [ewf-image](https://github.com/ebrig/ewf-image) (Apache-2.0); [libewf](https://github.com/libyal/libewf) (EWF1/EWF2) |
| Kayıt Defteri | [ys-registry-parser](https://github.com/Yamato-Security/ys-registry-parser) | Aşağıda teşekkür edilen kayıt defteri biçimi ve kurtarma araştırmaları |

## Referans araçlar ve bağımsız doğrulama { #reference-tools-and-independent-validation }

- [WMI Deposu](artifacts/wmi-repository.md) — Çevrimdışı ayrıştırıcı ve testleri için biçim açıklamaları ve bağımsız sonuçlar kullanıldı. [Joachim Metz, dtformats](https://github.com/libyal/dtformats/blob/main/documentation/WMI%20repository%20file%20format.asciidoc) · [Mandiant FLARE, python-cim](https://github.com/mandiant/flare-wmi/tree/master/python-cim) · [Sootmark WMI](https://github.com/Sootmark/wmi/tree/68c85870619a2a081d96857ab4da584858ddf360/tests/oracle)
- Hexastrike tarafından geliştirilen [**PyrsistenceSniper**](https://github.com/hexastrike/PyrsistenceSniper),
  yerel Rust `persistence-hunter` komutu için kalıcılık denetimi kataloğunu, varsayılan izin listesini,
  LOLBAS anlık görüntüsünü ve referans davranışı sağlamıştır. MIT lisansı ve telif hakkı bildirimi
  `THIRD_PARTY_NOTICES/PyrsistenceSniper-LICENSE.txt` dosyasında korunmaktadır. Özgün
  [PersistenceSniper](https://github.com/last-byte/PersistenceSniper) Python projesine ilham vermiştir;
  soy ağacının tamamı için [kalıcılık teşekkürleri](persistence-hunter/acknowledgements.md) sayfasına bakın.

- Vincent Thiberville'in [**Boreal**](https://github.com/vthib/boreal) projesi, `yara-scan` komutuna derlenen YARA uyumlu Rust motorudur (MIT veya Apache-2.0; bildirimi `THIRD_PARTY_NOTICES/crates.txt` dosyasındadır).
- YARAHQ altında Florian Roth tarafından sürdürülen [**YARA Forge**](https://github.com/YARAHQ/yara-forge), `yara-scan` komutunun istek üzerine indirdiği Core, Extended ve Full kural paketlerini derler. Kurallar kendi lisansları altında ilgili yazarlarının eseri olarak kalır; Juntei indirilen kaynağı her sonuç kümesiyle birlikte kaydeder.
- Florian Roth ve Thomas Patzke tarafından oluşturulan ve SigmaHQ topluluğu tarafından sürdürülen [**Sigma**](https://github.com/SigmaHQ/sigma), `parse-file iis --sigma` ve `auto-parse --sigma` komutlarının kural biçimidir. Kumade ile paylaşılan yerleşik [IIS kuralları](https://github.com/Yamato-Security/iis-sigma-rules), SigmaHQ web sunucusu kurallarını ve BLuef0x27, OffSeq, Lars Ostmann ile Axon Consulting Services'in çalışmalarından uyarlanan kuralları içerir. [IIS kural kaynakları](https://github.com/Yamato-Security/juntei/blob/main/THIRD_PARTY_NOTICES/iis/README.md) her birinin kaynağını belirtir. Kurallar, korelasyon kuralları dahil olmak üzere, Yamato Security'nin Johannes Pohl'un [**sigma-rust**](https://github.com/jopohl/sigma-rust) projesinden oluşturduğu [çatal](https://github.com/Yamato-Security/sigma-rust) ile değerlendirilir.
- Omer Ben-Amram'ın [**evtx**](https://github.com/omerbenamram/evtx) kitaplığı, `persistence-hunter` değişiklik zamanlarının dayandığı olay günlüklerini ve `carve-evtx` komutunun kurtardığı parçalardaki kayıtları okur.

- Maxim Suhanov'un **regf spesifikasyonu** ve **yarp** aracı; kayıt defteri yapılarına, işlem günlüğü
  yeniden oynatmaya ve silinmiş kayıt kurtarmaya yön vermiştir; **dfir_ntfs** aracı ise INDX kayıtları
  ve index slack oyma (carving) için referans olmuştur.
- Harel Segev'in **INDXRipper** aracı, index slack'ten dosya adlarını oymak için ek bir referanstır.
- **dfir_ntfs**, Joakim Schicht'in **LogFileParser** aracı ve Stroz Friedberg'in **ntfs-linker** aracı
  `$LogFile` doğrulamasına ve yorumlanmasına yön vermiştir; Velocidex'in **go-ntfs** projesi herkese açık
  NTFS test kanıtları sağlamıştır.
- Joachim Metz / libyal projeleri **libregf**, **libfsntfs**, **libscca**, **libfwsi**, **libesedb** ve
  **libpff**, ayrıntılı biçim araştırmaları ve bağımsız ayrıştırma referansları sunar.
- Fox-IT'in **dissect.esedb**, **dissect.ntfs** ve **dissect.target** projeleri, doğrulama sırasında
  kullanılan bağımsız SRUM, UAL, `$Secure:$SDS`, SAM ve Defender yorumlarını sağlamıştır.
- Stroz Friedberg'in **SIDR** aracı ve libyal'ın `esedbexport` aracı, Windows Search dizininin bağımsız
  okumaları olmuştur; libyal'ın dizinin tablolarına ilişkin **esedb-kb** notları ve kayıt biçimi için
  Microsoft'un yayımladığı **Extensible Storage Engine** kaynak kodu da bunlara eşlik etmiştir. Python'un
  **sqlite3** modülü ve Fox-IT'in **dissect.target** `search` eklentisi, dizinin SQLite biçiminin bağımsız
  okumaları olmuştur.
- **The Sleuth Kit**'in `fsstat` aracı, `mkntfs` ile oluşturulan birimlerin NTFS önyükleme sektörleri
  için referans olmuştur.
- Eric Zimmerman'ın bazı araçları, karşılaştırmalarda kullanılan alan adlarını ve inceleyici
  beklentilerini belirlemiştir.
- **regipy**, **python-registry**, **Notatin** ve **artemis**, kayıt defteri uygulamaları, testler veya
  örnek yorumlar sağlamıştır.
- **LnkParse3**, AbdulRhmanAlfaifi'nin **lnk_parser** ve **jumplist_parser** araçları ve JLECmd,
  bağımsız LNK/Jump List davranışı ve herkese açık test senaryoları sağlamıştır.
- Security Ronin'in **prefetch-forensic** aracı ve **forensicnomicon** projesi, Juntei'nin yüksek
  değerli Prefetch/Amcache/ShimCache gözlemlerine yön vermiştir.
- **defender-dump** ve dissect.target, Defender karantina yapılarını ve güvenli çıkarma davranışını
  anlamak için ayrı uygulamalar sunar.
- Orange Cyberdefense'in **wddh-parser** aracı Defender tespit geçmişi biçimini ortaya koymuştur; örnekleri de
  WMI'nin onlar için raporladığı değerlerle birlikte gelir. Plaso'nun `windefender_history` ayrıştırıcısı ve
  Velociraptor'ın `Windows.Applications.DefenderHistory` artefaktı bağımsız referanslar olmuştur.
- Intrinsec'in **mplog_parser** aracı, **CrowdStrike** ve **artefacts.help** kaynaklarının girdilere
  ilişkin açıklamalarıyla birlikte Defender koruma günlükleri için referans olmuştur; DFIR Artifact Museum
  herkese açık günlükler sağlamıştır.
- **Plaso**, **Chainsaw** ve **Velociraptor**, çeşitli artefaktlar genelinde ayrıştırıcı
  karşılaştırmaları, test kanıtları veya toplama odaklı referans davranış sağlamıştır.
- Obsidian Forensics'in **Hindsight** aracı ve Velocidex'in **SQLiteHunter** tanımları, tarayıcı
  geçmişi, indirmeler, çerezler ve form geçmişi için referans olmuştur.
- **Plaso**'nun `windows_timeline` ayrıştırıcısı, Velocidex'in **SQLiteHunter** ActivitiesCache tanımı ve
  **dissect.target**'ın activitiescache eklentisi, Windows Zaman Çizelgesi veritabanı için referans
  olmuştur; Plaso ve dissect.database bağımsız okumalar sağlamıştır. DFIR Artifact Museum ise herkese açık
  test veritabanlarını sağlamıştır.
- **dissect.target**'ın `cam` eklentisi ve test veritabanı, Yetenek Erişim Yöneticisi'nin (Capability
  Access Manager) veritabanları için referans olmuştur.
- **Plaso**'nun EventTranscript ayrıştırıcısı ve test veritabanı, tanılama verileri
  (`EventTranscript.db`) için referans olmuştur; Plaso'nun test veritabanı Juntei'nin testlerinde yer alır.
- **Plaso**'nun `windows_push_notification` ayrıştırıcısı, Velocidex'in **SQLiteHunter** bildirim
  hizmeti tanımı ve Zane Gittins'in **Velociraptor** için yazdığı
  `Windows.Forensics.NotificationsDatabase` artefaktı, Microsoft'un toast, kutucuk ve rozet
  şemalarına ilişkin belgeleriyle birlikte Windows bildirim veritabanı için referans olmuştur.
  Plaso'nun test veritabanı Juntei'nin testlerinde yer alır.
- Fox-IT'in **dissect.database** projesi, `ntds.dit` içindeki Active Directory hesaplarının bağımsız
  okuması olmuştur; Fortra'nın **impacket** ESE okuyucusu ise `link_table` için ikinci bir okuma
  sağlamıştır. dissect.database'in testleri, GOAD laboratuvarının etki alanı denetleyicisi ve AD LDS
  veritabanlarını sağlamıştır.
- Fortra'nın **impacket** projesi (`dpapi` modülü ve `secretsdump`), DPAPI ana anahtarlarının, CREDHIST'in,
  kimlik bilgilerinin, kasaların, Wi-Fi anahtarlarının ve `DPAPI_SYSTEM` değerinin bağımsız okuması olmuştur;
  biçimler için Microsoft'un DPAPI ve Kimlik Bilgileri Yöneticisi yapılarına ilişkin belgelerinden de
  yararlanılmıştır.
  Chromium'un uygulamaya bağlı şifrelemesi üzerine yayımlanmış araştırmalar, bu şifrelemenin anahtar
  bayrakları için başvuru kaynağı olmuştur.
- Fox-IT'nin **dissect.database** `certlog` aracı ile testlerindeki William Billaud'nun herkese açık CA
  veritabanı, Microsoft'un
  [MS-CSRA](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-csra/) belgesi ve
  **Velociraptor** ile **artemis**'in CA veritabanı okuyucuları, AD CS sertifika yetkilisi veritabanları için
  referans olmuştur; bağımsız okumayı Python'un **cryptography** paketiyle birlikte dissect.database
  sağlamıştır. SpecterOps'un *Certified Pre-Owned* araştırması, kimlik notlarının aradığı sertifika şablonu
  kötüye kullanımını tanımlamıştır.
- **bohops**'un .NET CLR kullanım günlüklerinin kurcalanması üzerine araştırması, çalışma zamanının
  kullanım günlüklerini ne zaman yazdığı ve `NGenAssemblyUsageLog` ayarı için referans olmuştur.
- AbdulRhman Alfaifi'nin **CryptnetURLCacheParser** aracı ve Microsoft'un `wincrypt.h` URL önbelleği
  yapılarına ilişkin belgeleri, CryptnetUrlCache için referans olmuştur.
- Andrew Rathbun'ın AboutDFIR'daki yazısı ve **PCAParser** aracı, **Sygnia**'nın araştırması ve **Plaso**'nun
  PCA ayrıştırıcıları, Program Uyumluluk Yardımcısı günlükleri için referans olmuştur; DFIR Artifact Museum
  herkese açık dosyalar sağlamıştır.
- **Plaso**'nun PowerShell transkript ayrıştırıcısı ile İngilizce ve Almanca test transkriptleri, bunları yazan PowerShell kaynak koduyla birlikte PowerShell transkriptleri için referans olmuştur.
- **Plaso**'nun bash, zsh ve fish geçmişi ayrıştırıcıları ile test dosyaları, bu geçmişleri yazan ve okuyan bash, zsh, fish, ksh93, CPython, libedit ve Node.js kaynak kodlarıyla birlikte kabuk geçmişleri için referans olmuştur.
- **Plaso**'nun Windows Güvenlik Duvarı ayrıştırıcısı ile test günlüğü, Microsoft'un günlük alanlarına ilişkin belgeleriyle birlikte Windows Güvenlik Duvarı günlükleri için referans olmuştur; plaso'nun test günlüğü Juntei'nin testlerinde yer alır.
- ogmini'nin **Notepad-State-Library** (MIT) kütüphanesi ve blog yazıları, AbdulRhman Alfaifi'nin *Exploring Windows Artifacts: Notepad Files* yazısı, **notepad_parser** aracı (MIT veya Apache-2.0) ve **Velociraptor**'ın `Windows.Forensics.NotepadParser` artefaktıyla birlikte Windows 11 Not Defteri'nin sekme ve pencere dosyaları için referans olmuştur. Notepad-State-Library ve notepad_parser'ın herkese açık test dosyaları Juntei'nin testlerinde yer alır; notepad_parser ayrıca bağımsız bir okuma sağlamıştır.
- Microsoft'un Task Scheduler şeması zamanlanmış görev dosyaları için referans olmuştur; DFIR Artifact Museum, Windows 10 ve Windows Server 2022'den herkese açık görev dosyaları sağlamıştır. Microsoft'un [MS-TSCH](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-tsch/96446df7-7683-40e0-a713-b01933b93b18) .JOB dosya biçimi Görev Zamanlayıcı 1.0 `.job` dosyaları için referans olmuş, **Plaso**'nun `winjob` ayrıştırıcısı da ikinci referans olarak kullanılmıştır; Plaso'nun `wintask.job` test dosyası Juntei'nin testlerinde yer alır.
- **Apache httpd**, **Nginx** ve **Apache Tomcat**'in belgeleri ve kaynak kodları web sunucusu erişim günlükleri için referans olmuş, **Plaso**'nun Apache erişim günlüğü ayrıştırıcısı da bağımsız bir okuma olarak kullanılmıştır; Plaso'nun `apache_access.log` test dosyası ve DFIR Artifact Museum'dan bir Nginx günlüğü Juntei'nin testlerinde yer alır.
- Abel Cheung'un **rifiuti2** aracı, libyal'ın bu biçimi belgeleyen **dtformats** belgeleriyle birlikte Geri Dönüşüm
  Kutusu `$I` dosyaları için referans olmuştur.
- Alexis Brignoni'nin **DLEAPP** aracı, beklenen sonuçları ve ölçülmüş kodlama ve saat bilgileriyle birlikte
  AnyDesk laboratuvar günlükleri sağlamıştır. **Plaso**'nun TeamViewer ayrıştırıcıları ve test dosyaları,
  Synacktiv'in *Legitimate RATs* makalesi ve DFIR Artifact Museum'daki laboratuvar günlüğü alıntıları ile
  Fox-IT'nin **dissect.target** uzaktan erişim eklentileri, AnyDesk, TeamViewer, Splashtop ve RustDesk
  günlükleri için referans olmuştur. JPCERT/CC ve Trend Micro'nun, fidye yazılımı saldırılarında kötüye
  kullanılan meşru araçlara ilişkin JSAC 2023 analizi, Japonca ayarlı bir bilgisayardaki Atera komut
  günlüğünü göstermiştir.
- Mandiant'ın **BitsParser** (Apache-2.0) ve ANSSI'nin **bits_parser** (MIT) araçları BITS kuyruklarındaki iş ve
  dosya kayıtları için referans olmuştur. BitsParser ayrıca `qmgr.db` dosyasının bağımsız bir okumasını sağlamış,
  Fox-IT'nin **dissect.esedb** kitaplığı da karşılaştırma için yazılan ikinci bir çözümlemede satırları okumuştur.
- ANSSI'nin **bmc-tools** aracı ve biçim hakkındaki CERT-FR bülteni, BSI'nin **RdpCacheStitcher** aracı,
  **Velociraptor**'ın RDPCache artefaktı ve **dissect.target**'ın RDP önbelleği eklentisi, **FreeRDP**'nin kalıcı
  bitmap önbelleği ve serpiştirmeli (interleaved) RLE kod çözücüsüyle birlikte RDP bitmap önbellekleri için referans
  olmuştur.
- Joachim Metz'in Windows Explorer küçük resim önbelleği biçimini anlatan **libwtcdb** belgeleri, Eric Kutcher'ın
  **Thumbcache Viewer** aracı ve Fox-IT'nin **dissect.thumbcache** kitaplığı küçük resim önbellekleri için referans
  olmuştur; dissect.thumbcache ayrıca bağımsız bir okuma sağlamıştır. Yogesh Khatri'nin **Velociraptor** ThumbCache
  artefaktında yayımlanan araştırması, bilgisayarın kendi diskleri dışındaki dosyaların tanımlayıcılarını
  açıklamıştır. DFIR Artifact Museum herkese açık Windows 10 ve 11 önbelleklerini, dfirlabs'in Greendale örnekleri de
  Windows Search dizinleriyle birlikte Windows 7 önbelleklerini sağlamıştır.

## Spesifikasyonlar ve araştırmalar { #specifications-and-research }

Shell Links, Compound Binary Files, NTFS/SAM protokolleri, kayıt defteri/hizmet/görev yapıları, Remote Desktop
Protocol ve API belgeleri için Open Specifications yayımladığı için Microsoft'a teşekkür ederiz. Bu artefaktları
uygulayıcılar için anlaşılır kılan AppCompatCache, Amcache, SRUM, Prefetch, kayıt defteri ve NTFS adli
bilişim araştırmalarının yazarlarına da teşekkür ederiz.

Grup İlkesi analizi, Microsoft'un
[MS-ADTS](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-adts/),
[MS-DRSR](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-drsr/),
[MS-GPOL](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-gpol/),
[MS-GPPREF](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-gppref/) ve
[MS-GPREG](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-gpreg/) spesifikasyonlarını izler.

## Test kanıtları { #test-evidence }

Andrew Rathbun'un
[DFIR Artifact Museum](https://github.com/AndrewRathbun/DFIRArtifactMuseum) projesi, NIST CFReDS, Plaso,
rifiuti2, Regipy, Artemis, Orange Cyberdefense'in wddh-parser projesi, ayrıştırıcı test depoları ve uygun şekilde lisanslanmış diğer koleksiyonlardaki herkese
açık kanıtlar, gerçek Windows verilerine karşı regresyon testini mümkün kılar. Juntei, dahil edilen test
dosyalarının yanında atıf/lisans notlarını tutar. Etki alanı denetleyicisi veritabanı, James Smith'in
[The Case of the Stolen Szechuan Sauce](https://dfirmadness.com/the-stolen-szechuan-sauce/) vakasından gelir;
DFIR Artifact Museum bu veritabanını onun izniyle yeniden dağıtır.

## Katkıda bulunanlar { #contributors }

Her Juntei ve Yamato Security ayrıştırıcı katkıcısına, gözden geçirene, sorun bildirene ve uç durumlar
sağlayan her kullanıcıya teşekkür ederiz. Güncel katkıda bulunanlar GitHub tarafından
[Juntei katkıda bulunanlar sayfasında](https://github.com/Yamato-Security/juntei/graphs/contributors)
listelenir.

## Lisans { #license }

Juntei,
[Reciprocal Public License 1.5](https://github.com/Yamato-Security/juntei/blob/main/LICENSE)
(RPL-1.5) altında yayımlanmıştır ve telif hakkı Shirofune Security Co., Ltd.'ye aittir. Kaynak kodu
1.0.0 sürümünden önce AGPLv3 altında yayımlanmıştı. Derlenmesinde kullanılan crate'lerin ve diğer
üçüncü taraf kod ve verilerin lisansları
[`THIRD_PARTY_NOTICES`](https://github.com/Yamato-Security/juntei/tree/main/THIRD_PARTY_NOTICES)
içinde yer alır.
