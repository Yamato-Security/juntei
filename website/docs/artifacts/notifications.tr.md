# Windows Bildirimleri (wpndatabase.db) { #windows-notifications-wpndatabasedb }

## Veritabanının kaydettikleri { #what-the-database-records }

Uygulamalar; toast bildirimleri göstermek, Başlangıç kutucuklarını ve rozetlerini güncellemek ve ham
(raw) anında iletme bildirimleri almak için Windows Anında İletme Bildirimi Platformu'nu (Windows Push
Notification Platform) kullanır. Her kullanıcının Windows Anında İletme Bildirimleri Kullanıcı Hizmeti
(`WpnUserService_<id>`) bunları kullanıcının profilindeki bir SQLite veritabanında, `wpndatabase.db`
içinde tutar:

- `Notification`: Windows'un tuttuğu her bildirim için bir satır; türü (`toast`, `tile`, `badge` veya
  `raw`; `toastCondensed`, bir yer tutucuya indirgenmiş bir toast bildirimini işaretler), uygulamanın
  sağladığı XML yükü (bir toast bildiriminin gösterdiği başlık ve metin, başlatma bağımsız değişkeni,
  görselleri ve düğmeleri), uygulamanın etiketi ve grubu, geldiği ve süresinin dolacağı zamanla birlikte;
- `NotificationHandler`: platforma kayıtlı her uygulama için bir satır (uygulama kimliği: bir
  AppUserModelID, uygulamasıyla birlikte bir paket aile adı veya bir masaüstü programının yolu); türü ve
  satırın oluşturulduğu ve en son değiştirildiği zamanla birlikte;
- `HandlerSettings` ve `HandlerAssets`: her uygulamanın bildirim ayarları ve varlıkları (assets);
- `NotificationData`: bir uygulamanın bir toast bildirimine bağladığı değerler; örneğin bir ilerleme
  çubuğunun değeri ve başlığı;
- `WNSPushChannel`: uygulamaların Windows Anında İletme Bildirimi Hizmetleri (WNS) ile açtığı bulut
  anında iletme kanalları; URI'leri ve zamanlarıyla birlikte;
- `TimedNotification` (Windows 11) ve `TransientTable`: zamanlayıcılar ve teslim ayrıntıları; genellikle
  boştur;
- `Metadata`: Windows'un her uygulama için her türden kaç bildirim tuttuğu.

Bir bildirim, süresi dolana veya kullanıcı, uygulama ya da uygulamanın sınırı onu kaldırana kadar
tabloda kalır. Laboratuvar sanal makinesinde bir toast bildiriminin süresi, uygulama başka bir zaman
ayarlamadıkça geldikten üç gün sonra doldu; bildirimi kapatmak veya kaldırmak satırını sildi; uygulama
başına 20 toast bildirimi aşıldığında (`toast:maxCount`) Windows en eski toast bildirimlerini; kimliği,
etiketi, grubu ve zamanları koruyan ancak yükü olmayan `toastCondensed` satırlarıyla değiştirdi. Bir
toast bildirimini aynı etiket ve gruba sahip bir başkasıyla değiştirmek eski satırı sildi ve yeni bir
kimlikle yeni bir satır yazdı. Zamanlanmış bir toast bildirimi ancak Windows onu teslim ettiğinde
yazıldı. Paketlenmemiş masaüstü uygulamalarının kutucukları ve rozetleri saklanmadı.

<span class="evidence-strength">En iyi sonuç:</span> Windows bildirimi geliş zamanında uygulamadan,
uygulamanın verdiği metin ve eylemlerle birlikte almıştır. Bildirimin varlığı, kullanıcının onu
gördüğünü, okuduğunu veya ona göre bir şey yaptığını göstermez; metin de uygulamanın yazdığı metindir.

## Konum ve toplama { #location-and-collection }

```text
C:\Users\<user>\AppData\Local\Microsoft\Windows\Notifications\wpndatabase.db
C:\Users\<user>\AppData\Local\Microsoft\Windows\Notifications\wpndatabase.db-wal
C:\Users\<user>\AppData\Local\Microsoft\Windows\Notifications\wpndatabase.db-shm
```

