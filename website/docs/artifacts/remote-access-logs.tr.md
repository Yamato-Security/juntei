# Uzaktan Erişim Aracı Günlükleri { #remote-access-tool-logs }

## Günlüklerin kaydettikleri { #what-the-logs-record }

Uzaktan erişim araçları, çalıştıkları bilgisayarda kendi günlüklerini yazar. Saldırganlar bu araçları
etkileşimli erişim ve dosya aktarımı için kurar, çünkü araçlar imzalıdır ve çoğu zaman izin verilen
yazılımlar arasındadır. Bu günlükler karşı tarafın kimliğini (ID), adını ve adresini, bir bağlantının
nasıl onaylandığını, ne zaman başlayıp bittiğini, hangi dosyaların gönderildiğini ve hangi komutların
çalıştırıldığını kaydeder.
`parse-file remote-access` şunları okur:

- **AnyDesk:**
  - `connection_trace.txt`: her bağlantı isteği için bir satır; isteğin yönü, nasıl sonuçlandığı
    (yerel kullanıcının kabul ettiği bir istek için `User`, parola için `Passwd`, kayıtlı oturum açma
    bilgisi için `Token` ve `REJECTED`) ve karşı tarafın AnyDesk kimliğiyle;
  - `file_transfer_trace.txt`: her dosya aktarımının başlangıcı ve bitişi, dosya adıyla birlikte;
  - izleme (trace) günlükleri (`ad.trace`, `ad_svc.trace` ve özel derlemelerin günlükleri): oturum
    istekleri, karşı tarafın kimliği, adresi, işletim sistemi ve sürümü, kimlik doğrulama sonuçları, her
    oturumun sonu, dosyaların gönderildiği klasörler ve AnyDesk'in başlatıldığı komut satırları.
- **TeamViewer:**
  - `Connections_incoming.txt`: sona eren her gelen bağlantı; karşı tarafın kimliği ve adı, başlangıç
    ve bitiş, yerel kullanıcı ve bağlantı türüyle birlikte;
  - `Connections.txt`: her giden bağlantı; ad dışında aynı alanlarla;
  - `TeamViewer<version>_Logfile.log`: gelen ve giden oturum istekleri, her oturumun katılımcıları,
    karşı tarafın adresi, dosya aktarımları ve her oturumun sonu.
- **Splashtop Streamer:**
  - `SPLog.txt`: adları ve adresleriyle bağlanan istemciler, oturumlar, dosya aktarımları ve bağlantı
    kesilmeleri;
  - `FTCLog.txt`: her dosya aktarımı için bir satır; dosya, boyutu, yönü, sonucu ve karşı tarafın adı
    ve adresiyle.
- **RustDesk:** `log` klasöründeki günlükler: her bağlantının geldiği adres, kimliğinin nasıl
  doğrulandığı ve neden kapandığı.
- **Atera:** her ajan paketinin `log.txt` dosyası. Konsolun terminali
  (`AgentPackageRunCommandInteractive`), teknisyenin çalıştırdığı her komutu, komutun çalıştığı klasörü
  ve çıktısını yazar.
- **ScreenConnect:** istemcinin `user.config` dosyası: istemcinin bağlandığı aktarma sunucuları, her
  birinin çözümlendiği adresle birlikte (`HostToAddressMap`) ve dosyaların en son gönderildiği klasör
  (`SendFilesDirectory`). Zaman damgası içermez.

<span class="evidence-strength">En iyi sonuç:</span> araç, kaydedilen zamanda listelenen kimlik veya
adresle bir bağlantıyı ve günlüğe yazdığı aktarımları kaydetmiştir. Bir bağlantı kaydı, karşı tarafta
kimin oturduğunu veya oturum sırasında ne yaptığını göstermez. Oturum açma olayları, süreç oluşturma ve
dosya sistemi kanıtlarıyla doğrulayın.

## Konum ve toplama { #location-and-collection }

