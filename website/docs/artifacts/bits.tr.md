# BITS İşleri { #bits-jobs }

## Kuyruğun kaydettikleri { #what-the-queue-records }

Arka Plan Akıllı Aktarım Hizmeti (BITS), programlar adına dosyaları arka planda indirir ve karşıya yükler:
Windows Update, Microsoft Edge, Defender ve diğer pek çok program bu hizmeti kullanır; `bitsadmin` ve
PowerShell'in `Start-BitsTransfer` komutu da öyle. Her aktarım, bir veya daha fazla **dosya** içeren bir
**iştir** (job). BITS kuyruğunu bir ESE veritabanında, `qmgr.db` dosyasında tutar: `Jobs` tablosunda her iş
için bir satır, `Files` tablosunda her dosya için bir satır bulunur; her satır bir GUID ve ikili bir kayıttan
oluşur.

Bir iş şunları tutar: adı, açıklaması, türü (indirme, karşıya yükleme veya yanıtlı karşıya yükleme), durumu,
önceliği, sahibinin SID'si, işi oluşturan program, iş bittiğinde veya başarısız olduğunda BITS'in sahip
olarak çalıştırdığı isteğe bağlı bir bildirim komut satırı, proxy ayarları, hatalar, yeniden deneme ayarları ve
üç zaman: işin oluşturulduğu, en son değiştirildiği ve aktarımının bittiği zaman. Bir dosya ise URL'sini,
yerel yolunu, geçici dosya adını, boyutlarını, bayt aralıklarını ve dosyanın kaynaktaki zamanını tutar.