Veritabanı SQLite'ın önceden yazma günlüğü (write-ahead log, WAL) kipindedir ve hizmet, kullanıcı oturum
açtığı sürece onu açık tutar. En yeni değişiklikler, SQLite onları veritabanı dosyasına kopyalayana kadar
yalnızca `wpndatabase.db-wal` içindedir; bu, varsayılan olarak günlük yaklaşık 1.000 sayfaya ulaştığında
olur: laboratuvar sanal makinesinde bir test oturumunun tüm toast bildirimleri hâlâ yalnızca `-wal`
dosyasındaydı. Veritabanının yanındaki `-wal` dosyasını her zaman toplayın; `-shm` dosyası yalnızca
günlüğün bir dizinidir. Açık dosyaların dosya sistemi zamanları içeriklerinin gerisinde kalabilir; bu
nedenle bildirimleri bu zamanlara göre tarihlendirmeyin. Klasör girdisi ve `auto-parse`, herhangi bir
derinlikteki her `wpndatabase.db` dosyasını yanındaki dosyalarla birlikte okur; tek bir veritabanı için
`-f` kullanın.

Windows 10'un ilk derlemeleri bildirimleri aynı klasördeki farklı bir dosyada, `appdb.dat` içinde
tutuyordu. Juntei bu dosyayı okumaz.

## Analist için uyarılar { #analyst-cautions }

- `ArrivalTime`, Windows'un bildirimi sakladığı zamandır: laboratuvar sanal makinesinde, uygulamanın
  çağrısından hemen önce ve hemen sonra kaydedilen zamanların arasına düştü. Zamanlanmış bir toast
  bildirimi için teslim zamanıdır.
- `ExpiryTime` planlanmış bir son tarihtir: uygulamanın `ExpirationTime` değeri, o yoksa (laboratuvar
  sanal makinesinde) gelişten üç gün sonrası. Toplama anında geçmişte kalan bir zaman, Windows'un satırı
  henüz kaldırmadığı anlamına gelir.
- `BootTime`, bildirimin geldiği önyüklemedir (`BootId`; laboratuvar sanal makinesinde WMI'nin bildirdiği
  önyükleme zamanıyla eşleşen bir FILETIME). `ExpiresOnReboot`, uygulama bildirimin bir sonraki yeniden
  başlatmada bildirim merkezinden kalkmasını istediğinde ayarlanır.
- Bir işleyicinin (handler) `HandlerCreatedTime` değeri, uygulamanın platforma ilk kaydolduğu zamandır
  (laboratuvar sanal makinesinde, yeni bir uygulama kimliğinin ilk toast bildirimi); `HandlerModifiedTime`
  ise satırının en son değiştiği zamandır. Bunlar UTC olarak metin biçiminde yazılır. Bir işleyici
  bildirimlerinden uzun yaşar; bu nedenle bildirimler çoktan gittikten sonra bile bir uygulamanın
  bildirim gönderdiğini gösterebilir.
- Başlık, gövde ve görseller, uygulamanın yüke koyduklarıdır. Uygulama kimliğini bildirimi gönderen
  program seçer: laboratuvar test verilerinde olduğu gibi, herhangi bir program PowerShell'in kimliği veya
  uydurma bir kimlik altında toast bildirimi gönderebilir.
- `DisplayTimestamp`, uygulamanın göstermek için seçtiği bir zamandır; bildirimin geldiği zaman değildir.
  Saat dilimi olmayan bir değer yazıldığı gibi tutulur.
- `toastCondensed` satırlarında metin yoktur. Bunların yerini aldığı tam toast bildirimi, silinmiş bir
  satır olarak kalmış olabilir.
- Kullanıcının veya uygulamanın kaldırdığı bildirimler tabloda yoktur. Boş alanda veya `-wal` dosyasının
  eski sayfalarında kalan silinmiş satırlar; `Status` değeri `Deleted` olarak, bir güven düzeyi ve
  bulundukları yerle birlikte kurtarılır. Güven düzeyleri genellikle `Low` olur; bir satıra uyan ama
  geçerli bir zaman içermeyen bir yapı bunu `Problems` içinde belirtir. Hâlâ canlı olan satırların önceki
  sürümleri (aynı kimlik ve tür) yazılmaz.
- `HandlerSettings` anahtarları Microsoft tarafından belgelenmemiştir ve saklandığı gibi tutulur.
  Laboratuvar sanal makinesindeki yeni bir masaüstü uygulamasında `s:toast` ve `s:banner` 1 olarak
  ayarlıydı.
- Anında iletme kanalı URI'leri, uygulamanın bulut hizmeti için erişim belirteçleri taşır. Bunları hassas
  veri olarak ele alın.
