# Toplanan Verilerin Otomatik Ayrıştırılması { #automatic-collection-parsing }

`auto-parse`, birden çok bilgisayardan alınmış bir Windows triyaj koleksiyonunu yapılandırılmış bir
analiz dizinine dönüştürmenin en hızlı yoludur. Ona kanıt kök dizinini ve yeni bir çıktı dizinini
verin. Toplanan sistemleri keşfeder, bilgisayar adlarını belirler ve uyumlu her Juntei ayrıştırıcısını
paralel olarak çalıştırır.

```bash
juntei auto-parse -d <EVIDENCE> -o <OUTPUT>
```

Varsayılan çıktı CSV'dir. Bu CSV sonuçlarını korurken `jq` veya SIEM içe aktarımı için bir JSONL zaman
çizelgesi ekleyin:

```bash
juntei auto-parse -d <EVIDENCE> -o <OUTPUT> -j <OUTPUT>/timeline.jsonl
```

!!! warning "Çıktı ve kanıt ağaçlarını ayrı tutun"
    Juntei, `<EVIDENCE>` içinde bulunan veya `<EVIDENCE>` dizinini içeren bir çıktı dizinini reddeder.
    Bu, üretilen verilerin yeniden kanıt olarak keşfedilmesini ve `--clobber` seçeneğinin kaynak
    koleksiyondaki dosyalara dokunmasını önler.

## VHDX disk imajları { #vhdx-disk-images }

Juntei, VHDX, E01 ve Ex01 imajlarındaki NTFS birimlerinde yerel Windows Overlay Filter (WOF) dosyalarını bloklar halinde okur (XPRESS4K, XPRESS8K, XPRESS16K ve LZX). Açılmış içeriği inceler, uygulama yürütme diğer adlarını ve dizin bağlantı noktalarını atlar ve okunamayan dosyaları `ImageErrors` alanında bildirir. İndirilmiş OneDrive dosyaları ve OneDrive klasörleri diğer dosya ve klasörler gibi okunur. Sembolik bağlantıların ve yalnızca çevrimiçi dosyaların yerel verisi yoktur; bunlar boş yer tutucu olur ve yalnızca bir ayrıştırıcı onları okuyacaksa `ImageErrors` alanında bildirilir.

