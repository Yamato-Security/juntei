# Komut Listesi { #command-list }

Ayrı ayrı ayrıştırıcılar kaynak türlerine göre gruplandırılmıştır. Bunları keşfetmek için `juntei --help`,
`juntei <SOURCE> --help` veya `juntei <SOURCE> <ARTIFACT> --help` komutlarını çalıştırın:

```bash
juntei parse-ntfs --help
juntei parse-registry amcache --help
juntei parse-file prefetch -d evidence/ -o prefetch.csv
```

Birden fazla bilgisayarı kapsayan bir Windows kanıt toplaması için
[`juntei auto-parse -d <EVIDENCE> -o <OUTPUT>`](auto-parse.md) komutunu kullanın. Bu komut aynı gruplanmış
komutları çağırır ve sonuçları ve günlükleri bilgisayara ve inceleme kategorisine göre düzenler.

Ayrıştırılmış artefaktlar genelinde bir zaman çizelgesi için [`juntei super-timeline -d <PARSED> -o SuperTimeline.csv`](super-timeline.md) kullanın. Bu komut zaman damgalarının anlamlarını genişletir ve etiketler. Çıktı varsayılan olarak sıralanmamıştır; kronolojik sıra ve yinelenenlerin birleştirilmesi için `--sort` ekleyin. `auto-parse -j` yerel kayıtları korumaya devam eder.

## [Disk İmajları](mount.md) { #disk-images }

| Komut | Girdi | Ayrıntılı kılavuz |
|---|---|---|
| `mount` | VHDX / E01 / Ex01 disk imajı | [Disk İmajlarını Bağlama](mount.md) |

## [ESE Komutları](user-activity.md) { #ese-commands }

| Komut | Girdi artefaktı | Ayrıntılı kılavuz |
|---|---|---|
| `parse-ese bits` | ESE `qmgr.db` (Windows 10 ve sonrası) | [BITS İşleri](../artifacts/bits.md) |
| `parse-ese certlog` | `Windows\System32\CertLog` içindeki ESE `<CA name>.edb` | [AD CS Sertifika Yetkilisi Veritabanı](../artifacts/certlog.md) |
| `parse-ese ntds` | ESE `ntds.dit` (bir etki alanı denetleyicisinin Active Directory veritabanı) | [Active Directory Hesapları](../artifacts/ntds.md) |
| `parse-ese srum` | ESE `SRUDB.dat` | [SRUM](../artifacts/srum.md) |
| `parse-ese ual` | ESE `Current.mdb`, `{GUID}.mdb`, `SystemIdentity.mdb` | [Kullanıcı Erişim Günlüğü (UAL)](../artifacts/ual.md) |
| `parse-ese webcache` | ESE `WebCacheV01.dat` | [Internet Explorer ve Eski Edge](../artifacts/webcache.md) |
| `parse-ese windows-search` | ESE `Windows.edb` (Windows 7'den Windows 11 21H2'ye kadar) | [Windows Search Dizini](../artifacts/windows-search.md) |

`parse-ese` komutları, kirli bir veritabanının yanındaki işlem günlüklerini bellekte yeniden oynatır.
`juntei ese-recover -f <FILE> -o <FILE>`, kirli bir veritabanının kurtarılmış bir kopyasını diğer araçlar için
yazar. Bkz. [ESE Günlüklerinin Yeniden Oynatılması](ese-recover.md).

## [Dosya Komutları](execution.md) { #file-commands }

