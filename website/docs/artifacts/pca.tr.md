# Program Uyumluluk Yardımcısı Günlükleri { #program-compatibility-assistant-logs }

## Günlüklerin kaydettikleri { #what-the-logs-record }

Program Uyumluluk Yardımcısı (Program Compatibility Assistant, PCA) hizmeti (`PcaSvc`), programları
uyumluluk sorunlarına karşı izler. Windows 11 22H2'den beri üç metin dosyası da tutar.
`parse-file pca` şunları okur:

- **`PcaAppLaunchDic.txt`**: program başına bir satır; tam yol ve programın son başlatıldığı zaman
  (`LastLaunch`). Yeniden çalıştırılan bir program kendi satırını günceller. Sygnia'nın testlerinde
  masaüstünden ve başka programların pencerelerinden (Explorer, bir tarayıcının indirmeler sayfası,
  7-Zip) yapılan başlatmalar, RDP üzerinden yapılanlar da dahil, kaydedildi; komut satırından,
  zamanlanmış bir görevle veya PsExec ile yapılan başlatmalar ise kaydedilmedi.
- **`PcaGeneralDb0.txt` ve `PcaGeneralDb1.txt`**: uyumluluk olayı başına bir satır; olayın zamanı, bir
  kayıt türü, programın yolu, dosyanın açıklaması, satıcısı ve sürümü, program kimliği (program ID) ve
  bir ileti. Sygnia dört kayıt türü belirledi:
  - `0`, başarısız olan veya kurulum sırasında sonlandırılan bir yükleyici (`InstallerFailed`);
  - `1`, Windows'un engellediği bir sürücü (`DriverBlocked`), `BlockReasonHvci` gibi bir nedenle;
  - `2`, sıfırdan farklı bir çıkış koduyla sonlanan bir program (`AbnormalExit`), bu kodla birlikte;
  - `3`, bir PCA çözümleyicisine (resolver) yapılan çağrı (`PcaResolve`), çözümleyicinin adı ve sonucuyla.

<span class="evidence-strength">En iyi sonuç:</span> kaydedilen yoldaki program kaydedilen zamanda
başlatılmıştır (`LastLaunch`) veya çalışmış ve kaydedilen kodla sonlanmıştır (`AbnormalExit`). Bir
başlatma zamanı, yalnızca başlatma sözlüğünün kaydettiği son başlatmadır. Girdilerin bulunmaması, bir
programın hiç çalışmadığını göstermez.

## Konum ve toplama { #location-and-collection }

```text
C:\Windows\appcompat\pca\PcaAppLaunchDic.txt
C:\Windows\appcompat\pca\PcaGeneralDb0.txt
C:\Windows\appcompat\pca\PcaGeneralDb1.txt
```

Dizin girdisi ve `auto-parse`, dosyaları herhangi bir klasörde adlarından bulur. Windows genel
veritabanlarından birine yaklaşık 2 MB'a ulaşana kadar yazar, ardından diğerini temizleyip ona yazmaya
devam eder; bu nedenle 2 ile 4 MB arasında olay saklanır. `pca` klasörünün tamamını toplayın. Kumade bu
klasörü varsayılan olarak toplar.

Program Uyumluluk Yardımcısı'nın kayıt defteri verileri (`Compatibility Assistant\Store`) ayrı bir
artefakttır: bkz. [Uygulama Uyumluluğu](appcompat.md).

## Analist için uyarılar { #analyst-cautions }

- **Zamanlar UTC'dir.** Sygnia, başlatma sözlüğündeki zamanların UTC olduğunu tespit etti. Genel
  veritabanları da aynı saati kullanır: herkese açık test sanal makinesinde MusicBee'nin son başlatması
  16:07:48.304'te, bu başlatmanın yol açtığı PCA çözümleme kaydı ise 16:07:48.536'dadır.
- **Başlatmaların yalnızca bir kısmı kaydedilir.** Komut satırından, bir betikten, bir hizmetten,
  zamanlanmış bir görevden veya uzaktan başlatılan bir program başlatma satırı bırakmaz. Herkese açık test
  sanal makinesinde FreeFileSync'in son kaydedilen başlatmasından sonra anormal çıkışları vardır: program,
  başlatma sözlüğünün kaydetmediği bir yolla yeniden çalışmıştır.
