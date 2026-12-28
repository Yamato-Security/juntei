# WMI Deposu { #wmi-repository }

**Hangi olay kayıtlı bir komutu veya betiği tetikler ve hangi işlem çalıştırılır?**

Windows Management Instrumentation (WMI), yöneticilerin belirli koşullarda yapılacak işlemleri tanımlamasını sağlar. Örneğin bir hizmet durum değiştirdiğinde günlüğe ileti yazılabilir. Abonelik yeniden başlatmadan sonra da kalabilir. Ayarın beklenen bir ayar olup olmadığını anlamak için koşulu, işlemi ve hesabı birlikte inceleyin.

**Dizinde bir abonelik bulunması, aboneliğin etkin olduğunu veya çalıştığını kanıtlamaz.**

## Tutarlı bir kopya alın { #collection }

Veri dosyasını, dizini ve tüm eşleme dosyalarını aynı bilgisayarın aynı anlık görüntüsünden alıp bir arada tutun. En az bir okunabilir eşleme gerekir. Başka bir zamandan alınan yedek farklı sayfaları gösterebilir. Depoyu yeniden oluşturmadan kopya üzerinde çalışın.

```text
Windows\System32\wbem\Repository\
├── OBJECTS.DATA
├── INDEX.BTR
├── MAPPING1.MAP
├── MAPPING2.MAP
└── MAPPING3.MAP
```

## Juntei ile ayrıştırma { #parsing }

Alt klasörleri taramak için `-d`, tek dosya için `-f` kullanın. `--computer` seçeneğini yalnızca verilerin tek bir bilinen bilgisayara ait olması durumunda belirtin. `-o` olmadan `-t` kullanılırsa kayıtlar standart çıktıya yazılır. Dosya için varsayılan biçim CSV'dir. Çok satırlı betikler için JSONL kullanışlıdır.

```bash
juntei parse-file wmi-repository -d evidence/ -o wmi.csv
juntei parse-file wmi-repository -f Repository/OBJECTS.DATA --computer LAB01 -o wmi.jsonl -t jsonl
juntei auto-parse -d evidence/ -o parsed/ -j combined.jsonl
```

`auto-parse` → `parsed/<host>/Persistence/WMIRepository.csv` · `WMIRepository-logs.txt`

## Bir aboneliği izleyin { #subscriptions }

`Binding` satırlarından başlayın. Aynı bilgisayarda ve aynı kaynak dosyada `FilterRecordID` ve `ConsumerRecordID` değerlerini `RecordID` ile eşleştirin. Filtre izlenecek koşulu, tüketici ise eylemi belirler. İzlenen ad alanı ile aboneliğin tutulduğu ad alanı farklı olabilir.

```bash
jq -c 'select(.RecordType == "Binding") | {SourceFile, RecordID, FilterRecordID, ConsumerRecordID}' wmi.jsonl
```

`tests/wmi_repository_cli.rs` · `LAB01` · `root\Lab`

| `RecordType` | `RecordID` | Alan |
| --- | --- | --- |
| `Binding` | `9.108` | `FilterRecordID = 6.106` · `ConsumerRecordID = 7.107` |
| `Filter` | `6.106` | `EventNamespace = root\Other` · `Query = SELECT * FROM Example` |
| `Consumer` | `7.107` | `Name = Viewer` · `ScriptingEngine = Demo` |

`Resolved` · `Unresolved` · `Ambiguous` · `MissingReference` · `UnsupportedReference`

Hedef eksik, uzak, belirsiz veya desteklenmeyen türdeyse özgün başvuru metni korunur. Hedef eksikliği toplama sırasında oluşabilir. Benzer adlardan veya farklı kopyalardan eşleştirme yapmayın.

Oluşturan kişi yerine yöneticiler grubu kaydedilebilir. Oluşturan, eylemi çalıştıracak hesap ve oturum açmış kullanıcı farklı olabilir.

Eylemi beklenen yazılım listesiyle karşılaştırın. Kayıt işlemini WMI Activity günlüğünde veya Sysmon 19–21 olaylarında arayın. Çalışmayı doğrulamak için ayrıca Security 4688 veya Sysmon 1 gibi işlem oluşturma kayıtlarına bakın. Betik metnine güvenmeyin.

