# Windows Search Dizini { #windows-search-index }

## Dizinin kaydettikleri { #what-the-index-records }

Windows Search (`WSearch` hizmeti) kullanıcı profillerini, Başlat menüsünü, Outlook'un posta kutularını,
Internet Explorer'ın geçmişini, çevrimdışı dosyaları ve kapsamındaki diğer her şeyi tarar ve okuduklarını
bir dizinde tutar. Windows 11 21H2'ye kadar dizin, bir ESE veritabanı olan `Windows.edb` dosyasıdır.
Windows 11 22H2 ve sonrası aynı tabloları SQLite veritabanlarında tutar: özellik deposunu `Windows.db`
içinde, toplayıcı tablolarını ise `Windows-gather.db` içinde. Dizinin iki bölümü bir inceleme için
önemlidir:

- her öğenin dizine eklenen özelliklerini içeren **özellik deposu** (`SystemIndex_PropertyStore`;
  Windows 7'de `SystemIndex_0A`; `Windows.db` içinde değer başına bir satırla
  `SystemIndex_1_PropertyStore`): öğenin yolu, adı, türü ve boyutu, sahibi, dizin oluşturucunun
  dosyadan kopyaladığı oluşturma, değiştirme ve erişim zamanları, dizin oluşturucunun onu ne zaman
  okuduğu, bir belgenin başlığı ve yazarı, metninin başlangıcı, bilgisayar adı ve yüzlerce başka özellik;
- tarayıcının (crawler) her öğeye ilişkin kendi kaydını içeren **toplayıcı** tabloları
  (`SystemIndex_Gthr`, `SystemIndex_GthrPth`): öğenin URL yolu, kuyruğa alındığı andaki değiştirme
  zamanı, tarama numarası ve bayrakları ile bir silme sayacı.

Bir öğe; dosya, ileti veya sayfa ortadan kalktıktan sonra da tarayıcı silinmeyi fark edene kadar dizinde
kalır. Bu nedenle dizin, artık var olmayan dosyaları, dizine eklendikleri andaki meta verileri ve
metinlerinden bir alıntıyla birlikte adlandırır.

<span class="evidence-strength">En iyi sonuç:</span> dizin oluşturucu, öğeyi kaydedilen yolda,
kaydedilen meta verilerle, `GatherTime` zamanında, adı geçen bilgisayarda okumuştur. Dizin, dosyanın var
olduğunu ve neler içerdiğini gösterir. Bir kullanıcının onu açtığını göstermez.

## Konum ve toplama { #location-and-collection }

```text
C:\ProgramData\Microsoft\Search\Data\Applications\Windows\Windows.edb
C:\ProgramData\Microsoft\Search\Data\Applications\Windows\Windows.db
C:\ProgramData\Microsoft\Search\Data\Applications\Windows\Windows-gather.db
```

Windows 7'den Windows 11 21H2'ye kadar olan sürümler ve aynı yılların Windows Server sürümleri dizini
`parse-ese windows-search` komutunun okuduğu `Windows.edb` içinde tutar. Windows 11 22H2 ve sonrası
dizini aynı klasördeki SQLite veritabanlarında tutar ve bunları `parse-sqlite windows-search` okur:
yanında `Windows-gather.db` bulunan `Windows.db`, her biri kendi `-wal` dosyasıyla. Yine orada bulunan
`Windows-usn.db` okunmaz. 22H2'ye yükseltilmiş bir sistem, eski `Windows.edb` dosyasını yeni
veritabanlarının yanında tutabilir.

`Applications\Windows` klasörünün tamamını bir disk imajından, bir birim gölge kopyasından veya
`WSearch` hizmetini durdurduktan sonra toplayın: hizmet çalışırken veritabanları açıktır. `Windows.edb`
dosyasının en yeni değişiklikleri yalnızca `MSS*.log` işlem günlüklerinde bulunur. Bu günlükler ve `MSS.chk`
kirli bir dizinin yanındaysa Juntei onları hiçbir dosyayı değiştirmeden bellekte yeniden oynatır (bkz.
[ESE Günlüklerinin Yeniden Oynatılması](../commands/ese-recover.md)); bunlar yoksa veya `--no-log-replay`
verilmişse dizin kirli kalır, çıktı bunu belirtir ve diskte olanı okur. SQLite veritabanlarının en yeni değişiklikleri, Juntei'nin onları veya veritabanlarını
değiştirmeden okuduğu `-wal` dosyalarındadır; bunları veritabanlarıyla birlikte toplayın, aksi hâlde bu
değişiklikler eksik kalır. `-d` ile her komut, kendi biçimindeki her dizini herhangi bir derinlikte okur
ve diğer biçimdekileri diğer komut için adlandırır. `auto-parse` her iki biçimi de okuyup aynı çıktıya
yazar. Tek bir dosya için `-f` kullanın.