`--vhdx` ile `auto-parse`, [ys-vhdx-parser](https://github.com/Yamato-Security/ys-vhdx-parser) üzerinden **Linux, macOS ve Windows** üzerinde VHDX’i yerel olarak okur. OS bağlaması, FUSE veya yönetici yetkisi gerekmez.

```bash
# A directory of images, searched recursively
juntei auto-parse -d /cases/vhdx --vhdx -o parsed
# One image
juntei auto-parse -d host1.vhdx --vhdx -o parsed -j timeline.jsonl
```

`--image-layout auto` ile, kökünde `Windows` bulunan ve toplama işareti taşımayan bir birim, dizin indeksi kurtarma için disk olarak ele alınır. Mantıksal bir koleksiyon için, özellikle birim köküne düzleştirilmişse, `--image-layout collection` kullanın; bu düzen yalnızca dışa aktarılmış indeksleri okur. Yerel indeksleri açıkça kurtarmak için `--image-layout disk` kullanın. Yerel kaynaklar `:$INDEX_ALLOCATION:$I30` ile biter.

Juntei, ayrıştırma için gereken dosyaları görüntüdeki NTFS birimlerinden özel bir çalışma alanına kopyalar. Kayıt defteri kovanları, NTFS üst verileri, veritabanları, IIS ve diğer web sunucularının günlükleri, Windows Güvenlik Duvarı günlükleri, PowerShell dökümleri, kabuk geçmişleri, küçük resim önbellekleri ve zamanlanmış görevler bunlara örnektir. ESE veritabanları için Juntei aynı klasördeki işlem günlüklerini ve denetim noktalarını da kopyalar (bkz. [ESE Günlüklerinin Yeniden Oynatılması](ese-recover.md)). Diğer normal dosyalar genellikle özgün değiştirilme zamanını koruyan boş dosyalarla temsil edilir. `persistence-hunter`, otomatik başlatma kaydının işaret ettiği bir program gibi bir dosyanın içeriğine ihtiyaç duyduğunda bu içeriği doğrudan görüntüden okur.

**Sonuçlara ek olarak kopyalanan dosyalar için alan gerekir.** Sıfırla dolu bölgeler, ana bilgisayarın dosya sistemi destekliyorsa seyrek (delik olarak) yazılır. Adlar, dizin yapısı, sabit bağlantılar ve değiştirme zamanları korunur. PowerShell geçmişi kaynaklarının değiştirme zamanları ile LNK ve Jump List kaynaklarının oluşturma/değiştirme/erişim zamanları geçici dosyalardan değil, özgün NTFS meta verilerinin bir anlık görüntüsünden alınır. Çalışma alanı, bildirilen ayrıştırıcı hataları olsa bile normal bitişte kaldırılır; zorla sonlandırma geçici dosyalar bırakabilir. Kaynak salt okunurdur; bekleyen VHDX günlükleri yalnızca bellekte uygulanır.

Bilgisayar keşfi, bilgisayar başına çıktı, CSV/JSON/JSONL ve `-j`, sıradan kanıt dizinleriyle aynı ayrıştırma hattını kullanır. `manifest.json` içindeki `Image` özgün imajı, `EvidenceRoot` ise hazırlanan imaj ağacının içindeki göreli yolu belirtir. Okunamayan imajlar, birimler, dosyalar ve güvenli biçimde gösterilemeyen dosya adları `ImageErrors` alanında ve `manifest.csv` içindeki başarısız satırlarda bildirilir. Okunabilen kanıtlar yine de ayrıştırılır ve bir imaj girdisi eksik kaldıysa işlem 1 durum koduyla çıkar. Güvensiz veya belirsiz adlar sessizce yeniden adlandırılmaz, reddedilir. Yukarıda açıklandığı gibi hazırlanan dizin indeksleri dışında, alternatif veri akışı `Zone.Identifier` gibi adlandırılmış NTFS akışları çıkarılmaz; bir triyaj imajının içinde sıradan dosyalar olarak saklanan, önceden toplanmış artefaktlar kullanılabilir kalır.

Ayrı [`mount` komutu](mount.md) dosya sistemini başka programlara sunar ve Linux FUSE gerektirir. `auto-parse --vhdx` bunu kullanmaz.

Hazırlama alanı varsayılan olarak çıktı dosya sistemindeki özel bir dizini kullanır. Başka bir diskteki mevcut dizini seçmek için `--temp-dir` kullanın. Özgün meta veriler çıktı dosya sisteminde ayrı tutulur; böylece hazırlama diski dolsa da okunabilen dosyalar ayrıştırılabilir. Hem kopyalar hem sonuçlar için yer ayırın; çıktı dosya sistemi doluysa sonuçlar kaydedilemez. Ctrl+C ayrıştırıcı süreçlerini durdurur, özel çalışma alanını temizler ve 130 koduyla çıkar. SIGKILL veya güç kesintisi kopya bırakabilir. İmaj ararken okunamayan alt dizinler atlanır; okunamayan bir girdi kökü hata olmaya devam eder.

Hazırlama dizini çıktı dizininin dışında olmalıdır. Linux ve macOS üzerinde SIGTERM ve SIGHUP da ayrıştırıcı süreçlerini durdurur ve çalışma alanını temizler.

```bash
juntei auto-parse --vhdx -d evidence.vhdx -o parsed --temp-dir /large-disk/work
```

## E01 ve Ex01 disk imajları { #e01-and-ex01-disk-images }

`--e01`, fiziksel EWF1 (`.E01`) ve EWF2 (`.Ex01`) imajlarını **Linux, macOS ve Windows** üzerinde yerel olarak okur; FUSE, işletim sistemi bağlaması veya yönetici yetkisi gerekmez. [ys-e01-parser](https://github.com/Yamato-Security/ys-e01-parser) ve yukarıdaki NTFS ayrıştırma hattını kullanır.

Bölünmüş imajın ilk parçasını belirtin. `.E02` dahil tüm parçaları özgün adlarıyla aynı dizinde tutun. Tam diskler (MBR/GPT) ve tek NTFS birimleri desteklenir. Karışık dizinler için `--vhdx --e01` kullanın.

Aynı geçici alan ve kaynak meta verisi gereksinimleri geçerlidir. E01 imajları genellikle diskin tamamını içerir ve tüm imajlar ayrıştırma başlamadan önce hazırlanır, ancak yalnızca ayrıştırıcıların okuduğu dosyalar kopyalanır; bu genellikle kullanılan alanın küçük bir bölümüdür. İmajlar salt okunurdur. Edinim boşlukları ve açma veya okuma sırasında bulunan hasarlar `ImageErrors` ve `manifest.csv` içinde bildirilir; okunabilen sonuçlar korunur ve çıkış kodu 1 olur. Bu denetim yalnızca erişilen verileri kapsar; her bloğu veya imajın tüm ortam karmasını doğrulamaz. Mantıksal `.L01` ve `.Lx01` dosyaları reddedilir; parola seçeneği yoktur.

Ayrı `mount` komutu hâlâ Linux FUSE gerektirir; yerel otomatik ayrıştırma gerektirmez.

```bash
juntei auto-parse --e01 -d evidence -o parsed
juntei auto-parse --e01 -d disk.E01 -o parsed
juntei auto-parse --vhdx --e01 -d evidence -o parsed -j timeline.jsonl
```

Juntei, VHDX ve E01 imajlarında `SYSTEM\MountedDevices` değerlerini GPT bölüm GUID’leriyle veya MBR disk imzaları ve bayt cinsinden başlangıç konumlarıyla karşılaştırır. Yalnızca tek bir eşleşme varsa sürücü harfi atar. Bu, farklı birimlerde bulunan Active Directory veritabanını ve günlüklerini bulmaya yardımcı olur. Her atamayı ve kaynağını `manifest.json` içindeki `ImageDriveMappings` alanında görebilirsiniz.

Tek bir imaj incelerken diğer kanıtlar okunabilen üçüncü NTFS biriminin D sürücüsü olduğunu doğruluyorsa gösterilen bayt konumunu kontrol edip `--map-drive D=Volume-3` seçeneğini kullanın. Diğer sürücüler için seçeneği tekrarlayın. Aynı harfi veya birimi iki kez belirtmeyin. Elle yapılan atamalar önceliklidir.

```bash
juntei auto-parse --e01 -d disk.E01 --map-drive D=Volume-3 -o parsed
```

## Çıktı saat dilimi { #output-time-zone }

Ayrıştırılan zaman damgaları, analistin bilgisayarının yerel saat diliminden bağımsız olarak varsayılan
olarak UTC'dir. UTC, Windows olay günlüğü biçimini kullanır: `2026-10-20T08:46:38.2001668Z`; yani
ISO 8601 tarih/saat, tarih ile saat arasında `T` ve UTC için `Z`. Mevcut kesirli basamaklar korunur.
`manifest.json` dosyasındaki `GeneratedUTC` de bu biçimi kullanır. Konsoldaki `Start time` ve
`End time`, çıktı saat diliminden bağımsız olarak analistin bilgisayarının yerel saatidir; örneğin
`2026-11-04 09:15:02`.

`-Z, --timezone` ile sabit bir görüntüleme ofseti seçin:

```bash
juntei auto-parse -d evidence/ -o parsed-jst/ --timezone "+09:00"
juntei auto-parse -d evidence/ -o parsed-offset/ -Z "-01:00"
juntei auto-parse -d evidence/ -o parsed-half-hour/ -Z "+02:30"
```

Ofset, işaretli ve iki basamaklı bir `HH:MM` değeridir (saat `00–23`, dakika `00–59`). `JST` gibi
adlar, `+9` gibi kısaltılmış değerler ve geçersiz aralıklar, örnek söz dizimiyle birlikte bir hata
üretir. UTC için seçeneği atlayın veya `--timezone "+00:00"` kullanın. Sabit bir ofset yaz saati
kurallarını uygulamaz.

Seçenek; artefakt başına CSV, JSON ve JSONL sonuçlarındaki ayrıştırılmış zaman damgalarına ve ek `-j`
JSONL dışa aktarımına uygulanır. Örneğin `2026-10-20T08:46:38.2001668Z`,
`2026-10-20T17:46:38.2001668+09:00` olur; ikisi de aynı anı tanımlar.

Alan adları, `UTC` ile biten mevcut adlar dahil olmak üzere sabit kalır. Dönüştürülen değerler seçilen
ofseti açıkça taşır. Her iki bildirim dosyasındaki `OutputTimeZone`, istenen görüntüleme ofsetini
kaydeder; `GeneratedUTC` ise UTC çalışma meta verisi olarak kalır. Ayrıştırıcı başına günlükler,
ayrıştırıcıların yerel UTC özetlerini korur.

Ham FILETIME/epoch sayıları, kayıt defteri değeri sözlükleri, kaynak saat dilimi yapılandırması, metin
meta verileri, yalnızca tarih içeren değerler ve ofseti bilinmeyen yerel saat değerleri korunur. Juntei,
bilinmeyen bir yerel saate `Z` eklemez. FAT'tan türetilen shell item saatlerinin (ShellBags/OpenSaveMRU
içindeki `Item*UTC` ve LNK/Jump List `TargetItems`) kaydedilmiş bir ofseti yoktur; eski UTC etiketleri
veya gösterilen `Z` soneki UTC olduklarını kanıtlamaz, bu nedenle ofset seçeneği bunları korur.
Serbest metin özetleri içeren CSV sütunları kaydedilmiş metinlerini korur; JSON/JSONL, iç içe
ayrıştırılmış zaman damgalarını yapılandırılmış alanlar olarak korur.

UTC, mevcut ayrıştırıcı çıktısını doğrudan kullanır. Açıkça belirtilmiş sıfır dışı bir ofset, her
ayrıştırıcı çalışanı içinde akışlı bir biçimlendirme geçişi ekler; bu, kanıtı değiştirmeden görüntülenen
değerleri değiştirir.

Bir ofset bir zaman damgasını `0000–9999` yıllarının dışına taşıyacaksa, o değer özgün açık ofsetini
korur. Dokuzdan fazla kesirli basamağa sahip değerler de yuvarlanmak yerine değiştirilmeden kalır.
Juntei, ayrıştırıcının `*-logs.txt` dosyasına bir uyarı kaydeder ve diğer zaman damgalarını dönüştürür.
Bozuk CSV/JSON veya bir çıktı hatası yine de görevi başarısız kılar ve etkilenen özgün sonuç dosyasını
değiştirmeden bırakır.

## Neleri keşfeder { #what-it-discovers }

Juntei, büyük/küçük harf duyarsız olarak `System32`, `Prefetch` veya `AppCompat` dizini içeren `Windows`
adlı dizinleri özyinelemeli olarak arar. Son ikisinin tanınması, yalnızca Prefetch veya Amcache içeren
hedefli koleksiyonları da destekler. Bu, `AppData\Roaming\Microsoft\Windows` gibi kullanıcı profili
dizinlerini dışarıda bırakır. `C:\Windows.old\Windows` gibi iç içe eski kurulumlar, yinelenen
bilgisayarlar haline gelmek yerine dıştaki toplanmış birime atanır. Varsayılan en fazla derinlik
10'dur. Bu, aşağıdaki gibi yaygın Velociraptor yollarını kapsar:

```text
<EVIDENCE>/<collection>/uploads/auto/C%3A/Windows
```

Sınırı yalnızca koleksiyon daha derinde iç içe geçmişse değiştirin:

```bash
juntei auto-parse -d evidence -o parsed --max-depth 15
```

Keşfedilen her sistem için bilgisayar adı şu sırayla seçilir:

1. En yakın üst dizindeki `client_info.json` dosyasındaki `hostname` (değeri bildirim dosyasında
   `FQDN` olarak korunur).
2. Toplanmış bir `SYSTEM` kayıt defteri kovanındaki `ComputerName`.
3. Sürücü ve Velociraptor `uploads/auto` iskeleti atlanarak ve `_F.…` gibi bir sonek kaldırılarak
   bulunan en yakın yararlı koleksiyon dizini adı.

Adlar, dizin adı olarak kullanılmaya uygun hale getirilir. Yinelenen adlar hem çıktı dizinlerinde hem
de `Comp` değerinde sayısal bir sonek alır; böylece ayrı sistemler JSON'da ayırt edilebilir kalır.
Bildirim dosyası, ana bilgisayar adını keşfedildiği gibi ayrı bir `Hostname` alanında tutar.

Sistemleri listeledikten sonra `auto-parse`, `Parser tasks` satırının hemen üstüne bir `Timezone:`
satırı yazdırır. Bu satır seçilen çıktı saat dilimini gösterir: varsayılan olarak `UTC` veya
`--timezone "+09:00"` kullanıldığında `UTC+09:00` gibi bir değer. Etiket yeşildir ve değer, diğer
özet değerleri gibi terminalin varsayılan metin rengini kullanır. `-K, --no-color` satırı düz tutar.
Toplanan sistemlerin saat dilimi yapılandırması [Sistem Bilgileri](../artifacts/system-info.md)
sonuçlarında bulunur.

## Çalıştırdığı ayrıştırıcılar { #parsers-it-runs }

[**72 ailede 295 ayrı adli bilişim artefaktı**](../overview/supported-evidence.md#individual-artifacts)

Bir ayrıştırıcının başarısız olması diğerlerini durdurmaz. `auto-parse`, keşfedilen her bilgisayar
için aşağıdaki işleri çalıştırır. İşler, `parse-ntfs mft`, `parse-registry amcache`, `parse-ese srum`
ve `parse-file prefetch` gibi, el ile ayrıştırmayla aynı kaynağa göre gruplanmış komutları kullanır:

- Amcache
- [Grup İlkesi dosyaları](../artifacts/group-policy.md#files) (`parse-file group-policy`)
- [Grup İlkesi kayıt defteri durumu](../artifacts/group-policy.md#registry) (`parse-registry group-policy`)
- `$MFT`
- `$LogFile` NTFS redo/undo kayıtları
- Prefetch kayıtları ve ayrı bir Prefetch yürütme zaman çizelgesi
- USN Journal
- `$I30` dizin indeksleri
- `$Boot` önyükleme sektörleri ve `$Secure:$SDS` güvenlik tanımlayıcıları
- SRUM
- Kullanıcı Erişim Günlüğü (UAL)
- [AD CS Sertifika Yetkilisi Veritabanı](../artifacts/certlog.md): bir CA'nın aldığı her sertifika isteği;
  verilen sertifikası ve istek, istek sahibinden başka bir kimlik belirttiğinde notlarla birlikte
- [Sertifika iptal listeleri](../artifacts/certlog.md#crls)
- Bir etki alanı denetleyicisinin `ntds.dit` veritabanının SYSVOL ve toplanan her bilgisayarla birlikte Grup İlkesi analizi
- Bir etki alanı denetleyicisinin `ntds.dit` veritabanındaki Active Directory hesapları: bayrakları, yetki devri
  ayarları, zamanları ve grup üyelikleriyle birlikte kullanıcılar, bilgisayarlar, gruplar, yönetilen hizmet hesapları ve güven hesapları
- Windows Zaman Çizelgesi (`ActivitiesCache.db`): etkinlikler, bekleyen yüklemeler ve kurtarılan silinmiş satırlar
- [Yetenek Erişim Yöneticisi](../artifacts/capability-access.md) (`CapabilityAccessManager.db`,
  `CapabilityConsentStorage.db`): kameranın, mikrofonun, konumun ve diğer yeteneklerin kullanımları,
  izin istemleri ve gizlilik ayarları
- [Tanılama Verileri](../artifacts/event-transcript.md) (`EventTranscript.db`): Windows'un Tanılama
  Veri Görüntüleyicisi için tuttuğu olaylar
- Windows bildirimleri (`wpndatabase.db`): metinleriyle birlikte toast, kutucuk, rozet ve ham bildirimler,
  bildirimler için kayıtlı uygulamalar, anında iletme kanalları ve kurtarılan silinmiş bildirimler
- Web tarayıcısı geçmişi, indirmeleri, çerezleri ve form geçmişi (Chromium ve Firefox tabanlı tarayıcılar)
- Internet Explorer'ın ve eski Edge'in WebCache verileri: geçmiş, indirmeler, çerezler ve önbellek girdileri
- BITS işleri (`qmgr.db`): kuyruktaki her indirme ve karşıya yükleme; URL'si, yerel yolu, sahibi, durumu,
  hataları ve bildirim komut satırıyla birlikte; ayrıca veritabanından oyma (carving) ile kurtarılan önceki kayıtlar
- Windows Search dizini: dizine eklenen her dosya, klasör, e-posta ve web sayfası; meta verileri ve metin alıntısıyla birlikte;
  `Windows.edb` dosyasından ve Windows 11 22H2 ve sonrasının SQLite veritabanlarından, tek bir tabloda
- Outlook PST, OST, MSG ve OFT dosyaları: klasörler, öğeler, alıcılar, ekler, kişiler, takvim öğeleri ve görevler
- LNK kısayolları
- Jump Lists
- [Not Defteri Sekmeleri](../artifacts/notepad-tabs.md): Windows 11 Not Defteri'nin sekmeleri (dosyaları, ayarları ve kaydedilmemiş düzenlemeleri yeniden uygulanmış metinleriyle) ve pencerelerinin sekme sırası
- Geri Dönüşüm Kutusu: silinen öğelerin özgün yolları, boyutları, silinme zamanları ve kullanıcıları
- [Küçük resim önbellekleri](../artifacts/thumbcache.md): Explorer'ın önbelleğe aldığı her küçük resim; önbellek
  kimliği, görüntü türü, boyutu ve SHA-256 değeriyle (görüntüler kaydedilmez)
- Zamanlanmış görev dosyaları (`Windows\System32\Tasks` ve `Windows\Tasks\*.job`): her görevin eylemleri, hesabı,
  tetikleyicileri, ayarları ve kayıt ayrıntıları ile bir `.job` dosyasının son çalıştırması
- RDP bitmap önbellekleri: bir kullanıcının gördüğü uzak ekranların karoları ve her önbellek dosyasının bir kolaj
  görüntüsü
- AnyDesk, TeamViewer, Splashtop, RustDesk, Atera ve ScreenConnect günlükleri: bağlantılar, oturum
  istekleri, uzak kimlikler ve adresler, kimlik doğrulamaları, dosya aktarımları, komutlar ve oturum
  sonları
- ShimCache
- Persistence Hunter (izin/engelleme profilleriyle 131 kaynaklar arası kalıcılık denetimi)
- Defender tespit geçmişi: hiç karantinaya alınmamış tehditler dahil, durumu, kullanıcısı, süreci ve
  kaynaklarıyla birlikte her tespit
- Defender karantina meta verileri
- Aç ve Farklı Kaydet iletişim kutusu geçmişi
- kurtarılabilir silinmiş veriler dahil tüm kayıt defteri anahtarları ve değerleri
- hizmetler, RecentDocs, TaskCache, SAM hesapları, kayıt defteri otomatik başlatma konumları,
  UserAssist, BAM, yüklü programlar, MuiCache, ShellBags ve USB aygıtları
- sistem bilgileri: adlar, Windows sürümü, saat dilimi, son kapatma, profiller ve SID'ler
- denetim ilkesi: sistemin hangi güvenlik olaylarını günlüğe kaydedecek şekilde ayarlandığı
- önyükleme yapılandırması (BCD ve BCD-Template)
- ağ profilleri, arabirimler, paylaşımlar, bağlantı noktası proxy'leri ve yollar
- LSA sırlarının adları ve zamanları ile kullanımdaki önbelleğe alınmış etki alanı oturum açmaları
  (hiçbir şeyin şifresi çözülmez)
- [DPAPI Kimlik Bilgileri ve Anahtarları](../artifacts/dpapi.md): ana anahtarlar, CREDHIST, Kimlik Bilgileri
  Yöneticisi dosyaları, kasalar, Wi-Fi profilleri ve Chromium tarayıcı anahtarları ile bilgisayarın kendi
  `DPAPI_SYSTEM` değerinin açtıkları (hiçbir parola alınmaz ve hiçbir sır açığa çıkarılmaz)
- [Program Uyumluluk Yardımcısı Günlükleri](../artifacts/pca.md)
- [.NET CLR Kullanım Günlükleri](../artifacts/clr-usage-logs.md)
- [WMI Deposu](../artifacts/wmi-repository.md)
- [PowerShell geçmişi](../artifacts/powershell-history.md), [PowerShell transkriptleri](../artifacts/powershell-transcripts.md), [Unix kabuğu ve REPL geçmişi](../artifacts/shell-history.md)
- [CryptnetUrlCache](../artifacts/cryptnet-url-cache.md)
- [Windows Güvenlik Duvarı Günlükleri](../artifacts/firewall.md)
- [IIS W3C ve HTTPERR günlükleri](execution.md#parse-file-iis)
- [Web Erişim Günlükleri](../artifacts/web-access-logs.md) (Apache, Nginx ve Tomcat)
- [Defender Koruma Günlükleri](../artifacts/defender-logs.md)
- [Uygulama Uyumluluğu](../artifacts/appcompat.md), [FeatureUsage, RecentApps ve Görev Çubuğuna Sabitlenmiş Öğeler](../artifacts/featureusage.md), [Uygulama Geçmişi](../artifacts/app-history.md)
- [En Son Kullanılan (MRU) Listeleri](../artifacts/mru.md), [Microsoft Office](../artifacts/office.md), [Güvenlik Ayarları](../artifacts/security-settings.md)

Persistence Hunter, kısmi izin eşleşmeleri dahil her önem düzeyini korur (`--min-severity info`).
`LOW`, incelenmesi gereken bir sınıflandırmadır; eksik imza meta verileri kötü amaçlı komutlar için de
bunu üretebilir. Otomatik envanter, el ile çalıştırılan komutun varsayılan orta eşiğini kullanarak bu
girdileri atmaz.

Hunter, her otomatik ayrıştırıcı işleminin içinde tek bir çalışan kullanır. Bu, `auto-parse -T <N>`
komutunun işlem bütçesini her alt işlemde CPU boyutunda bir başka havuzla çarpmasını önler. Bağımsız
`persistence-hunter -T <N>`, hunter'ın kendi çalışan iş parçacıklarını denetler.

CSV `$MFT` çıktısı tüm zaman damgalarını ve kısa adları içerir. Kayıt defteri çıktısı ham verileri ve
`REG_QWORD` değerlerinin FILETIME yorumunu içerir. JSON ve JSONL SRUM çıktısı değer durumu meta
verilerini içerir. Defender dosyaları ve yerleşik (resident) `$MFT` akışları otomatik olarak
**çıkarılmaz**.

`--mft-slack` ile `$MFT` çıktısı, FILE kayıtlarının slack alanında kalan dosya adlarını da [`parse-ntfs mft -x`](../artifacts/mft.md) ile aynı biçimde içerir: CSV'de `FromSlack` ile işaretlenmiş satırlar, JSON ve JSONL'de `SlackFileNames`. `--code-page`, LNK dosyalarına, Jump List'lere, ShellBags ve OpenSaveMRU'ya uygulanır.

Toplanmamış bir artefakt, başarısızlık değil, normal bir `skipped` görevidir.

## Çıktı düzeni { #output-layout }

Sonuçlar bilgisayara ve inceleme kategorisine göre düzenlenir. Kategori dizinleri `Accounts` ve
`FileAndFolderOpening` gibi PascalCase kullanır. Amcache ve Jump Lists tabloları, dosya adı önekleriyle
doğrudan kendi kategorilerinde yer alır. Bilgisayar dizini adları keşfedildikleri yazımı korur. Mevcut
çıktı dizinleri taşınmaz; eski adlandırmadan geçerken yeni bir çıktı dizini seçin. Her ayrıştırıcı,
artefakt toplanmamış olsa bile sonuçlarının yanına bir `<artifact>-logs.txt` dosyası yazar. Her
artefaktın farklı sütunları olduğundan CSV ayrı tablolar tutar:

```text
<OUTPUT>/
├── manifest.json
├── manifest.csv
├── HOST1/
│   ├── Accounts/
│   │   ├── CertLog.csv
│   │   ├── CertLog-CRLs.csv
│   │   ├── CertLog-logs.txt
│   │   ├── DPAPI.csv
│   │   ├── DPAPI-logs.txt
│   │   ├── Registry-LsaSecrets.csv
│   │   ├── Registry-LsaSecrets-logs.txt
│   │   ├── Registry-SAM.csv
│   │   └── Registry-SAM-logs.txt
│   ├── Applications/
│   │   ├── Registry-AppHistory.csv
│   │   ├── Registry-AppHistory-logs.txt
│   │   ├── Registry-InstalledPrograms.csv
│   │   └── Registry-InstalledPrograms-logs.txt
│   ├── BrowserActivity/
│   │   ├── Browser-Cookies.csv
│   │   ├── Browser-Downloads.csv
│   │   ├── Browser-FormHistory.csv
│   │   ├── Browser-History.csv
│   │   ├── Browser-logs.txt
│   │   ├── WebCache-Containers.csv
│   │   ├── WebCache-Cookies.csv
│   │   ├── WebCache-Downloads.csv
│   │   ├── WebCache-Entries.csv
│   │   ├── WebCache-History.csv
│   │   └── WebCache-logs.txt
│   ├── Communication/
│   │   ├── Notifications.csv
│   │   ├── Notifications-logs.txt
│   │   ├── Outlook-Attachments.csv
│   │   ├── Outlook-Calendar.csv
│   │   ├── Outlook-Contacts.csv
│   │   ├── Outlook-Files.csv
│   │   ├── Outlook-Folders.csv
│   │   ├── Outlook-Items.csv
│   │   ├── Outlook-Recipients.csv
│   │   ├── Outlook-Tasks.csv
│   │   └── Outlook-logs.txt
│   ├── ExternalDevices/
│   │   ├── Registry-USB.csv
│   │   └── Registry-USB-logs.txt
│   ├── FileAndFolderOpening/
│   │   ├── JumpLists-AutomaticDestinations.csv
│   │   ├── JumpLists-CustomDestinations.csv
│   │   ├── JumpLists-logs.txt
│   │   ├── LNK.csv
│   │   ├── LNK-logs.txt
│   │   ├── NotepadTabs.csv
│   │   ├── NotepadTabs-logs.txt
│   │   ├── Registry-Office.csv
│   │   ├── Registry-Office-logs.txt
│   │   ├── Registry-MRU.csv
│   │   ├── Registry-MRU-logs.txt
│   │   ├── Registry-OpenSaveMRU.csv
│   │   ├── Registry-OpenSaveMRU-logs.txt
│   │   ├── Registry-RecentDocs.csv
│   │   ├── Registry-RecentDocs-logs.txt
│   │   ├── Registry-ShellBags.csv
│   │   └── Registry-ShellBags-logs.txt
│   ├── FileExistence/
│   │   ├── RecycleBin.csv
│   │   ├── RecycleBin-logs.txt
│   │   ├── Registry-Amcache-Devices.csv
│   │   ├── Registry-Amcache-Files.csv
│   │   ├── Registry-Amcache-Summary.csv
│   │   ├── Registry-Amcache-logs.txt
│   │   ├── Registry-ShimCache.csv
│   │   ├── Registry-ShimCache-logs.txt
│   │   ├── Thumbcache.csv
│   │   ├── Thumbcache-logs.txt
│   │   ├── WindowsSearch.csv
│   │   └── WindowsSearch-logs.txt
│   ├── FileSystem/
│   │   ├── Boot.csv
│   │   ├── Boot-logs.txt
│   │   ├── I30.csv
│   │   ├── I30-logs.txt
│   │   ├── LogFile.csv
│   │   ├── LogFile-logs.txt
│   │   ├── MFT.csv
│   │   ├── MFT-logs.txt
│   │   ├── SecureSDS.csv
│   │   ├── SecureSDS-logs.txt
│   │   ├── UsnJournal.csv
│   │   └── UsnJournal-logs.txt
│   ├── NetworkActivity/
│   │   ├── BitsJobs.csv
│   │   ├── BitsJobs-logs.txt
│   │   ├── CryptnetUrlCache.csv
│   │   ├── CryptnetUrlCache-logs.txt
│   │   ├── FirewallLogs.csv
│   │   ├── FirewallLogs-logs.txt
│   │   ├── IIS-Requests.csv  # when IIS logs are found
│   │   ├── IIS-SigmaAlerts.csv  # with --sigma or --sigma-rules
│   │   ├── IIS-logs.txt
│   │   ├── Registry-Networks.csv
│   │   ├── Registry-Networks-logs.txt
│   │   ├── SRUM-NetworkConnections.csv
│   │   ├── SRUM-NetworkUsages.csv
│   │   ├── SRUM-PushNotifications.csv
│   │   ├── WebAccessLogs-Requests.csv
│   │   ├── WebAccessLogs-SigmaAlerts.csv
│   │   └── WebAccessLogs-logs.txt
│   ├── LateralMovement/
│   │   ├── GPO-GPOs.csv  # and the other GPO-<Table>.csv tables, from a domain controller
│   │   ├── GPO-logs.txt
│   │   ├── NTDS.csv  # accounts, computers and groups, from a domain controller
│   │   ├── NTDS-logs.txt
│   │   ├── RdpCache/  # collages; also every tile with --extract-rdp-tiles
│   │   ├── RdpCache.csv
│   │   ├── RdpCache-logs.txt
│   │   ├── Registry-RemoteAccess.csv
│   │   ├── Registry-RemoteAccess-logs.txt
│   │   ├── RemoteAccessLogs.csv
│   │   ├── RemoteAccessLogs-logs.txt
│   │   ├── UAL-Clients.csv
│   │   ├── UAL-RoleAccess.csv
│   │   ├── UAL-SystemIdentity.csv
│   │   └── UAL-logs.txt
│   ├── Persistence/
│   │   ├── PersistenceHunter.csv
│   │   ├── PersistenceHunter-logs.txt
│   │   ├── Registry-BCD.csv
│   │   ├── Registry-BCD-logs.txt
│   │   ├── Registry-Persistence.csv
│   │   ├── Registry-Persistence-logs.txt
│   │   ├── Registry-Services.csv
│   │   ├── Registry-Services-logs.txt
│   │   ├── Registry-TaskCache.csv
│   │   ├── Registry-TaskCache-logs.txt
│   │   ├── ScheduledTasks.csv
│   │   ├── ScheduledTasks-logs.txt
│   │   ├── WMIRepository.csv
│   │   └── WMIRepository-logs.txt
│   ├── ProcessExecution/
│   │   ├── ActivitiesCache.csv
│   │   ├── ActivitiesCache-logs.txt
│   │   ├── CapabilityAccess.csv
│   │   ├── CapabilityAccess-logs.txt
│   │   ├── Registry-AppCompat.csv
│   │   ├── Registry-AppCompat-logs.txt
│   │   ├── Registry-FeatureUsage.csv
│   │   ├── Registry-FeatureUsage-logs.txt
│   │   ├── Registry-BAM.csv
│   │   ├── Registry-BAM-logs.txt
│   │   ├── Registry-MuiCache.csv
│   │   ├── Registry-MuiCache-logs.txt
│   │   ├── Prefetch.csv
│   │   ├── Prefetch-logs.txt
│   │   ├── PrefetchTimeline.csv
│   │   ├── PrefetchTimeline-logs.txt
│   │   ├── PCA.csv
│   │   ├── PCA-logs.txt
│   │   ├── CLRUsageLogs.csv
│   │   ├── CLRUsageLogs-logs.txt
│   │   ├── SRUM-AppResourceUseInfo.csv
│   │   ├── SRUM-AppTimelineProvider.csv
│   │   ├── Registry-UserAssist.csv
│   │   └── Registry-UserAssist-logs.txt
│   ├── Registry/
│   │   ├── Registry-Dump.csv
│   │   └── Registry-Dump-logs.txt
│   ├── SecurityProducts/
│   │   ├── Registry-SecuritySettings.csv
│   │   ├── Registry-SecuritySettings-logs.txt
│   │   ├── DefenderHistory.csv
│   │   ├── DefenderHistory-logs.txt
│   │   ├── DefenderLogs.csv
│   │   ├── DefenderLogs-logs.txt
│   │   ├── DefenderQuarantine.csv
│   │   ├── DefenderQuarantine-logs.txt
│   │   └── DefenderQuarantined/  # only with -x
│   ├── ShellHistory/
│   │   ├── PowerShellHistory.csv
│   │   ├── PowerShellHistory-logs.txt
│   │   ├── PowerShellTranscripts.csv
│   │   ├── PowerShellTranscripts-logs.txt
│   │   ├── ShellHistory.csv
│   │   └── ShellHistory-logs.txt
│   └── SystemInformation/
│       ├── EventTranscript.csv
│       ├── EventTranscript-logs.txt
│       ├── GroupPolicy.csv
│       ├── GroupPolicy-logs.txt
│       ├── Registry-AuditPolicy.csv
│       ├── Registry-AuditPolicy-logs.txt
│       ├── Registry-GroupPolicy.csv
│       ├── Registry-GroupPolicy-logs.txt
│       ├── Registry-SystemInfo.csv
│       ├── Registry-SystemInfo-logs.txt
│       ├── SRUM-IdentityMap.csv
│       ├── SRUM-VfuProvider.csv
│       └── SRUM-logs.txt
└── HOST2/
    └── …
```

| Kategori | Artefaktlar |
|---|---|
| `Accounts` | SAM yerel hesapları, LSA sırlarının adları ve zamanları, DPAPI ana anahtarları, kimlik bilgileri, kasalar, Wi-Fi profilleri ve tarayıcı anahtarları, AD CS sertifika istekleri |
| `Applications` | Uygulama geçmişi (üçüncü taraf araçların izleri) |
| `Applications` | Yüklü programlar |
| `BrowserActivity` | Web tarayıcısı geçmişi, indirmeleri, çerezleri ve form geçmişi; kurtarılan silinmiş girdilerle birlikte; Internet Explorer'ın ve eski Edge'in WebCache verileri |
| `Communication` | Outlook PST, OST, MSG ve OFT dosyaları: klasörler, öğeler, alıcılar, ekler, kişiler, takvim öğeleri ve görevler; Windows bildirimleri (`wpndatabase.db`) |
| `ExternalDevices` | USB aygıtları ve birimleri |
| `FileAndFolderOpening` | Jump Lists, LNK kısayolları, Microsoft Office, MRU listeleri, Not Defteri sekmeleri, Aç ve Farklı Kaydet iletişim kutuları, RecentDocs, ShellBags |
| `FileExistence` | Amcache, Geri Dönüşüm Kutusu, ShimCache, küçük resim önbellekleri, Windows Search dizini |
| `FileSystem` | `$Boot`, `$I30`, `$LogFile`, `$MFT`, `$Secure:$SDS`, USN Journal |
| `NetworkActivity` | BITS işleri (kuyruğa alınmış indirmeler ve karşıya yüklemeler); CryptoAPI'nin URL önbelleği (`certutil -urlcache` indirmeleri, CRL'ler ve OCSP yanıtları); Windows Güvenlik Duvarı günlükleri (izin verilen bağlantılar ve bırakılan paketler); IIS istekleri ve `--sigma` ile bunların Sigma uyarıları; ağ profilleri, arabirimler, paylaşımlar, bağlantı noktası proxy'leri ve yollar; SRUM bağlantıları, trafik ve anında iletme bildirimleri; Apache, Nginx ve Tomcat erişim günlükleri ve bunların Sigma uyarıları |
| `LateralMovement` | Kullanıcıların giden Uzak Masaüstü, PuTTY ve WinSCP bağlantıları, eşlenmiş sürücüler ve paylaşımlar; AnyDesk, TeamViewer, Splashtop, RustDesk, Atera ve ScreenConnect günlükleri; RDP bitmap önbellekleri (uzak ekranların karoları); Kullanıcı Erişim Günlüğü (bir sunucunun rollerinin istemcileri); bir etki alanı denetleyicisinin `ntds.dit` veritabanından ve SYSVOL'dan Grup İlkesi; `ntds.dit` veritabanından Active Directory hesapları, bilgisayarları ve grupları |
| `Persistence` | Persistence Hunter bulguları, önyükleme yapılandırması (BCD), kayıt defteri otomatik başlatmaları, hizmetler, TaskCache, zamanlanmış görev dosyaları (`Windows\System32\Tasks` ve `Windows\Tasks\*.job`), WMI Deposu |
| `ProcessExecution` | Uygulama uyumluluğu, BAM ve DAM, Yetenek Erişim Yöneticisi (kamera, mikrofon ve konum kullanımları), .NET CLR kullanım günlükleri, FeatureUsage ve sabitlenmiş öğeler, MuiCache, Prefetch, Prefetch zaman çizelgesi, SRUM uygulama/CPU etkinliği, UserAssist, Windows Zaman Çizelgesi (`ActivitiesCache.db`) |
| `Registry` | Kurtarılmış kayıtlar dahil genel kovan anahtarları ve değerleri |
| `SecurityProducts` | Defender tespit geçmişi; Defender karantina meta verileri ve isteğe bağlı çıkarılmış içerik; güvenlik ayarları (Defender, UAC, kimlik bilgisi koruması, RDP, güvenlik duvarı, günlük kaydı) |
| `ShellHistory` | PowerShell PSReadLine komut geçmişi; dosya değiştirme zamanı meta veridir, komut yürütme zamanları yoktur; Unix kabuklarının (Git Bash ve WSL) ve Python ile Node.js istemlerinin geçmişleri |
| `SystemInformation` | Adlar, Windows sürümü, saat dilimi, son kapatma, profiller, SID'ler ve denetim ilkesi; tanılama verileri (`EventTranscript.db`); SRUM enerji/kapasite, kimlik eşlemeleri ve bilinmeyen sağlayıcılar |

Kategoriler incelemeleri düzenlemeye yardımcı olur; belirli bir etkinliğin kanıtı değildir. Örneğin,
Amcache ve ShimCache girdileri tek başına yürütmeyi kanıtlamaz. SRUM kaynak kullanımını kaydeder; bir
programın çalıştığına dair sonuç çıkarmadan önce artefakt kılavuzuna başvurun.

CSV, JSON ve JSONL aynı kategorileri kullanır. Ayrıştırıcı işi başına bir `<artifact>-logs.txt`
dosyası, işin tam komutunu ve iletilerini içerir; örneğin `HOST1/FileSystem/MFT-logs.txt` ve
`HOST1/ProcessExecution/Prefetch-logs.txt`. JSON ve JSONL aynı günlük dosya adlarını kullanır.
Amcache ve Jump Lists'in her birinin, önekli tablolarının yanında ortak bir günlüğü vardır. SRUM
sağlayıcı tabloları doğrudan `NetworkActivity`, `ProcessExecution` ve `SystemInformation` içine
yerleştirilir ve ortak bir `SystemInformation/SRUM-logs.txt` dosyası bulunur. Hiçbir `logs/` alt
dizini oluşturulmaz.

Varsayılan CSV dosya adları şunlardır: `Registry-SAM.csv`, `LNK.csv`, `RecycleBin.csv`, `RdpCache.csv`, `Registry-RecentDocs.csv`, `Registry-ShimCache.csv`, `LogFile.csv`,
`I30.csv`, `MFT.csv`, `UsnJournal.csv`, `Boot.csv`, `SecureSDS.csv`, `Registry-Networks.csv`, `Registry-Persistence.csv`, `Registry-Services.csv`, `Registry-TaskCache.csv`, `Registry-BCD.csv`,
`PersistenceHunter.csv`,
`PCA.csv`,
`CLRUsageLogs.csv`,
`BitsJobs.csv`,
`CryptnetUrlCache.csv`,
`FirewallLogs.csv`,
`NotepadTabs.csv`,
`WebAccessLogs-Requests.csv`, `WebAccessLogs-SigmaAlerts.csv`,
`NTDS.csv`,
`PowerShellHistory.csv`, `PowerShellTranscripts.csv`,
`ShellHistory.csv`,
`ScheduledTasks.csv`, `WMIRepository.csv`,
`Registry-LsaSecrets.csv`,
`DPAPI.csv`,
`GroupPolicy.csv`, `Registry-GroupPolicy.csv`,
`PrefetchTimeline.csv`, `Prefetch.csv`, `Registry-UserAssist.csv`, `Registry-AppCompat.csv`, `Registry-Office.csv`, `Registry-FeatureUsage.csv`, `Registry-AppHistory.csv`, `Registry-MRU.csv`, `Registry-SystemInfo.csv`, `Registry-RemoteAccess.csv`, `RemoteAccessLogs.csv`, `Registry-OpenSaveMRU.csv`, `Registry-InstalledPrograms.csv`, `Registry-BAM.csv`, `Registry-MuiCache.csv`, `Registry-ShellBags.csv`, `Registry-USB.csv`, `Registry-SecuritySettings.csv`, `Registry-AuditPolicy.csv`, `Registry-Dump.csv`,
`DefenderHistory.csv`, `DefenderLogs.csv`, `DefenderQuarantine.csv`, `Thumbcache.csv`, `WindowsSearch.csv`, `ActivitiesCache.csv`, `Notifications.csv`, `CapabilityAccess.csv` ve `EventTranscript.csv`. Kayıt defterinden türetilen tablolar `Registry-` önekini kullanır; buna
`Registry-ShimCache.csv`, `Registry-UserAssist.csv`, `Registry-BAM.csv` ve `Registry-SystemInfo.csv`
dahildir. Genel kovan anahtarları ve değerleri `Registry-Dump.csv` içindedir. Amcache tabloları
`FileExistence/Registry-Amcache-Devices.csv`, `Registry-Amcache-Files.csv`
ve `Registry-Amcache-Summary.csv` dosyalarıdır. Jump Lists,
`FileAndFolderOpening/JumpLists-AutomaticDestinations.csv` ve
`JumpLists-CustomDestinations.csv` dosyalarını kullanır. Amcache veya Jump Lists alt dizini yoktur.
SRUM tabloları, kategorilerinin hemen altında `SRUM-` dosya adlarını kullanır; örneğin
`NetworkActivity/SRUM-NetworkConnections.csv`.
IIS istekleri `NetworkActivity/IIS-Requests.csv` içindedir ve yanında `IIS-logs.txt` bulunur. `--sigma` veya
`--sigma-rules` ile kural eşleşmeleri `IIS-SigmaAlerts.csv` içine yazılır; bkz.
[IIS W3C ve HTTPERR günlükleri](execution.md#parse-file-iis).
Kullanıcı Erişim Günlüğü tabloları `LateralMovement` içindedir; her tablo için bir dosya vardır, örneğin
`UAL-Clients.csv` ve `UAL-SystemIdentity.csv`, bunlarla birlikte `UAL-logs.txt` bulunur; bkz.
[Kullanıcı Erişim Günlüğü (UAL)](../artifacts/ual.md#automatic-parsing).
Grup İlkesi tabloları `LateralMovement` içindedir; her tablo için bir dosya vardır, örneğin `GPO-GPOs.csv` ve
`GPO-Affected.csv`, bunlarla birlikte `GPO-logs.txt` bulunur; bkz.
[Grup İlkesi Analizi](gpo-analysis.md#in-auto-parse-and-super-timeline).
Active Directory hesapları, Grup İlkesi tablolarının yanında `LateralMovement/NTDS.csv` içindedir ve bunlarla
birlikte `NTDS-logs.txt` bulunur; bkz. [Active Directory Hesapları](../artifacts/ntds.md#automatic-parsing).
DPAPI kayıtları `Accounts/DPAPI.csv` içindedir ve bunlarla birlikte `DPAPI-logs.txt` bulunur. Kayıtlar meta
verileri ve bilgisayarın kendi `DPAPI_SYSTEM` değerinin açtıklarını yalnızca sır uzunluklarıyla içerir; bkz.
[DPAPI Kimlik Bilgileri ve Anahtarları](../artifacts/dpapi.md#automatic-parsing).
RDP bitmap önbelleği kayıtları `LateralMovement/RdpCache.csv` içindedir; her önbellek dosyasının kolajı
`LateralMovement/RdpCache/<user>/<cache file>/` içindedir ve `--extract-rdp-tiles` verildiğinde tüm karolar da
yanında bulunur; bkz. [RDP Bitmap Önbelleği](../artifacts/rdp-cache.md#automatic-parsing).
Web tarayıcısı tabloları `BrowserActivity` içindedir: `Browser-History.csv`, `Browser-Downloads.csv`,
`Browser-Cookies.csv` ve `Browser-FormHistory.csv`, bunlarla birlikte `Browser-logs.txt` bulunur; bkz.
[Web Tarayıcıları](../artifacts/browser.md#automatic-parsing). Internet Explorer'ın ve eski Edge'in
WebCache tabloları da oradadır: `WebCache-History.csv`, `WebCache-Downloads.csv`,
`WebCache-Cookies.csv`, `WebCache-Entries.csv` ve `WebCache-Containers.csv`, bunlarla birlikte
`WebCache-logs.txt` bulunur; bkz. [Internet Explorer ve Eski Edge](../artifacts/webcache.md#automatic-parsing).
Outlook tabloları `Communication` içindedir: `Outlook-Files.csv`, `Outlook-Folders.csv`,
`Outlook-Items.csv`, `Outlook-Recipients.csv`, `Outlook-Attachments.csv`, `Outlook-Contacts.csv`,
`Outlook-Calendar.csv` ve `Outlook-Tasks.csv`, bunlarla birlikte `Outlook-logs.txt` bulunur; bkz.
[Outlook](../artifacts/outlook.md#automatic-parsing). Windows bildirimleri `Communication/Notifications.csv`
içindedir, bununla birlikte `Notifications-logs.txt` bulunur; bkz.
[Windows Bildirimleri](../artifacts/notifications.md#timeline-behavior).
[SRUM yerleşiminin tam tablosuna](../artifacts/srum.md#categorized-auto-parse-output) bakın.

Günlükler, büyük harfle başlayan artefakt adıyla eşleşir; örneğin `Registry-SAM-logs.txt`,
`PrefetchTimeline-logs.txt` ve `Registry-UserAssist-logs.txt`. JSON/JSONL dosyaları aynı gövde
adlarını kullanır; örneğin `MFT.jsonl`; sorgular için kaydın `Artifact` tanımlayıcısı `mft`
değeridir. Çok tablolu çıktıların tablolarının yanında `Registry-Amcache-logs.txt` veya
`JumpLists-logs.txt` bulunur. Ortak SRUM günlüğü `SystemInformation` içindedir.


`manifest.json`; keşfedilen özgün `Hostname` değerini, benzersiz çıktı/kayıt `Comp` kimliğini, ana
bilgisayar adının kökenini, kanıt yollarını, artefakt `Category` değerini, komut satırlarını, süreyi,
çıkış kodunu, sonuç yolunu, günlük yolunu, istenen JSONL zaman çizelgesini ve herhangi bir dışa
aktarma hatasını, Defender çıkarmanın istenip istenmediğini
ve her görevin
başarılı olup olmadığını, kısmi sonuç verip vermediğini, atlanıp atlanmadığını veya başarısız olup olmadığını kaydeder. Kirli ESE
veritabanlarını okuyan bir görev bunları `EseLogReplay` alanında, yeniden oynatılan işlem günlükleriyle veya
bunların neden yeniden oynatılmadığıyla birlikte listeler.

Auto-parse hiçbir mutlak yol yazmaz; böylece sonuçlar, kanıtların, sonuçların veya Juntei'nin analiz
sisteminde nerede olduğu gösterilmeden paylaşılabilir:

- Kanıt yolları kanıt dizinine göredir. Terminal her bilgisayarı kanıt içindeki diziniyle listeler
  (`HOST1: ./HOST1_F`); ayrıştırıcılar kanıt dizininde çalışır ve onlara bu tür yollar verilir.
  Sonuçların kaynak yolu sütunları (`SourceFile`, `SourcePath`, …), günlükler ve bildirim
  dosyalarındaki `EvidenceRoot` ve `WindowsDirectories`, her dosyanın kanıt içinde nerede olduğunu
  gösterir (`./HOST1_F/C/Windows/Prefetch/CMD.EXE-6D6290C5.pf`).
- Bildirim dosyalarındaki ve günlüklerdeki sonuç yolları (`Output`, `OutputFiles`, `Log`,
  `JSON-Timeline`, `Command` içindeki çıktı yolları) ve Defender'ın `ExtractedFile` değeri çıktı
  dizinine göredir (`./HOST1/ProcessExecution/Prefetch.csv`, yanındaki bir zaman çizelgesi için
  `../siem.jsonl`). `Command`, programın adıyla (`juntei`) başlar; kanıt yolları kanıt dizinine,
  çıktı yolları ise çıktı dizinine göredir.
- `EvidenceDirectory` ve `OutputDirectory`, iki dizinin adlarıdır. `ManifestVersion` 2, sonuç
  yollarını çıktı dizinine göre kaydeden bildirim dosyalarını işaretler; önceki bildirim
  dosyalarında `ManifestVersion` yoktur ve yolları `-o` seçeneğine verildiği şekilde kaydeder. Bir
  `-C` yeniden çalıştırması her ikisini de okur.
- Terminal, bir çıktı veya zaman çizelgesi yolunu göreli olduğunda verildiği gibi, mutlak olduğunda
  ise geçerli dizine göre (`../results/`) gösterir.

Paralel işlem sayısından sonra terminal, bulunan Windows sistemlerinin dosyalarının toplam boyutunu
gösterir (`Total filesize: 26.1 MiB`).

İlerleme iletisi, etkin bilgisayarı ve artefaktı ve ardından yaklaşık bir girdi boyutunu gösterir;
örneğin `HOST1 / prefetch (~2.0 MiB)`. Bir dosya grubu toplam boyutunu kullanır; her MFT, LogFile veya
USN Journal görevi kendi girdi boyutunu gösterir. Tahminler, yardımcı işlem günlüklerini ve
zenginleştirme dosyalarını içermez ve ayrıştırılmış çıktının boyutunu öngörmez.

`manifest.csv`, aynı görev dizinini, ayrıştırıcı görevi başına bir satır içeren, elektronik tabloya
uygun bir tablo olarak sunar. `Comp`, özgün `Hostname`, `FQDN`, `HostnameSource`, `EvidenceRoot`,
`Artifact`, `Category`, `OutputType`, `Purpose`, `Status`, `DurationMs`, `ExitCode`, `Output`, `OutputFiles`, `Log`,
`Error` ve `Command` alanlarını içerir. `Purpose`, kategorilere ayrılmış sonuçlar için `artifact`, CSV
ile birlikte kullanılan ek yerel JSONL geçişi için ise `json_timeline` değeridir. `OutputType`,
ayrıştırıcının gerçek çıktı biçimidir. `Command`, boşlukları ve tırnaklamayı koruyan, yürütülebilir
dosya ve bağımsız değişkenlerinden oluşan bir JSON dizisidir. SRUM için `Output` bilgisayar dizinidir,
`OutputFiles` sağlayıcı çıktılarının tam yollarını içeren bir JSON dizisidir ve `Category` ortak
günlük konumunu (`SystemInformation`) belirtir. Dosyalar tek tek kategorilere ayrılır; `OutputFiles`
JSON bildirim dosyasında da bulunur.

İnceleme gerektiren görevleri bulmak için `Status` alanını `skipped` veya `failed` olarak
filtreleyin; atlanan bir görevin `Error` değeri boş olabilir ve açıklama `Log` dosyasında yer alır.

`partial` işaretli WMI görevlerini de inceleyin. Bazı veriler çözülemezse veya eski bir nesil gerekirse `auto-parse` okunabilen satırları korur, istenirse birleşik JSONL çıktısına da ekler ve 1 koduyla sonlanır. Aynı neslin başka bir kopyasından tam kurtarma yapılırsa yalnızca uyarı verir.

Terminal özeti, her iki bildirim dosyası, ayrıştırıcı günlükleri ve çıkarılan dosyalar dahil olmak
üzere, çıktı dizininin altında şu anda bulunan normal dosyaların toplam sayısını ve boyutunu içerir.
Sembolik bağlantılar izlenmez. Boyutlar, `Total filesize` ile aynı biçimlendirici kullanılarak
`KiB`, `MiB` ve `GiB` gibi birimlerle otomatik olarak ölçeklenir:

```text
Results saved: output/ ( 125 files / 40.5 MiB )
```

Birden çok kaynak veritabanı toplandığında Amcache ve SRUM tabloları `-Source1`, `-Source2` vb.
kullanır. Ortak ayrıştırıcı günlüğü özgün yollardan nihai yollara eşlemeyi kaydeder ve JSON/JSONL
kayıtları kaynak kökenini korur. CSV Amcache/Jump Lists görevleri, tam tablo yollarını bildirim
dosyasının `OutputFiles` alanında listeler; `Output` değerleri inceleme kategorisi dizinidir. JSON ve
JSONL Amcache ve Jump Lists dışa aktarımları zaten `Registry-Amcache.json[l]` ve
`JumpLists.json[l]` adlı tek dosyalardır. Birleştirilmiş `-j` zaman çizelgesi aynı kayıt içeriklerini
ve `Artifact` değerlerini korur. `--clobber`, önceki adlar dahil kaydedilmiş çıktıları temizlemek için
bir önceki bildirim dosyasını kullanır ve ilgisiz kategori dosyalarını korur. Normal tek birimli bir
koleksiyon, `$MFT` ve USN Journal kayıtlarını doğrudan
`FileSystem/MFT.csv` ve `FileSystem/UsnJournal.csv` dosyalarına yazar. Toplanan ek birimler,
`FileSystem/MFT-2.csv` ve `FileSystem/MFT-2-logs.txt` gibi numaralandırılmış kardeş dosyalar kullanır.

## Kumade gölge kopyaları { #kumade-shadow-copies }

Kumade dışa aktarımının tamamını `-d` ile belirtin. `Plan.json` veya `Manifest.jsonl` dosyasını
birim klasörleriyle birlikte tutun. Anlık görüntü oluşturmak veya bağlamak gerekmez. Eski `C/VSS1_…`
düzeninde güncel dosyaları ayırmak için çıktı dizininde geçici kopya alanı gerekir.

Her kaynağın envanteri ayrıdır. `SourceVolume` ve `KumadeSourceID` birimi ve kaynak klasörünü
belirtir. `SourceKind` doğrudan toplamayı (`Live`), toplama sırasında oluşturulan anlık görüntüyü
(`CollectorSnapshot`) ve önceki görüntüleri (`Historical`) ayırt eder. Biliniyorsa kimlik ve
oluşturulma zamanı `ShadowCopyID` ve `ShadowCopyCreatedUTC` alanlarında yer alır.

Yalnızca eski kopyada bulunan EVTX kayıtları ile kayıt defteri anahtarlarını, eksik veya değişmiş
değerleri görmek için geçmiş kaynak klasöründeki `SystemInformation/ShadowCopyFindings.csv`
dosyasını açın. `ComparisonUnavailable` karşılaştırılamayan öğeleri gösterir. Saklama süresi, günlük
dönüşümü ve toplama kapsamı da fark yaratabilir. Olay veya son anahtar yazma zamanı, verinin ne
zaman kaybolduğunu kanıtlamaz.

## JSON ve SIEM içe aktarımı { #json-and-siem-ingestion }

Her JSON veya JSONL kaydı iki üst düzey alan alır:

- `Comp`: kaynak sistem.
- `Artifact`: kaydı üreten Juntei ayrıştırıcısı; örneğin `mft` veya `prefetch-timeline`.

`-j, --json-timeline <FILE>`, tek tek sonuçların biçiminden bağımsız olarak ek bir JSONL dosyası
oluşturur. Kategorilere ayrılmış tüm çıktılar ve günlükleri korunur:

```bash
# Default CSV tables plus a SIEM timeline
juntei auto-parse -d evidence -o parsed -j parsed/timeline.jsonl

# Pretty JSON results plus a SIEM timeline
juntei auto-parse -d evidence -o parsed-json -t json -j parsed-json/timeline.jsonl

# Individual JSONL results plus a consolidated JSONL timeline
juntei auto-parse -d evidence -o parsed-jsonl -t jsonl -j parsed-jsonl/timeline.jsonl
```

Dosya adı verildiği gibi kullanılır; göreli yollar geçerli çalışma dizinine göredir. Dosya çıktı
kökünde, ayrılmamış başka bir çıktı alt dizininde veya çıktı dizininin dışında olabilir. Kanıtlar,
bildirim dosyaları, bilgisayar başına sonuçlar/günlükler ve geçici ayrıştırıcı dizinleri hedef olarak
kullanılamaz. Var olan bir dosya `-C` gerektirir; başarısız bir dışa aktarma onu olduğu gibi bırakır.

**CSV modunda** Juntei ek bir yerel JSONL geçişi gerçekleştirir; böylece SIEM dosyası sayısal ve boole
türlerini, iç içe verileri, ham alanları ve CSV tablolarının atlayabileceği meta verileri korur. Ek
işler aynı `-T` eşzamanlılık sınırını paylaşır, karantina içeriklerini yeniden çıkarmaz ve ayrı
`*-json-timeline-logs.txt` yan günlüklerine sahiptir. Her iki bildirim dosyası da amaçlarını ve çıktı
biçimlerini ayırt eder. Geçici JSONL dosyaları başarılı bir çalışmadan sonra kaldırılır; bir
ayrıştırıcı veya dışa aktarma başarısız olursa korunur. Ek işlem süresini ve geçici disk alanını
hesaba katın.

**JSON modunda** Juntei, kanıtı yeniden ayrıştırmadan mevcut sonuçları sıkıştırılmış JSONL'ye akış
olarak aktarır. Amcache raporları, yerel JSONL ile aynı tek tek özet, dosya ve aygıt kayıtlarına
genişletilir. **JSONL modunda** mevcut açıklamalı kayıtlar doğrudan birleştirilir. Tüm modlar aynı SIEM
kayıt yapısını kullanır. Veri kümesi yerel zaman damgalarını ve artefakt alanlarını korur; ortak bir olay
zaman damgası uydurmaz veya farklı türdeki artefaktları genel olarak sıralamaz.

`Findings` tablosu yalnızca eski bir raporda mevcutsa korunur; yeni ayrıştırıcı çıktısı bu tabloyu oluşturmaz.

```bash
jq -c 'select(.Comp == "HOST1" and .Artifact == "prefetch")' parsed/timeline.jsonl
jq -r 'select(.Artifact == "mft") | .FullPath? // empty' parsed/timeline.jsonl
```

`manifest.json`, istenen `JSON-Timeline` yolunu ve varsa `JSON-TimelineError` değerini kaydeder. Görev
kayıtları ve `manifest.csv` yine korunan artefakt çıktılarını gösterir. Başarılı, yalnızca zaman
çizelgesi amaçlı CSV işleri, silinmiş geçici dosyalar yerine nihai JSONL dosyasına başvurur. Herhangi
bir ayrıştırıcı başarısız olursa çalışma başarısızlıkla sonlanır ve zaman çizelgesi yalnızca başarılı
sonuçları içerir; onu eksiksiz kabul etmeden önce bildirim dosyalarını ve kategori günlüklerini
inceleyin. Dosya sayısı/boyutu özeti çıktı dizini içindeki dosyaları kapsar; harici bir zaman
çizelgesi ayrıca `JSONL timeline: <FILE>` olarak raporlanır.

## Performans { #performance }

Ayrıştırıcı işleri ayrı işlemlerdir; bu nedenle CPU yoğun artefaktlar aynı anda çalışabilir ve bir
ayrıştırıcıdaki hasar tüm çalışmayı sonlandıramaz. Varsayılan olarak Juntei mantıksal CPU sayısını
kullanır. Kanıt yavaş bir diskte olduğunda veya sistemin belleği az olduğunda eşzamanlılığı sınırlayın:

```bash
juntei auto-parse -d evidence -o parsed -T 4
```

## Kullanım { #usage }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei auto-parse -d <EVIDENCE> -o <OUTPUT> [OPTIONS]

Web Server Sigma:
      --sigma               Scan IIS, Apache, Nginx and Tomcat requests with the bundled webserver Sigma rules
      --sigma-rules <PATH>  Also load webserver rules from a YAML file or directory (enables the scan)

Input:
  -d, --directory <EVIDENCE>       Evidence directory containing one or more collected Windows systems
      --max-depth <DEPTH>          Maximum directory depth at which to discover a Windows directory [default: 10]
      --vhdx                       Parse VHDX images natively on Linux, macOS and Windows (read-only; temporary disk space required)
      --e01                        Parse E01/Ex01 images natively (split images from their first segment; temporary disk space required)
      --temp-dir <DIR>             Directory for private image staging (default: output filesystem)
      --image-layout <LAYOUT>      Source layout for native directory indexes (auto detects Windows at the volume root) [default: auto] [possible values: auto, disk, collection]
      --map-drive <LETTER=VOLUME>  Assign a drive letter in one image, e.g. D=Volume-3 (repeatable)
      --no-log-replay              Read ESE databases without replaying transaction logs

Output:
  -o, --output <DIR>                  New directory in which to create per-computer results
  -t, --output-type <TYPE>            Output type: csv (default), json, or jsonl [default: csv]
  -j, --json-timeline <FILE>          Create a single JSONL timeline to import into a SIEM
  -Z, --timezone <OFFSET>             Display parsed timestamps using a fixed UTC offset (UTC by default) [default: +00:00]
  -C, --clobber                       Overwrite outputs in an existing directory (never deletes unrelated files)
  -x, --extract-defender-quarantined  Extract Defender-quarantined files
      --extract-rdp-tiles             Save each RDP bitmap cache tile as a BMP image too, not only the collages

Performance:
  -T, --threads <N>  Parser processes to run at once (default: logical CPU count)

Parsing:
      --code-page <NUMBER>  Windows code page for ANSI strings in LNK files, Jump Lists, ShellBags and OpenSaveMRU [default: 1252]
      --mft-slack           Recover the file names left in the slack of $MFT records

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

Mümkün olduğunda yeni bir çıktı dizini kullanın. `-C`, yalnızca bu çalışma için üretilen tam hedefleri
kaldırır veya üzerine yazar; böylece artık bulunmayan bir artefakt güncelliğini yitirmiş bir sonuç
bırakamaz. İlgisiz dosyaları veya çıktı ağacının tamamını silmez. Ayrıca ayrıştırmadan önce, yeni
çalışma `-x` veya `--extract-rdp-tiles` kullansın ya da kullanmasın, her bilgisayarın
`SecurityProducts/DefenderQuarantined/` ve `LateralMovement/RdpCache/` dizinlerini ve önceki düz düzenden kalan
ayrılmış `defender-quarantined/` dizinini kaldırır.

Eski düz bir düzenden geçerken yeni bir çıktı dizini kullanın. Önceki CSV/JSON dosyaları otomatik olarak
taşınmaz veya silinmez.

!!! danger "Çıkarılan Defender içeriğini kötü amaçlı yazılım olarak ele alın"
    `-x, --extract-defender-quarantined`, karantinaya alınmış içeriği her bilgisayarın
    `SecurityProducts/DefenderQuarantined/` dizini altında diske yazar. Kurtarılan ikili akışlar
    `.quarantined` ile biter ve Juntei yürütme iznini kaldırır. Her ikili güvenlik tanımlayıcısı için
    ayrıca sahiplik, izinler ve SDDL içeren okunabilir bir `.security_descriptor.txt` raporu
    oluşturulur. Kurtarılan yükleri asla çalıştırmayın. Yalıtılmış bir analiz sistemi kullanın ve
    virüsten koruma veya EDR yazılımının kurtarılan içerik için uyarı vermesini veya onu kaldırmasını
    bekleyin.

Rapor alanları ve adli bilişim açısından sınırlamaları için
[kurtarılan güvenlik tanımlayıcısını okuma](../artifacts/defender-quarantine.md#reading-the-recovered-security-descriptor)
bölümüne bakın.

Auto-parse, kullanıcıların uzak bağlantılarını da (RDP, PuTTY, WinSCP ve eşlenmiş sürücüler) okur.

## Kronolojik birleşik zaman çizelgesi oluşturma { #build-a-chronological-super-timeline }

Ayrıştırmadan sonra [`super-timeline`](super-timeline.md) ile kayıtlı zamanları etiketli olaylara dönüştürün. Bilgisayarlar ve artefaktlar arasında sıralamak için `--sort` ekleyin:

```bash
juntei super-timeline -d output/ -o SuperTimeline.csv --sort
```

`-j, --json-timeline` dışa aktarımı, şemaları koruyan yerel kayıtların birleşik JSONL dosyasıdır; zamanları genişletmez veya sıralamaz. Kanıt incelemesi için bunu ve ayrı ayrıştırıcı çıktılarını saklayın.

## PowerShell geçmişi { #powershell-history }

Doğrudan bir `PSReadLine` klasöründeki `<Host>_history.txt` dosyaları özyinelemeli olarak keşfedilir ve VHDX/E01 hazırlığı sırasında kopyalanır. Klasör dışındaki aynı son ekli dosyalar hariç tutulur; özel konumdaki veya yeniden adlandırılmış kopyaları açıkça `parse-file powershell-history -f <FILE>` ile ayrıştırın.

Sonuçlar, olağan manifest ve ayrıştırıcı günlük kayıtlarıyla birlikte `ShellHistory/PowerShellHistory.csv` (veya seçilen biçime göre `.json`/`.jsonl`) olarak kaydedilir. `FileLastWriteTime`, özgün imaj meta verileri dahil kaynak dosyanın değiştirme zamanıdır, asla komut yürütme zamanı değildir. `auto-parse -Z`, diğer çıktı zamanlarıyla birlikte bunun görüntüleme farkını değiştirir; bağımsız ayrıştırıcıda `-Z` seçeneği yoktur. Birleştirilmiş `-j` zaman çizelgesi geçmiş satırlarını içerir. Bu satırların zamanı olmadığından `super-timeline` bunlardan olay oluşturmaz ve bunları zamanı olmayan kayıtlar olarak sayar. Bkz. [PowerShell geçmişi](../artifacts/powershell-history.md).

## PowerShell transkriptleri { #powershell-transcripts }

`PowerShell_transcript.*.txt` adlı dosyalar herhangi bir klasörde bulunur ve VHDX/E01 hazırlığı sırasında kopyalanır. Sonuçlar `ShellHistory/PowerShellTranscripts.csv` (veya seçilen biçime göre `.json`/`.jsonl`) olarak kaydedilir. Zamanlar bilgisayarın ofsetsiz yerel saatidir; bu nedenle `-Z` onları yazıldığı gibi bırakır ve `super-timeline` onları yerleştirmek için `--assume-offset` gerektirir. Başlangıç zamanı olmayan komutlar yalnızca ayrıştırılmış sonuçlarda kalır. Bkz. [PowerShell transkriptleri](../artifacts/powershell-transcripts.md).

## Unix kabuğu ve REPL geçmişleri { #unix-shell-and-repl-histories }

`.bash_history`, `.sh_history`, `.zsh_history`, `.zhistory`, `.local\share\fish\fish_history`, `.python_history` ve `.node_repl_history` dosyaları kullanıcı, hizmet ve sistem profillerinde ve WSL dağıtımlarının ev klasörlerinde (`rootfs\home\<user>` ve `rootfs\root` ile ilk WSL sürümündeki `lxss\home\<user>` ve `lxss\root`) bulunur ve VHDX/E01 hazırlığı sırasında kopyalanır. Başka klasörlerdeki aynı adlı dosyalar dışarıda bırakılır. Sonuçlar `ShellHistory/ShellHistory.csv` (veya seçilen biçime göre `.json`/`.jsonl`) olarak kaydedilir. Zamanlar UTC'dir; bu nedenle `-Z` onları belirtilen ofsette gösterir ve `super-timeline` zamanı olan her girdiden bir olay oluşturur. Girdilerin çoğunun zamanı yoktur ve bunlar yalnızca ayrıştırılmış sonuçlarda kalır. Bkz. [Unix kabuğu ve REPL geçmişi](../artifacts/shell-history.md).

## Not Defteri sekmeleri { #notepad-tabs }

`TabState` ve `WindowState` klasörlerindeki, adı bir GUID olan dosyalar (`<GUID>.bin`, `<GUID>.0.bin` ve `<GUID>.1.bin`) herhangi bir profilde bulunur ve VHDX/E01 hazırlığı sırasında kopyalanır. Başka klasörlerdeki aynı adlı dosyalar dışarıda bırakılır. Sonuçlar `FileAndFolderOpening/NotepadTabs.csv` (veya seçilen biçime göre `.json`/`.jsonl`) olarak kaydedilir. Saklanan dosya zamanları UTC'dir; bu nedenle `-Z` onları belirtilen ofsette gösterir ve `super-timeline` her sekmenin saklanan dosya zamanından bir olay oluşturur. Bkz. [Not Defteri Sekmeleri](../artifacts/notepad-tabs.md).

## Küçük resim önbellekleri { #thumbnail-caches }

`thumbcache_idx.db` dahil `thumbcache_*.db` dosyaları herhangi bir klasörde bulunur ve VHDX/E01 hazırlığı sırasında kopyalanır. Sonuçlar, önbelleğe alınan her küçük resim için bir satır olmak üzere `FileExistence/Thumbcache.csv` (veya seçilen biçime göre `.json`/`.jsonl`) olarak kaydedilir. Görüntüler kaydedilmez; bunlar için toplanan `Explorer` klasörlerinde `parse-file thumbcache --extract <DIR>` komutunu çalıştırın. Yalnızca Windows Vista'nın indeksinde zaman vardır, o da kaynak dosyaların son değiştirilme zamanlarıdır: `-Z` bunları belirtilen ofsette gösterir ve `super-timeline` her birinden bir olay oluşturur. Bkz. [Küçük Resim Önbelleği](../artifacts/thumbcache.md).