```text
C:\ProgramData\AnyDesk\connection_trace.txt
C:\ProgramData\AnyDesk\file_transfer_trace.txt
C:\ProgramData\AnyDesk\ad_svc.trace
C:\Users\<user>\AppData\Roaming\AnyDesk\ad.trace
C:\Users\<user>\AppData\Roaming\AnyDesk\connection_trace.txt
C:\Program Files\TeamViewer\Connections_incoming.txt
C:\Program Files\TeamViewer\TeamViewer15_Logfile.log
C:\Users\<user>\AppData\Roaming\TeamViewer\Connections.txt
C:\Program Files (x86)\Splashtop\Splashtop Remote\Server\log\SPLog.txt
C:\Program Files (x86)\Splashtop\Splashtop Remote\Server\log\FTCLog.txt
C:\Windows\ServiceProfiles\LocalService\AppData\Roaming\RustDesk\log\server\
C:\Users\<user>\AppData\Roaming\RustDesk\log\
C:\Program Files\ATERA Networks\AteraAgent\Packages\AgentPackageRunCommandInteractive\log.txt
C:\ProgramData\ScreenConnect Client (<id>)\user.config
C:\Windows\SysWOW64\config\systemprofile\AppData\Local\ScreenConnect Client (<id>)\user.config
```

Kurulu bir AnyDesk, hizmet dosyalarını `ProgramData` içine yazar; taşınabilir bir kopya ise
kullanıcının `AppData` klasörüne yazar. Özel AnyDesk derlemeleri `ad_<name>` alt klasörlerini kullanır.
TeamViewer, `TeamViewer<version>_Logfile.log` dosyasını programın yanına yazar; kurulmadan çalıştığında
bunu ayrıca kullanıcının `AppData` klasörüne de yazar. Dizin girdisi ve `auto-parse` bu günlükleri
adlarından bulur: başka programlar da aynı adları kullandığı için `Connections.txt` yalnızca bir
`TeamViewer` klasöründe, RustDesk günlükleri de yalnızca bir `RustDesk` klasöründe okunur. Atera'nın
`log.txt` dosyası yalnızca bir `AgentPackage<name>` klasöründe, `user.config` ise yalnızca bir
`ScreenConnect Client` klasöründe okunur. Tek bir dosya için `-f` kullanın; bu durumda da dosyanın nasıl
okunacağını adı ve klasörleri belirler.

Araçlar günlüklerini döndürür (`ad.trace.old`, `TeamViewer15_Logfile_OLD.log`) ve yalnızca yakın
tarihli olanları saklar. Klasörlerin tamamını, döndürülmüş kopyalarla birlikte toplayın. Kumade;
AnyDesk, TeamViewer, Splashtop ve RustDesk günlüklerini varsayılan olarak toplar. İsteğe bağlı
`--remote-logs` grubu Atera'nın paket günlüklerini ekler; `--remote-profiles` ise ScreenConnect'in
`user.config` dosyasını ekler ve bu dosyayı kullanıcı ve sistem profillerinden de toplar.

ScreenConnect istemcisi bağlantılarını, komutlarını ve dosya aktarımlarını dosyalara değil, Application
olay günlüğüne yazar; bunları Hayabusa ile okuyun. Kendi sunucunuzda barındırılan (self-hosted) bir
ScreenConnect sunucusu oturumlarını `App_Data\Session.db` içinde tutar; bu komut onu henüz okumaz.

## Analist için uyarılar { #analyst-cautions }

- **Saatler araçtan araca ve günlükten günlüğe farklıdır.** `TimeZone`, her `Time` değerinin nasıl
  elde edildiğini belirtir:
  - `UTC`: araç UTC yazar. AnyDesk'in izleme günlükleri böyle yapar; Windows'ta AnyDesk'in iki listesi de
    öyle. TeamViewer'ın iki bağlantı listesi de UTC yazar.
  - `+09:00` gibi bir ofset: ofseti günlük yazar. RustDesk bunu her satıra yazar. TeamViewer, bilgisayarın
    ofsetini günlüğünün `Start:` satırlarına yazar: her satır kendisinden önceki `Start:` satırının
    ofsetini alır; hepsinden önce gelen satırlar ise ilkinin ofsetini alır. Bir çalışma sırasında saatin
    değişmesi (yaz saati uygulaması), bir sonraki `Start:` satırına kadar zamanları bir saat kaydırır.
  - `Local`: yazılmış bir ofset olmadan bilgisayarın yerel saati (Splashtop'un `FTCLog.txt` dosyası,
    Atera'nın günlükleri, Linux ve macOS'ta AnyDesk'in listeleri, `Start:` satırı olmayan bir TeamViewer
    günlüğü). Bu durumda `Time` da ofset içermez: `super-timeline` onu yalnızca `--assume-offset` ile
    kullanır.
  - `Local (no year)`: Splashtop'un `SPLog.txt` dosyası ayı ve günü yıl olmadan yazar; bu nedenle
    `Time` boştur. `TimeWritten`, zamanı yazıldığı gibi tutar.

  Juntei hiçbir zaman dosyanın kendi zamanlarından bir zaman almaz.