- `DataVersion` saklandığı gibi tutulur. Laboratuvar sanal makinesinde Windows, bağlı veri içeren bir
  toast bildiriminden sonra bu değeri her satırda yeniden yazdı.

## Juntei ile ayrıştırma { #parse-with-juntei }

```text
Usage: juntei parse-sqlite notifications <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Directory to search recursively for Windows notification databases
                         (wpndatabase.db)
  -f, --file <FILE>      File path to one wpndatabase.db (its -wal file next to it is read too)

Output:
  -o, --output <FILE>       Save every record to this file
  -t, --output-type <TYPE>  csv (default), json or jsonl
  -C, --clobber             Overwrite the output file when saving
```

```bash
juntei parse-sqlite notifications -d Users -o notifications.csv
juntei parse-sqlite notifications -f wpndatabase.db -t jsonl \
  | jq 'select(.RecordType == "Notification") | {ArrivalTime, AppID, Title, Body, Launch}'
```

Varsayılan dosya biçimi CSV'dir. `-t csv`, `-t json` veya `-t jsonl` verilip `-o` verilmezse kayıtlar
stdout'a yazılır. İki seçenek de verilmezse yalnızca özet gösterilir. Var olan çıktının üzerine yazmak
için `-C` ekleyin. Çıktı, `-C` ile bile hiçbir zaman veritabanının ya da onun `-wal` veya `-shm`
dosyasının üzerine yazılmaz.

Juntei veritabanını SQLite kullanmadan ve onu değiştirmeden okur; `-wal` dosyasının işlenmiş
(committed) çerçevelerini SQLite'ın yapacağı gibi uygular. `RecordType` sütunu olan tek bir dosya yazar:

- `Notification`: her `Notification` satırı için bir kayıt; işleyicisinin uygulama kimliği, türü ve
  zamanları ile `NotificationData` değerleriyle birlikte;
- `Handler`: her `NotificationHandler` satırı için bir kayıt (bildirimi olmayan uygulamalar için de);
  kaç canlı bildirimi olduğu, ayarları ve varlıklarıyla birlikte;
- `PushChannel` ve `TimedNotification`: bu tabloların her satırı için bir kayıt; işleyicinin uygulama
  kimliğiyle birlikte;

ardından kurtarılan silinmiş satırları yazar. İşleyiciler ve kanallar azdır; onları bildirimlerle aynı
dosyada tutmak her uygulamanın bağlamını tek bir tabloda bir arada tutar; ayırmak için `RecordType`
alanına göre süzün. Tablolar ve sütunları adlarına göre bulunur; bu sayede hem Windows 10 hem de
Windows 11 şemaları okunur; yorumlanmayan sütunlar değerlerini `OtherColumns` içinde korur.

Yük XML'i, belge türü bildirimi (document type declaration) olmadan ve boyutu, derinliği ve öğe sayısı
için konan sınırlar içinde okunur. Başlık, metni olan ilk bağlamanın (binding) ilk metnidir; gövde ise
o bağlamanın geri kalan metnidir; atıf (attribution) olarak yerleştirilen metin ayrı tutulur. Bir kutucuk
metnini her boyut için ayrı bir bağlamada tekrarlar; bu nedenle yalnızca ilki okunur, ancak hepsinin
şablonları listelenir. İyi biçimlendirilmemiş bir yük, hasardan önce okunanı korur ve `Problems` içine bir
not düşülür. Ham bildirimler uygulamanın kendi verilerini taşır; bu veriler saklandığı gibi tutulur ve
XML olarak okunmaz.

Özet; veritabanlarını (ve kaçına bir `-wal` dosyası uygulandığını), kullanıcıları, şema sürümlerini, türe
göre bildirimleri, bildirimi olan uygulamaları, işleyicileri, anında iletme kanallarını, kurtarılan
silinmiş satırları, geliş zamanlarının aralığını, hiç zamanı olmayan kayıtları ve sorunları sayar. `-wal`
dosyası eksik, okunamaz veya hasarlı olan bir veritabanı raporlanır ve okunabildiği kadarıyla okunur.
`wpndatabase.db` adını taşıyan ama bildirim veritabanı olmayan bir dosya raporlanır ve atlanır; diğer
veritabanları yine de okunur.

## Çıktı alanları { #output-fields }