## Analist için uyarılar { #analyst-cautions }

- Değişmez bir delil kopyasını ayrıştırın. Juntei verimli erişim için dosyayı belleğe eşler; okuma sırasında veritabanını değiştirmeyin veya kısaltmayın.
- `GatherTime`, dizin oluşturucunun öğeyi okuduğu zamandır; bir kullanıcının onu oluşturduğu,
  değiştirdiği veya açtığı zaman değildir. Dizin oluşturma arka planda, çoğu zaman bir değişiklikten
  dakikalar ila saatler sonra çalışır ve bilgisayar meşgulken veya pille çalışırken duraklar.
- `DateCreated`, `DateModified` ve `DateAccessed`, dizin oluşturucunun dosyadan aldığı kopyalardır.
  Öğe yeniden dizine eklendiğinde yenilenirler; bu nedenle dosyayı `GatherTime` anındaki hâliyle
  tanımlarlar.
- `ItemPath` görüntülenen yoldur. `ItemURL` ve `GatherPath` tarayıcının URL'leridir: dosyalar için
  `file:` (Windows 8 ve sonrasında birim `[GUID]` olarak yazılır), Internet Explorer'ın geçmişi için
  `iehistory://{SID}/`, Outlook öğeleri için `mapi://`, çevrimdışı dosyalar için `csc://{SID}/` ve
  Windows uygulamalarının içeriği için `winrt://{SID}/`.
- `User`, öğenin yolunda adı geçen profildir (`C:\Users\<name>\…`). Öğenin nerede olduğunu gösterir,
  kimin oluşturduğunu değil; `FileOwner`, dizin oluşturucunun gördüğü hâliyle dosyanın sahibidir.
- `AutoSummary`, öğenin metninin başlangıcıdır. O zamandan beri silinmiş veya şifrelenmiş bir belgeden
  alıntı yapabilir; belgenin kendisi değil, kısaltılmış bir alıntıdır.
- Günlükleri olmadan okunan kirli bir veritabanı, dal sayfalarının henüz ulaşmadığı sayfalar içerebilir. Juntei yaprak sayfaların
  kendi zincirini izler ve bu yolla kaç sayfa okuduğunu özette belirtir. Veritabanının en yeni
  değişiklikleri yine de işlem günlüklerindedir.
- Toplayıcı tablolarında bulunup özellik deposunda satırı olmayan bir öğe (`InTables` değeri `Gthr`)
  kuyruğa alınmış veya taranmıştır ve özellikleri henüz yazılmamış ya da kaldırılmıştır. Yolu, adı ve
  toplayıcı zamanları yine de oradadır.
- Windows 7, dizeleri kendine özgü sıkıştırılmış ve karartılmış bir kodlamayla saklar. Juntei bunun
  kodunu çözer; çözülemeyen bir değer onaltılık olarak kalır ve `Problems` içinde bir not bulunur.