- **Atera tarihleri bilgisayarın bölgesel biçiminde yazar**; örneğin Japonca ayarlı bir bilgisayarda
  `2022/12/27`, Fransızca ayarlı bir bilgisayarda `01/09/2022`. Juntei gün ile ayın sırasını dosyanın
  tamamından çıkarır: 12'den büyük bir gün bu sırayı ortaya koyar. Hiçbir tarih sırayı göstermiyorsa
  `Time` boş kalır ve `Problems` nedenini belirtir; bu durumda `TimeWritten` değerini bilgisayarın bölge
  ayarlarına göre okuyun.
- **AnyDesk'in listeleri dakika hassasiyetindedir ve başarısız denemeleri içermez.** Windows'ta kabul
  edilmeyen parola denemelerinin kendi satırı yoktur. Denemeler (`AuthenticationFailed`) ve her oturumun
  başladığı ve bittiği saniye için izleme günlüklerini okuyun.
- **Adres kimin?** AnyDesk'in `Logged in from` satırı (`Detail` içinde `relay` bulunan
  `RemoteAddress`), karşı tarafın AnyDesk'in aktarma sunucusu (relay) üzerinden bağlandığı adresi verir.
  İki bilgisayar aynı genel adresi paylaşıyorsa bu adres iki tarafta da aynıdır. `External address`
  (`LocalAddress`), bu bilgisayarın kendi genel adresidir. `[address] Incoming connection`, doğrudan bir
  bağlantıda karşı tarafın adresidir; bu çoğu zaman özel bir adrestir.
- **Yön, günlüğü yazan tarafa göredir.** `file_transfer_trace.txt` içinde bu bilgisayara gönderilen
  bir dosya `download`, bu bilgisayardan gönderilen bir dosya ise `upload` olarak görünür. TeamViewer'ın
  `Send file` satırı bu bilgisayardan gönderimi; `Write file` ise alınan bir dosyanın buraya yazılmasını
  gösterir.
- **Karşı tarafın kimliği bir kişi değildir.** Bir kurulumu tanımlar. Saldırgan aracı herhangi bir
  bilgisayara kurabilir ve bazı sürümler kullanıcının bir takma ad belirlemesine izin verir.
- **TeamViewer katılımcıları bu bilgisayarı da içerir.** Kimliği, TeamViewer'ın oturum açarken
  kullandığı kimlik olan bir `Participant`, bu kimliği `RemoteID` içinde değil `LocalID` içinde taşır.
- **Splashtop'un `127.0.0.1` adresinden gelen bağlantıları** kendi süreçlerine aittir ve olaylara
  alınmaz. `--all-lines` ile her satır yine de çıktıdadır.
- **Her ileti bir olay değildir.** Juntei, `EventType` altında listelenen iletileri raporlar. Araçlar
  iletilerini sürümden sürüme değiştirir: her satırı tutmak için `--all-lines` ekleyin ve `Message`
  içinde arama yapın.

## Juntei ile ayrıştırma { #parse-with-juntei }

```text
Usage: juntei parse-file remote-access <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find AnyDesk, TeamViewer, Splashtop and RustDesk logs
  -f, --file <FILE>      Parse one log
  -a, --all-lines        Keep every log line, not only the events

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json, or jsonl
  -C, --clobber             Overwrite an existing output
```

```bash
juntei parse-file remote-access -d evidence/ -o remote-access-logs.csv
juntei parse-file remote-access -d evidence/ -t jsonl \
  | jq 'select(.EventType == "Connection" or .EventType == "FileTransfer")'
juntei parse-file remote-access -f TeamViewer15_Logfile.log --all-lines -o teamviewer.csv
```

