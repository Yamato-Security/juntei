# Microsoft Defender Koruma Günlükleri { #microsoft-defender-protection-logs }

## Günlüklerin kaydettikleri { #what-the-logs-record }

Microsoft Defender, olay günlüklerinden ayrı olarak sorun giderme için kendi metin günlüklerini yazar.
Olay günlükleri dolup üzerine yazıldıktan veya temizlendikten sonra bile bu günlükler çoğu zaman neyin
çalıştığını ve neyin bulunduğunu hâlâ tutar. `parse-file defender-logs` şunları okur:

- **Koruma günlükleri** (`MPLog-<date>-<time>.log`):
  - Defender'ın adına dosya taradığı programlar; her programın süreç kimliği ve en uzun süren dosyayla
    birlikte (`EstimatedImpact`), ayrıca bir süreç taramasının sayıları (`ProcessCounts`);
  - tespitler (`DetectionAdd`, `DetectionEvent`), bunlara karşı ne yapıldığı (`DetectionClean`,
    `ThreatAction`) ve onları bulan taramalar (`ResourceScan`);
  - Defender'ın raporladığı komut satırları (`Threat`, `Lowfi`) ile süreç belleğindeki taramalar ve
    tespitler (`EmsScan`, `EmsDetection`);
  - bulutta sorgulanan dosyalar, SHA-1 ve SHA-256 değerleriyle (`SdnQuery`); dosya sistemi filtresinin
    engellediği veya tarayamadığı dosyalar (`BlockedFile`, `UnsuccessfulScan`); Defender'ın kararını
    önbelleğe almayı bıraktığı dosyalar (`FilterCachingDisabled`) ve dosyaların özgün adları
    (`OriginalFileName`);
  - davranış izleme telemetrisi: kimliği, yürütülebilir dosya yolu, SHA-256 değeri ve eşleştiği davranış
    imzasıyla birlikte bir süreç (`BmTelemetry`);
  - yol ve süreç dışlamaları (`Exclusion`, `ProcessExclusion`), gerçek zamanlı koruma ayarları ve
    değişiklikleri (`RtpPerf`, `RtpConfigChange`) ve hizmet günlüğü başlıkları (`LogHeader`).
- **Tespit günlükleri** (`MPDetection-<date>-<time>.log`): hizmetin başlatılmaları ve durdurulmaları ile
  ürün, motor ve imza sürümleri (`ServiceStarted`, `ServiceStopped`, `Version`).

Bu günlüklerdeki satırların çoğu Defender'ın kendi sorun giderme iletileridir. Juntei yukarıda listelenen
girdileri dışa aktarır.

<span class="evidence-strength">En iyi sonuç:</span> Defender girdiyi kaydedilen zamanda kaydetmiştir.
Bir `EstimatedImpact` veya `BmTelemetry` girdisindeki program, Defender onun için tarama yaptığında
çalışıyordu. Tespit ürünün kararıdır; tehdidin çalıştığını göstermez. Bir düzeltme girdisi de tehdidin
tamamen kaldırıldığını göstermez.

## Konum ve toplama { #location-and-collection }

```text
C:\ProgramData\Microsoft\Windows Defender\Support\MPLog-<date>-<time>.log
C:\ProgramData\Microsoft\Windows Defender\Support\MPDetection-<date>-<time>.log
```

Dizin girdisi ve `auto-parse`, günlükleri herhangi bir klasörde adlarından bulur. Defender'ın `Support`
içindeki diğer dosyaları, örneğin `MpCmdRun.log`, başka biçimlerdedir ve okunmaz. Defender zamanla yeni
günlükler başlatır ve bunların yalnızca bir kısmını saklar; bu nedenle günlüklerin ne kadar geriye gittiği
değişir. `Support` klasörünün tamamını toplayın. Kumade bu klasörü, Defender klasörünün geri kalanıyla
birlikte varsayılan olarak toplar.