| Alan | Yorumlama |
|---|---|
| `SourceFile` | Okunan veritabanı; girdi dizinine göre göreli yolu veya `-f` ile yalnızca adı. |
| `User`, `UserSource` | Kullanıcı: veritabanının yolundaki profil klasörü (`ProfilePath`). Bir profil klasörünün dışındaki bir veritabanı için boştur. |
| `RecordType` | `Notification`, `Handler`, `PushChannel` veya `TimedNotification`. |
| `Status` | `Live` mevcut satırları, `Deleted` kurtarılan silinmiş satırları gösterir. `Uncommitted` onaylanmamış bir işlemden, `InvalidWAL` geçersiz bir günlük çerçevesinden gelir. Bu iki tür dışa aktarılır ancak silinen satır sayısına ve `super-timeline` çıktısına dahil edilmez. |
| `ArrivalTime`, `ExpiryTime` | Bildirimin geldiği ve süresinin dolacağı zaman (UTC). |
| `NotificationType` | Saklandığı hâliyle `toast`, `tile`, `badge`, `raw` veya `toastCondensed`. |
| `AppID`, `HandlerType` | İşleyicinin uygulama kimliği ve türü: `app:desktop` (bir masaüstü programı veya onun kaydettiği bir uygulama kimliği), `app:immersive` (paketlenmiş bir uygulama) veya `app:system` (bir Windows bileşeni). |
| `Title`, `Body`, `Attribution` | Yükün metni: ilk satır; satır sonlarıyla birleştirilmiş diğer satırlar; atıf olarak yerleştirilen metin. |
| `Launch`, `ActivationType`, `Scenario` | Kök öğenin `launch` bağımsız değişkeni (toast bildirimine tıklamanın neyi açtığı veya uygulamaya ne aktardığı), `activationType` ve `scenario` değerleri (örneğin `reminder`, `alarm` veya `incomingCall`). |
| `Template` | Her bağlamanın şablonu, `, ` ile birleştirilir: çoğu toast bildirimi için `ToastGeneric`, bir kutucuk için ise boyutları; örneğin `TileSmall, TileMedium, TileWide`. |
| `ImageSources` | Her görselin `src` değeri; CSV'de ` \| ` ile birleştirilir. |
| `Actions` | Her düğmenin veya menü öğesinin `Content`, `Args` (`arguments` değeri) ve `ActivationType` değerleri; CSV'de `content (arguments)` biçiminde, ` \| ` ile birleştirilir. |
| `BadgeValue` | Bir rozetin `value` değeri: bir sayı veya bir glif adı. |
| `DisplayTimestamp` | Yükün `displayTimestamp` değeri; UTC olarak veya saat dilimi yoksa yazıldığı gibi. |
| `Tag`, `Group` | Uygulamanın bildirim için verdiği etiket ve grup, saklandığı hâliyle. Aynı etiket ve gruba sahip yeni bir bildirim eskisinin yerini alır. |
| `NotificationData` | Yükün `{placeholders}` yer tutucularına bağlanan değerler, anahtara göre. |
| `ExpiresOnReboot` | Bildirimin bir sonraki önyüklemede kaldırılıp kaldırılmayacağı. |
| `BootTime` | `BootId`: bildirimin geldiği önyüklemenin başlangıcı (UTC). |
| `HandlerCreatedTime`, `HandlerModifiedTime` | İşleyici satırının oluşturulduğu ve en son değiştirildiği zaman (UTC). Bildirim ve kanal kayıtlarında kaydın işleyicisini tanımlar. |
| `NotificationCount` | İşleyici kayıtlarında: işleyicinin canlı bildirimleri. |
| `HandlerSettings`, `HandlerAssets` | İşleyici kayıtlarında: işleyicinin `HandlerSettings` ve `HandlerAssets` satırları, anahtara göre. |
| `WNSID`, `ParentID` | İşleyicinin `WNSId` değeri (örneklerde bir masaüstü programı için `NonImmersivePackage`; bir Windows bileşeni için `System` veya bir paket adı; paketlenmiş uygulamalar için boş) ve `ParentId` değeri. |
| `ChannelID`, `ChannelURI` | Bir anında iletme kanalının kimliği ve URI'si. |
| `ChannelCreatedTime`, `ChannelExpiryTime` | Anında iletme kanalının açıldığı ve süresinin dolacağı zaman (UTC). |
| `URL` | Zamanlanmış bir bildirimin `Url` değeri. |
| `NotificationID`, `Order` | Bildirimin `Id` değeri (Windows bildirimi yoğunlaştırdığında korunur) ve satırın anahtarı olan `Order` (her yeni satır için yeni bir değer). |
| `HandlerID` | İşleyicinin `RecordId` değeri. |
| `ActivityID` | Bildirimin `ActivityId` GUID'i; tamamen sıfırsa boştur. |
| `PayloadType`, `DataVersion` | Saklandığı hâliyle. |
| `TransientTable` | Bildirimin `TransientTable` satırları, nesneler olarak. |
| `Payload` | Saklandığı hâliyle yük: XML metni, bayt sırası işaretiyle (BOM) birlikte kodu çözülmüş UTF-16 metni veya diğer baytlar için onaltılık rakamlar. |
| `OtherColumns` | Satırın yorumlanmayan sütunları, değerleriyle birlikte (örneğin bir işleyicinin `WNFEventName` ve `ContainerSid` değerleri, bir anında iletme kanalının `DeviceVersion` değeri ve zamanlanmış bir bildirimin `TimerEventId` ve `WnfStateName` değerleri). |
| `Confidence`, `RecoveredFrom`, `LostColumns` | Kurtarılmış bir satır için: tablosuyla eşleşmesinden ne kadar emin olunduğu, kaydının nerede bulunduğu (sayfa, ofset, boş alan veya daha eski bir `-wal` çerçevesi) ve değerleri kaybolan sütunlar. |
| `Problems` | Kodu çözülemeyen değerler, zaman olmayan zamanlar, yük hasarı, eksik işleyiciler ve diğer hasarlar. Gizlemeyin. |

