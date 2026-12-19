# Windows Zaman Çizelgesi (ActivitiesCache.db) { #windows-timeline-activitiescachedb }

## Veritabanının kaydettikleri { #what-the-database-records }

Windows 10 sürüm 1803, Görev Görünümü'nün açık pencerelerin altında gösterdiği etkinlik geçmişi olan Zaman
Çizelgesi'ni (Timeline) ekledi. Bağlı Cihazlar Platformu kullanıcı hizmeti (`CDPUserSvc`) "etkinlikleri"
bir SQLite veritabanı olan `ActivitiesCache.db` içine kaydeder; bilgisayarda oturum açan her hesap için
ayrı bir veritabanı bulunur:

- açılan bir uygulama, dosya veya web sayfası (`ActivityType` 5, `Open`); uygulama bildirdiğinde
  belgenin yolu ve içerik URI'siyle birlikte;
- ön planda kullanılan bir uygulama (`ActivityType` 6, `AppInUse`); başlangıcı, bitişi ve kullanıcının
  uygulamada etkin olduğu saniyelerle birlikte;
- bir kopyalama veya yapıştırma (`ActivityType` 16, `CopyPaste`) ve bulut panosu kullanılıyorsa
  kopyalanan metnin kendisi (`ActivityType` 10, `Clipboard`);
- Windows'un burada tuttuğu ayarlar (`ActivityType` 11, `Settings`); örneğin gece ışığı, kalem ve Hızlı
  Ayarlar, ikili bir yük (payload) içinde.

Etkinlikleri `Activity` tablosu tutar. `ActivityOperation`, hesabın bulutuna yüklenmek üzere kuyruğa
alınmış değişiklikleri tutar: kuyruğa alınan her ekleme, güncelleme veya silme için bir satır.
`Activity_PackageId`, her etkinliğin hangi uygulama adlarıyla bulunabileceğini listeler.

"Etkinlik geçmişimi Microsoft'a gönder" seçeneği açıkken etkinlikler karşıya yükleniyor ve hesabın diğer
cihazlarının etkinlikleri bu veritabanına iniyordu. Microsoft, Temmuz 2021'de Microsoft hesapları için
yeni etkinlikleri karşıya yüklemeyi durdurdu; iş ve okul hesapları eşitlenmeye devam etti. Windows 11'de
Zaman Çizelgesi görünümü yoktur ve Windows 11'in Ocak 2024 güncelleştirmesi (KB5034204), etkinlik
geçmişini gönderme seçeneğini Windows 11 22H2 ve 23H2'den kaldırdı. Windows 11 veritabanını hâlâ yazar,
ancak daha az ve daha kısa ömürlü kayıtlarla.

<span class="evidence-strength">En iyi sonuç:</span> hesabın etkinlik geçmişi, etkinliği kaydedilen
uygulama, belge ve zamanlarla kaydetmiştir. Aynı hesabın başka bir cihazından eşitlenen bir etkinlik de
veritabanında bulunur: tek başına varlığı, veritabanının alındığı bilgisayarda herhangi bir şeyin
çalıştığını göstermez.

## Konum ve toplama { #location-and-collection }

```text
C:\Users\<user>\AppData\Local\ConnectedDevicesPlatform\<account folder>\ActivitiesCache.db
C:\Users\<user>\AppData\Local\ConnectedDevicesPlatform\<account folder>\ActivitiesCache.db-wal
C:\Users\<user>\AppData\Local\ConnectedDevicesPlatform\<account folder>\ActivitiesCache.db-shm
```

Hesap klasörünün adı hesabı belirtir: yerel bir hesap için `L.<name>`, bir iş veya okul (Microsoft
Entra ID) hesabı için `AAD.<identifier>` ve bir Microsoft hesabı için bir tanımlayıcı. Bir profil bunlardan
birden fazlasını barındırabilir.