- SQLite dizini her özelliğin türünü kendi meta veri tablosunda adlandırır ve Juntei her değerin kodunu
  bu türe göre çözer. Türüne uymayan bir değer saklandığı gibi kalır ve `Problems` içinde bir not
  bulunur. `System_ThumbnailCacheId` her iki dizinden de sayı olarak gelir. Bu değerin küçük resim
  önbellekleriyle nasıl eşleştirileceğini [Küçük Resim Önbelleği](thumbcache.md#link-a-thumbnail-to-its-file) açıklar.

## Juntei ile ayrıştırma { #parse-with-juntei }

```text
Usage: juntei parse-ese windows-search <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Directory to search recursively for Windows Search indexes
                         (Windows.edb; the SQLite Windows.db of Windows 11 22H2 and later is
                         named for parse-sqlite windows-search)
  -f, --file <FILE>      File path to one Windows.edb

Output:
  -o, --output <FILE>       Save every indexed item to this file
  -t, --output-type <TYPE>  csv (default), json, or jsonl
  -C, --clobber             Overwrite the output file when saving
```

```text
Usage: juntei parse-sqlite windows-search <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Directory to search recursively for Windows Search indexes (Windows.db
                         with Windows-gather.db in the same folder; Windows.edb is named for
                         parse-ese windows-search)
  -f, --file <FILE>      File path to one Windows.db or Windows-gather.db (the other one and
                         each one's -wal file next to it are read too)

Output:
  -o, --output <FILE>       Save every indexed item to this file
  -t, --output-type <TYPE>  csv (default), json, or jsonl
  -C, --clobber             Overwrite the output file when saving
```

```bash
juntei parse-ese windows-search -f Windows.edb -o windows-search.csv
juntei parse-sqlite windows-search -f Windows.db -o windows-search-22h2.csv
juntei parse-sqlite windows-search -d evidence/ -t jsonl \
  | jq 'select(.Store == "file") | {ItemPath, DateModified, GatherTime, FileOwner, AutoSummary}'
```

Varsayılan dosya biçimi CSV'dir. `-t csv`, `-t json` veya `-t jsonl` verilip `-o` verilmezse kayıtlar
stdout'a yazılır. İki seçenek de verilmezse yalnızca özet gösterilir. Var olan çıktının üzerine yazmak
için `-C` ekleyin. Çıktı, `-C` ile bile hiçbir zaman girdi dosyalarından birinin üzerine yazılmaz.

Juntei, özellik deposu ile toplayıcı tablolarını öğenin tanımlayıcısı üzerinden birleştirerek dizine
eklenen her öğe için bir kayıt yazar. İki komut da aynı alanları yazar; böylece her Windows sürümünün
sonuçları tek bir tabloya sığar. Özet; veritabanlarını şemaya göre, kirli olanları, önceden yazma
günlükleriyle birlikte okunan SQLite veritabanlarını, her iki tabloda, yalnızca toplayıcıda ve yalnızca
özellik deposunda bulunan öğeleri, klasörleri, silinmiş olarak işaretlenen öğeleri, depo başına öğeleri,
saklanmış zamanı olmayan öğeleri ve sorunları sayar.

`parse-sqlite windows-search -f` iki SQLite veritabanından herhangi birini alır ve yanındaki diğerini de
okur; ikisi aynı şekilde yeniden adlandırılmış olsa bile (`Host-Windows.db` ile `Host-Windows-gather.db`).
`Windows-gather.db` olmadan öğelerin toplayıcı alanları olmaz; `Windows.db` olmadan toplayıcının
kayıtları tek başına okunur.

Hasar çalışmayı durdurmaz. Kısa kesilmiş bir veritabanı, kalan sayfalarının tuttuğu öğeleri korur ve
özet neyin okunamadığını belirtir. `Windows.edb` veya `Windows.db` adını taşıyan ama Windows Search
dizini olmayan bir dosya raporlanır ve atlanır. Diğer veritabanları yine de okunur.

## Çıktı alanları { #output-fields }

| Alan | Yorumlama |
|---|---|
| `DocumentID` | Öğenin dizindeki tanımlayıcısı: özellik deposunun `WorkID` değeri (Windows 7'de `DocID`, `Windows.db` içinde `WorkId`) ve toplayıcı satırının `DocumentID` değeri. |
| `InTables` | `Gthr+PropertyStore`, `Gthr` (özellikleri olmayan, kuyruğa alınmış veya taranmış bir öğe) veya `PropertyStore`. |
| `ItemPath` | `System_ItemPathDisplay`: Windows'un gösterdiği hâliyle yol. Özellik deposunda satır yoksa boştur. |
| `ItemURL` | `System_ItemUrl`: tarayıcının öğe için kullandığı URL (`file:`, `iehistory://`, `mapi://`, `csc://`, `winrt://`). |
| `GatherPath` | Toplayıcının yolu; kapsam ağacı ile satırın dosya adından birleştirilir. |
| `Name` | `System_ItemName` veya toplayıcı satırının dosya adı. |
| `ItemType`, `ItemTypeText` | `System_ItemType` (uzantı veya `Directory`) ve görünen adı. |
| `Kind` | `System_Kind`: `document`, `folder`, `link`, `program`, `email`, `picture`, …; birden fazlası `\|` ile birleştirilir. |
| `MimeType` | `System_MIMEType`. |
| `Store` | `System_Search_Store`: `file`, `mapi` (Outlook), `iehistory`, `csc` (çevrimdışı dosyalar) veya `winrt` (Windows uygulamaları). |
| `IsFolder`, `IsDeleted` | Saklandığı hâliyle `System_IsFolder` ve `System_IsDeleted`. |
| `DeletedCount` | Toplayıcı satırının silme sayacı. |
| `Size` | Bayt cinsinden `System_Size`. Klasörler için boştur; klasörlerde yalnızca bir yer tutucu bulunur. |
| `FileAttributes` | Sayı olarak `System_FileAttributes` (16 dizin, 32 arşiv, 2 gizli, …). |
| `FileOwner` | Dizin oluşturucunun okuduğu hâliyle `System_FileOwner` (`DOMAIN\user`). |
| `DateCreated`, `DateModified`, `DateAccessed` | Dizin oluşturucunun kopyaladığı hâliyle dosyanın zamanları (UTC). |
| `ItemDate` | `System_ItemDate`: öğenin kendi tarihi; örneğin bir iletinin gönderilme zamanı veya bir fotoğrafın çekilme tarihi; bir dosya için genellikle saniye hassasiyetinde değiştirme zamanı. |
| `GatherTime` | `System_Search_GatherTime`: dizin oluşturucunun öğeyi okuduğu zaman (UTC). |
| `GatherLastModified` | Toplayıcı satırının `LastModified` değeri: tarayıcı öğeyi kuyruğa aldığında öğenin değiştirme zamanı (UTC). Sıfır veya bir tik, zamanın ayarlanmadığını gösterir ve yalnızca toplayıcının ham verilerinde kalır. |
| `Title`, `Author` | `System_Title` ve `System_Author`. |
| `AutoSummary` | `System_Search_AutoSummary`: öğenin metninin başlangıcı. |
| `CompName` | `System_ComputerName`: dizinin ait olduğu bilgisayar. |
| `TargetURL`, `DateVisited` | Bir Internet Explorer geçmiş öğesinin URL'si ve ziyaret zamanı (`System_Link_TargetUrl`, `System_Link_DateVisited`). |
| `ActivityApp`, `ActivityText`, `ActivityContentURI`, `ActivityStartTime`, `ActivityEndTime` | Bir Windows 10 etkinlik geçmişi öğesi (`System_Activity_*`, `System_ActivityHistory_*`). |
| `User`, `UserSource` | Öğenin yolunda adı geçen profil ve hangi yoldan okunduğu (`ItemPath`, `ItemURL` veya `GatherPath`). Profil dışında boştur. |
| `ScopeID`, `SDID` | Toplayıcı satırının kapsam ve güvenlik tanımlayıcısı kimlikleri. |
| `CrawlNumber` | Toplayıcı satırının `CrawlNumberCrawled` değeri. |
| `GatherFlags` | Toplayıcı satırının `TransactionFlags` değeri; her iki biçimde de işaretli 32 bitlik bir sayı olarak. |
| `Priority` | Hâlâ kuyrukta olan bir öğenin tarama önceliği. ESE, öğe tarandığında bunu NULL olarak işaretler; bu nedenle çoğu öğe için boştur. |
| `PropertyCount` | Özellik deposunun öğe için tuttuğu özellik sayısı. |
| `OtherProperties` | Diğer tüm özellikler, `; ` ile ayrılmış `Name=Value` biçiminde. |
| `SourceFile` | Okunan veritabanı; girdi dizinine göre göreli yolu veya `-f` ile yalnızca adı. SQLite dizini için `Windows.db`, tek başına okunduğunda ise `Windows-gather.db`. |
| `Problems` | Kodu çözülemeyen değerler, zaman olmayan zamanlar, yinelenen satırlar ve hasar. Gizlemeyin. Eksik WAL dosyaları ve atlanan çerçeveler için veritabanı uyarılarını inceleyin. Denetim noktasından sonra WAL dosyasının bulunmaması normal olabilir. |

JSON ve JSONL aynı alanları türlü değerlerle tutar: sayılar sayı olarak kalır ve eksik değerler `null`
olur. `OtherProperties` yerine `Properties` alanını içerirler; bu alan öğenin her özelliğini adı, sayısal
tanımlayıcısı, türü (ESE sütun türü ya da SQLite dizininde `VT_LPWSTR` veya `VT_FILETIME` gibi varyant
türü) ve değeriyle verir ve bir zaman için okunduğu zamanın yanında ham FILETIME tik
sayısını da içerir. `Gather`, toplayıcı satırının sütunlarını tutar.

## Zaman çizelgesi davranışı { #timeline-behavior }

`auto-parse`, her iki biçimin kayıtlarını `FileExistence/WindowsSearch.csv` (veya `.json`/`.jsonl`) olarak kaydeder ve
birleştirilmiş `-j` zaman çizelgesine ekler. `super-timeline`; `DateCreated`, `DateModified` ve
`DateAccessed` alanlarından (Windows Search'ün kaydettiği hâliyle dosyanın zamanları), `GatherTime`
alanından (öğenin dizine eklendiği zaman), bir Internet Explorer geçmiş öğesinin `DateVisited`
alanından ve bir etkinliğin `ActivityStartTime` ile `ActivityEndTime` alanlarından olaylar oluşturur.
`GatherLastModified`, yalnızca özellik deposunda değiştirme zamanı bulunmayan bir öğe için olaya
dönüşür. Bunların hiçbirine sahip olmayan bir öğe ayrıştırılmış çıktıda kalır ve zamanı olmayan kayıt
olarak sayılır.

## İnceleme stratejisi { #investigation-strategy }

1. `Store` alanını `file` değerine göre süzün ve vakanın dosyalarını, adlarını ve sözcüklerini `ItemPath`,
   `Name` ve `AutoSummary` içinde arayın. Dizin, o zamandan beri silinmiş dosyaları adlandırır.
2. `GatherTime` değerini dosyanın kaydedilen meta verilerle var olduğu en son zaman, `DateModified`
   değerini ise o andaki değiştirme zamanı olarak okuyun.
3. Bir dosyayı bir hesapla ilişkilendirmek için `FileOwner` ve `User` alanlarını kullanın, ardından
   `$MFT`, USN Journal ve `$Secure:$SDS` ile doğrulayın.
4. E-posta (`Store` değeri `mapi`) ve Internet Explorer geçmişi (`iehistory`) için tam kayıtlara
   ulaşmak üzere Outlook'un dosyalarına ve WebCache'e pivot yapın.
5. Dizini ana bilgisayarlar arasında karşılaştırın: `CompName` dizinin ait olduğu bilgisayarı
   adlandırır ve bir imajdan toplanan dizin o imajdaki dosyaları adlandırır.

## Test edilen sürümler { #tested-versions }

Testler, sonuçlarını başka araçların bağımsız olarak okuduğu herkese açık dizinler kullanır:

- plaso'nun Windows 7 dizini (`SystemIndex_0A`); Windows 7 dize kodlamaları dâhil olmak üzere libyal'ın
  `esedbexport` aracıyla karşılaştırılmıştır.
- DFIRArtifactMuseum'un kirli bırakılmış Windows 10 dizini; Stroz Friedberg'in SIDR aracıyla
  karşılaştırılmıştır. Ayrıca Windows 11 dizini (ESE biçim revizyonu 200); `esedbexport` ile
  karşılaştırılmıştır.
- DFIRArtifactMuseum'un Windows 11 22H2 SQLite dizini; Python'un `sqlite3` modülüyle ve her değerin
  bağımsız bir kod çözümüyle (572 öğenin ve 20.646 değerin tamamı) ve Fox-IT'in dissect.target
  `search` eklentisiyle karşılaştırılmıştır.
- En yeni satırları yalnızca önceden yazma günlüklerinde bulunan, türlerine uymayan değerler içeren
  yapay bir SQLite çifti.
- Kısa kesilmiş, boş veya başka türden veritabanları.

## Daha fazla ayrıntı { #further-details }

- [Microsoft — Windows Search'e genel bakış](https://learn.microsoft.com/en-us/windows/win32/search/-search-3x-wds-overview)
- [Microsoft — Extensible Storage Engine](https://learn.microsoft.com/en-us/windows/win32/extensible-storage-engine/extensible-storage-engine)
- [SQLite — Veritabanı dosya biçimi](https://www.sqlite.org/fileformat2.html)
- [Microsoft — PROPVARIANT ve varyant türleri](https://learn.microsoft.com/en-us/windows/win32/api/propidlbase/ns-propidlbase-propvariant)
- [libesedb — ESE veritabanı dosya biçimi](https://github.com/libyal/libesedb/blob/main/documentation/Extensible%20Storage%20Engine%20%28ESE%29%20Database%20File%20%28EDB%29%20format.asciidoc)
- [esedb-kb — Windows Search](https://github.com/libyal/esedb-kb/blob/main/documentation/Windows%20Search.asciidoc)
- [Stroz Friedberg — SIDR](https://github.com/strozfriedberg/sidr)
- [Microsoft — Extensible Storage Engine kaynak kodu](https://github.com/microsoft/Extensible-Storage-Engine)