Tespit geçmişi ve karantina ayrı artefaktlardır: bkz.
[Defender Tespit Geçmişi](defender-history.md) ve [Defender Karantinası](defender-quarantine.md).

## Analist için uyarılar { #analyst-cautions }

- **Zamanlar.** `TimeZone`, her `Time` değerinin nasıl yazıldığını belirtir:
  - `UTC`: satır `Z` ile biten veya ofset içeren bir zaman yazar; Juntei bunu UTC'ye çevirir. Daha yeni
    günlükler `Z` olmadan da zaman yazar: başlığı (`Current time: … UTC`) ilk zamanlı satırından en
    fazla 60 saniye uzakta olan bir hizmet günlüğünün içinde bu zamanlar UTC olarak okunur.
  - `Local`: kaynak taraması ve tehdit eylemi blokları, bilgisayarın yerel saatini ay önce gelecek
    şekilde yazar (`03-10-2022 14:49:22`). Bu durumda `Time` ofset içermez: `super-timeline` onu yalnızca
    `--assume-offset` ile kullanır.
  - `Unknown`: saat dilimi belirtilmeden yazılmış başka bir zaman; örneğin bir tespit günlüğündeki zaman
    veya başlığı UTC olduğunu göstermeyen bir günlüğün bir satırı.

  Juntei hiçbir zaman dosyanın kendi zamanlarından bir zaman almaz.
- **Bir davranış izleme girdisi, sürecinin oluşturulma zamanıyla tarihlenir**; bu zaman Defender'ın
  yazdığı FILETIME değerinden (`ProcessCreationTime`) alınır. Blok, Defender'ın yazdığı yerel saati de
  tutar (`Details` içinde `CreationTime`).
- **Bir süreç taramasının sayılarının kendi zamanı yoktur.** `ProcessCounts`, kendisinden önceki zamanlı
  satırın zamanını, yani taramanın başlangıcını alır.
- **Dışlama satırları Defender'ın kendi dışlamalarını da listeler.** Gerçek zamanlı koruma her
  başladığında Defender, kendi programları ve Windows Error Reporting için yerleşik olanlar da dahil olmak
  üzere dışlamalarını yazar. Bir dışlama satırının zamanı, dışlamanın eklendiği zaman değil, Defender'ın
  satırı yazdığı zamandır.
- **Yollar Defender'ın yazdığı gibidir**: sürücü harfli bir yol, bir `\Device\HarddiskVolume<n>` yolu
  veya bir `\\?\` yolu; bazen bir arşiv üyesiyle birlikte (`->`).

## Juntei ile ayrıştırma { #parse-with-juntei }

```text
Usage: juntei parse-file defender-logs <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find MPLog-*.log and MPDetection-*.log
  -f, --file <FILE>      Parse one log

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json, or jsonl
  -C, --clobber             Overwrite an existing output
```

```bash
juntei parse-file defender-logs -d evidence/ -o defender-logs.csv
juntei parse-file defender-logs -d evidence/ -t jsonl \
  | jq 'select(.EntryType == "DetectionAdd" or .EntryType == "Threat")'
