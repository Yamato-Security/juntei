# Tanılama Verileri (EventTranscript.db) { #diagnostic-data-eventtranscriptdb }

## Veritabanının kaydettikleri { #what-the-database-records }

Windows, tanılama verilerini Bağlı Kullanıcı Deneyimleri ve Telemetri hizmeti (Connected User
Experiences and Telemetry, `DiagTrack`) aracılığıyla Microsoft'a gönderir. **"Turn on the Diagnostic
Data Viewer"** ayarı (Ayarlar > Gizlilik & güvenlik > Tanılama & geri bildirim, Tanılama verilerini
görüntüle altında) açıkken hizmet, Tanılama Veri Görüntüleyicisi uygulamasının gösterebilmesi için her
olayın bir kopyasını `EventTranscript.db` adlı bir SQLite veritabanında da tutar. Bu ayar varsayılan
olarak kapalıdır; bu nedenle çoğu bilgisayarda bu veritabanı yoktur.

Her olayın bir adı (`Win32kTraceLogging.AppInteractivitySummary` veya
`Microsoft.NotepadApp.ProcessLaunchStart` gibi), bir zamanı, ilgili olduğu kullanıcının SID'i (sistem
için boş), olayı günlüğe yazan ikili dosyası, üreticisi (Windows, Microsoft Edge ve diğerleri) ve bir
JSON yükü vardır: `data` olayın kendi alanlarını, `ext` ise olayın geldiği cihazı, işletim sistemini,
uygulamayı ve kullanıcıyı tutar. Gizlilik etiketleri olayları sınıflandırır: Browsing History, Product
and Service Usage, Product and Service Performance, Software Setup and Inventory, Device Connectivity
and Configuration ve diğerleri. Bir incelemede işe yarayabilecek olaylardan bazıları:

- `Win32kTraceLogging.AppInteractivitySummary`: ön plandaki bir uygulama; `AggregationStartTime`
  değeri, odakta kaldığı süre ve klavye, fare ve diğer girdilerin saniyeleriyle birlikte, uygulama
  kimliğine ve sürümüne göre;
- Microsoft Edge'in `…HistoryJournal…` olayları (Browsing History etiketli): gidilen sayfalar;
  `navigationUrl`, sayfa başlığı, sekme ve yönlendiren sayfa (referrer) ile birlikte;
- uygulama başlatmaları (`Microsoft.NotepadApp.ProcessLaunchStart` ve diğerleri), yazılım yükleme ve
  güncelleştirme olayları, cihazlar ve sürücüleri.

<span class="evidence-strength">En iyi sonuç:</span> telemetri istemcisi bu olayı, bu yükle ve kendi
saatine göre olay zamanında kaydetmiştir. Bir olayın ne gösterdiği üreticisine ve yüküne bağlıdır:
birçok olay bir eylem değil, dönemsel bir özet veya durum raporudur.

## Konum ve toplama { #location-and-collection }

```text
C:\ProgramData\Microsoft\Diagnosis\EventTranscript\EventTranscript.db
C:\ProgramData\Microsoft\Diagnosis\EventTranscript\EventTranscript.db-wal
C:\ProgramData\Microsoft\Diagnosis\EventTranscript\EventTranscript.db-shm
```

Veritabanı yalnızca görüntüleyici açıkken vardır: görüntüleyiciyi kapatmak veritabanını siler. Hizmet
onu SQLite'ın önceden yazma günlüğü (write-ahead log, WAL) kipinde açık tutar; bu nedenle en yeni
olaylar, SQLite onları veritabanı dosyasına kopyalayana kadar yalnızca `EventTranscript.db-wal`
içindedir. `-wal` dosyasını her zaman toplayın; `-shm` dosyası yalnızca günlüğün bir dizinidir ve
gerekmez. Dosyaları bir birim gölge kopyasından veya kilitli dosyaları okuyabilen bir toplayıcıyla
kopyalayın. Klasör girdisi ve `auto-parse`, herhangi bir derinlikteki her `EventTranscript.db` dosyasını
yanındaki dosyalarla birlikte okur; tek bir veritabanı için `-f` kullanın.

Ayarlar kayıt defterindedir: `HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Diagnostics\DiagTrack\EventTranscriptKey`
(görüntüleyici açıkken `EnableEventTranscript` 1) ve tanılama verisi düzeyi için
`HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\DataCollection` (isteğe bağlı tanılama
verileri için `AllowTelemetry` 3). Juntei bunları okumaz.