Veritabanı SQLite'ın önceden yazma günlüğü (write-ahead log, WAL) kipindedir ve hizmet, kullanıcı oturum
açtığı sürece onu açık tutar. En yeni değişiklikler, SQLite onları veritabanı dosyasına kopyalayana kadar
yalnızca `ActivitiesCache.db-wal` içindedir. Windows 11'de dosyanın kendisi, tüm tabloları `-wal`
dosyasında bulunan tek bir boş sayfadan ibaret olabilir. Veritabanının yanındaki `-wal` dosyasını her
zaman toplayın; `-shm` dosyası yalnızca günlüğün bir dizinidir ve günlüğü okumak için gerekmez. Klasör
girdisi ve `auto-parse`, herhangi bir derinlikteki her `ActivitiesCache.db` dosyasını yanındaki
dosyalarla birlikte okur; tek bir veritabanı için `-f` kullanın.

## Analist için uyarılar { #analyst-cautions }

- Eşitlenen bir etkinlik, hesabın başka bir cihazından gelmiş olabilir. `PlatformDeviceID`, etkinliği
  kaydeden cihazı tanımlar: hiç eşitleme yapmamış bir bilgisayarda her etkinlik aynı değeri taşır. Dolu
  bir `CreatedInCloud` zamanı, kaydın hesabın bulutundan geçtiğini gösterir. `IsLocalOnly` değerinin 1
  olması, bu cihazda tutulan ve hiç karşıya yüklenmemiş bir etkinliği işaretler.
- Bir `Open` etkinliğinin `StartTime` değeri, uygulamanın etkinliği bildirdiği zamandır; bu genellikle
  dosyanın veya sayfanın açıldığı andır. Bir `AppInUse` etkinliğinin `EndTime` değeri, kısa duraklamaları
  içerebilen bir ön plan dönemini kapatır (yükün `MergedGap` değeri; örneklerde 600 saniye).
  `ActiveDurationSeconds`, kullanıcının bu dönemde etkin olduğu saniyeleri sayar ve `EndTime` eksi
  `StartTime` farkından kısa olabilir.
- `LastModifiedTime` ve `LastModifiedOnClient`, kaydın sırasıyla hizmet tarafından ve onu kaydeden
  cihazda en son değiştirildiği zamanlardır. Kullanımdaki bir uygulamanın etkinliği sürdüğü müddetçe
  güncellenir; bu nedenle bu zamanlar etkinliğin başlangıcına değil, sonuna yakındır.
- `ExpirationTime`, Windows'un kaydı sileceği zamandır. Genellikle diğer zamanlardan ileridedir: açılan
  dosyalar ve kullanımdaki uygulamalar için etkinlikten 30 gün, kopyalama ve yapıştırmalar için 7 gün,
  örneklerdeki ayarlar için ise yıllar sonra. Süresi dolan kayıtlar silinir; bu nedenle açılan dosyalar ve
  kullanımdaki uygulamalar yaklaşık son 30 günü kapsar.
- Kabuk, başlatılan ve kullanılan her programı kaydeder. Açılan dosyalar ve sayfalar ise yalnızca
  bunları bildiren uygulamalar için görünür; örneğin Not Defteri, Office ve eski Edge.
- `Clipboard` etkinlikleri kopyalanan metni tutar; bu metin bir parola veya başka hassas bir veri
  olabilir.
- `App`, kaydedildiği hâliyle uygulama tanımlayıcısıdır. Bilinen bir klasör GUID'iyle başlayan bir yol
  (`{1AC14E77-…}\notepad.exe`), `AppPath` içinde klasörün varsayılan yoluna çözülür
  (`%windir%\system32\notepad.exe`); gerçek klasör farklı olabilir.
- `ActivityStatus` değerinin 3 olması ve bekleyen bir `OperationType` 3 (`Deleted`), henüz
  tamamlanmamış bir silmeyi kaydeder.
- `-wal` dosyası sayfaların eski sürümlerini tutar. Orada veya boş alanda kalan silinmiş `Activity` ve
  `ActivityOperation` satırları; `Status` değeri `Deleted` olarak, bir güven düzeyi ve bulundukları yerle
  birlikte kurtarılır. Tabloda hâlâ bulunan etkinliklerin önceki sürümleri (uzamadan önceki bir kullanım
  dönemi) yazılmaz. Kurtarma güveni genellikle `Low` olur; çünkü GUID sütunları bayt tutar ve SQLite,
  `GUID` olarak bildirilmiş bir sütunda bunu beklemez.

