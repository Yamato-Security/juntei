# Zamanlanmış Görev Dosyaları { #scheduled-task-files }

## Dosyaların kaydettikleri { #what-the-files-record }

Görev Zamanlayıcı 2.0 (Windows Vista ve sonrası), kayıtlı her görevi `C:\Windows\System32\Tasks` altında bir XML dosyası olarak tutar. Dosya görevin adını taşır, uzantısı yoktur ve görevin kendi klasör yapısını izleyen klasörlerde bulunur: `\Microsoft\Windows\Defrag\ScheduledDefrag` görevi `Tasks\Microsoft\Windows\Defrag\ScheduledDefrag` dosyasıdır. Dosyalar bayt sırası işaretli UTF-16LE'dir. `schtasks /query /xml` ve Görev Zamanlayıcı konsolu da aynı XML'i dışa aktarır.

Her dosya Microsoft'un Task Scheduler şemasını izler:

- **`RegistrationInfo`**: görevin URI'si (adı), yazarı, açıklaması, kayıt tarihi, kaynağı, sürümü, belgeleri ve güvenlik tanımlayıcısı.
- **`Triggers`**: görevin ne zaman başladığı: belirli bir zamanda, günlük, haftalık veya aylık bir zamanlamayla, sistem başlangıcında, oturum açıldığında, bilgisayar boşta kaldığında, bir olay günlüğü olayında, görev kaydedildiğinde, bir oturum değişikliğinde (bağlanma, bağlantıyı kesme, kilitleme veya kilidi açma) ve Windows 8 ve sonrasının yerleşik görevlerinde bir WNF durum değişikliğinde. Her tetikleyicinin isteğe bağlı başlangıç ve bitiş sınırları (etkin hâle geldiği ve sona erdiği zamanlar), yinelemesi, gecikmeleri ve bir süre sınırı olabilir.
- **`Principals`**: görevin hangi hesapla çalıştığı (bir kullanıcı veya bir grup), oturum açma türü ve çalıştırma düzeyi.
- **`Settings`**: görevin etkin ve gizli olup olmadığı, süre sınırı, boşta kalma, ağ, güç ve yeniden başlatma ayarları ve daha fazlası.
- **`Actions`**: görevin ne çalıştırdığı: bağımsız değişkenleri ve çalışma dizini olan programlar, COM işleyicileri (bir sınıf kimliği ve veri) ve eski sistemlerde e-postalar ve ileti kutuları.

<span class="evidence-strength">En iyi sonuç:</span> bu tanıma sahip bir görev bilgisayara kaydedilmiştir: bu tetikleyiciler devreye girdiğinde bu eylemler bu hesapla çalışır. Dosya, görevin çalışıp çalışmadığını veya ne zaman çalıştığını göstermez.

## Konum ve toplama { #location-and-collection }

```text
C:\Windows\System32\Tasks\<folder>\<task name>
```

`Tasks` ağacının tamamını `SOFTWARE` kovanıyla (kovandaki `TaskCache` anahtarı her görevin kayıt defteri tarafını ve son çalıştırma zamanlarını tutar) ve `Microsoft-Windows-TaskScheduler/Operational` olay günlüğüyle birlikte toplayın. Dizin girdisi ve `auto-parse`, her `Windows\System32\Tasks` klasörünün altındaki tüm dosyaları okur. `-d` ile verilen klasörün kendi adı `Tasks` olduğunda (kopyalanmış bir `Tasks` klasörü), içindeki her dosya okunur ve görev adları bu klasörden başlar. `-f` herhangi bir yerdeki tek bir görev dosyasını veya dışa aktarılmış bir XML dosyasını okur; bir `Tasks` klasörünün dışındaki görev, URI'siyle adlandırılır.

`C:\Windows\Tasks` içindeki Görev Zamanlayıcı 1.0 `.job` dosyaları henüz okunmaz.

## Analist için uyarılar { #analyst-cautions }

