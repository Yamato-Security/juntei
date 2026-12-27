# Yetenek Erişim Yöneticisi (CapabilityAccessManager.db) { #capability-access-manager-capabilityaccessmanagerdb }

## Veritabanlarının kaydettikleri { #what-the-databases-record }

Windows'un gizlilik ayarları, hangi uygulamaların kamerayı, mikrofonu, konumu ve diğer hassas
yetenekleri kullanabileceğini belirler. Yetenek Erişim Yöneticisi (Capability Access Manager) hizmeti
(`camsvc`) bu ayarları uygular ve yeni Windows 11 sürümlerinde her kullanımı bir SQLite veritabanına
kaydeder:

- **`CapabilityAccessManager.db`**, bir yeteneğin her kullanımı için bir satır tutar: paketlenmiş bir
  uygulamanın kullanımı (`PackagedUsageHistory`, paket ailesi adıyla) veya bir masaüstü programının
  kullanımı (`NonPackagedUsageHistory`, yolu, dosya açıklaması ve dosyanın SHA-1 değeriyle); kullanıcının
  SID'i ve başlangıç ile bitiş zamanlarıyla birlikte. Ayrıca bir yetenek herkes için kapalıyken onu
  isteyen programları (`NonPackagedGlobalPromptHistory`, `PackagedGlobalPromptHistory`) ve her program
  yolu için görülen dosya ve program kimliklerini (`NonPackagedIdentityRelationship`) tutar. Diğer tüm
  değerler bir arama tablosundadır (`Capabilities`, `BinaryFullPaths`, `Users`, `AppNames` ve
  diğerleri); satırlar yalnızca kimlikleri (ID) tutar.
- **`CapabilityConsentStorage.db`** gizlilik ayarlarını tutar: bilgisayarın tamamı için açma/kapama
  ayarı (`SystemGlobal`), her kullanıcının kendi açma/kapama ayarı (`UserGlobal`), her kullanıcının
  masaüstü uygulamaları için açma/kapama ayarı (`ClassicGlobal`) ve her kullanıcının her paketlenmiş
  uygulama için ayarı (`App`).

Bir laboratuvar sanal makinesinde (Windows 11 derleme 26300) Windows, bir kullanım satırını yalnızca
kullanım bittiğinde ve her kullanım için bir satır olarak yazdı: konumu iki kez kullanan bir program iki
satır aldı. Veritabanı kopyalandığında hâlâ süren bir kullanım veritabanında yer almaz.

<span class="evidence-strength">En iyi sonuç:</span> bu yoldaki program veya paketlenmiş uygulama,
yeteneği başlangıç ve bitiş zamanları arasında, kullanıcının SID'i altında kullanmıştır. Satır,
programın kamerayla, mikrofonla veya konumla ne yaptığını ya da klavyenin başında kimin olduğunu
söylemez.

### Kayıt defterindeki ConsentStore anahtarları { #the-registrys-consentstore-keys }