## Juntei ile ayrıştırma { #parse-with-juntei }

```text
Usage: juntei parse-sqlite activities-cache <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Directory to search recursively for Windows Timeline databases
                         (ActivitiesCache.db)
  -f, --file <FILE>      File path to one ActivitiesCache.db (its -wal file next to it is read too)

Output:
  -o, --output <FILE>       Save every record to this file
  -t, --output-type <TYPE>  csv (default), json or jsonl
  -C, --clobber             Overwrite the output file when saving
```

```bash
juntei parse-sqlite activities-cache -d Users -o timeline-activities.csv
juntei parse-sqlite activities-cache -f ActivitiesCache.db -t jsonl \
  | jq 'select(.ActivityTypeName == "Open") | {StartTime, App, DisplayText, Description}'
```

Varsayılan dosya biçimi CSV'dir. `-t csv`, `-t json` veya `-t jsonl` verilip `-o` verilmezse kayıtlar
stdout'a yazılır. İki seçenek de verilmezse yalnızca özet gösterilir. Var olan çıktının üzerine yazmak
için `-C` ekleyin. Çıktı, `-C` ile bile hiçbir zaman veritabanının ya da onun `-wal` veya `-shm`
dosyasının üzerine yazılmaz.

Juntei veritabanını SQLite kullanmadan ve onu değiştirmeden okur; `-wal` dosyasının işlenmiş
(committed) çerçevelerini SQLite'ın yapacağı gibi uygular. Her `Activity` satırı ve her
`ActivityOperation` satırı için, aynı etkinliğin `Activity_PackageId` satırlarıyla birlikte bir kayıt
yazar; ardından kurtarılan silinmiş satırları yazar. Tablolar ve sütunları adlarına göre bulunur; bu
sayede daha az sütunlu eski Windows 10 şemaları da daha fazla sütunlu yeni şemalar da okunur. Juntei'nin
yorumlamadığı sütunlar değerlerini `OtherColumns` içinde korur.

Özet; veritabanlarını (ve kaçına bir `-wal` dosyası uygulandığını), hesapları, etkinlikleri, bekleyen
işlemleri ve kurtarılan silinmiş satırları, türe göre etkinlikleri, yalnızca yerel etkinlikleri, bulutta
oluşturulanları, cihaz tanımlayıcılarını, başlangıç zamanlarının aralığını, hiç zamanı olmayan kayıtları
ve sorunları sayar. `-wal` dosyası eksik, okunamaz veya hasarlı olan bir veritabanı raporlanır ve
okunabildiği kadarıyla okunur. `ActivitiesCache.db` adını taşıyan ama Zaman Çizelgesi veritabanı olmayan
bir dosya raporlanır ve atlanır; diğer veritabanları yine de okunur.

## Çıktı alanları { #output-fields }