- **Kayıt tarihi, görevi kaydeden programın yazdığı değerdir.** `RegistrationInfo/Date` dosya sisteminden değil, XML'den gelir. Konsol ve `schtasks /create` normalde kayıt zamanını yazar; ancak bir yükleyici veya bir saldırganın aracı bu değeri hiç yazmayabilir ya da herhangi bir değer yazabilir. Yerleşik görevler de çoğu zaman Microsoft'un onları yazdığı döneme ait eski tarihler (2005 ile 2010 arası) taşır.
- **Zamanların çoğunda ofset yoktur.** Kayıt tarihi ve tetikleyici sınırları XML tarihleri olarak yazılır. Ofset yoksa bunlar bilgisayarın yerel saatidir; `Z` UTC anlamına gelir ve bazılarında `-08:00` gibi bir ofset bulunur. Juntei her değeri yazıldığı gibi tutar ve dayanağını `RegistrationTimeZone` içinde ve her sınır için `StartBoundaryTimeZone` veya `EndBoundaryTimeZone` içinde (`Local`, `UTC` veya ofset) belirtir.
- **Tetikleyici bir zamanlamadır, bir çalıştırma değildir.** Başlangıç sınırı, bir tetikleyicinin etkin hâle geldiği zamandır ve görevin kaydedilmesinden çok önce veya çok sonra olabilir. Görevin çalıştığını göstermez. Son çalıştırma zamanı ve sonucu [TaskCache](taskcache.md) içindedir; Görev Zamanlayıcı günlüğü her çalıştırmayı kaydeder (100, 102, 200 ve 201 numaralı olaylar).
- **Dosya ile kayıt defteri çelişebilir.** Görev Zamanlayıcı her görevin bir kopyasını `TaskCache` içinde tutar. Kurcalama, eksik bir kayıt işlemi veya hasar sonrasında bir görev birinde bulunup diğerinde bulunmayabilir ya da her birinde farklı eylemlere sahip olabilir. İkisini karşılaştırın: bu komutun ve `parse-registry taskcache` komutunun eylem satırları `TaskName` alanını ve sıfır tabanlı `ActionIndex` alanını paylaşır.
- **Buradaki `Hidden`, görevin ayarıdır.** `Settings/Hidden`, "Show Hidden Tasks" (Gizli Görevleri Göster) seçilmedikçe görevi konsolda gizler. Birçok yerleşik görev bu ayarı kullanır. TaskCache'in `Hidden` değeri farklı bir şeydir: kayıt defteri girdileri gizlenmek üzere değiştirilmiş bir görevi gösterir.
- **Adlar, yazarlar ve açıklamalar serbest metindir.** Yerleşik görevler `$(@%SystemRoot%\system32\defragsvc.dll,-801)` gibi kaynak dizeleri kullanır. Görev kaydeden herkes istediği yazar adını yazabilir; bu nedenle bir görev Microsoft'a aitmiş gibi görünebilir ve `\Microsoft\` klasöründe durabilir.
- **Dosyanın yolundan farklı bir URI**, dosyanın yeniden adlandırıldığı veya oraya başka bir adla kopyalandığı anlamına gelir. `PathMatchesURI` değeri `false` olur ve özet bu görevleri listeler. Bazı yerleşik görevlerin URI'sinde baştaki ters eğik çizgi yoktur; bu bir fark sayılmaz.
- **Hesap, sorumlunun hesabıdır.** Eylemler, `Context` değerlerinin adlandırdığı sorumlu olarak veya `Context` yoksa tek sorumlu olarak çalışır. `User`, o sorumlunun kullanıcısı ya da kullanıcısı yoksa grubudur (`UserSource` hangisi olduğunu belirtir). Juntei, `S-1-5-18` (`NT AUTHORITY\SYSTEM`) ve `S-1-5-4` (`INTERACTIVE`) gibi bilinen SID'leri adlandırır; diğer SID'ler yazıldığı gibi kalır. `LogonType` `Password`, görev kaydedilirken bir parolanın saklandığı anlamına gelir; `RunLevel` `HighestAvailable` ise görevi hesabın en yüksek haklarıyla (yönetici için yükseltilmiş olarak) çalıştırır.
- **COM işleyici eylemi bir DLL çalıştırır.** Hangi DLL olduğunu bulmak için sınıf kimliğini `SOFTWARE` kovanında (`Classes\CLSID\{…}\InprocServer32`) arayın.
- **E-posta ve ileti eylemleri eskidir.** Windows 8 ve sonrası bunları artık desteklemez; yakın zamanda kaydedilmiş bir görevde bunlardan birinin bulunması olağandışıdır.
- **Hasar, okunmuş olanı yok etmez.** Yarıda kesilmiş veya bozuk XML içeren bir dosya, hasardan önce okunan değerlerle bir kayıt verir ve `Problems` okumanın nerede durduğunu belirtir. Şemada olmayan öğeler ve öznitelikler `UnknownXML` içinde yazıldığı gibi tutulur. Görev XML'i olmayan dosyalar (boş bir dosya, başka türde bir XML) çıktıda okunmadı olarak belirtilir ve özette sayılır.