Saldırganlar BITS'i araç indirmek ve bir programı daha sonra yeniden çalıştırmak için kullanır: bildirim komut
satırı iş her tamamlandığında veya başarısız olduğunda çalışır ve bir iş günlerce bekleyebilir (MITRE ATT&CK
[T1197](https://attack.mitre.org/techniques/T1197/)).

<span class="evidence-strength">En iyi sonuç:</span> sahip olarak çalışan bir program, dosyanın aktarımını
oluşturma zamanında kuyruğa almıştır ve BITS son kaydetme anında gösterilen durum, boyutlar ve hatayı tutuyordu. Güncel bir
işteki bildirim komut satırı, iş sona erdiğinde çalışacaktır. Kuyruk, bildirim programının çalışıp çalışmadığını
kaydetmez.

## Konum ve toplama { #location-and-collection }

```text
C:\ProgramData\Microsoft\Network\Downloader\qmgr.db
C:\ProgramData\Microsoft\Network\Downloader\edb.log, edb00001.log, ..., edb.chk, edbres*.jrs
```

`Downloader` klasörünün tamamını toplayın. BITS veritabanını açık tutar; bu nedenle çalışan bir bilgisayardan
alınan kopya genellikle kirlidir: en yeni değişiklikleri yalnızca yanındaki işlem günlüklerinde (`edb*.log`) ve
denetim noktası dosyasında (`edb.chk`) bulunur. `parse-ese bits`, her `parse-ese` komutu gibi bunları bellekte
yeniden oynatır; bkz. [ESE Günlüklerinin Yeniden Oynatılması](../commands/ese-recover.md). Dizin girdisi ve
`auto-parse` her `qmgr.db` dosyasını bulur; girdi bir disk imajı olduğunda günlükler de veritabanıyla birlikte
kopyalanır.

Windows Vista ile 8.1 (ve Server 2008 ile 2012 R2) kuyruğu başka bir biçimde, `qmgr0.dat` ve `qmgr1.dat`
dosyalarında tutuyordu. `parse-ese bits` bunları henüz okumaz: dizin taraması bu dosyaları okunmadı olarak
listeler ve devam eder.

## Analist için uyarılar { #analyst-cautions }

- **Biten işler kuyruktan çıkar.** Bir iş, onu oluşturan program işi tamamladığında veya iptal ettiğinde
  kaldırılır; bu nedenle güncel işler hâlâ bekleyen, başarısız olan, askıya alınmış ya da aktarılmış ama henüz
  onaylanmamış işlerdir. İşlerin eski sürümleri ve kaldırılmış işlerin kayıtları veritabanı dosyasında
  kalabilir: Juntei bunları oyma (carving) ile kurtarır ve `Carved` kayıtları olarak yazar.
- **Durum, son kaydetme anındaki durumdur.** BITS bir işi, her özellik değişikliğinde değil, durumu değiştiğinde
  yazar: yeni bir açıklama daha sonraki bir kaydetmeye kadar eksik olabilir. Testlerde geçici hata durumundaki bir iş
  `Queued` olarak kaydedildi; bu nedenle geçici hata durumu hiç görünmeyebilir.
- **İşlerin çoğu meşrudur.** Windows Update, Edge ve diğer güncelleyiciler BITS'i her gün kullanır. Bildirim
  komut satırlarına, `bitsadmin.exe` veya `powershell.exe` tarafından oluşturulan işlere, IP adreslerine ya da
  tanımadığınız ana bilgisayarlara giden URL'lere ve kullanıcı, `Temp` veya `ProgramData` klasörlerindeki yerel
  yollara bakın.
- **Sahip bir SID'dir.** Juntei, iyi bilinen hesapların (SYSTEM, LOCAL SERVICE, NETWORK SERVICE) adını `User`
  alanına yazar. Diğer SID'leri SAM'de, `ProfileList` anahtarında veya Active Directory'de arayın. Bildirim komut
  satırı sahip olarak çalışır.
- **Oluşturan, ilk programdır.** `CreatorProgram` işi oluşturan programdır; işi daha sonra değiştiren bir program
  kaydedilmez.
- **Oyulmuş bir kayıt işin kendisi değil, bir sürümüdür.** Oyulmuş bir iş, o sürümün alanlarını ve zamanlarını
  gösterir ve o andaki dosyalarının GUID'lerini listeler. Juntei onu hiçbir zaman GUID üzerinden dosyalarla
  birleştirmez: `FileID` değerlerini elle eşleştirin ve aynı `JobID` değerine sahip güncel işle karşılaştırın.
- **Boş alan başka programların kayıtlarını da tutar.** Eski Edge güncellemeleri gibi bir işe bağlı olmayan
  oyulmuş dosya kayıtları yaygındır. Bunlar bir dosyanın aktarıldığını söyler, ne zaman aktarıldığını söylemez.
- **Özel üst bilgiler şifrelidir.** BITS, bir işin özel HTTP üst bilgilerini DPAPI ile korur; `CustomHeaders`
  yalnızca işin bunlara sahip olup olmadığını söyler.
- **Kaynak zamanı sunucuya aittir.** `SourceFileTime`, indirilen bir dosya için sunucunun bildirdiği zamandır;
  karşıya yüklemede ise yerel dosyanın son yazma zamanıdır. Bu bilgisayardaki etkinliği göstermez.
- **Zamanlar UTC'dir.** Tüm zamanlar UTC olarak yazılmış FILETIME değerleridir.
- **Windows 11'de test edilmiştir.** Kayıt düzeni belgelenmemiştir. Düzen Windows 11'de (derleme 26300)
  çıkarılmış ve doğrulanmıştır. Başka bir sürümde farklı düzenlenmiş bir alan o kaydın okunmasını durdurur; kayıt
  okunanları korur ve okumanın nerede durduğunu `Problems` alanında belirtir.

## Juntei ile ayrıştırma { #parse-with-juntei }

```text
Usage: juntei parse-ese bits <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find qmgr.db files
  -f, --file <FILE>      Parse one qmgr.db
      --no-log-replay    Read a dirty qmgr.db as it is

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json, or jsonl
  -C, --clobber             Overwrite an existing output
```

```bash
juntei parse-ese bits -d evidence/ -o bits.csv
juntei parse-ese bits -f qmgr.db -t jsonl | jq 'select(.NotifyCommandLine != null)'
juntei parse-ese bits -f qmgr.db -t jsonl | jq 'select(.Record == "Current") | {JobName, State, RemoteName, LocalName}'
```

Varsayılan CSV biçiminde kaydetmek için `-o` kullanın. Çıktı dosyası yoksa `-t json` veya `-t jsonl`
kayıtları standart çıktıya gönderir. Diğer durumlarda terminal mevcut ve kurtarılan işleri ve
dosyaları, durum ve sahibe göre mevcut işleri ve ilk 20 farklı bildirim komutunu özetler. Raporu
değiştirmek için `-C` kullanın. Juntei kaynak veritabanlarını, işlem günlüklerini ve dizin
taramasında bulunan eski kuyrukları korur. Hiç kayıt okunamazsa eski rapor korunur.

Juntei her işin her dosyası için, işin alanları tekrarlanmış olarak bir kayıt, dosyası olmayan bir iş için de bir
kayıt yazar. Önce güncel işler tablo sırasıyla, dosyaları da işin listelediği sırayla gelir; ardından oyulmuş
işler veritabanı dosyasında göründükleri sırayla, hiçbir işin listelemediği güncel dosyalar ve oyulmuş dosyalar
yine veritabanı dosyasında göründükleri sırayla gelir.
Her farklı oyulmuş kayıt bir kez yazılır; güncel bir kaydın kopyaları çıktıya alınmaz. Hasar çalışmayı
durdurmaz: sonuna kadar okunamayan bir kayıt okunanları korur ve `Problems` okumanın nerede durduğunu belirtir.

## Çıktı alanları { #output-fields }

| Alan | Yorumlama |
|---|---|
| `CreationTime` | İşin oluşturulduğu zaman (UTC, RFC 3339). |
| `ModificationTime` | İşin en son değiştirildiği zaman (UTC). |
| `TransferCompletionTime` | İşin tüm dosyalarının aktarımının bittiği zaman (UTC). O zamana kadar boş. |
| `JobName` | Programın belirlediği hâliyle işin görünen adı. |
| `Description` | İşin açıklaması. |
| `JobID` | `bitsadmin` aracının gösterdiği hâliyle işin GUID'si. |
| `JobType` | `Download`, `Upload` veya `UploadReply`. |
| `State` | `Queued`, `Connecting`, `Transferring`, `Suspended`, `Error`, `TransientError`, `Transferred`, `Acknowledged` veya `Cancelled`. |
| `Priority` | `Foreground`, `High`, `Normal` veya `Low`. |
| `OwnerSID` | İşin sahibinin SID'si. |
| `User` | İyi bilinen bir SID için sahibin adı. |
| `OwnerIntegrity` | BITS'in sahibin belirteci (token) için kaydettiği bütünlük düzeyi: `Low`, `Medium`, `High`, `System` ve diğerleri ya da onaltılık RID. |
| `OwnerElevated` | Sahibin belirtecinin yükseltilmiş olup olmadığı. |
| `CreatorProgram` | İşi oluşturan program. |
| `NotifyCommandLine` | İş tamamlandığında veya başarısız olduğunda BITS'in çalıştırdığı komut. BITS programı çoğu zaman parametrelerin başında bir kez daha saklar: bu durumda alan yalnızca parametreleri, aksi hâlde programı ve ardından parametreleri içerir. |
| `NotifyProgram`, `NotifyParameters` | Saklandığı hâliyle bildirim programı ve parametreleri. |
| `NotifyFlags` | İşin ne zaman bildirimde bulunduğu: `JobTransferred`, `JobError`, `Disable`, `JobModification`, `FileTransferred`, `FileRangesTransferred` veya `None`. |
| `FileCount` | İşin listelediği dosya sayısı. |
| `FileIndex` | Dosyanın işin listesindeki konumu, 1'den başlayarak. |
| `FileID` | Dosyanın GUID'si. Oyulmuş bir dosya için yalnızca çevresindeki veritabanı satırı hâlâ duruyorsa. |
| `RemoteName` | Uzak dosyanın URL'si veya UNC yolu (karşıya yüklemede hedef). |
| `LocalName` | Yerel dosya. |
| `TempName` | BITS'in yeniden adlandırmadan önce içine indirdiği geçici dosya (`BIT*.tmp`). |
| `BytesTotal` | Dosyanın boyutu. BITS boyutu bilmediği sürece boş. |
| `BytesTransferred` | Aktarılan bayt sayısı. |
| `Ranges` | İndirilecek bayt aralıkları, `offset:length` biçiminde (sona kadar için `eof`). Dosyanın tamamı için boş. |
| `SourceFileTime` | İndirmede uzak dosyanın, karşıya yüklemede yerel dosyanın son yazma zamanı (UTC). |
| `VolumePath` | Yerel dosyanın birimi, birim GUID yolu olarak. |
| `ReplyFile` | Yanıtlı karşıya yükleme işinin yanıt dosyası. |
| `HttpMethod` | `GET`; karşıya yüklemeler için `BITS_POST`. |
| `ProxyUsage` | `Preconfig` (sistemin ayarları), `NoProxy`, `Override` veya `AutoDetect`. |
| `ProxyList`, `ProxyBypassList` | `Override` için proxy'ler ve onları atlayan ana bilgisayarlar. |
| `CustomHeaders` | İşin özel HTTP üst bilgileri olup olmadığı (şifreli saklanır, gösterilmez). |
| `ACL-Flags` | BITS'in dosyaların güvenlik tanımlayıcılarının hangi bölümlerini kopyaladığı: `Owner`, `Group`, `Dacl`, `Sacl` veya `None`. |
| `ErrorCode` | İşin son hatası; `0x80072EE2` (zaman aşımı) gibi bir HRESULT. |
| `ErrorContext` | Hatanın oluştuğu yer: `LocalFile`, `RemoteFile`, `GeneralTransport`, `RemoteApplication` ve diğerleri. |
| `TransientErrorCount` | İşin yaşadığı geçici hata sayısı. |
| `RetryDelay` | Geçici bir hatadan sonra BITS'in yeniden denemeden önce beklediği saniye. |
| `NoProgressTimeout` | Geçici bir hatanın kalıcı hataya dönüşmesi için ilerleme olmadan geçmesi gereken saniye. |
| `MaxDownloadTime` | İşin aktarım için harcayabileceği saniye. |
| `TransferPolicy` | İşin aktarım yapabileceği ağ maliyetleri, onaltılık `BITS_COST_STATE` bayrakları olarak (`0x800000FF`: her zaman). |
| `Record` | `Jobs` veya `Files` tablosundaki bir satır için `Current`, dosyanın baytlarında bulunan bir kayıt için `Carved`. |
| `Page` | Satırın veya oyulmuş kaydın bulunduğu veritabanı sayfası. |
| `Offset` | Oyulmuş bir kaydın dosyada başladığı yer. |
| `SourceFile` | Veritabanı, girdi dizinine göre göreli yoluyla. |
| `Problems` | Sonuna kadar okunamayan bir kayıt, GUID'si kaydındaki GUID'den farklı bir satır, hiçbir işin listelemediği bir dosya veya satırı olmayan bir iş dosyası. Gizlemeyin. |

JSON ve JSONL aynı alanları tutar: boyutlar, sayılar, saniyeler, `Page` ve `Offset` birer sayı,
`OwnerElevated` ve `CustomHeaders` birer Boolean, `Ranges` bir listedir ve boş değerler `null` olur.

## Zaman çizelgesi davranışı { #timeline-behavior }

`auto-parse`, kayıtları `NetworkActivity/BitsJobs.csv` (veya `.json`/`.jsonl`) olarak kaydeder ve birleştirilmiş
`-j` zaman çizelgesine ekler. `super-timeline`, her kayıt için işin `CreationTime` (`BITS job created`),
`ModificationTime` (`BITS job last modified`) ve `TransferCompletionTime` (`BITS job transfer completed`)
zamanlarında en fazla üç olay oluşturur; yol olarak URL'yi, kullanıcı olarak da sahibi kullanır.
`SourceFileTime` ayrıntılarda kalır. Oyulmuş bir kayıt, ofsetini olay kimliğinde taşır; bu nedenle olayları
hiçbir zaman güncel işin olaylarıyla birleşmez.

## İnceleme stratejisi { #investigation-strategy }

1. Özetteki güncel ve oyulmuş bildirim komut satırlarını okuyun ve çalıştırdıkları programları bulun.
2. `bitsadmin.exe`, `powershell.exe` veya güncelleyici olmayan başka programların oluşturduğu işleri ve IP
   adreslerine ya da olağandışı ana bilgisayarlara giden URL'leri filtreleyin.
3. Dosyaların nereye gittiğini (`LocalName`, `TempName`) `$MFT`, USN Günlüğü ve Defender geçmişinde kontrol edin;
   hâlâ duranların karmasını alın.
4. Oyulmuş kayıtları güncel işlerle karşılaştırın: kaldırılmış bir iş ya da daha önceki bir URL veya komut satırı
   orada olabilir.
5. Zamanları `Microsoft-Windows-Bits-Client/Operational` olay günlüğüyle (3, 59 ve 60 numaralı olaylar: iş
   oluşturuldu, aktarım başladı ve durdu) ve `bitsadmin.exe` için işlem oluşturma olaylarıyla ilişkilendirin.

## Test edilen sürümler { #tested-versions }

Testler, bu amaçla oluşturulmuş 16 iş içeren gerçek bir Windows 11 (derleme 26300) kuyruğu kullanır: SYSTEM ve
NETWORK SERVICE işleri, karşıya yüklemeler ve yanıtlı karşıya yüklemeler, bir bildirim komut satırı, bir proxy
üzerinden birkaç dosya, aktarılmış, başarısız olmuş ve askıya alınmış işler ve ASCII olmayan adlar; boş alanda da
işlerin önceki sürümleri ve eski Edge indirmeleri bulunur. 568 değer, `Get-BitsTransfer` ve `bitsadmin`
araçlarının aynı işler için bildirdikleriyle eşleşti; bağımsız bir okuma da aynı kayıtları verdi. Windows'un kendi
ESE'siyle oluşturulmuş sentetik bir kirli kuyruk, Windows'un kurtarmasının okuduğu gibi okunur. Mandiant'ın
BitsParser aracı, düzeninin eriştiği yerlerde aynı değerleri okur. Windows 10 kuyrukları test edilmedi. Bkz.
[Ayrıştırıcı Doğrulaması](../resources/validation.md#bits-jobs).

## Daha fazla ayrıntı { #further-details }

- [CryptnetUrlCache](cryptnet-url-cache.md): CryptoAPI'nin ve `certutil` aracının indirdikleri
- [Persistence Hunter](../commands/persistence-hunter.md): BITS bildirim komut satırlarını oyma ile kurtarır
- [Microsoft: Background Intelligent Transfer Service](https://learn.microsoft.com/en-us/windows/win32/bits/background-intelligent-transfer-service-portal)
- [Microsoft: BG_JOB_STATE](https://learn.microsoft.com/en-us/windows/win32/api/bits/ne-bits-bg_job_state)
- [Microsoft: IBackgroundCopyJob2::SetNotifyCmdLine](https://learn.microsoft.com/en-us/windows/win32/api/bits1_5/nf-bits1_5-ibackgroundcopyjob2-setnotifycmdline)
- [Microsoft: bitsadmin](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/bitsadmin)
- [MITRE ATT&CK: BITS Jobs (T1197)](https://attack.mitre.org/techniques/T1197/)
- [BitsParser](https://github.com/fireeye/BitsParser)