| Alan | Yorumlama |
|---|---|
| `SourceFile` | Okunan veritabanı; girdi dizinine göre göreli yolu veya `-f` ile yalnızca adı. |
| `User`, `UserSource` | Kullanıcı: veritabanının yolundaki profil klasörü (`ProfilePath`) ya da, bu yoksa, bir `L.<name>` hesap klasöründeki ad (`AccountFolder`). |
| `AccountFolder` | `ConnectedDevicesPlatform` içinde veritabanını barındıran klasör: `L.<name>`, `AAD.<identifier>` veya bir Microsoft hesabı tanımlayıcısı. |
| `RecordType` | `Activity` veya `ActivityOperation` (karşıya yüklenmek üzere kuyruğa alınmış bir değişiklik). |
| `Status` | `Live` mevcut satırları, `Deleted` kurtarılan silinmiş satırları gösterir. `Uncommitted` onaylanmamış bir işlemden, `InvalidWAL` geçersiz bir günlük çerçevesinden gelir. Bu iki tür dışa aktarılır ancak silinen satır sayısına ve `super-timeline` çıktısına dahil edilmez. |
| `StartTime`, `EndTime` | Etkinliğin başladığı ve bittiği zaman (UTC). Ayarlanmamışsa `EndTime` boştur. |
| `ActiveDurationSeconds` | Yükün `activeDurationSeconds` değeri: kullanıcının kullanımdaki bir uygulamada etkin olduğu saniyeler. |
| `ActivityType`, `ActivityTypeName` | Tür numarası ve bilindiği durumlarda adı: 5 `Open`, 6 `AppInUse`, 10 `Clipboard`, 11 `Settings`, 16 `CopyPaste`. Diğer numaraların adı yoktur. |
| `App`, `AppPlatform` | `AppId` içindeki uygulama: platforma göre boş olmayan ilk girdi (`packageId`, `x_exe_path`, `windows_win32`, `windows_universal`, `alternateId`, ardından diğerleri) ve o platform. |
| `AppPath` | Baştaki bilinen klasör GUID'i klasörün varsayılan yoluna çözülmüş hâliyle `App`; tam bir yol olduğu gibi kalır; `Microsoft.Windows.Explorer` gibi bir uygulama adı için boştur. |
| `AppDisplayName`, `DisplayText`, `Description`, `ContentURI` | Yükün `appDisplayName`, `displayText`, `description` (çoğu zaman belgenin yolu) ve `contentUri` (dosya veya sayfa; bir dosya için birim ve nesne tanımlayıcılarıyla birlikte) değerleri. |
| `PayloadType`, `UserTimezone` | Yükün `type` değeri (kullanımdaki bir uygulama için `UserEngaged`) ve `userTimezone`: kaydedildiği andaki saat dilimi ayarı. |
| `ClipboardText` | base64'ten çözülmüş `ClipboardPayload` metni. |
| `Group`, `Tag` | Saklandığı hâliyle `Group` (bir kopyalama veya yapıştırma için `Copy` ya da `Paste`) ve `Tag`. |
| `ActivityStatus`, `ActivityStatusName` | 1 `Active`, 2 `Updated`, 3 `Deleted`, 4 `Ignored`. |
| `OperationType`, `OperationTypeName` | Bekleyen bir işlem için, aynı adlarla: karşıya yüklemenin ne yapacağı. |
| `OperationOrder` | Bekleyen bir işlemin yükleme kuyruğundaki yeri. Kuyruk boşaldığında SQLite numaraları yeniden kullanır. |
| `IsLocalOnly` | Yalnızca bu cihazda tutulan bir etkinlik için 1. |
| `CreatedInCloud` | Bulut hizmetinin kaydı oluşturduğu zaman (UTC); buluttan hiç geçmemiş bir kayıt için boştur. |
| `PlatformDeviceID` | Etkinliği kaydeden cihazın tanımlayıcısı. |
| `LastModifiedTime` | Hizmetin kaydı en son değiştirdiği zaman (UTC). |
| `LastModifiedOnClient`, `OriginalLastModifiedOnClient` | Kaydın onu kaydeden cihazda en son değiştirildiği zaman ve kayıtla birlikte saklanan, bu türden daha önceki zaman (UTC). |
| `ExpirationTime`, `LocalExpirationTime` | Windows'un kaydı her yerde ve yalnızca bu cihazda sileceği zaman (UTC). |
| `CreatedTime`, `OperationExpirationTime` | Bekleyen bir işlemin kuyruğa alındığı ve süresinin dolacağı zaman (UTC). |
| `ID` | Etkinliğin tanımlayıcısı; Windows'un sakladığı biçimde okunan bir GUID (ilk üç grup little-endian). Baytları dosyadaki sırasıyla yazdıran araçlar bu grupları ters çevrilmiş olarak gösterir. |
| `ParentActivityID` | Bu etkinliğin ait olduğu etkinlik; örneğin bir kopyalamanın içinde yapıldığı kullanım dönemi. Yoksa boştur. |
| `AppActivityID`, `GroupAppActivityID`, `MatchID`, `EnterpriseID` | Uygulamanın veya hizmetin etkinliğe verdiği tanımlayıcılar, saklandığı hâliyle. |
| `PackageID-Hash` | `PackageIdHash`: uygulama kimliğinin bir karması (hash). |
| `Priority`, `ETag`, `UserActionState`, `IsRead` | Saklandığı hâliyle. `ETag` veritabanındaki her değişiklikle büyür: aradaki boşluklar, o zamandan beri değiştirilmiş veya silinmiş satırları gösterir. |
| `AppID` | Saklandığı hâliyle `AppId` JSON'u. |
| `PackageIDs` | Etkinliğin `Activity_PackageId` satırları; `platform: name` biçiminde, CSV'de ` \| ` ile birleştirilir. |
| `Payload`, `ClipboardPayload`, `OriginalPayload` | Saklandığı hâliyle yükler (JSON veya bir ayar etkinliğinin base64 metni). |
| `OtherColumns` | Satırın yorumlanmayan sütunları, değerleriyle birlikte (örneğin `DdsDeviceId`, `CorrelationVector`, `ThrottleReleaseTime`). |
| `Confidence`, `RecoveredFrom`, `LostColumns` | Kurtarılmış bir satır için: tablosuyla eşleşmesinden ne kadar emin olunduğu, kaydının nerede bulunduğu (sayfa, ofset, boş alan veya daha eski bir `-wal` çerçevesi) ve değerleri kaybolan sütunlar. |
| `Problems` | Kodu çözülemeyen değerler, zaman olmayan zamanlar ve hasar. Gizlemeyin. |