## Juntei ile ayrıştırma { #parse-with-juntei }

```text
Usage: juntei parse-file scheduled-tasks <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find Windows\System32\Tasks folders (or read a copied Tasks folder)
  -f, --file <FILE>      Parse one task file or exported task XML

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json or jsonl
  -C, --clobber             Overwrite an existing output
```

```bash
juntei parse-file scheduled-tasks -d evidence/ -o scheduled-tasks.csv
juntei parse-file scheduled-tasks -d evidence/ -t jsonl | jq 'select(.Hidden == true)'
juntei parse-file scheduled-tasks -f exported-task.xml -t json
```

Varsayılan dosya biçimi CSV'dir. `-t csv`, `-t json` veya `-t jsonl` verilip `-o` verilmezse kayıtlar stdout'a yazılır. İki seçenek de verilmezse yalnızca bir özet gösterilir: görevler (kaçının devre dışı ve gizli olduğuyla birlikte), türe göre eylemler ve tetikleyiciler, görevlerin çalıştığı hesaplar, URI'si yoluyla aynı olmayan görevler ve `\Microsoft\` dışındaki her görevin ne çalıştırdığı. Var olan çıktının üzerine yazmak için `-C` ekleyin. Çıktı, `-C` ile bile hiçbir zaman girdi dosyalarından birinin üzerine yazılmaz.

Juntei, görevleri yol sırasıyla tek tek ele alarak **her eylem için bir kayıt** yazar. Üç eylemi olan bir görev üç kayıt verir; eylemi olmayan bir görev de yine bir kayıt verir. Her kayıt görevin tamamını içerir; böylece bir komut, hesap veya ayar üzerindeki filtre görevi birleştirme (join) yapmadan bulur ve satırlar TaskCache'in satırlarıyla hizalanır. Tetikleyiciler `Triggers` içinde `Every 2 weeks on Monday and Friday from 2024-03-04T22:30:00-05:00` veya `At logon of any user, delay 30 seconds` gibi cümleler olarak, `TriggerDetails` içinde ise eksiksiz olarak bulunur.

Okuma sınırlıdır: 8 MiB'den büyük dosyalar okunmaz ve bir dosya en fazla 65.536 öğeye, 128 düzey derinliğe, 256'şar tetikleyiciye, eyleme ve sorumluya ve her biri en fazla 16.384 karakterlik 256 bilinmeyen öğeye kadar okunur. Belge türü bildirimi kullanılmaz ve varlıklar (entity) hiçbir zaman genişletilmez.

## Çıktı alanları { #output-fields }