## Analist için uyarılar { #analyst-cautions }

- `Time`, olayın `timestamp` sütunudur; UTC olarak bir FILETIME değeridir. Test edilen her
  veritabanında yükteki `time` ile aynı andır. Ancak bu, telemetri istemcisinin saatidir ve sistem
  saatinden farklı olabilir: duraklatılıp sürdürülen bir laboratuvar sanal makinesinde her olay zamanı
  sistem saatinin 4 gün 10 saat gerisindeydi; çünkü Windows her sürdürmeden sonra sistem saatini ileri
  aldı, telemetri istemcisinin saati ise bunu izlemedi. Zamanlara güvenmeden önce birkaç olayı başka
  kaynaklarla karşılaştırın. Bir `AppInteractivitySummary` olayı bunda yardımcı olur: zamanı, toplama
  döneminin sonudur; bu nedenle `AggregationStartTime` artı `AggregationDurationMS` olay zamanına yakın
  olmalıdır. Laboratuvar sanal makinesinin veritabanında `AggregationStartTime` sistem saatinden
  geliyordu.
- Varsayılan olarak veritabanı, hangisine önce ulaşılırsa, en fazla 1 GB'lık veya 30 günlük olay tutar ve
  daha eski olaylar kaldırılır (Microsoft'un Tanılama Veri Görüntüleyicisi belgeleri; görüntüleyici
  uygulaması bu sınırları değiştirebilir). `TelClientSynthetic.EventTranscriptEnabled_0`,
  görüntüleyicinin ne zaman açıldığını kaydeder: laboratuvar sanal makinesindeki ilk olay buydu.
- Sistem olaylarında `UserSID` boştur. İyi bilinen SID'ler `User` içinde adlandırılır; yerel veya etki
  alanı hesabının SID'i bir ada çözülmez, çünkü veritabanı ad tutmaz. Yükteki `ext.user.localId` ve
  `ext.device.localId`, kullanıcının ve cihazın telemetri için kullanılan tanımlayıcılarıdır, adları
  değildir.
- `LoggingBinary`, olayı günlüğe yazan program veya DLL'dir (`svchost.exe` içindeki bir hizmet için
  `svchost_?<dll>?`, paketlenmiş bir uygulama için bir paket tam adı, Windows bilmediğinde `?unknown?`).
  Her zaman olayın konu aldığı program değildir: yükü okuyun.
- Etiketler veritabanının kendi tablolarından (`event_tags` ve `tag_descriptions`) gelir; veritabanında
  İngilizce bir ad varsa İngilizce olarak yazılır.
