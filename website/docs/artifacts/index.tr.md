# Artefakt Kılavuzu { #artifact-guide }

[**72 ailede 295 ayrı adli bilişim artefaktı**](../overview/supported-evidence.md#individual-artifacts)

Windows; dosya sisteminde, kayıt defterinde, uyumluluk veritabanlarında, kullanıcı arabirimi geçmişinde,
kaynak kullanım muhasebesinde ve güvenlik ürünlerinde birbiriyle örtüşen izler saklar. Juntei bu
kaynakları ayrıştırır, ancak her kaynağın ne anlama geldiğini yine de inceleyicinin yorumlaması gerekir.

## Soruya göre artefakt seçin { #choose-an-artifact-by-question }

| İnceleme sorusu | Buradan başlayın | Şunlarla doğrulayın |
|---|---|---|
| Hangi ilke bu bilgisayara bir başlangıç betiği dağıtmış olabilir? | [Grup İlkesi kayıt defteri durumu](group-policy.md#registry) | [Grup İlkesi dosyaları](group-policy.md#files), [Prefetch](prefetch.md) |
| Hangi PowerShell komut satırları kaydedilmiş? | [PowerShell geçmişi](powershell-history.md) | PowerShell olay günlükleri, süreç telemetrisi, Prefetch |
| Bir PowerShell oturumu ne çalıştırdı ve ne gösterdi? | [PowerShell transkriptleri](powershell-transcripts.md) | [PowerShell geçmişi](powershell-history.md), PowerShell olay günlükleri, süreç telemetrisi |
| Git Bash'te, bir WSL dağıtımında veya Python ve Node.js istemlerinde neler yazıldı? | [Unix kabuğu ve REPL geçmişi](shell-history.md) | [PowerShell geçmişi](powershell-history.md), işlem oluşturma olayları, [Prefetch](prefetch.md), `$MFT` ve USN Günlüğü |
| Bu yürütülebilir dosya çalıştı mı? | [Prefetch](prefetch.md) | [ShimCache](shimcache.md), [SRUM](srum.md), olay günlükleri |
| Bir kullanıcı Windows 11'de bir programı en son ne zaman başlattı ve program çöktü mü? | [Program Uyumluluk Yardımcısı Günlükleri](pca.md) | [Amcache](amcache.md), [Prefetch](prefetch.md), [BAM](bam.md) |
| Her hesapla hangi .NET Framework programları çalıştı ve hangi kitaplıkları yüklediler? | [.NET CLR Kullanım Günlükleri](clr-usage-logs.md) | [Prefetch](prefetch.md), [Amcache](amcache.md), işlem oluşturma olayları, `$MFT` ve USN Günlüğü |
| Bu dosya hiç var oldu mu? | [Amcache](amcache.md), [$MFT](mft.md) | [USN Günlüğü](usn-journal.md), [$I30](i30.md), [Windows Search Dizini](windows-search.md), ShimCache |
| Bu bilgisayarda hangi dosyalar, e-postalar ve sayfalar vardı ve bir belgede ne yazıyordu? | [Windows Search Dizini](windows-search.md) | [$MFT](mft.md), [USN Günlüğü](usn-journal.md), [Outlook](outlook.md), [Web Tarayıcıları](browser.md) |
| Bir kullanıcının göz attığı resimler, videolar ve belgeler, silinmiş olsalar bile neye benziyordu? | [Küçük Resim Önbelleği](thumbcache.md) | [Windows Search Dizini](windows-search.md), [Geri Dönüşüm Kutusu](recycle-bin.md), [$MFT](mft.md), [USN Günlüğü](usn-journal.md) |
| Bir dosya ne zaman oluşturuldu, yeniden adlandırıldı veya silindi? | [USN Günlüğü](usn-journal.md) | [$MFT](mft.md), [$I30](i30.md), Defender karantinası |
| Bir kullanıcı neyi ne zaman Geri Dönüşüm Kutusu'na taşıdı? | [Geri Dönüşüm Kutusu](recycle-bin.md) | [USN Günlüğü](usn-journal.md), [$MFT](mft.md), [LNK](lnk.md), [Jump Lists](jump-lists.md) |
| Bir meta veri değişikliğinden önce hangi ad veya zaman damgası vardı? | [$LogFile](logfile.md) | [$MFT](mft.md), [USN Günlüğü](usn-journal.md), [$I30](i30.md) |
| Bir dosyanın sahibi kim ve onu kim değiştirebilir? | [$MFT](mft.md) ile birlikte [$Secure:$SDS](secure-sds.md) | [SAM](sam.md), Security olay günlükleri |
| Bir kısayolun veya Prefetch dosyasının hedefi hangi birimdeydi? | [$Boot](boot.md) | [LNK](lnk.md), [Prefetch](prefetch.md), [USB aygıtları](usb.md) |
| Bir kullanıcı neyi açtı? | [Jump Lists](jump-lists.md), [LNK](lnk.md), [RecentDocs](recentdocs.md) | [Windows Zaman Çizelgesi](activities-cache.md), SRUM, Prefetch |
| Not Defteri'ne ne yazıldı ve hiç kaydedilmedi, Not Defteri'nde hangi dosyalar açıktı? | [Not Defteri Sekmeleri](notepad-tabs.md) | [Jump Lists](jump-lists.md), [LNK](lnk.md), [RecentDocs](recentdocs.md), `$MFT` ve USN Günlüğü |
| Bir kullanıcı hangi programları ve dosyaları açtı, programlar ne kadar süre kullanıldı? | [Windows Zaman Çizelgesi](activities-cache.md) | [Prefetch](prefetch.md), [UserAssist](userassist.md), [Jump Lists](jump-lists.md), [LNK](lnk.md) |
| Kamerayı, mikrofonu veya konumu hangi programlar ne zaman kullandı? | [Yetenek Erişim Yöneticisi](capability-access.md) | [Prefetch](prefetch.md), [Amcache](amcache.md), [BAM](bam.md), işlem oluşturma olayları |
| Windows'un tanılama verileri, kullanılan uygulamalar, cihazlar ve sayfalar hakkında neler kaydetti? | [Tanılama Verileri](event-transcript.md) | [Web Tarayıcıları](browser.md), [Windows Zaman Çizelgesi](activities-cache.md), [SRUM](srum.md), olay günlükleri |
| Bir program büyük miktarda veri aktardı mı? | [SRUM](srum.md) | Güvenlik duvarı, proxy, DNS, paket veya EDR telemetrisi |
| Bir kullanıcı hangi web sitelerini ziyaret etti ve neler indirdi? | [Web Tarayıcıları](browser.md), [Internet Explorer ve Eski Edge](webcache.md) | Proxy ve DNS günlükleri, `$MFT` ve USN Günlüğü, Defender, SRUM |
| Güvenlik duvarı hangi bağlantılara izin verdi, hangilerini engelledi; bunlar hangi adreslerden geldi ve hangi bağlantı noktalarına gitti? | [Windows Güvenlik Duvarı Günlükleri](firewall.md) | Security 5156 ve 5157 olayları, [SRUM](srum.md), [Ağlar](networks.md), proxy, DNS ve uzak bilgisayarların günlükleri |
| `certutil` veya Windows URL üzerinden neler indirdi ve dosya hâlâ önbellekte mi? | [CryptnetUrlCache](cryptnet-url-cache.md) | [Prefetch](prefetch.md), işlem oluşturma olayları, proxy ve DNS günlükleri, `$MFT` ve USN Günlüğü |
| Bir program BITS ile indirme veya karşıya yükleme için neyi kuyruğa aldı ve iş bittiğinde ne çalışacak? | [BITS İşleri](bits.md) | BITS-Client olay günlüğü, işlem oluşturma olayları, [Prefetch](prefetch.md), `$MFT` ve USN Günlüğü, proxy günlükleri |
| Bir kullanıcı kimlerle e-posta alışverişinde bulundu ve iletilere neler eklenmişti? | [Outlook](outlook.md) | Posta sunucusu ve ağ geçidi günlükleri, `$MFT` ve USN Günlüğü, Defender, LNK ve Jump Lists |
| Hangi uygulamalar bildirim gösterdi; iletiler, uyarılar ve anımsatıcılar ne diyordu? | [Windows Bildirimleri](notifications.md) | Uygulamaların kendi verileri, [SRUM](srum.md), [Outlook](outlook.md), [Web Tarayıcıları](browser.md) |
| Hangi web istekleri IIS’e ulaştı, hangilerini HTTP.sys reddetti? | [IIS W3C ve HTTPERR günlükleri](../commands/execution.md#parse-file-iis) | Web uygulaması günlükleri ve işlem oluşturma olayları |
| Hangi istekler bir Apache, Nginx veya Tomcat sunucusuna ulaştı ve bunlardan herhangi biri saldırıya benziyor muydu? | [Web Erişim Günlükleri](web-access-logs.md) | Web uygulaması günlükleri, web kök dizinindeki dosyalar (`$MFT` ve USN Günlüğü), işlem oluşturma olayları |
| Bu sunucuyu hangi istemciler ve hesaplar, hangi günlerde kullandı? | [Kullanıcı Erişim Günlüğü (UAL)](ual.md) | Security olay günlükleri, SMB ve RDP günlükleri, güvenlik duvarı günlükleri |
| AnyDesk, TeamViewer, Splashtop, RustDesk, Atera veya ScreenConnect ile kim, nereden bağlandı ve neleri aktardı ya da çalıştırdı? | [Uzaktan Erişim Aracı Günlükleri](remote-access-logs.md) | Hizmet oluşturma ve oturum açma olayları, [Prefetch](prefetch.md), [Amcache](amcache.md), güvenlik duvarı ve proxy günlükleri |
| Bir kullanıcı Uzak Masaüstü ile ulaştığı bilgisayarlarda ne gördü? | [RDP Bitmap Önbelleği](rdp-cache.md) | [Uzaktan Erişim (Kullanıcı Tarafı)](remote-access.md), [Jump Lists](jump-lists.md), uzak bilgisayarların oturum açma olayları ve [UAL](ual.md) |
| Hangi etki alanı hesapları oluşturuldu, silindi veya ayrıcalıklı gruplara eklendi ve hangileri yetki devredebilir? | [Active Directory Hesapları](ntds.md) | Etki alanı denetleyicilerinin Security olay günlükleri (4720, 4726, 4728, 4732, 4756), [Active Directory'de Grup İlkesi](group-policy-ad.md) |
| Bir GPO birçok bilgisayara görev, betik veya yönetici dağıttı mı ve hangilerine? | [Active Directory'de Grup İlkesi](group-policy-ad.md) | Bilgisayarların Grup İlkesi olay günlükleri, [Görev Zamanlayıcı Önbelleği](taskcache.md), [Hizmetler](services.md), [SAM](sam.md) |
| Kalıcılık yapılandırıldı mı? | [Hizmetler](services.md), [TaskCache](taskcache.md), [Kayıt Defteri](registry.md) | Olay günlükleri, Prefetch, `$MFT` |
| Hangi zamanlanmış görevler kayıtlı, ne çalıştırıyorlar, hangi hesapla ve ne zaman başlıyorlar? Bir `.job` görevi en son ne zaman çalıştı? | [Zamanlanmış Görev Dosyaları](scheduled-tasks.md) | [TaskCache](taskcache.md), Task Scheduler ve Security olay günlükleri, [Prefetch](prefetch.md) |
| Hangi olay kayıtlı bir komutu veya betiği tetikler ve hangi işlem çalıştırılır? | [WMI Deposu](wmi-repository.md) | WMI-Activity, Sysmon 19–21, Security 4688 |
| Defender neyi tespit etti ve buna karşı ne yaptı? | [Defender Tespit Geçmişi](defender-history.md) | [Defender Karantinası](defender-quarantine.md), olay günlükleri |
| Defender hangi programları taradı ve hangi komut satırlarını ve dosyaları raporladı? | [Defender Koruma Günlükleri](defender-logs.md) | [Defender Tespit Geçmişi](defender-history.md), [Prefetch](prefetch.md), olay günlükleri |
| Defender neyi kaldırdı? | [Defender Karantinası](defender-quarantine.md) | Olay günlükleri, `$MFT`, USN Journal |
| Yerel hesaplar eklendi veya değiştirildi mi? | [SAM](sam.md) | Security olay günlükleri ve kayıt defteri işlem geçmişi |
| Bir kullanıcı hangi sunucular ve siteler için hangi kimlik bilgilerini kaydetti, bilgisayar hangi Wi-Fi ağlarını biliyordu? | [DPAPI Kimlik Bilgileri ve Anahtarları](dpapi.md) | Oturum açma olayları (4624 ve açık kimlik bilgileriyle yapılan oturum açmalar için 4648), [Uzaktan Erişim (Kullanıcı Tarafı)](remote-access.md), [Ağlar](networks.md), [LSA Sırları](lsa-secrets.md) |
| CA'dan kim sertifika aldı ve hangi kimlik için? Sertifikayla başka biri olarak oturum açılabilir mi? | [AD CS Sertifika Yetkilisi Veritabanı](certlog.md) | Etki alanı denetleyicilerinin Security olay günlükleri (sertifika alanlarını içeren 4768 olayı), CA denetim olayları, [UAL](ual.md) |

## Alanlardan önce uyarıları okuyun { #read-warnings-before-fields }

Her artefakt sayfası aynı sırayı izler:

1. **Nedir** ve hangi soruları yanıtlayabilir.
2. **Nerede bulunur** ve toplama onu nasıl etkiler.
3. **Neyi kanıtlar ve neyi kanıtlamaz.**
4. Juntei ile **nasıl ayrıştırılır**.
5. **Her çıktı alanı nasıl okunur.**
6. Bağımsız kanıtlarla **nasıl ilişkilendirilir**.
7. Düşük seviyeli araştırma için **Daha fazla ayrıntı**.

!!! danger "Olağandışı kayıtları kötü amaçlı faaliyetin kanıtı saymayın"
    Juntei, analistin yorumlayacağı kanıtları ayrıştırır. Persistence Hunter denetimleri kullanılabilir olmaya devam eder; ancak yapılandırılmış bir başlangıç girdisi meşru yönetimin parçası da olabilir. Kötü amaçlı olduğuna karar vermeden önce gözlemleri bağlam ve bağımsız kanıtlarla ilişkilendirin.