| Komut | Girdi artefaktı | Ayrıntılı kılavuz |
|---|---|---|
| `parse-file clr-usage-logs` | `CLR_v4.0*\UsageLogs\<program>.log` | [.NET CLR Kullanım Günlükleri](../artifacts/clr-usage-logs.md) |
| `parse-file cryptnet-url-cache` | `CryptnetUrlCache\MetaData` ve `Content` | [CryptnetUrlCache](../artifacts/cryptnet-url-cache.md) |
| `parse-file defender-history` | `DetectionHistory\<nn>\<GUID>` | [Defender Tespit Geçmişi](../artifacts/defender-history.md) |
| `parse-file defender-logs` | `MPLog-*.log`, `MPDetection-*.log` | [Defender Koruma Günlükleri](../artifacts/defender-logs.md) |
| `parse-file defender-quarantine` | Defender karantina ağacı veya girdisi | [Defender Karantinası](../artifacts/defender-quarantine.md) |
| `parse-file firewall` | `pfirewall.log`, `pfirewall.log.old` ve başka yollardaki günlükler | [Windows Güvenlik Duvarı Günlükleri](../artifacts/firewall.md) |
| `parse-file group-policy` | `Registry.pol`, `GPT.ini`, `GptTmpl.inf`, `scripts.ini`, `psscripts.ini`, XML | [Grup İlkesi dosyaları](../artifacts/group-policy.md#files) |
| `parse-file iis` | IIS W3C / HTTPERR | [IIS W3C ve HTTPERR günlükleri](execution.md#parse-file-iis) |
| `parse-file jump-lists` | `*.automaticDestinations-ms`, `*.customDestinations-ms` | [Jump Lists](../artifacts/jump-lists.md) |
| `parse-file lnk` | `*.lnk` | [LNK Kısayolları](../artifacts/lnk.md) |
| `parse-file notepad-tabs` | Not Defteri'nin `TabState` ve `WindowState` dosyaları | [Not Defteri Sekmeleri](../artifacts/notepad-tabs.md) |
| `parse-file outlook` | `*.pst`, `*.ost`, `*.msg`, `*.oft` | [Outlook](../artifacts/outlook.md) |
| `parse-file powershell-history` | `PSReadLine\*_history.txt` | [PowerShell geçmişi](../artifacts/powershell-history.md) |
| `parse-file powershell-transcript` | `PowerShell_transcript.*.txt` | [PowerShell transkriptleri](../artifacts/powershell-transcripts.md) |
| `parse-file pca` | `PcaAppLaunchDic.txt`, `PcaGeneralDb*.txt` | [Program Uyumluluk Yardımcısı Günlükleri](../artifacts/pca.md) |
| `parse-file prefetch` | `*.pf` | [Prefetch](../artifacts/prefetch.md) |
| `parse-file rdp-cache` | `Cache????.bin`, `bcache*.bmc` | [RDP Bitmap Önbelleği](../artifacts/rdp-cache.md) |
| `parse-file recycle-bin` | `$Recycle.Bin\<SID>\$I*` | [Geri Dönüşüm Kutusu](../artifacts/recycle-bin.md) |
| `parse-file remote-access` | `connection_trace.txt`, `file_transfer_trace.txt`, `*.trace`, `Connections_incoming.txt`, `Connections.txt`, `TeamViewer*_Logfile.log`, `SPLog.txt`, `FTCLog.txt`, RustDesk günlükleri, Atera'nın `log.txt` dosyası, ScreenConnect'in `user.config` dosyası | [Uzaktan Erişim Aracı Günlükleri](../artifacts/remote-access-logs.md) |
| `parse-file scheduled-tasks` | `Windows\System32\Tasks\...`, `Windows\Tasks\*.job`, dışa aktarılmış görev XML'i | [Zamanlanmış Görev Dosyaları](../artifacts/scheduled-tasks.md) |
| `parse-file shell-history` | `.bash_history`, `.sh_history`, `.zsh_history`, `.zhistory`, `fish_history`, `.python_history`, `.node_repl_history` | [Unix kabuğu ve REPL geçmişi](../artifacts/shell-history.md) |
| `parse-file thumbcache` | `thumbcache_*.db`, `thumbcache_idx.db` | [Küçük Resim Önbelleği](../artifacts/thumbcache.md) |
| `parse-file web-access-logs` | `access.log`, `access_log`, `localhost_access_log.*.txt` ve döndürülmüş ya da gzip ile sıkıştırılmış kopyaları | [Web Erişim Günlükleri](../artifacts/web-access-logs.md) |
| `parse-file wmi-repository` | `OBJECTS.DATA`, `INDEX.BTR`, `MAPPING*.MAP` | [WMI Deposu](../artifacts/wmi-repository.md) |

## [NTFS Komutları](filesystem.md) { #ntfs-commands }

| Komut | Girdi artefaktı | Ayrıntılı kılavuz |
|---|---|---|
| `parse-ntfs boot` | `$Boot` veya bir NTFS birim imajı | [Önyükleme Sektörü ($Boot)](../artifacts/boot.md) |
| `parse-ntfs i30` | `$I30` (`$INDEX_ALLOCATION`) veya bir disk imajı | [Dizin İndeksleri ($I30)](../artifacts/i30.md) |
| `parse-ntfs logfile` | NTFS `$LogFile` | [NTFS İşlem Günlüğü](../artifacts/logfile.md) |
| `parse-ntfs mft` | NTFS `$MFT` | [Ana Dosya Tablosu](../artifacts/mft.md) |
| `parse-ntfs secure-sds` | `$Secure:$SDS` (`$Secure_$SDS`) | [Güvenlik Tanımlayıcıları ($Secure:$SDS)](../artifacts/secure-sds.md) |
| `parse-ntfs usn-journal` | `$UsnJrnl:$J` | [USN Günlüğü](../artifacts/usn-journal.md) |

## [Kayıt Defteri Komutları](security-registry.md) { #registry-commands }

| Komut | Girdi artefaktı | Ayrıntılı kılavuz |
|---|---|---|
| `parse-registry amcache` | `Amcache.hve` | [Amcache](../artifacts/amcache.md) |
| `parse-registry networks` | `SOFTWARE`, `SYSTEM` | [Ağlar](../artifacts/networks.md) |
| `parse-registry lsa-secrets` | `SECURITY` | [LSA Sırları](../artifacts/lsa-secrets.md) |
| `parse-registry bcd` | `BCD` (ve `BCD-Template`) | [Önyükleme Yapılandırma Verileri (BCD)](../artifacts/bcd.md) |
| `parse-registry app-compat` | `SOFTWARE`, `NTUSER.DAT` | [Uygulama Uyumluluğu](../artifacts/appcompat.md) |
| `parse-registry auditpol` | `SECURITY` | [Denetim İlkesi](../artifacts/auditpol.md) |
| `parse-registry office` | `NTUSER.DAT` | [Microsoft Office](../artifacts/office.md) |
| `parse-registry feature-usage` | `NTUSER.DAT` | [FeatureUsage, RecentApps ve Görev Çubuğuna Sabitlenmiş Öğeler](../artifacts/featureusage.md) |
| `parse-registry group-policy` | `SOFTWARE`, `NTUSER.DAT` | [Grup İlkesi kayıt defteri durumu](../artifacts/group-policy.md#registry) |
| `parse-registry app-history` | `NTUSER.DAT` | [Uygulama Geçmişi](../artifacts/app-history.md) |
| `parse-registry mru` | `NTUSER.DAT` | [En Son Kullanılan (MRU) Listeleri](../artifacts/mru.md) |
| `parse-registry bam` | `SYSTEM` (kullanıcı adları için `SAM`, `SOFTWARE` ile birlikte) | [BAM / DAM](../artifacts/bam.md) |
| `parse-registry muicache` | `UsrClass.dat` | [MuiCache](../artifacts/muicache.md) |
| `parse-registry installed-programs` | `SOFTWARE`, `NTUSER.DAT` | [Yüklü Programlar](../artifacts/installed-programs.md) |
| `parse-registry open-save-mru` | `NTUSER.DAT` | [Aç ve Farklı Kaydet İletişim Kutuları](../artifacts/opensavemru.md) |
| `parse-registry persistence` | `SOFTWARE`, `SYSTEM`, `NTUSER.DAT`, `UsrClass.dat` | [Kayıt Defteri Otomatik Başlatmaları](../artifacts/persistence.md) |
| `parse-registry read` | Herhangi bir birincil kayıt defteri kovanı | [Kayıt Defteri Kovanları](../artifacts/registry.md) |
| `parse-registry recent-docs` | `NTUSER.DAT` | [RecentDocs](../artifacts/recentdocs.md) |
| `parse-registry remote-access` | `NTUSER.DAT` (kullanıcı SID'leri için `SOFTWARE` ile birlikte) | [Uzaktan Erişim (Kullanıcı Tarafı)](../artifacts/remote-access.md) |
| `parse-registry sam` | `SAM` | [SAM Yerel Hesapları](../artifacts/sam.md) |
| `parse-registry security-settings` | `SOFTWARE`, `SYSTEM`, `NTUSER.DAT` | [Güvenlik Ayarları](../artifacts/security-settings.md) |
| `parse-registry services` | `SYSTEM` | [Windows Hizmetleri](../artifacts/services.md) |
| `parse-registry shimcache` | `SYSTEM` veya dışa aktarılmış bir AppCompatCache değeri | [ShimCache](../artifacts/shimcache.md) |
| `parse-registry system-info` | Tek bir sistemin `SYSTEM`, `SOFTWARE`, `SAM`, `SECURITY` kovanları | [Sistem Bilgileri](../artifacts/system-info.md) |
| `parse-registry taskcache` | `SOFTWARE` | [Görev Zamanlayıcı Önbelleği](../artifacts/taskcache.md) |
| `parse-registry usb` | `SYSTEM`; `SOFTWARE` ve `NTUSER.DAT` ile birlikte | [USB Aygıtları](../artifacts/usb.md) |
| `parse-registry user-assist` | `NTUSER.DAT` | [UserAssist](../artifacts/userassist.md) |
| `parse-registry shell-bags` | `UsrClass.dat`, `NTUSER.DAT` | [ShellBags](../artifacts/shellbags.md) |

## [SQLite Komutları](sqlite.md) { #sqlite-commands }

| Komut | Girdi artefaktı | Ayrıntılı kılavuz |
|---|---|---|
| `parse-sqlite activities-cache` | `ActivitiesCache.db` (`-wal` dosyasıyla birlikte) | [Windows Zaman Çizelgesi](../artifacts/activities-cache.md) |
| `parse-sqlite notifications` | `wpndatabase.db` (`-wal` dosyasıyla birlikte) | [Windows Bildirimleri](../artifacts/notifications.md) |
| `parse-sqlite browser` | `History`, `Cookies`, `Web Data`, `places.sqlite`, `cookies.sqlite`, `formhistory.sqlite` | [Web Tarayıcıları](../artifacts/browser.md) |
| `parse-sqlite capability-access` | `CapabilityAccessManager.db`, `CapabilityConsentStorage.db` (`-wal` dosyalarıyla birlikte) | [Yetenek Erişim Yöneticisi](../artifacts/capability-access.md) |
| `parse-sqlite event-transcript` | `EventTranscript.db` (`-wal` dosyasıyla birlikte) | [Tanılama Verileri](../artifacts/event-transcript.md) |
| `parse-sqlite windows-search` | `Windows.db`, `Windows-gather.db` (Windows 11 22H2 ve sonrası) | [Windows Search Dizini](../artifacts/windows-search.md) |

## Kaynak türleri ve biçim değişiklikleri { #source-types-and-format-changes }

Gruplar, Juntei'nin şu anda desteklediği biçimleri tanımlar. `parse-registry amcache`, `Amcache.hve`
dosyasını okur; bu, SQLite Amcache envanter veritabanlarının desteklendiği anlamına gelmez. Artefakt
ayrıştırıcı crate'leri ayrı tutulur; böylece başka bir depolama biçimi için destek bağımsız olarak
eklenebilir.

Eski düz ayrıştırıcı adlarının yerini yukarıdaki kaynak ve artefakt yolları almıştır. Mevcut ayrıştırıcı
seçeneklerini artefakt adından sonra yazmaya devam edin. `auto-parse` ve mevcut kayıt defteri alt komutları
adlarını korur.

## [Persistence Hunter](persistence-hunter.md) { #persistence-hunter }

`juntei persistence-hunter` birden fazla kaynak biçiminde tarama yapar; bu nedenle üst düzey bir analiz
komutudur. `parse-registry persistence` komutunun sunduğu tam yapılandırma envanterini 131 kontrol, izin/engel
sınıflandırması, yük (payload) meta verileri, kapsam ve zaman damgası ilişkilendirmesiyle tamamlar.

## [Grup İlkesi Analizi](gpo-analysis.md) { #group-policy-analysis }

`juntei gpo-analysis -f <NTDS.DIT> -o <DIR>`, Grup İlkesi'ni bir etki alanı denetleyicisinin veritabanından, varsa SYSVOL ve toplanan bilgisayarlarla birlikte çevrimdışı olarak yeniden oluşturur: GPO'lar ve değişiklikleri, bağlantıları, izinleri ve WMI filtreleri, her GPO'nun kimlere uygulandığı, SYSVOL klasöründeki ayarları ve her bilgisayarın neyi uyguladığını söylediği.

## [DPAPI](../artifacts/dpapi.md) { #dpapi }

`juntei parse-dpapi -d <DIR>`, DPAPI ana anahtarlarını, CREDHIST'i, Kimlik Bilgileri Yöneticisi dosyalarını, kasaları, Wi-Fi profillerini ve Chromium tarayıcılarının `Local State` dosyalarındaki anahtarları tek bir komutla birlikte okur, çünkü korunan her öğe için kendi ana anahtarı gerekir. Anahtar malzemesi olmadan açık olarak saklananları ve toplanan `DPAPI_SYSTEM` değerinin açtıklarını bildirir; geri kalanını `--password`, `--ntlm-hash`, `--pvk`, `--master-key` ve `--dpapi-system` açar. Sırlar yalnızca `--reveal` ile yazılır.

## [Olay Günlüğü Oyma](carve-evtx.md) { #event-log-carving }

`juntei carve-evtx -f <FILE> -o <RESULTS>`, temizlenen veya silinen bir günlükten geriye kalan olay günlüğü chunk'larını bir disk imajından, boş alandan, sayfa dosyasından veya bellek imajından kurtarır ve Hayabusa için kanal başına bir `.evtx` günlüğü yazar. NTFS disk imajlarında canlı günlüklerin chunk'larını dışarıda bırakır ve silinmiş günlükleri `$MFT` üzerinden yeniden oluşturur.

## [YARA Taraması](yara-scan.md) { #yara-scan }

`juntei yara-scan -d <EVIDENCE> -o <RESULTS>`, kurtarılan karantina yükleri ve yerleşik `$MFT` verileri dahil toplanan dosyaları YARA kurallarıyla tarar. Varsayılan olarak YARA Forge Core paketini indirir; `--ruleset extended` veya `--ruleset full` daha geniş bir paket seçer, `--rules <FILE_OR_DIRECTORY>` ise yerel kurallarla çevrimdışı tarama yapar. Tarama isteğe bağlıdır ve `auto-parse` işleminden ayrıdır.

## Üst düzey kullanım { #top-level-usage }

```text
Usage: juntei <COMMAND>

Commands:
  auto-parse          Discover and parse Windows evidence
  carve-evtx          Carve event-log chunks from disk images and memory
  ese-recover         Write a recovered copy of a dirty ESE database (its transaction logs replayed)
  gpo-analysis        Reconstruct Group Policy from ntds.dit, SYSVOL and collected computers
  help                Print this message or the help of the given subcommand(s)
  mount               Mount a VHDX or E01 disk image read-only (FUSE)
  parse-dpapi         Parse and decrypt DPAPI master keys, credentials, vaults, Wi-Fi profiles and browser keys
  parse-ese           Parse ESE databases
  parse-file          Parse file artifacts
  parse-ntfs          Parse NTFS artifacts
  parse-registry      Parse registry hives
  parse-sqlite        Parse SQLite databases
  persistence-hunter  Hunt offline Windows persistence
  super-timeline      Build a forensic timeline (optionally sorted)
  yara-scan           Scan collected files with local or YARA Forge rules

Options:
  -h, --help     Print help
  -V, --version  Print version
```

Kaynak sayfaları komut kullanımını yeniden verir ve kısa örnekler sunar. Artefakt kılavuzları kanıtı, çıktı
alanlarını, sınırlamaları ve inceleme stratejisini açıklar.