- Yük, olduğu gibi JSON nesnesi olarak korunur. JSON nesnesi olmayan veya 1 MiB'tan uzun bir yük metin
  olarak korunur (1 MiB'ta kesilir) ve `Problems` içinde belirtilir.
- `-wal` dosyası sayfaların eski sürümlerini tutar. Orada veya boş alanda kalan silinmiş olaylar;
  `Status` değeri `Deleted` olarak, bir güven düzeyi ve bulundukları yerle birlikte kurtarılır. Tabloda
  hâlâ bulunan olayların kopyaları yazılmaz; zamanı olmayan oyulmuş (carved) kayıtlar (tablonun
  yapısından yeniden oluşturulanlar) dışarıda bırakılır ve veritabanının sorunları arasında sayılır.

## Juntei ile ayrıştırma { #parse-with-juntei }

```text
Usage: juntei parse-sqlite event-transcript <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Directory to search recursively for EventTranscript.db
  -f, --file <FILE>      File path to EventTranscript.db (its -wal file next to it is read too)

Output:
  -o, --output <FILE>       Save every record to this file
  -t, --output-type <TYPE>  csv (default), json or jsonl
  -C, --clobber             Overwrite the output file when saving
```

```bash
juntei parse-sqlite event-transcript -d EventTranscript -o event-transcript.csv
juntei parse-sqlite event-transcript -f EventTranscript.db -t jsonl \
  | jq 'select(.EventName | test("HistoryJournal")) | {Time, url: .Payload.data.navigationUrl}'
```

Varsayılan dosya biçimi CSV'dir. `-t csv`, `-t json` veya `-t jsonl` verilip `-o` verilmezse kayıtlar
stdout'a yazılır. İki seçenek de verilmezse yalnızca özet gösterilir. Var olan çıktının üzerine yazmak
için `-C` ekleyin. Çıktı, `-C` ile bile hiçbir zaman veritabanının ya da onun `-wal` veya `-shm`
dosyasının üzerine yazılmaz.

Juntei veritabanını SQLite kullanmadan ve onu değiştirmeden okur; `-wal` dosyasının işlenmiş
(committed) çerçevelerini SQLite'ın yapacağı gibi uygular. `events_persisted` tablosunun her satırı
için, üreticisi, sağlayıcı grubu, etiketleri ve kategorileri kendi tablolarından alınmış bir kayıt yazar;
ardından kurtarılan silinmiş olayları yazar. Sütunlar adlarına göre bulunur; bu sayede `user_version` 11
(`producer_id_text`) ve 12 (`producer_id_name`) şemalarının üretici adları da okunur ve arama tabloları
olmayan bir veritabanı kimliklerini korur. Bir veritabanından en fazla 5.000.000 olay okunur.

Özet; veritabanlarını (ve kaçına bir `-wal` dosyası uygulandığını), olayları, olay adlarını, üretici
başına olayları, kullanıcı SID'lerini, olay zamanlarının aralığını, zamanı olmayan olayları, kurtarılan
silinmiş olayları, işlenmemiş veya geçersiz günlük çerçevelerinden gelen satırları ve sorunları sayar.
`-wal` dosyası eksik, okunamaz veya hasarlı olan bir veritabanı raporlanır ve okunabildiği kadarıyla
okunur. `EventTranscript.db` adını taşıyan ama bu veritabanı olmayan bir dosya raporlanır ve atlanır;
diğer veritabanları yine de okunur.

## Çıktı alanları { #output-fields }

| Alan | Yorumlama |
|---|---|
| `SourceFile` | Okunan veritabanı; girdi dizinine göre göreli yolu veya `-f` ile yalnızca adı. |
| `Status` | `Live` mevcut satırları, `Deleted` kurtarılan silinmiş satırları gösterir. `Uncommitted` onaylanmamış bir işlemden, `InvalidWAL` geçersiz bir günlük çerçevesinden gelir. Bu iki tür dışa aktarılır ancak silinen satır sayısına ve `super-timeline` çıktısına dahil edilmez. |
| `Time` | Olayın zamanı (UTC); `timestamp` değerinden, telemetri istemcisinin saatine göre. |
| `EventName`, `EventNameHash` | `full_event_name` (sağlayıcının ve olayın adı) ve etiket tablolarının kullandığı karması (hash). |
| `Producer`, `ProducerID` | `producers` tablosundaki üretici adı (Windows, Microsoft Edge ve diğerleri) ve kimliği. |
| `ProviderGroupGUID`, `ProviderGroupID` | `provider_groups` tablosundaki sağlayıcı grubunun GUID'i ve kimliği. |
| `LoggingBinary`, `FriendlyLoggingBinary` | Olayı günlüğe yazan ikili dosya ve onun kolay anlaşılır adı; bazı satırların sonundaki NUL karakterleri olmadan. |
| `UserSID`, `User`, `UserSource` | Olayın ilgili olduğu SID, saklandığı hâliyle. `User` yalnızca iyi bilinen SID'leri adlandırır (`UserSource` `WellKnownSID`); diğer SID'ler için boştur. |
| `Tags` | Olayın gizlilik etiketleri; `event_tags` ve `tag_descriptions` tablolarından (CSV'de aralarında `, ` bulunur). Açıklaması olmayan bir etiket numarasını korur. |
| `Categories` | Veritabanında varsa, olayın `event_categories` ve `categories` tablolarından gelen kategorileri. |
| `EventKeywords`, `IsCore`, `CompressedPayloadSize` | Saklandığı hâliyle: olayın anahtar sözcük bitleri, temel (core) bir olay olup olmadığı ve gönderildiğinde yükün sıkıştırılmış boyutu. |
| `Payload` | JSON yükü: CSV'de boşluksuz JSON metni, JSON ve JSONL'de nesnenin kendisi. JSON nesnesi olmadığında veya çok uzun olduğunda metindir (bkz. `Problems`). |
| `RowID` | Olayın satır kimliği. |
| `OtherColumns` | Satırın yorumlanmayan ve değeri olan sütunları (`extra1` ile `extra3` arası). |
| `Confidence`, `RecoveredFrom`, `LostColumns` | Kurtarılmış bir satır için: tablosuyla eşleşmesinden ne kadar emin olunduğu, kaydının nerede bulunduğu (sayfa, ofset, boş alan veya daha eski bir `-wal` çerçevesi) ve değerleri kaybolan sütunlar. |
| `Problems` | Zaman olmayan zamanlar, tablolarında bulunmayan kimlikler, JSON nesnesi olmayan veya kesilen yükler ve hasar. Gizlemeyin. |

0 zamanı boş bir alan verir; 1980 sonrasına ait bir FILETIME olmayan bir zaman kendi alanına yazılmaz ve
`Problems` içinde belirtilir. JSON ve JSONL aynı alanları aynı sırada, türlü değerlerle tutar: sayılar
sayı olarak kalır ve eksik değerler `null` olur. `Tags`, `Categories` ve `LostColumns` birer liste,
`Payload` ve `OtherColumns` ise birer nesnedir. `auto-parse -Z`, `Time` alanını dönüştürür ve yükü
saklandığı gibi bırakır.

## Zaman çizelgesi davranışı { #timeline-behavior }

`auto-parse`, kayıtları `SystemInformation/EventTranscript.csv` (veya `.json`/`.jsonl`) olarak kaydeder
ve birleştirilmiş `-j` zaman çizelgesine ekler. `super-timeline`, zamanı olan her olay için bir zaman
çizelgesi olayı oluşturur:

| Alan | Olay |
|---|---|
| `Time` | `Diagnostic data event (<event name>)` |

Bu olay `recorded_activity` olarak sınıflandırılır. Olayın yolu, olayı günlüğe yazan ikili dosyadır;
kullanıcısı ise iyi bilinen ad, o yoksa SID'dir. Yük yalnızca ayrıştırılmış çıktıda kalır. Zamanı
olmayan bir olay ayrıştırılmış çıktıda kalır ve zamanı olmayan kayıt olarak sayılır.

## İnceleme stratejisi { #investigation-strategy }

1. Önce saati denetleyin: ilk ve son olay zamanlarını toplama zamanıyla, bir `AppInteractivitySummary`
   olayının `AggregationStartTime` değerini de olay zamanıyla karşılaştırın.
2. `Tags` alanını Browsing History etiketine göre süzün ve Edge'in gittiği sayfalar için
   `Payload.data.navigationUrl` değerini okuyun.
3. Ön plandaki uygulamaları, ne kadar süre ve ne kadar girdiyle kullanıldıklarını görmek için
   `AppInteractivitySummary` olaylarını, başlatılan programlar için uygulama başlatma olaylarını okuyun.
4. Yüklenen, güncelleştirilen veya kaldırılan yazılımlar için `Tags` alanında Software Setup and
   Inventory etiketine bakın.
5. [Web Tarayıcıları](browser.md), [Windows Zaman Çizelgesi](activities-cache.md),
   [SRUM](srum.md), [Prefetch](prefetch.md) ve olay günlükleriyle doğrulayın.

## Test edilen sürümler { #tested-versions }

- Plaso'nun herkese açık veritabanı: Windows 10 derleme 19041, `user_version` 11, Windows ve Microsoft
  Edge'e ait 2.526 olay; değerler Plaso'nun testiyle eşleşir.
- Bir laboratuvar sanal makinesinin veritabanı: Windows 11 derleme 26300, `user_version` 12, `-wal`
  dosyasıyla birlikte. Olaylarından altısı, tanımlayıcıları değiştirilerek testlerde tutulur.
- Sentetik veritabanları: iki dilde etiketler, kategoriler, hiçbir yeri göstermeyen üreticiler ve
  sağlayıcı grupları, JSON olmayan veya çok uzun yükler, eksik zamanlar, silinmiş ve işlenmemiş olaylar,
  arama tabloları olmadan olaylar tablosu ile hasarlı, eksik ve başka türden dosyalar.

Sonuçlar, Python'un `sqlite3` modülünün bağımsız bir okumasıyla karşılaştırıldı. Bkz.
[Ayrıştırıcı Doğrulaması](../resources/validation.md#diagnostic-data).

## Daha fazla ayrıntı { #further-details }

- [Microsoft — Tanılama Veri Görüntüleyicisi'ne genel bakış](https://learn.microsoft.com/en-us/windows/privacy/diagnostic-data-viewer-overview)
- [SQLite — Write-Ahead Logging](https://www.sqlite.org/wal.html)
- [Plaso — EventTranscript ayrıştırıcısı](https://github.com/log2timeline/plaso/blob/main/plaso/parsers/sqlite_plugins/windows_eventtranscript.py)