Zamanlar saklandığı gibi yazılır: UTC olarak Unix saniyeleri. Sıfır, ayarlanmamış anlamına gelir ve boş
bir alan verir. Zaman olmayan bir değer (negatif ya da saniye olamayacak kadar büyük) kendi alanına
yazılmaz ve `Problems` içinde belirtilir.

JSON ve JSONL aynı alanları aynı sırada, türlü değerlerle tutar: sayılar sayı olarak kalır ve eksik
değerler `null` olur. `PackageIDs`, `Platform`, `PackageName` ve `ExpirationTime` alanlarını içeren
nesnelerden oluşan bir listedir; `OtherColumns` bir nesne, `LostColumns` ise bir listedir.

## Zaman çizelgesi davranışı { #timeline-behavior }

`auto-parse`, kayıtları `ProcessExecution/ActivitiesCache.csv` (veya `.json`/`.jsonl`) olarak kaydeder ve
birleştirilmiş `-j` zaman çizelgesine ekler. `super-timeline`, ayarlanmış her zaman için bir olay
oluşturur:

| Alan | Olay |
|---|---|
| `StartTime` | `Windows Timeline activity start (<type>)` |
| `EndTime` | `Windows Timeline activity end (<type>)` |
| `LastModifiedTime` | `Windows Timeline activity last modified` |
| `LastModifiedOnClient` | `Windows Timeline activity last modified on the client device` |
| `OriginalLastModifiedOnClient` | `Windows Timeline activity originally last modified on the client device` |
| `CreatedInCloud` | `Windows Timeline activity created in the cloud` |
| `ExpirationTime`, `LocalExpirationTime` | `Windows Timeline activity expiration (scheduled removal)`, `… local expiration (scheduled removal)` |
| `CreatedTime` | `Windows Timeline pending operation created` |
| `OperationExpirationTime` | `Windows Timeline pending operation expiration (scheduled removal)` |

`<type>`, tür adı veya `type <number>` olur. Bekleyen bir işlemin etkinlik zamanları
`Windows Timeline pending operation: activity start (<type>)` vb. biçiminde etiketlenir. Başlangıç ve
bitiş `recorded_activity`; değiştirme ve bulut zamanları `activity_metadata`; süre sonları ise
`configuration_metadata` olarak sınıflandırılır: bunlar, gerçekleşmiş hiçbir şeyi tanımlamayan planlanmış
zamanlardır. Olayın yolu içerik URI'sidir; o yoksa uygulamadır. Hiç zamanı olmayan bir kayıt
ayrıştırılmış çıktıda kalır ve zamanı olmayan kayıt olarak sayılır.