- **Bir başlatma satırı zamanını kaybedebilir.** Windows başlatma sözlüğünü ANSI kod sayfasında
  (CP-1252) yazar ve satırı bu kod sayfasının dışındaki ilk karakterde, örneğin Kiril veya Japon
  alfabesinden bir harfte keser. Kısmi yol `Time` olmadan korunur ve `Problems` nedenini belirtir. Sygnia
  ayrıca Windows'un bundan sonra dosyaya yeni program eklemeyi bıraktığını tespit etti.
- **Genel veritabanları yolları değiştirir.** Yollar küçük harfle yazılır, sürücü harfi kaldırılır,
  klasörler çoğu zaman `%programfiles%` ve `%USERPROFILE%` gibi değişkenlerle değiştirilir ve kullanıcı adı
  değiştirilir (`%USERNAME%` veya `\users\` sonrasında `x` karakterleri). Bu yolları başlatma sözlüğü ve
  diğer artefaktlarla sonlarından eşleştirin.
- **`ProgramID`, Amcache program kimliğidir.** Bu kimliği Amcache'in `InventoryApplication` ve
  `InventoryApplicationFile` kayıtlarında arayın.

## Juntei ile ayrıştırma { #parse-with-juntei }

```text
Usage: juntei parse-file pca <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find PcaAppLaunchDic.txt and PcaGeneralDb<n>.txt
  -f, --file <FILE>      Parse one file

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json, or jsonl
  -C, --clobber             Overwrite an existing output
```

```bash
juntei parse-file pca -d evidence/ -o pca.csv
juntei parse-file pca -d evidence/ -t jsonl | jq 'select(.EventType == "LastLaunch")'
juntei parse-file pca -f PcaGeneralDb0.txt -o pca-db0.csv
```

Varsayılan dosya biçimi CSV'dir. `-t csv`, `-t json` veya `-t jsonl` verilip `-o` verilmezse kayıtlar
stdout'a yazılır. İki seçenek de verilmezse yalnızca bir özet gösterilir: sayılan dosyalar ve kayıtlar,
en son başlatmalar ve en çok anormal çıkışı olan programlar. Var olan çıktının üzerine yazmak için `-C`
ekleyin. Çıktı, `-C` ile bile hiçbir zaman girdi dosyalarından birinin üzerine yazılmaz.

Juntei, dosyadaki sırayla her satır için bir kayıt yazar. Hasar çalışmayı durdurmaz. Boş bir dosya veya
adı uygun olup biçimine uyan hiçbir satır içermeyen bir dosya raporlanır ve atlanır. Yarıda kesilmiş
veya var olmayan bir tarih içeren bir satır kaydını korur ve `Problems` neyin yanlış olduğunu belirtir.

## Çıktı alanları { #output-fields }

| Alan | Yorumlama |
|---|---|
| `Time` | Yazılan zaman, UTC olarak (RFC 3339, `Z` ile biten), milisaniye hassasiyetinde. Satırda geçerli bir zaman yoksa boş. |
| `TimeZone` | Bir `Time` varsa `UTC`. |
| `Log` | `PcaAppLaunchDic`, `PcaGeneralDb0` veya `PcaGeneralDb1`. |
| `EventType` | `LastLaunch`, `InstallerFailed`, `DriverBlocked`, `AbnormalExit`, `PcaResolve` veya başka bir kayıt türü için `Other`. |
| `RecordType` | Genel veritabanındaki kayıt türü, yazıldığı hâliyle (`0` ile `4` arası). Diğer araçlar bunu çalışma durumu (run status) olarak adlandırır. |
| `Path` | Programın yolu, yazıldığı hâliyle. |
| `PathUser` | Birim kökündeki `Users` altında yer alan profil klasörü. Ad gizliyse veya yol bir ağ paylaşımını ya da başka bir dizin altındaki klasörü gösteriyorsa alan boş kalır. Yalnızca yola bakarak programı kimin başlattığı belirlenemez. |
| `Description` | Dosyanın açıklaması, genel veritabanından. |
| `Vendor` | Dosyanın satıcısı (şirket), genel veritabanından. |
| `Version` | Dosyanın sürümü, genel veritabanından. |
| `ProgramID` | Amcache program kimliği, genel veritabanından. |
| `ExitCode` | Anormal bir çıkışın çıkış kodu, iletiden alınır (`0xc0000005`). |
| `Message` | Genel veritabanındaki ileti, yazıldığı hâliyle. |
| `SourceFile` | Okunan dosya; girdi dizinine göre göreli yolu veya `-f` ile yalnızca adı. |
| `Line` | Satırın dosyadaki numarası. |
| `Problems` | Kesilmiş veya hasarlı bir satır, geçersiz metin veya Unicode olmayan bir yol. Gizlemeyin. |

JSON ve JSONL aynı alanları tutar: `Line` bir sayı, `Problems` bir listedir ve boş değerler `null`
olur.

## Zaman çizelgesi davranışı { #timeline-behavior }

`auto-parse`, kayıtları `ProcessExecution/PCA.csv` (veya `.json`/`.jsonl`) olarak kaydeder ve
birleştirilmiş `-j` zaman çizelgesine ekler. `-Z` ile zamanlar o ofsette gösterilir. `super-timeline`,
her kaydın `Time` değerinden bir olay oluşturur: `PCA last launch`, `PCA abnormal process exit`,
`PCA installer failed`, `PCA driver blocked` veya `PCA resolve called`.

## İnceleme stratejisi { #investigation-strategy }

1. Kullanıcının yazabildiği klasörlerdeki (`Downloads`, `AppData`, `Temp`) ve çıkarılabilir ya da ağ
   sürücülerindeki `LastLaunch` kayıtlarını zamanlarıyla birlikte listeleyin.
2. Artık diskte bulunmayan programları arayın: dosya silindikten sonra da başlatma satırı kalır.
3. Çöken veya durdurulan araçlar için `AbnormalExit` kayıtlarını, bir saldırganın yüklemeye çalıştığı
   güvenlik açığı bulunan sürücüler için de `DriverBlocked` kayıtlarını okuyun.
4. Dosyanın karmaları için `ProgramID` değerini Amcache ile birleştirin ve zamanları Prefetch, BAM ve
   olay günlükleriyle karşılaştırın.

## Test edilen sürümler { #tested-versions }

Testler, sonuçlarını başka araçların bağımsız olarak okuduğu herkese açık dosyalar kullanır:

- DFIRArtifactMuseum'dan, Andrew Rathbun'ın yazısındaki sanal makineden alınan Windows 11 Pro 22H2
  dosyaları; onun PCAParser aracıyla karşılaştırılmıştır: 231 satırın tümünde her alan aynıdır.
- plaso'nun test dosyaları; plaso'nun PCA ayrıştırıcılarıyla karşılaştırılmıştır.
- Sygnia'nın araştırmasına dayanarak testler için yazılmış dosyalar: bir CP-1252 yolu, CP-1252 dışındaki
  bir karakterde kesilmiş bir satır, CRLF satır sonları, her türden birer genel veritabanı kaydı, yarıda
  kesilmiş satırlar, var olmayan tarihler ve boş bir dosya.

## Daha fazla ayrıntı { #further-details }

- [Uygulama Uyumluluğu](appcompat.md): Program Uyumluluk Yardımcısı'nın kayıt defteri verileri
- [Amcache](amcache.md): program kimlikleri, karmalarıyla birlikte
- [Sygnia: Yeni Windows 11 PCA artefaktına yakından bakış](https://www.sygnia.co/blog/new-windows-11-pca-artifact/)
- [AboutDFIR: Yeni bir Windows 11 Pro (22H2) yürütme kanıtı artefaktı](https://aboutdfir.com/new-windows-11-pro-22h2-evidence-of-execution-artifact/)
- [PCAParser](https://github.com/AndrewRathbun/PCAParser)
- [plaso PCA ayrıştırıcıları](https://github.com/log2timeline/plaso/blob/main/plaso/parsers/winpca.py)