Varsayılan dosya biçimi CSV'dir. `-t csv`, `-t json` veya `-t jsonl` verilip `-o` verilmezse kayıtlar
stdout'a yazılır. İki seçenek de verilmezse yalnızca bir özet gösterilir: sayılan günlükler ve olaylar
ile en sık görülen uzak kimlikler, uzak adresler ve dosyalar. Var olan çıktının üzerine yazmak için `-C`
ekleyin. Çıktı, `-C` ile bile hiçbir zaman girdi dosyalarından birinin üzerine yazılmaz.

Juntei her olay için, dosya ve satır sırasına göre bir kayıt yazar. `--all-lines` ile diğer her satır da
`EventType` değeri `Line` olan bir kayıt olur. Kendi zamanı olmayan bir satır, örneğin TeamViewer'ın her
`Start:` satırından sonra yazdığı blok veya birden çok satıra yayılan bir iletinin devamı, önceki satırın
`Message` alanına eklenir.

Hasar çalışmayı durdurmaz. Günlük biçiminde hiç satır içermeyen bir dosya, örneğin boş bir günlük,
raporlanır ve atlanır. Tarihi var olmayan bir satır, kaydını `Time` olmadan korur ve `Problems` nedenini
belirtir. Geçerli UTF-8 veya UTF-16 olmayan bir dosya, geçersiz baytları değiştirilerek okunur ve
`Problems` bunu belirtir.

## Çıktı alanları { #output-fields }

| Alan | Yorumlama |
|---|---|
| `Time` | Olayın zamanı: araç UTC veya bir ofset yazıyorsa UTC (RFC 3339, `Z` ile biten), ikisini de yazmıyorsa ofsetsiz yerel saat; tam tarih yoksa (Splashtop'un `SPLog.txt` dosyası), hiç zaman bilgisi yoksa (ScreenConnect'in `user.config` dosyası) veya gün aydan ayırt edilemiyorsa (Atera) boş. Hassasiyet, yazılan hassasiyettir. |
| `EndTime` | TeamViewer'ın bağlantı listelerinde bağlantının bitişi (UTC). |
| `TimeWritten` | Tarih ve saat, tam olarak günlüğün yazdığı biçimde. |
| `TimeZone` | `Time` değerinin nasıl elde edildiği: `UTC`, `+09:00` gibi yazılmış bir ofset, `Local` veya `Local (no year)`. Ofset geçersizse `Time` boş kalır. Bkz. `Problems`. |
| `Tool` | `AnyDesk`, `TeamViewer`, `Splashtop`, `RustDesk`, `Atera` veya `ScreenConnect`. |
| `EventType` | `Connection`, `ConnectionRequest`, `ConnectionAccepted`, `SessionRequest`, `SessionStart`, `SessionEnd`, `Participant`, `ParticipantRemoved`, `RemoteID`, `RemoteAddress`, `RemoteInfo`, `LocalID`, `LocalAddress`, `Authentication`, `AuthenticationFailed`, `FileTransfer`, `CommandLine`, `Command`, `CommandOutput`, `WorkingDirectory`, `Setting` veya `--all-lines` ile `Line`. |
| `Direction` | Günlük belirtiyorsa, günlüğü yazan tarafa göre `Incoming` veya `Outgoing`. |
| `RemoteID` | Karşı tarafın AnyDesk veya TeamViewer kimliği. Juntei, AnyDesk `RemoteAddress` kaydı için aynı işlem ve iş parçacığındaki bir önceki kimliği yalnızca bir kez kullanır. Kaydedilmişse fiber da eşleşmelidir. |
| `RemoteName` | Karşı tarafın bildirdiği şekliyle adı: bir bilgisayar adı, bir TeamViewer hesap adı veya bir Splashtop görünen adı. ScreenConnect için aktarma sunucusu. |
| `RemoteAddress` | Karşı tarafın adresi ve bağlantı noktası, yazıldığı gibi. |
| `LocalID` | Bu bilgisayarın AnyDesk veya TeamViewer kimliği; aynı günlükteki önceki satırlardan alınır. |
| `LocalAddress` | Bu bilgisayarın, AnyDesk'in gördüğü şekliyle genel adresi (`External address`). |
| `LocalUser` | TeamViewer'ın bir bağlantı için kaydettiği Windows kullanıcısı. |
| `ProfileUser` | Günlüğün bulunduğu profil: `AppData` klasörünün üstündeki klasör; örneğin RustDesk hizmeti için `LocalService`. Profil dışındaki günlüklerde boştur. |
| `Authentication` | Bir bağlantının nasıl onaylandığı, yazıldığı gibi: AnyDesk'in `User`, `Passwd`, `Token` veya `REJECTED` değerleri, `Authenticated by local user`, `Passphrase not accepted`, Splashtop'un `ok` değeri. |
| `ConnectionType` | TeamViewer'ın bağlantı türü; örneğin `RemoteControl` veya `FileTransfer`. |
| `ConnectionID` | TeamViewer'ın bağlantı GUID'i, Splashtop'un oturum kimliği veya RustDesk'in bağlantı numarası (`#7`). |
| `File` | Bir aktarımın dosyası veya klasörü, Atera'nın çalışma klasörü ya da ScreenConnect'in `SendFilesDirectory` değeri, yazıldığı gibi. |
| `FileAction` | Dosyaya ne olduğu; örneğin `download start`, `upload finish`, `prepare`, `send`, `write` veya `upload completed`. |
| `Detail` | Olayın geri kalanı: aktarma sunucusu, bir parmak izi, işletim sistemi veya sürüm, bir oturumun neden kapandığı, aktarım yöntemi ve boyutu, komut satırı, bir Atera komutu veya çıktısı, bir ScreenConnect ayarı. |
| `Message` | Devam satırlarıyla birlikte özgün kayıt. Birden fazla ScreenConnect aktarma sunucusu olduğunda `Setting` XML kaydının tamamını, her `RemoteAddress` ise kendi ana bilgisayar ve adres eşlemesini saklar. |
| `Log` | Aracın hangi günlüğü olduğu: `connection_trace`, `file_transfer_trace`, `trace`, `Connections_incoming`, `Connections`, `Logfile`, `SPLog`, `FTCLog`, `log`, `package log` veya `user.config`. |
| `SourceFile` | Okunan dosya; girdi dizinine göre göreli yolu veya `-f` ile yalnızca adı. |
| `Line` | Satırın dosyadaki numarası; `user.config` için ayarın başladığı satır. |
| `Problems` | Var olmayan bir tarih, geçersiz metin veya Unicode olmayan bir yol. Gizlemeyin. |