| Alan | Yorumlama |
|---|---|
| `RegistrationDate` | Yazıldığı gibi `RegistrationInfo/Date`. Görevde yoksa boş. Bir dosya sistemi zamanı değildir ve görevin ne zaman oluşturulduğunun kanıtı değildir. |
| `RegistrationTimeZone` | Tarihin dayanağı: `Local` (ofset yok; bilgisayarın yerel saati), `UTC` veya ofset (`+09:00`). Değer bir tarih değilse boş. |
| `TaskName` | Görevin `Tasks` klasörü altındaki yolu (`\Microsoft\Windows\Defrag\ScheduledDefrag`). Bir `Tasks` klasörünün dışında URI'si (URI yoksa dosya adı). |
| `Enabled`, `Hidden` | Görevin `Settings/Enabled` ve `Settings/Hidden` değerleri; dosya belirtmiyorsa şemanın varsayılanları (etkin, gizli değil). Değer true veya false değilse boş. |
| `ActionIndex` | Eylemin görevdeki yeri, 0'dan başlayarak. Eylemi olmayan bir görev için boş. |
| `ActionCount` | Görevin kaç eylemi olduğu. |
| `ActionType` | `Exec`, `ComHandler`, `SendEmail` veya `ShowMessage` (başka bir ad yalnızca hasarlı veya uydurma bir dosyada görülür ve `Problems` bunu bildirir). |
| `Command`, `Args`, `WorkingDirectory` | Bir program eyleminin komutu, bağımsız değişkenleri ve çalışma dizini, yazıldığı gibi: ortam değişkenleri genişletilmez. |
| `COM-ClassID` | Bir COM işleyicisinin sınıf kimliği. |
| `ActionData` | Bir COM işleyicisinin verisi (öğe içeriyorsa yazıldığı gibi XML'i), bir e-postanın `From -> To: Subject` değeri veya bir iletinin `Title: Body` değeri. |
| `User` | Eylemlerin çalıştığı hesap; bilinen SID'ler adlandırılmış olarak. |
| `UserSource` | `Principal UserId` veya `Principal GroupId`. |
| `LogonType`, `RunLevel` | Sorumlunun oturum açma türü (`InteractiveToken`, `Password`, `S4U`, …) ve çalıştırma düzeyi (`LeastPrivilege` veya `HighestAvailable`). |
| `Triggers` | Dosyadaki sırayla, sözcüklerle yazılmış her tetikleyici. Ofseti olmayan sınırlar `(local time)` ile işaretlenir. |
| `Author`, `Description`, `URI` | Yazıldığı gibi kayıt ayrıntıları. |
| `PathMatchesURI` | URI'nin görevin yolu olup olmadığı (baştaki ters eğik çizgi ve büyük/küçük harf farkı yok sayılır). `-f` ile bir `Tasks` klasörünün dışında veya URI yoksa boş. |
| `TaskSource`, `TaskVersion`, `Documentation` | `RegistrationInfo/Source`, `Version` ve `Documentation`. |
| `SecurityDescriptor` | `RegistrationInfo/SecurityDescriptor`; yazıldığı gibi bir SDDL dizesi. |
| `Context` | Eylemlerin `Context` değerinin adlandırdığı sorumlu kimliği. |
| `UserID`, `GroupID` | O sorumlunun yazıldığı gibi `UserId` ve `GroupId` değerleri. |
| `Settings` | Yazıldığı gibi her ayar (`"true"`, `"PT72H"`); iç içe ayarlar (`IdleSettings`, `NetworkSettings`, `RestartOnFailure`, `MaintenanceSettings`) nesne olarak. |
| `TriggerDetails` | Her tetikleyici için bir nesne: `Type`, `ID` ve yazıldığı gibi her değer, `StartBoundaryTimeZone` ve `EndBoundaryTimeZone`, zamanlamalar, yineleme ve bir olay tetikleyicisinin `Subscription` ve `ValueQueries` değerleri. Bir `UserID`, `User` adıyla birlikte gelir. |
| `PrincipalDetails` | Her sorumlu için her değeri ve `User` veya `Group` adını içeren bir nesne. |
| `ActionDetails` | Kaydın ait olduğu eylemin her değeri (bir e-postanın `HeaderFields` ve `Attachments` değerleri dahil). |
| `TaskData` | Görevin kendi `Data` öğesi. |
| `UnknownXML` | Şemada olmayan veya başka bir ad alanındaki öğeler ve öznitelikler; yazıldığı gibi ve bulundukları yerle birlikte (`Task/Settings: <Shiny>true</Shiny>`). |
| `Format`, `FormatVersion` | `XML` ve `<Task>` öğesinin `version` özniteliği: görevin hangi şema sürümü için kaydedildiği. |
| `SourceFile` | Görev dosyası; girdi dizinine göre göreli yolu (`-f` ile adı). |
| `Problems` | XML hataları ve okumanın durduğu yer, tarih veya Boolean olmayan değerler, eksik komutlar veya sınıf kimlikleri, hiçbir sorumluyu adlandırmayan bir `Context`, birden fazla sorumlu ve geçerli UTF-16 veya UTF-8 olmayan metin. Gizlemeyin. |

CSV'de metin listeleri `; ` ile birleştirilir ve ayrıntılar kompakt JSON olarak yazılır. JSON ve JSONL aynı alanları tutar: `Enabled`, `Hidden` ve `PathMatchesURI` Boolean, `ActionIndex` ve `ActionCount` sayıdır, `Triggers`, `UnknownXML` ve `Problems` listedir, ayrıntılar nesne ve listedir ve boş değerler `null` olur.

## Zaman çizelgesi davranışı { #timeline-behavior }

`auto-parse`, kayıtları `Persistence/ScheduledTasks.csv` (veya `.json`/`.jsonl`) olarak kaydeder ve birleştirilmiş `-j` zaman çizelgesine ekler. `super-timeline`, her eylem için görevin `RegistrationDate` zamanında bir `Scheduled task registration date (as written in the task)` olayı oluşturur; olayda yol olarak görev adı, kullanıcı olarak hesap, ayrıntılarda da komut veya sınıf kimliği bulunur. Ofseti olmayan bir tarih yerel saattir ve `--assume-offset` gerektirir. Kayıt tarihi olmayan bir görev yalnızca ayrıştırılmış çıktıda kalır. Tetikleyici sınırları hiçbir zaman olaya dönüşmez: bunlar zamanlamadır, gerçekleşmiş şeyler değildir.

## İnceleme stratejisi { #investigation-strategy }

1. Özette `\Microsoft\` dışındaki görevlerin çalıştırdığı komutların listesini okuyun; ardından `\Microsoft\` içinde komutu bir Windows programı olmayan görevleri arayın.
2. Gizli görevleri, `LogonType` değeri `Password` veya `S4U` olanları, `RunLevel` değeri `HighestAvailable` olanları ve kullanıcının yazabildiği klasörlerdeki (`AppData`, `ProgramData`, `Users\Public`, `Temp`) ya da betik yorumlayıcılarını çalıştıran (`powershell -enc`, `cmd /c`, `mshta`, `rundll32`, `regsvr32`, `wscript`) komutları filtreleyin.
3. Kısa yineleme aralıklarını ve bir programı çalışır durumda tutan oturum açma, sistem başlangıcı ve olay tetikleyicilerini kontrol edin.
4. `TaskName` ve `ActionIndex` üzerinden `parse-registry taskcache` çıktısıyla karşılaştırın ve oradaki son çalıştırma zamanını ve sonucunu kontrol edin.
5. Görev adını 4698 ile 4702 arasındaki Security olaylarıyla, Task Scheduler'ın 106 (kaydedildi), 140 (güncellendi), 141 (silindi) ile 200 ve 201 (eylem başladı ve tamamlandı) olaylarıyla, komut için de Prefetch ve işlem oluşturma olaylarıyla ilişkilendirin.

## Test edilen sürümler { #tested-versions }

DFIR Artifact Museum'dan Windows 10 ve Windows Server 2022 görev dosyaları (204'ünün tamamı; bunların 15'i Juntei'nin testlerinde yer alır) ve her tetikleyici ve eylem türünü, her ayarı, iki bayt sırasında UTF-16'yı, UTF-8'i, dolguyu, bilinmeyen öğeleri ve hasarlı dosyaları kapsayan yapay dosyalar. Python'un ElementTree modülüyle yapılan bağımsız bir okuma, herkese açık 204 dosyanın tamamında aynı değerleri bulur.

## Daha fazla ayrıntı { #further-details }

- [Görev Zamanlayıcı Önbelleği](taskcache.md): her görevin kayıt defteri tarafı, son çalıştırma zamanlarıyla birlikte
- [Persistence Hunter](../commands/persistence-hunter.md): görev eylemlerini diğer kalıcılık kayıtlarıyla birlikte puanlar
- [Microsoft: Task Scheduler şeması](https://learn.microsoft.com/en-us/windows/win32/taskschd/task-scheduler-schema)
- [Microsoft: schtasks](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/schtasks)
- [MITRE ATT&CK T1053.005 Scheduled Task](https://attack.mitre.org/techniques/T1053/005/)
- [DFIR Artifact Museum](https://github.com/AndrewRathbun/DFIRArtifactMuseum)