Aynı ayarlar kayıt defterinde,
`Software\Microsoft\Windows\CurrentVersion\CapabilityAccessManager\ConsentStore\<capability>` altında da
bulunur: bilgisayarın tamamı için `HKLM` içinde; kullanıcının açma/kapama ayarı için her kullanıcının
`NTUSER.DAT` dosyasında; bunun altında masaüstü uygulamaları için bir `NonPackaged` alt anahtarı ve
her paket ailesi için ayrı bir alt anahtar bulunur. `Value` değerleri `Allow`, `Deny` veya `Prompt` olur; bunlar
veritabanındaki 1, 2 ve 3'tür. Veritabanından önce Windows burada her uygulamanın yalnızca son
kullanımını tutuyordu: paket ailesi veya masaüstü program yolu başına bir alt anahtarın (`#`, `\`
yerine geçer) `LastUsedTimeStart` ve `LastUsedTimeStop` değerlerinde FILETIME olarak.

`parse-sqlite capability-access`, `ConsentStore` anahtarlarını okumaz. Bunları
[`parse-registry read`](registry.md) ile okuyun:

```bash
juntei parse-registry read -f NTUSER.DAT --key-regex 'CapabilityAccessManager\\ConsentStore' \
  --qword-as-filetime -o consentstore.csv
```

## Konum ve toplama { #location-and-collection }

```text
C:\ProgramData\Microsoft\Windows\CapabilityAccessManager\CapabilityAccessManager.db
C:\ProgramData\Microsoft\Windows\CapabilityAccessManager\CapabilityAccessManager.db-wal
C:\ProgramData\Microsoft\Windows\CapabilityAccessManager\CapabilityAccessManager.db-shm
C:\ProgramData\Microsoft\Windows\CapabilityAccessManager\CapabilityConsentStorage.db
C:\ProgramData\Microsoft\Windows\CapabilityAccessManager\CapabilityConsentStorage.db-wal
C:\ProgramData\Microsoft\Windows\CapabilityAccessManager\CapabilityConsentStorage.db-shm
```

Bilgisayarın tüm kullanıcıları tek bir veritabanı çiftinde bulunur. Veritabanları SQLite'ın önceden
yazma günlüğü (write-ahead log, WAL) kipindedir ve hizmet onları açık tutar. Laboratuvar sanal
makinesinde testin bütün satırları yalnızca `CapabilityAccessManager.db-wal` içindeydi: o olmadan
veritabanı dosyasının tabloları boştu. `-wal` dosyalarını her zaman toplayın; `-shm` dosyaları yalnızca
günlüğün bir dizinidir ve gerekmez. Hizmet dosyaları açık tuttuğundan, onları bir birim gölge
kopyasından veya kilitli dosyaları okuyabilen bir toplayıcıyla kopyalayın. Klasör girdisi ve
`auto-parse`, iki veritabanını da herhangi bir derinlikte, yanlarındaki dosyalarla birlikte okur; tek
bir veritabanı için `-f` kullanın.

## Analist için uyarılar { #analyst-cautions }

- Zamanlar UTC olarak FILETIME değerleridir. `StartTime` kullanımın başladığı, `StopTime` bittiği
  zamandır; `DurationSeconds` ikisinin farkıdır. Başlangıçtan önce gelen bir bitiş korunur ve
  `Problems` içinde belirtilir.
- Satır, kullanım bittiğinde yazılır. Bilgisayar toplandığında hâlâ kayıt yapan bir programın o
  kullanım için satırı yoktur; aniden sonlanan bir programın da satırı olmayabilir.
- `AccessBlocked` değerinin 1 olması, ayarların engellediği bir kullanımı işaretler: testlerde böyle
  bir satırın yalnızca bitiş zamanı vardır ve süresi yoktur.
- Bir hizmetinki gibi SYSTEM olarak yapılan bir kullanımın `UserSid` değeri, laboratuvar sanal
  makinesinin veritabanında 0'dır; bu nedenle kaydında kullanıcı SID'i bulunmaz. Windows bir hizmet adı
  yazdıysa bu ad `ServiceName` içindedir. İyi bilinen SID'ler `User` içinde adlandırılır; yerel veya
  etki alanı hesabının SID'i bir ada çözülmez, çünkü veritabanı ad tutmaz.
- `AppName`, Windows'un dosyadan okuduğu hâliyle programın dosya açıklamasıdır; yeniden adlandırılmış
  veya sahte bir dosyada değiştirilmiş olabilir. `SHA1` (`FileID` değerinden) çalışan dosyayı tanımlar.
- Genel istem (global prompt) satırı, programın yetenek herkes için kapalıyken izin istediği anlamına
  gelir. Laboratuvar sanal makinesinde konum bilgisayarın tamamı için kapalıyken yapılan bir istek,
  `ShownTime` değeri olmayan bir satır yazdı: hiçbir istem gösterilmedi.
- Masaüstü uygulamalarının erişimini reddetmek, bir programın izin istemesini engellemedi: laboratuvar
  sanal makinesinde istek, hiçbir kullanım veya istem satırı oluşturmadan yalnızca programın dizelerini
  arama tablolarına yazdı.
- `Label`, `Context`, `AccessGUID` ve `ProgramID` saklandığı hâliyle korunur. Anlamları
  belgelenmemiştir; laboratuvar sanal makinesinin kullanımlarında 0'dı. `ProgramID`, Amcache'in program
  kimlikleriyle aynı biçimdedir.
- Adı `WithConsentID` ve `ShowGlobalPrompts` ile biten tablolar laboratuvar sanal makinesinde boştu:
  değerleri bir kapsam veya ayar adı olmadan sayı olarak korunur.
- `-wal` dosyası sayfaların eski sürümlerini tutar. Orada veya boş alanda kalan silinmiş satırlar;
  `Status` değeri `Deleted` olarak, bir güven düzeyi ve bulundukları yerle birlikte kurtarılır.
  Tablolarda hâlâ bulunan satırların önceki sürümleri (örneğin değişmeden önceki bir ayar) yazılmaz.
  Değerlerini tablonun tutamayacağı oyulmuş (carved) kayıtlar (tablonun yapısından yeniden
  oluşturulanlar) dışarıda bırakılır ve veritabanının sorunları arasında sayılır.

## Juntei ile ayrıştırma { #parse-with-juntei }

```text
Usage: juntei parse-sqlite capability-access <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Directory to search recursively for CapabilityAccessManager.db and
                         CapabilityConsentStorage.db
  -f, --file <FILE>      File path to one of the databases (its -wal file next to it is read too)

Output:
  -o, --output <FILE>       Save every record to this file
  -t, --output-type <TYPE>  csv (default), json or jsonl
  -C, --clobber             Overwrite the output file when saving
```

```bash
juntei parse-sqlite capability-access -d CapabilityAccessManager -o capability-access.csv
juntei parse-sqlite capability-access -f CapabilityAccessManager.db -t jsonl \
  | jq 'select(.RecordType == "Usage") | {StartTime, StopTime, Capability, BinaryPath, PackageFamilyName, UserSID}'
```

Varsayılan dosya biçimi CSV'dir. `-t csv`, `-t json` veya `-t jsonl` verilip `-o` verilmezse kayıtlar
stdout'a yazılır. İki seçenek de verilmezse yalnızca özet gösterilir. Var olan çıktının üzerine yazmak
için `-C` ekleyin. Çıktı, `-C` ile bile hiçbir zaman veritabanlarının ya da onların `-wal` veya `-shm`
dosyalarının üzerine yazılmaz.

Juntei veritabanlarını SQLite kullanmadan ve onları değiştirmeden okur; her `-wal` dosyasının işlenmiş
(committed) çerçevelerini SQLite'ın yapacağı gibi uygular. Her kullanım, istem ve kimlik satırı ile her
ayar için, bütün kimlikleri arama tablolarındaki değerlerle değiştirilmiş bir kayıt yazar; ardından
kurtarılan silinmiş satırları yazar. Tablolar ve sütunlar adlarına göre bulunur; bu sayede eski şema da
(`Context` ve `BinaryName` sütunları ile `PackagedGlobalPromptHistory` ve `BinaryNames` tabloları
olmayan şema) okunur. Juntei'nin yorumlamadığı sütunlar değerlerini `OtherColumns` içinde korur.

Özet; veritabanlarını (ve kaçına bir `-wal` dosyası uygulandığını), kullanımları, yetenek başına
kullanımları, uygulamaları ve programları, kullanıcı SID'lerini, engellenen kullanımları, kullanım
zamanlarının aralığını, istem ve kimlik satırlarını, ayarları, kurtarılan silinmiş satırları, işlenmemiş
veya geçersiz günlük çerçevelerinden gelen satırları ve sorunları sayar. `-wal` dosyası eksik, okunamaz
veya hasarlı olan bir veritabanı raporlanır ve okunabildiği kadarıyla okunur. Bu adlardan birini taşıyan
ama böyle bir veritabanı olmayan bir dosya raporlanır ve atlanır; diğerleri yine de okunur.

## Çıktı alanları { #output-fields }

| Alan | Yorumlama |
|---|---|
| `SourceFile` | Okunan veritabanı; girdi dizinine göre göreli yolu veya `-f` ile yalnızca adı. |
| `RecordType` | `Usage` (bir yeteneğin kullanımı), `GlobalPrompt` (yetenek herkes için kapalıyken yapılan bir istek), `Identity` (bir program yolunun dosya ve program kimlikleri) veya `Consent` (bir gizlilik ayarı). |
| `Table` | Satırın bulunduğu tablo. |
| `Status` | `Live` mevcut satırları, `Deleted` kurtarılan silinmiş satırları gösterir. `Uncommitted` onaylanmamış bir işlemden, `InvalidWAL` geçersiz bir günlük çerçevesinden gelir. Bu iki tür dışa aktarılır ancak silinen satır sayısına ve `super-timeline` çıktısına dahil edilmez. |
| `StartTime`, `StopTime` | Kullanımın başladığı ve bittiği zaman (UTC); `LastUsedTimeStart` ve `LastUsedTimeStop` değerlerinden. 0 olduğunda boştur. |
| `DurationSeconds` | İkisi de ayarlanmışsa ve bitiş başlangıçtan önce değilse, saniye cinsinden `StopTime` eksi `StartTime`. |
| `ShownTime` | Bir istem satırının `ShownTime` değeri (UTC): istemin gösterildiği zaman. 0 olduğunda boştur (hiçbir istem gösterilmedi). |
| `LastObservedTime` | Bir kimlik satırının `LastObservedTime` değeri (UTC). |
| `Capability` | Windows'un verdiği adla yetenek: `webcam`, `microphone`, `location`, `humanPresence`, `systemAIModels` ve diğerleri. |
| `AppType` | `Packaged` (paketlenmiş bir uygulama) veya `NonPackaged` (bir masaüstü programı). |
| `PackageFamilyName` | Paketlenmiş bir uygulamanın paket ailesi adı. |
| `BinaryPath`, `BinaryName` | Bir masaüstü programının tam yolu; bir istem satırında programın dosya adı. |
| `AppName` | Uygulamanın adı: bir masaüstü programı için dosya açıklaması, paketlenmiş bir uygulama için görünen adı. |
| `ServiceName` | Windows bir ad yazdıysa, yeteneği kullanan hizmet. |
| `UserSID`, `User`, `UserSource` | Saklandığı hâliyle kullanıcının SID'i. `User` yalnızca iyi bilinen SID'leri adlandırır (`UserSource` `WellKnownSID`); diğer SID'ler için boştur. |
| `AccessBlocked` | Ayarlar kullanımı engellediyse 1, engellemediyse 0. |
| `Scope`, `Setting`, `SettingValue` | Bir ayarın kapsamı (`System`, `User`, kullanıcının tüm masaüstü uygulamaları için `DesktopApps`, tek bir paketlenmiş uygulama için `App`), adı (`Allow`, `Deny`, `Prompt`) ve numarası. Diğer numaraların adı yoktur. |
| `ConsentID` | `WithConsentID` tablolarındaki bir satırın onay kimliği. |
| `FileID`, `SHA1` | Program dosyasının kimliği (`0000` ve ardından dosyanın SHA-1 değeri) ve bu SHA-1. |
| `ProgramID`, `AccessGUID`, `Label`, `Context` | Saklandığı hâliyle; kimlik sütunları 0 olduğunda boştur. |
| `RowID` | Satırın tablosundaki kimliği. Ayar tablolarında satır kimliği yoktur. |
| `OtherColumns` | Satırın yorumlanmayan sütunları, değerleriyle birlikte. |
| `Confidence`, `RecoveredFrom`, `LostColumns` | Kurtarılmış bir satır için: tablosuyla eşleşmesinden ne kadar emin olunduğu, kaydının nerede bulunduğu (sayfa, ofset, boş alan veya daha eski bir `-wal` çerçevesi) ve değerleri kaybolan sütunlar. |
| `Problems` | Arama tablosunda bulunmayan kimlikler, zaman olmayan zamanlar, başlangıçtan önce gelen bir bitiş ve hasar. Gizlemeyin. |

1980 sonrasına ait bir FILETIME olmayan bir zaman kendi alanına yazılmaz ve `Problems` içinde
belirtilir. JSON ve JSONL aynı alanları aynı sırada, türlü değerlerle tutar: sayılar sayı olarak kalır
ve eksik değerler `null` olur. `OtherColumns` bir nesne, `LostColumns` ise bir listedir.

## Zaman çizelgesi davranışı { #timeline-behavior }

`auto-parse`, kayıtları `ProcessExecution/CapabilityAccess.csv` (veya `.json`/`.jsonl`) olarak kaydeder
ve birleştirilmiş `-j` zaman çizelgesine ekler. `super-timeline`, bir kullanımın her zamanı için bir olay
oluşturur:

| Alan | Olay |
|---|---|
| `StartTime` | `Capability use started (<capability>)` |
| `StopTime` | `Capability use stopped (<capability>)` |

İkisi de `recorded_activity` olarak sınıflandırılır. Olayın yolu program yoludur, o yoksa paket ailesi
adıdır; kullanıcısı ise iyi bilinen ad, o yoksa SID'dir. İstem, kimlik ve ayar kayıtları yalnızca
ayrıştırılmış çıktıda kalır.

## İnceleme stratejisi { #investigation-strategy }

1. `RecordType` alanını `Usage` değerine göre süzün ve `StartTime` alanına göre sıralayın: vaka
   sırasında kamerayı, mikrofonu veya konumu hangi programların, ne kadar süre ve hangi SID altında
   kullandığını görün.
2. Olağandışı klasörlerdeki (`Users\<name>\AppData`, `ProgramData`, `Temp`) masaüstü programlarını ve
   mikrofonu veya kamerayı kullanan uzaktan erişim araçlarını arayın. `SHA1` değerini Amcache ve
   bilinen dosyalarla karşılaştırın.
3. Toplama anındaki ayarlar için `Consent` kayıtlarını, erişim kapalıyken izin isteyen programlar için
   `GlobalPrompt` kayıtlarını okuyun.
4. `Status` değeri `Deleted` olan satırlara bakın: bunlar Windows'un tablolardan kaldırdığı eski
   kullanımlardır.
5. [Prefetch](prefetch.md), [BAM](bam.md), [Amcache](amcache.md), [SRUM](srum.md) ve işlem
   oluşturma olaylarıyla doğrulayın.

## Test edilen sürümler { #tested-versions }

- Windows 11 derleme 26300 çalıştıran bir laboratuvar sanal makinesinin veritabanları (şema sürümleri
  1538 ve 257): PowerShell ve bir test programının bir kullanıcı olarak ve SYSTEM olarak yaptığı konum
  kullanımları, konum kapalıyken yapılan bir istek ve kayıt defterindeki `ConsentStore` anahtarlarıyla
  karşılaştırılan 14 ayar. Satırlar sanal makinenin tablo tanımlarıyla yeniden oluşturulmuştur ve
  sanal makinede olduğu gibi tamamı `-wal` dosyalarındadır.
- Sentetik veritabanları: her tablo, paketlenmiş uygulamalar, hiçbir yeri göstermeyen başvurular,
  engellenmiş bir kullanım, bir hizmetin kullanımı, silinmiş ve işlenmemiş satırlar, eski şema (1537)
  ile hasarlı, eksik ve başka türden dosyalar.
- dissect.target'ın test veritabanı (Edge ve Ses Kaydedici kullanımları), yerel olarak kullanıldı:
  değerler onun testiyle eşleşir.

Sonuçlar, Python'un `sqlite3` modülünün bağımsız bir okumasıyla karşılaştırıldı. Bkz.
[Ayrıştırıcı Doğrulaması](../resources/validation.md#capability-access-manager).

## Daha fazla ayrıntı { #further-details }

- [Microsoft — Policy CSP: Privacy (yeteneğe göre uygulama erişimi ayarları)](https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-privacy)
- [SQLite — Write-Ahead Logging](https://www.sqlite.org/wal.html)
- [dissect.target — Yetenek Erişim Yöneticisi eklentisi](https://github.com/fox-it/dissect.target/blob/main/dissect/target/plugins/os/windows/cam.py)