`ArrivalTime`, `ExpiryTime`, `BootTime` ve anında iletme kanalı zamanları FILETIME olarak saklanır ve 100
nanosaniyelik hassasiyetleriyle UTC olarak yazılır. Bir işleyicinin zamanları, SQLite'ın UTC olarak
yazdığı metin biçiminde saklanır (`YYYY-MM-DD HH:MM:SS`). Sıfır, ayarlanmamış anlamına gelir ve boş bir
alan verir. Zaman olmayan bir değer kendi alanına yazılmaz ve `Problems` içinde belirtilir.

JSON ve JSONL aynı alanları aynı sırada, türlü değerlerle tutar: sayılar sayı olarak kalır,
`ExpiresOnReboot` `true` veya `false` olur ve eksik değerler `null` olur. `ImageSources`, `Actions`,
`TransientTable` ve `LostColumns` birer listedir; `NotificationData`, `HandlerSettings`, `HandlerAssets`
ve `OtherColumns` ise anahtarları saklandığı gibi tutulan nesnelerdir.

## Zaman çizelgesi davranışı { #timeline-behavior }

`auto-parse`, kayıtları `Communication/Notifications.csv` (veya `.json`/`.jsonl`) olarak kaydeder ve
birleştirilmiş `-j` zaman çizelgesine ekler. `super-timeline`, ayarlanmış her zaman için bir olay
oluşturur:

| Kayıt | Alan | Olay |
|---|---|---|
| `Notification` | `ArrivalTime` | `Windows notification arrived (<type>)` |
| `Notification` | `ExpiryTime` | `Windows notification expiration (<type>, scheduled removal)` |
| `Handler` | `HandlerCreatedTime` | `Windows notification handler created (app registered for notifications)` |
| `Handler` | `HandlerModifiedTime` | `Windows notification handler last modified` (only when it differs from the creation) |
| `PushChannel` | `ChannelCreatedTime` | `Windows push notification channel created` |
| `PushChannel` | `ChannelExpiryTime` | `Windows push notification channel expiration (scheduled)` |

`<type>`, bildirim türüdür. Geliş `recorded_activity`; işleyicinin oluşturulması ve son değişikliği ile
kanalın oluşturulması `activity_metadata`; süre sonları ise `configuration_metadata` olarak sınıflandırılır:
bunlar, gerçekleşmiş hiçbir şeyi tanımlamayan planlanmış zamanlardır. Olayın yolu uygulama kimliğidir. Bir
işleyicinin zamanları her bildirimde değil, yalnızca bir kez, kendi kaydında görünür. `BootTime` ve
`DisplayTimestamp` olay oluşturmaz. Hiç zamanı olmayan bir kayıt ayrıştırılmış çıktıda kalır ve zamanı
olmayan kayıt olarak sayılır.

## İnceleme stratejisi { #investigation-strategy }