JSON ve JSONL aynı alanları tutar: `Line` bir sayı, `Problems` bir listedir ve boş değerler `null`
olur.

## Zaman çizelgesi davranışı { #timeline-behavior }

`auto-parse`, kayıtları `LateralMovement/RemoteAccessLogs.csv` (veya `.json`/`.jsonl`) olarak kaydeder
ve birleştirilmiş `-j` zaman çizelgesine ekler. `-Z` ile UTC zamanları o ofsette gösterilir;
`TimeWritten` ve yerel saatler olduğu gibi bırakılır. `super-timeline`, her kaydın `Time` değerinden
araç ve olayla etiketlenmiş bir olay (örneğin `AnyDesk session request`), bir bağlantının `EndTime`
değerinden de ikinci bir olay oluşturur. Ofsetsiz bir yerel saat yalnızca `--assume-offset` ile olaya
dönüşür; tam tarihi olmayan bir kayıt zamanı olmayan kayıt olarak sayılır.

## İnceleme stratejisi { #investigation-strategy }

1. `Connection` kayıtlarını listeleyin: karşı tarafın kimlikleri, her isteğin nasıl onaylandığı
   (`Authentication`) ve ne zaman. `Passwd` veya `Token` ile kurulan bir bağlantı için klavye başında
   kimsenin bulunması gerekmez.
2. Bağlandıkları adresler (`RemoteAddress`) ve oturumun tam başlangıç ve bitişi için bu kimlikleri
   izleme günlüklerinde ve TeamViewer'ın günlüğünde arayın.
3. İçeri getirilen araçları veya dışarı çıkarılan verileri bulmak için `FileTransfer` kayıtlarını
   listeleyin ve dosya adlarını `$MFT`, USN Journal ve Defender'a pivot olarak kullanın.