## Çıktı alanları { #fields }

| Alan | Yorum |
| --- | --- |
| `RecordType`, `State` | Kayıt türü ve çözümleme durumu. Sınıf yapıyı tanımlar, örnek değerleri tutar. |
| `Comp`, `CompSource` | Bilgisayar ve adının kaynağı. Otomatik ayrıştırma bilgisayarın nasıl belirlendiğini kaydeder. Bilinmiyorsa boş kalır. |
| `User`, `UserSource`, `CreatorSID` | Oluşturanın SID'si ve varsa bilinen adı. Çözümlenemeyen SID sayısal kalır. |
| `Namespace`, `NamespaceSource`, `ChildNamespace` | Ad alanı, nasıl belirlendiği ve alt ad alanının tam yolu. |
| `NamespaceOwnerSID`, `NamespaceDACL` | Ad alanının güvenlik tanımlayıcısındaki sahip ve kayıt sırasıyla isteğe bağlı erişim izinleri. Maskeler sayısal WMI haklarıdır. Özgün baytlar özelliklerde kalır. |
| `Class`, `SuperClass`, `Name` | Sınıf, üst sınıf ve varsa örnek adı. |
| `EventNamespace`, `QueryLanguage`, `Query`, `EventAccess` | Filtrenin olay kaynağı, sorgu dili, koşulu ve erişim kısıtlaması. |
| `ExecutablePath`, `CommandLineTemplate` | Kayıtlı çalıştırılabilir dosya ve komut şablonu. Bağımsız değişkenler yer tutucular içerebilir. |
| `ScriptingEngine`, `ScriptFileName`, `ScriptText` | Betik motoru, başvurulan dosya ve satır içi içerik. Dosya adı tek başına dosyanın içeriğini vermez. |
| `Filter`, `Consumer`, `MaintainSecurityContext` | Filtre ve tüketicinin özgün yolları ile güvenlik bağlamının korunup korunmayacağı. |
| `FilterStatus`, `FilterRecordID`, `ConsumerStatus`, `ConsumerRecordID` | Her hedefin eşleşme durumu ve tek eşleşme varsa yerel kayıt kimliği. |
| `ClassTimeUTC`, `InstanceTime1UTC`, `InstanceTime2UTC` | UTC başlık saatleri. Oluşturma saati değildir. Bkz. [Zaman çizelgesi](#timeline-behavior). |
| `Properties` | Sınıfın bildirdiği özellik türleri veya örneğin türleriyle birlikte değerleri. CSV aynı nesneyi bir hücrede JSON olarak saklar. `CIMObjectOffset` veri alanı içindeki konumdur. İç içe nesneler özyinelemeli olarak çözümlenmez. |
| `SourceFile`, `IndexFile`, `MappingFile`, `MappingGeneration` | Göreli kaynak yolu ve aynı klasördeki yardımcı dosya adları. Kullanılabilir en yeni eşleme nesli seçilir. |
| `IndexKey`, `IndexPage`, `RecordID` | Dizin yolu, mantıksal dizin sayfası ve nesne kimliği (mantıksal nesne sayfası ve giriş kimliği). Kimliği belirlerken kaynak dosyayı da kullanın. |
| `LogicalPage`, `Offset`, `Size` | Mantıksal nesne sayfası, ilk parçanın fiziksel bayt konumu ve dizindeki bayt uzunluğu. Sonraki sayfalar bitişik olmayabilir. |
| `Problems` | Okuma veya çözümleme hataları. Eksik bir değeri yokluk kanıtı saymadan önce kontrol edin. |

## Zaman çizelgesi { #timeline-behavior }

Başlık saatleri bir nesnenin ne zaman oluşturulduğunu veya değiştirildiğini göstermez. Windows 11 üzerindeki testlerde, WMI hizmeti çalışırken yazılan her sınıf ve örnek, hizmetin depoyu açtığı saate her yazma için 100 nanosaniye eklenmiş değeri aldı. Hizmetin başlamasından günler sonra oluşturulan bir nesne de başlangıç saatini gösterdi. `InstanceTime2UTC`, örneğin sınıfına ait `ClassTimeUTC` değerini tekrarlar.

`ClassTimeUTC` ve `InstanceTime1UTC` yalnızca Windows'un nesneyi en son bu saatte veya sonrasında yazdığını gösterir. Bu nedenle `super-timeline`, WMI satırlarını zaman çizelgesine koymaz ve zamansız olarak sayar. Kaydın ne zaman yapıldığını belirlemek için WMI Activity günlüğüne veya Sysmon 19–21 olaylarına bakın.

## Kapsam ve sınırlar { #limits }

Juntei aynı dosyadaki nesne ve dizin eşleme tablolarını birlikte kullanır. Aynı neslin kopyaları farklıysa önce eksiksiz çifti, ardından en çok kaydın çözülebildiği çifti seçer. Yalnızca yeni nesilde hiçbir nesne çözülemezse eski bir nesli dener. Okunamayan bir eşleme dosyası olduğunda da envanter eksik sayılır, çünkü dosyanın nesli bilinmez ve en yeni nesil olabilir. Hangi kopyanın neden seçildiğini görmek için `MappingFile` ve `Problems` alanlarına bakın.

Juntei kopyaları karşılaştırırken zaman damgalarını, oluşturucuların SID değerlerini ve ad alanı izinlerini denetler. Kayıt ve sorun sayıları eşitse önce her iki ucu da çözümlenmiş bağlama sayısı, ardından çözümlenmiş uç noktaların toplam sayısı daha yüksek olan kopyayı tercih eder. Eşitlik sürerse dosya adına göre sıralamada ilk dosyayı seçer ve eşitliği bildirir.

`Indexed` seçilen dizinden erişilebildiğini, `IndexWithWarnings` depoda sorun olduğunu belirtir. `Partial` okunabilen alanları korur. `Undecoded` girdi veya nesne sorununu gösterir. Bu durumlar etkin ve silinmiş abonelikleri ayırmaz.

[Persistence Hunter](../persistence-hunter/index.md#wmi_event_subscription) silme sonrasında kalmış olabilecek dizeleri ham veride ayrıca arar. Yeniden yapılandırma veya sayfaların tekrar kullanılması eski kanıtları silebilir. Bu yöntemler canlı WMI sağlayıcılarını listelemez.

Vista ile gelen 64 karakterli kimliklere sahip 2.2 biçimi desteklenir. Eski XP biçimi desteklenmez. Dizin taraması ve çözümlenen veri sınırları depo dosyalarının boyutuyla birlikte büyür, böylece büyük bir sunucu deposu da tamamen okunur. Kalıtım derinliği de sınırlıdır. Ulaşılan her sınır çıktıda belirtilir.

Windows 7, Windows 10 22H2, Windows 11 ve Windows Server 2016 ve 2019 verileriyle test edildi.

## Ayrıntılı bilgi { #further-details }

- [`parse-file wmi-repository`](../commands/execution.md#parse-file-wmi-repository) · [WMI Deposu](../resources/validation.md#wmi-repository)
- Microsoft Learn · [WMI](https://learn.microsoft.com/en-us/windows/win32/wmisdk/receiving-events-at-all-times) · [`__EventFilter`](https://learn.microsoft.com/en-us/windows/win32/wmisdk/--eventfilter) · [`__FilterToConsumerBinding`](https://learn.microsoft.com/en-us/windows/win32/wmisdk/--filtertoconsumerbinding)
- [Sysmon 1, 19–21](https://learn.microsoft.com/en-us/sysinternals/downloads/sysmon) · [Security 4688](https://learn.microsoft.com/en-us/windows/security/threat-protection/auditing/event-4688)
- [Joachim Metz, dtformats](https://github.com/libyal/dtformats/blob/main/documentation/WMI%20repository%20file%20format.asciidoc) · [Mandiant FLARE, python-cim](https://github.com/mandiant/flare-wmi/tree/master/python-cim) · [Sootmark WMI](https://github.com/Sootmark/wmi/tree/68c85870619a2a081d96857ab4da584858ddf360/tests/oracle)