1. `Handler` kayıtlarını listeleyin: hangi uygulamalar bildirimler için kayıtlıydı ve ne zamandan beri.
   Beklenmedik bir masaüstü programı veya uydurma görünen bir uygulama kimliği daha yakından incelenmeye
   değer.
2. `Notification` kayıtlarını `ArrivalTime` sırasıyla okuyun: sohbet ve posta önizlemeleri, güvenlik
   ürünü uyarıları, tarayıcı bildirimleri, anımsatıcılar ve toast bildirimlerinin açacağı başlatma
   bağımsız değişkenleri.
3. O zamandan beri kaldırılmış bildirimler için `Status` değeri `Deleted` olan satırları, çok sayıda toast
   bildirimi göndermiş uygulamalar için `toastCondensed` satırlarını denetleyin.
4. `ExpiryTime` değerini toplama zamanıyla karşılaştırın: tablo yalnızca süresi henüz dolmamış ve henüz
   kaldırılmamış bildirimleri ve her uygulamanın yalnızca en yeni bildirimlerini tutar.
5. Uygulamaların kendi verileri, [SRUM](srum.md)'un anında iletme bildirimi tablosu, olay günlükleri ve
   `AppID` içinde adı geçen programlar için [Prefetch](prefetch.md) ile doğrulayın.

## Test edilen sürümler { #tested-versions }

Testler Plaso'nun herkese açık Windows 10 veritabanını (şema sürümü 7) ve testler için hazırlanan
veritabanlarını kullanır. Bunlardan ikisi, Windows 11 derleme 26300'ün (şema sürümü 8) bir laboratuvar
sanal makinesinde, PowerShell'den üç uygulama kimliği altında gönderilen uydurma toast bildirimleri için
sakladığı satırları yeniden oluşturur: biri değişiklikler hâlâ `-wal` dosyasındayken, diğeri
yoğunlaştırma, silmeler ve bir denetim noktasından sonra. Sentetik veritabanları her bildirim türünü,
olağandışı değerleri ve hasarlı yükleri, geri alınmış bir işlemi, asgari bir tabloyu ve başka bir
programın veritabanını içerir; testler ayrıca sayfaları bozar, dosyaları keser ve günlükleri kırar.
Sonuçlar; Python'un `sqlite3` modülü ve ElementTree ile yapılan bağımsız bir okumayla, her `-wal`
dosyasının işlenmiş her durumuyla ve Plaso'nun test değerleriyle, laboratuvar sanal makinesinde ise toast
bildirimlerinin gönderildiği zamanlarla ve önyükleme zamanıyla karşılaştırılarak denetlendi.

## Daha fazla ayrıntı { #further-details }

- [Microsoft — Kutucuk, toast ve rozet şemaları](https://learn.microsoft.com/en-us/uwp/schemas/tiles/tiles-xml-schema-portal)
- [Microsoft — Toast şeması](https://learn.microsoft.com/en-us/uwp/schemas/tiles/toastschema/schema-root)
- [Microsoft — Uygulama bildirimi içerik şeması](https://learn.microsoft.com/en-us/windows/apps/develop/notifications/app-notifications/app-notifications-schema)
- [Microsoft — Toast ilerleme çubuğu ve veri bağlama](https://learn.microsoft.com/en-us/windows/apps/design/shell/tiles-and-notifications/toast-progress-bar)
- [Microsoft — ToastNotification.ExpirationTime](https://learn.microsoft.com/en-us/uwp/api/windows.ui.notifications.toastnotification.expirationtime)
- [Microsoft — Windows Anında İletme Bildirimi Hizmetleri (WNS) genel bakış](https://learn.microsoft.com/en-us/windows/apps/design/shell/tiles-and-notifications/windows-push-notification-services--wns--overview)
- [SQLite — Write-Ahead Logging](https://www.sqlite.org/wal.html)
- [Plaso — Windows anında iletme bildirimi ayrıştırıcısı](https://github.com/log2timeline/plaso/blob/main/plaso/parsers/sqlite_plugins/windows_push_notification.py)
- [Velociraptor — SQLiteHunter bildirim hizmeti tanımı](https://github.com/Velocidex/SQLiteHunter/blob/master/definitions/Windows_Notification_Service.yaml)
- [Velociraptor — Windows.Forensics.NotificationsDatabase](https://github.com/Velocidex/velociraptor-docs/blob/master/content/exchange/artifacts/Windows.Forensics.NotificationsDatabase.yaml)