4. `CommandLine` kayıtlarında `--install`, `--set-password` veya `--start-with-win` arayın: bunlar
   gözetimsiz erişim için yapılmış bir kurulumu gösterir. Neyin çalıştırıldığını ve ne döndürdüğünü
   görmek için Atera'nın `Command` ve `CommandOutput` kayıtlarını okuyun.
5. ScreenConnect'in aktarma sunucularını ve adreslerini gösterge olarak kullanın: başka bilgisayarlarda
   aynı örneğin (instance) görülmesi aynı operatöre işaret eder.
6. Aracın ilk çalıştırılması için hizmet oluşturma ve oturum açma olayları, Prefetch ve Amcache ile;
   adresler için de güvenlik duvarı veya proxy günlükleriyle doğrulayın.

## Test edilen sürümler { #tested-versions }

Testler, sonuçlarını başka araçların bağımsız olarak okuduğu herkese açık dosyalar kullanır:

- DLEAPP'in laboratuvar verilerinden Windows 11'de AnyDesk 9.8.3 ve Ubuntu'da AnyDesk 8.1.0; DLEAPP'in
  beklenen sonuçlarıyla karşılaştırılmıştır.
- plaso'nun test dosyalarından Windows 10'da TeamViewer 15.50.5; plaso'nun TeamViewer ayrıştırıcılarıyla
  karşılaştırılmıştır. Günlükteki oturum, UTC olarak, gelen bağlantının başlangıcı ve bitişiyle aynıdır.
- DFIRArtifactMuseum'dan, Synacktiv'in laboratuvarına ait AnyDesk 7.0 ve Splashtop 3.52 günlüklerinden
  alıntılar.
- Testler için RustDesk biçiminde yazılmış bir RustDesk günlüğü.
- Synacktiv'in (Fransızca ayarlı bir bilgisayar) ve JPCERT/CC ile Trend Micro'nun (Japonca ayarlı bir
  bilgisayar) yayımladığı satırlardan testler için yazılmış, biri günü başta, diğeri yılı başta okunan Atera
  komut günlükleri.
- Testler için yazılmış bir ScreenConnect `user.config` dosyası; karşılaştırılacak herkese açık bir
  örnek bulunamadı.
- Boş dosyalar, başka içerikli dosyalar, geçerli UTF-8 veya UTF-16 olmayan metin ve var olmayan
  tarihler.

Splashtop'un daha yeni günlük düzeni ve TeamViewer 10, herkese açık yazılardaki satırlarla kontrol
edilmiştir. ScreenConnect'in sunucu veritabanı (`Session.db`) henüz okunmamaktadır: zamanlarını nasıl
sakladığını gösteren herkese açık bir örnek yoktur.

## Daha fazla ayrıntı { #further-details }

- [Uzaktan Erişim (Kullanıcı Tarafı)](remote-access.md): bir kullanıcının bu bilgisayardan yaptığı bağlantılar
- [Synacktiv: Legitimate RATs, olağan şüphelilerin kapsamlı bir adli analizi](https://www.synacktiv.com/en/publications/legitimate-rats-a-comprehensive-forensic-analysis-of-the-usual-suspects)
- [AnyDesk: Trace dosyaları nedir?](https://support.anydesk.com/docs/what-are-trace-files)
- [TeamViewer: Günlük dosyalarınızı bulun](https://www.teamviewer.com/en/global/support/knowledge-base/teamviewer-classic/contact-support/find-your-log-files/)
- [DLEAPP AnyDesk artefaktları](https://github.com/abrignoni/DLEAPP/blob/main/scripts/artifacts/anyDesk.py)
- [plaso TeamViewer ayrıştırıcıları](https://github.com/log2timeline/plaso/blob/main/plaso/parsers/text_plugins/teamviewer.py)
- [RustDesk](https://github.com/rustdesk/rustdesk)
- [JPCERT/CC ve Trend Micro: İnsan eliyle yürütülen fidye yazılımı saldırılarında kötüye kullanılan meşru araçların analizi (JSAC 2023)](https://jsac.jpcert.or.jp/archive/2023/pdf/JSAC2023_1_1_yamashige-nakatani-tanaka_en.pdf)