juntei parse-file defender-logs -f MPLog-20220310-113238.log -o mplog.csv
```

Varsayılan dosya biçimi CSV'dir. `-t csv`, `-t json` veya `-t jsonl` verilip `-o` verilmezse kayıtlar
stdout'a yazılır. İki seçenek de verilmezse yalnızca bir özet gösterilir: sayılan günlükler ve girdiler,
en sık adı geçen tehditler ve günlüğe yazılan dışlamalar. Var olan çıktının üzerine yazmak için `-C`
ekleyin. Çıktı, `-C` ile bile hiçbir zaman girdi dosyalarından birinin üzerine yazılmaz.

Juntei her girdi için, dosya ve satır sırasına göre bir kayıt yazar. Hasar çalışmayı durdurmaz. Boş bir
günlük, örneğin yalnızca bayt sırası işaretini içeren bir tespit günlüğü, raporlanır ve atlanır. Kısa
kesilmiş bir blok veya geçerli UTF-16 ya da UTF-8 olmayan metin kayıtlarını korur ve `Problems` neyin
yanlış olduğunu belirtir.

## Çıktı alanları { #output-fields }

| Alan | Yorumlama |
|---|---|
| `Time` | Girdinin zamanı: UTC (RFC 3339, `Z` ile biten) veya günlük saat dilimini yazmıyorsa ofsetsiz bir zaman (`YYYY-MM-DD HH:MM:SS`). Hassasiyet, yazılan hassasiyettir. Girdinin zamanı yoksa boştur; örneğin koruma başlamadan önce yazılmış bir gerçek zamanlı koruma günlüğü (`RTP Start:N/A`). |
| `TimeZone` | `UTC`, `Local` veya `Unknown`. Yukarıdaki uyarılara bakın. |
| `Log` | `MPLog` veya `MPDetection`. |
| `EntryType` | `EstimatedImpact`, `ProcessCounts`, `DetectionAdd`, `DetectionEvent`, `DetectionClean`, `ThreatAction`, `ResourceScan`, `Threat`, `Lowfi`, `EmsScan`, `EmsDetection`, `SdnQuery`, `BlockedFile`, `UnsuccessfulScan`, `FilterCachingDisabled`, `OriginalFileName`, `BmTelemetry`, `Exclusion`, `ProcessExclusion`, `RtpPerf`, `RtpConfigChange`, `LogHeader`, `ServiceStarted`, `ServiceStopped` veya `Version`. |
| `ThreatName` | Tehdit veya imza adı; örneğin `Trojan:BAT/Vigorf.A`. |
| `Process` | Süreç: Defender'ın adına tarama yaptığı program, engellenen bir dosyayı açan süreç, bellekte taranan süreç veya bir davranış izleme girdisinin yürütülebilir dosya yolu. |
| `ProcessID` | Defender'ın yazdığı süreç kimliği. |
| `Path` | Girdinin ilgili olduğu dosya: tespit edilen, taranan, engellenen, sorgulanan veya dışlanan dosya. |
| `CommandLine` | Bir `Threat` veya `Lowfi` girdisinin komut satırı. Algılama hedefi `CmdLine:` ile başlıyorsa bu alanda komut da gösterilir. Varsa `;internalCmdLine:` işaretinden önceki bölüm alınır. Hedefin tamamı `Details` içinde kalır. |
| `SHA1` | Bir dosyanın SHA-1 değeri: bir bulut sorgusundaki dosyanın veya bir tehdit eyleminin uygulandığı dosyanın. |
| `SHA256` | Bir dosyanın SHA-256 değeri: bir bulut sorgusundaki dosyanın veya bir davranış izleme girdisinin yürütülebilir dosyasının. |
| `Action` | Ne yapıldığı; örneğin `MP_THREAT_ACTION_QUARANTINE` veya `quarantine`. |
| `Details` | Diğer tüm değerler, Defender'ın yazdığı etiketle ve yazıldıkları sırayla (CSV'de `Label: value; …`). JSON'da bu değerlerden oluşan bir nesnedir; bir bloğun kaynakları gibi birden fazla kez yazılan bir etiketin tüm değerleri bir listede yer alır. |
| `SourceFile` | Okunan dosya; girdi dizinine göre göreli yolu veya `-f` ile yalnızca adı. |
| `Line` | Girdinin başladığı satır. |
| `Problems` | Kısa kesilmiş bir blok, geçersiz metin veya Unicode olmayan bir yol. Gizlemeyin. |

Kendi sütunu olan bir değer `Details` içinde tekrarlanmaz. Bir girdi bir etiketi birden fazla kez
yazdığında ilk değer sütunda yer alır, diğerleri `Details` içinde kalır. JSON ve JSONL aynı alanları
tutar: `Line` bir sayı, `Problems` bir listedir ve boş değerler `null` olur.

## Zaman çizelgesi davranışı { #timeline-behavior }

`auto-parse`, kayıtları `SecurityProducts/DefenderLogs.csv` (veya `.json`/`.jsonl`) olarak kaydeder ve
birleştirilmiş `-j` zaman çizelgesine ekler. `-Z` ile UTC zamanları o ofsette gösterilir; yerel ve
bilinmeyen zamanlar olduğu gibi bırakılır. `super-timeline`, her kaydın `Time` değerinden, Defender'ın
kaydettiği şeyle etiketlenmiş bir olay oluşturur; örneğin `Defender detection added`,
`Defender scanned files for a process` veya `Process created (Defender behavior monitoring)`. Ofsetsiz
bir zaman yalnızca `--assume-offset` ile olaya dönüşür.

## İnceleme stratejisi { #investigation-strategy }

1. Tespitleri (`DetectionAdd`, `DetectionEvent`), bunların tehditlerini ve yollarını ve bunlara karşı ne
   yapıldığını (`DetectionClean`, `ThreatAction`) listeleyin. Bunları
   [tespit geçmişiyle](defender-history.md) karşılaştırın: günlükler, geçmiş dosyaları artık bulunmayan
   tespitleri tutuyor olabilir.
2. `Threat` ve `Lowfi` komut satırlarını okuyun: Defender, kimlik bilgilerini dökme veya görev zamanlama
   gibi şüpheli komut satırlarını raporlar. Düşük doğruluklu bir rapor (`Lowfi`) hiçbir şeyi engellemez.
3. `EstimatedImpact` ve `BmTelemetry` girdilerindeki programları listeleyin: her biri o anda, süreç
   kimliğiyle birlikte çalışıyordu. Başka hiçbir izi olmayan araçları arayın.
4. `SdnQuery` ve `BmTelemetry` girdilerindeki SHA-1 ve SHA-256 değerlerini gösterge olarak alın ve başka
   bilgisayarların günlüklerinde arayın.
5. `Exclusion` ve `ProcessExclusion` girdilerinde Defender'a ait olmayan yolları kontrol edin: bir
   saldırganın eklediği bir dışlama, araçlarının taranmasını engeller.
6. Defender'ın olay günlükleri, Prefetch, Amcache ve USN Journal ile doğrulayın.

## Test edilen sürümler { #tested-versions }

Testler herkese açık dosyalar kullanır ve günlüklerin kendi metnindeki girdileri sayar:

- DFIRArtifactMuseum'dan, APT Simulator çalıştırıldıktan sonraki Windows 10 ve Windows Server 2022 koruma
  günlükleri ile Belkasoft'un CTF'ine ait günlükler. Ayrıştırıcı, Intrinsec'in `mplog_parser` aracının üç
  koruma günlüğünden okuduğu her satırı ve onun kaçırdığı girdileri (numaralı `DETECTION_ADD#1`
  satırları, başka kaynaklardan gelen tespit olayları, daha fazla başarısız tarama ve EMS taraması) okur.
- Aynı CTF'ten bir tespit günlüğü ve boş bir tespit günlüğü.
- Ayrıştırıcının testleri için CrowdStrike, Intrinsec ve artefacts.help'in belgelediği satır biçimlerinde
  yazılmış, herkese açık günlüklerde bulunmayan girdileri içeren bir koruma günlüğü.
- Kısa kesilmiş bloklar, UTF-16'da artık kalan tek bir son bayt ve `Support` klasöründeki diğer dosyalar.

## Daha fazla ayrıntı { #further-details }

- [Defender Tespit Geçmişi](defender-history.md): her tespit için bir dosya
- [Defender Karantinası](defender-quarantine.md): karantinaya alınan dosyalar
- [CrowdStrike: Adli incelemelerde Microsoft Protection Logging nasıl kullanılır](https://www.crowdstrike.com/en-us/blog/how-to-use-microsoft-protection-logging-for-forensic-investigations/)
- [Intrinsec mplog_parser](https://github.com/Intrinsec/mplog_parser)
- [ys-defender-history-parser](https://github.com/Yamato-Security/ys-defender-history-parser)