## İnceleme stratejisi { #investigation-strategy }

1. Önce `AccountFolder` ve `PlatformDeviceID` alanlarını denetleyin: cihaz tanımlayıcılarını sayın ve
   geri kalanını bu bilgisayardaki etkinlik olarak okumadan önce diğer cihazların etkinliklerini ve
   `CreatedInCloud` değeri olanları ayırın.
2. `ActivityTypeName` alanını `Open` değerine göre süzün; açılan dosyalar için `Description` ve
   `ContentURI` alanlarını, uygulama için `App` veya `AppPath` alanını okuyun.
3. Bir programın ne kadar süre kullanıldığını görmek için `AppInUse` dönemlerini,
   `ActiveDurationSeconds` değerlerini ve dönemlerin `EndTime` değerini kullanın; ardından `CopyPaste`
   etkinliklerinin `ParentActivityID` değerini ait oldukları dönemle eşleştirin.
4. `Status` değeri `Deleted` olan satırlara ve `ActivityStatusName` değeri `Deleted` olanlara bakın:
   bunlar Zaman Çizelgesi'nden veya hizmet tarafından kaldırılan etkinliklerdir.
5. [Prefetch](prefetch.md), [UserAssist](userassist.md), [Jump Lists](jump-lists.md), [LNK](lnk.md) ve
   `$MFT` ile doğrulayın. İçerik URI'sindeki birim ve nesne tanımlayıcıları, LNK dosyalarının kaydettiği
   nesne tanımlayıcılarıyla karşılaştırılabilir.

## Test edilen sürümler { #tested-versions }

Testler DFIR Artifact Museum'un herkese açık veritabanlarını kullanır; sonuçlar Python'un `sqlite3`
modülü, dissect.database ve Plaso tarafından bağımsız olarak okunmuştur:

- Her şeyi veritabanı dosyasında bulunan Windows 10 (şema sürümü 29) ve etkinliklerinin çoğu `-wal`
  dosyasında bulunan Windows 10 (şema sürümü 28).
- Veritabanı dosyası boş bir sayfa olan ve tablolarının tamamı `-wal` dosyasında bulunan Windows 11
  (şema sürümü 29).
- Sentetik veritabanları: Windows 10 1803 şeması, bekleyen işlemler, pano metni, silinmiş etkinlikler ve
  işlemler, bilinmeyen sütunlar ve türler ile hasarlı, eksik ve başka türden dosyalar.

## Daha fazla ayrıntı { #further-details }

- [Microsoft — Windows etkinlik geçmişi ve gizliliğiniz](https://support.microsoft.com/en-us/windows/windows-activity-history-and-your-privacy-2b279964-44ec-8c2f-e0c2-6779b07d2cbd)
- [Microsoft — KNOWNFOLDERID](https://learn.microsoft.com/en-us/windows/win32/shell/knownfolderid)
- [SQLite — Write-Ahead Logging](https://www.sqlite.org/wal.html)
- [Plaso — Windows Timeline ayrıştırıcısı](https://github.com/log2timeline/plaso/blob/main/plaso/parsers/sqlite_plugins/windows_timeline.py)
- [Velociraptor — SQLiteHunter ActivitiesCache tanımı](https://github.com/Velocidex/SQLiteHunter/blob/master/definitions/Windows_ActivitiesCache.yaml)
- [artifacts-kb — ActivitiesCache veritabanı](https://artifacts-kb.readthedocs.io/en/latest/sources/windows/ActivitiesCacheDatabase.html)
- [Salt4n6 — Windows 10 Timeline forensic artefacts](https://salt4n6.com/2018/05/03/windows-10-timeline-forensic-artefacts/)
- [kacos2000 — WindowsTimeline](https://github.com/kacos2000/WindowsTimeline)
