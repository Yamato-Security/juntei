# PowerShell transkriptleri { #powershell-transcripts }

## Transkriptlerin kaydettikleri { #what-the-transcripts-record }

PowerShell, bir kullanıcı `Start-Transcript` çalıştırdığında ve transkript oluşturma ilkeyle açıldığında her oturum için bir transkript yazar (Grup İlkesi ayarı **Turn on PowerShell Transcription** veya PowerShell 7 için `powershell.config.json`). Transkript, şunları içeren bir metin dosyasıdır:

- her oturum için bir üst bilgi: başlangıç zamanı, kullanıcı ve run-as kullanıcısı, oturum yapılandırması, bilgisayar ve işletim sistemi sürümü, tüm komut satırıyla birlikte konak uygulaması, süreç kimliği ve PowerShell sürüm tablosu;
- her komut, istem ve ardından komut metni olarak; çıktısı da hatalar dahil konsolun gösterdiği gibi;
- çağrı üst bilgileri (`Start-Transcript -IncludeInvocationHeader` veya ilkedeki **Include invocation headers**) varsa her komutun başladığı zaman;
- transkript durdurulduğunda bitiş zamanını içeren bir alt bilgi.

<span class="evidence-strength">En iyi sonuç:</span> üst bilgideki kullanıcı, başlangıç zamanından itibaren bilgisayarda bir PowerShell oturumu çalıştırmıştır ve kaydedilen komutlar bu oturumda, gösterilen çıktıyla çalıştırılmıştır. Çağrı üst bilgileri varsa her komut kaydedilen zamanında başlamıştır.

## Konumlar ve toplama { #locations-and-collection }

```text
C:\Users\<user>\Documents\PowerShell_transcript.<computer>.<id>.<time>.txt
C:\Users\<user>\Documents\<yyyyMMdd>\PowerShell_transcript.<computer>.<id>.<time>.txt
<OutputDirectory>\<yyyyMMdd>\PowerShell_transcript.<computer>.<id>.<time>.txt
```

`-Path` olmadan çalıştırılan `Start-Transcript`, kullanıcının Belgeler klasörüne (Linux ve macOS'ta `$HOME`) yazar. İlkeyle transkript oluşturma, ilkenin çıktı dizini altında her gün için bir klasöre (`yyyyMMdd`) yazar. Çıktı dizini belirtilmemişse kullanıcının Belgeler klasörüne, doğrudan veya her gün için bir klasöre yazar. Çıktı dizini çoğu zaman bir ağ paylaşımıdır: bunu `HKLM\SOFTWARE\Policies\Microsoft\Windows\PowerShell\Transcription` altındaki `OutputDirectory` değerinden (PowerShell 7 için `PowerShellCore`) okuyun ve orayı da toplayın. Windows PowerShell 2.0 ile 4.0 dosyayı `PowerShell_transcript.<time>.txt` olarak adlandırıyordu.

Dizin girdisi ve `auto-parse`, `PowerShell_transcript.*.txt` adlı dosyaları büyük/küçük harf ayrımı yapmadan herhangi bir klasörde bulur. `-Path` ile kaydedilmiş bir transkript herhangi bir ada sahip olabilir: bunu, transkript üst bilgisi, alt bilgisi veya komut başlangıç zamanı içeren her dosyayı okuyan `-f` ile ayrıştırın. Kumade transkriptleri `--command-output` ile toplar.

## Analist için uyarılar { #analyst-cautions }

- **Zamanlar yereldir ve ofset içermez.** PowerShell, bilgisayarın yerel saatini saniye hassasiyetinde yazar. UTC artefaktlarıyla karşılaştırmadan önce bilgisayarın saat dilimini (`SYSTEM` kovanındaki `TimeZoneInformation`) bulun.
- **Çağrı üst bilgileri yoksa komutların zamanı yoktur.** Yalnızca oturumun başlangıcı ve bitişi zamanlıdır; komutlar çalıştırıldıkları sırada yer alır.
- **Her komut yazılmaz.** `-Command`, `-File` veya `-EncodedCommand` ile çalıştırılan bir betik çıktısını yazar, ancak komutlarını yazmaz. Betik, `-Command` için `HostApplication` içindedir; `-EncodedCommand` için ise orada base64 kodlu UTF-16LE metin olarak bulunur. `Enter-PSSession` içinde yazılan komutlar uzak istemle (`[SRV01]: PS C:\>`) yazılır; `Invoke-Command` ile diğer bilgisayarda çalıştırılanlar ise yazılmaz.
- **Bir oturum alt bilgi olmadan bitebilir.** Pencereyi kapatmak veya süreci sonlandırmak bitiş zamanı bırakmaz ve son komutun çıktısı eksik kalabilir.
- **Transkriptler değiştirilebilir veya silinebilir.** Çıktı dizini korunmadığı sürece, kullanıcının yazabildiği bir klasördeki düz metin dosyalarıdır. Windows PowerShell 2.0 (yüklü olduğu yerlerde `powershell.exe -Version 2`) ilkeyi yok sayar. Bir transkriptin bulunmaması, PowerShell'in çalışmadığını göstermez.
- **Juntei, PowerShell'in varsayılan istemini tanır** (`PS <location>>`). Bir komut başlangıç zamanından sonraki satır, istem ne olursa olsun komuttur. Çağrı üst bilgileri yoksa özel bir istem, komutlarını çıktının içinde bırakır; varsayılan bir istemle başlayan çıktı ise (`Get-Help` çıktısındaki bir örnek gibi) komut olarak okunur.

## Juntei ile ayrıştırma { #parse-with-juntei }

```text
Usage: juntei parse-file powershell-transcript <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find PowerShell_transcript.*.txt
  -f, --file <FILE>      Parse one transcript, with any name

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json, or jsonl
  -C, --clobber             Overwrite an existing output
```

```bash
juntei parse-file powershell-transcript -d evidence/ -o transcripts.csv
juntei parse-file powershell-transcript -d evidence/ -t jsonl | jq -r 'select(.EntryType == "Command") | .Command'
juntei parse-file powershell-transcript -f transcript-copy.txt -o transcript.csv
```

Varsayılan dosya biçimi CSV'dir. `-t csv`, `-t json` veya `-t jsonl` verilip `-o` verilmezse kayıtlar stdout'a yazılır. İki seçenek de verilmezse yalnızca bir özet gösterilir: sayılan dosyalar, oturumlar ve kayıtlar, bitişi olmayan oturumlar ile kullanıcılar, bilgisayarlar ve konak uygulamaları. Var olan çıktının üzerine yazmak için `-C` ekleyin. Çıktı, `-C` ile bile hiçbir zaman girdi dosyalarından birinin üzerine yazılmaz.

Juntei, dosyadaki sırayla her oturum başlangıcı, komut, oturum bitişi ve oturum dışındaki her metin bloğu için bir kayıt yazar:

- **Üst bilgiler konuma göre okunur.** Windows PowerShell 5.1, başlığı ve etiketleri sistem dilinde yazar (Almanca sistem `Startzeit` ve `Befehlsstartzeit` yazar); bu nedenle değerler üst bilgideki yerlerine göre alınır. Windows PowerShell 2.0 ile 4.0'ın daha kısa üst bilgisi ve `-UseMinimalHeader` da okunur.
- **Bir komut, devam satırlarıyla birlikte tutulur.** Komutun metni eksik olduğunda (açık kalmış bir parantez, dize, here-string veya yorum ya da ters tırnak veya boru karakteriyle biten bir satır), sonraki satırlar komut tamamlanana kadar ona dahildir. Hiç tamamlanmayan metin yalnızca ilk satırını tutar. Komuttan sonra gelen ve PowerShell'in çıktıdan önce devam eden komut satırları için yazdığı `>> ` ile başlayan satırlar da komuta dahildir.
- **İlk komuttan önceki çıktı oturum başlangıcına aittir**: transkript dosyasını adlandıran satır veya bir betiğin tüm çıktısı.
- **Bir dosyada birden çok üst bilgi olabilir.** `-Append` ile ekleme aynı dosyaya yeni oturumlar ekler ve bir süreç üst bilgisini yeniden yazabilir (testlerde PowerShell 7, ilkeyle transkript oluşturmada bunu yaptı): her üst bilgi yeni bir oturum numarası başlatır.

Hasar çalışmayı durdurmaz. Boş bir dosya veya transkript üst bilgisi, alt bilgisi ya da komut başlangıç zamanı içermeyen bir dosya raporlanır ve atlanır. 256 MiB'den büyük bir dosya okunmaz.

## Kodlama { #encoding }

PowerShell UTF-8 yazar (Windows PowerShell bayt sırası işaretiyle) veya eklediği dosyanın kodlamasını korur. Juntei; bayt sırası işaretli veya işaretsiz UTF-8'i, bayt sırası işaretli UTF-16LE ve UTF-16BE'yi ve işaretsiz UTF-16LE'yi okur. Geçersiz baytlar U+FFFD'ye dönüştürülür ve `Problems` bunu belirtir. CRLF ve LF satır sonları kaldırılır.

## Çıktı alanları { #output-fields }

| Alan | Yorumlama |
|---|---|
| `Time` | Yazılan zaman: oturumun başlangıç zamanı, komutun başlangıç zamanı (çağrı üst bilgileriyle) veya bitiş zamanı; bilgisayarın yerel saatinde `YYYY-MM-DD HH:MM:SS` biçiminde. Başlangıç zamanı olmayan bir komut ve oturum dışındaki metin için boş. |
| `TimeZone` | Bir `Time` varsa `Local`. Transkript ofseti belirtmez. |
| `EntryType` | `TranscriptStart`, `Command`, `TranscriptEnd` veya herhangi bir oturumun dışındaki metin için `Output`. Komut metni olmadan yalnızca başlangıç zamanı kalmışsa `InvocationHeader` kullanılır. |
| `Session` | Oturumun dosyadaki numarası, 1'den başlar. Oturum dışında boş. |
| `SessionStart` | Oturumun başlangıç zamanı. |
| `Prompt` | Komuttan önceki istem, yazıldığı hâliyle: `PS C:\Users\alice>`, `PS>`, `PS C:\>>` (iç içe bir istem) veya `[SRV01]: PS C:\>`. |
| `Location` | İstemdeki geçerli klasör. |
| `RemoteComputer` | Uzak bir oturumun bilgisayarı, istemden alınır. |
| `Command` | Komut, yazıldığı hâliyle; devam satırları ve `>> ` satırlarıyla birlikte. |
| `Output` | Sonraki komuta, üst bilgiye veya alt bilgiye kadar gelen çıktı; öncesindeki ve sonrasındaki boş satırlar olmadan. `TranscriptStart` kaydında ilk komuttan önceki çıktı. |
| `User` | Üst bilgideki kullanıcı (`Username`). |
| `RunAsUser` | Üst bilgideki run-as kullanıcısı. |
| `ConfigurationName` | Oturum yapılandırması; örneğin bir JEA uç noktası. Genellikle boş. |
| `Machine` | Bilgisayar adı. |
| `OperatingSystem` | Bilgisayar adından sonra gelen işletim sistemi sürümü; örneğin `Microsoft Windows NT 10.0.19045.0`. |
| `HostApplication` | Program ve komut satırı; kaç satır sürüyorsa o kadar satırda. |
| `ProcessID` | Oturumun süreç kimliği. |
| `PowerShellVersion` | Üst bilgideki `PSVersion`. |
| `PowerShellEdition` | `Desktop` (Windows PowerShell) veya `Core` (PowerShell 7). |
| `Details` | `TranscriptStart` kaydında başlık ve diğer sürüm değerleri (`BuildVersion`, `CLRVersion`, `GitCommitId`, `OS`, `Platform` ve diğerleri); `TranscriptEnd` kaydında başlık. CSV'de `; ` ile ayrılmış `Label: value` çiftleri, JSON'da bir nesne. |
| `SourceFile` | Okunan dosya; girdi dizinine göre göreli yolu veya `-f` ile yalnızca adı. |
| `FirstLine`, `LastLine` | Kaydın dosyadaki ilk ve son satırları. |
| `Problems` | Tarih olmayan bir zaman, yarıda kesilmiş bir üst bilgi, dosyanın ilk üst bilgisinden önceki metin, komutu olmayan bir komut başlangıç zamanı, geçersiz metin veya Unicode olmayan bir yol. Gizlemeyin. |

Bir oturumun her kaydı, üst bilgisindeki `User` ile `PowerShellEdition` arasındaki değerleri tekrarlar. JSON ve JSONL aynı alanları tutar: `Session`, `FirstLine` ve `LastLine` sayıdır, `Problems` bir liste, `Details` bir nesnedir ve boş değerler `null` olur.

## Zaman çizelgesi davranışı { #timeline-behavior }

`auto-parse`, kayıtları `ShellHistory/PowerShellTranscripts.csv` (veya `.json`/`.jsonl`) olarak kaydeder ve birleştirilmiş `-j` zaman çizelgesine ekler. `-Z` bu zamanları değiştirmez: dönüştürülecek bir ofsetleri yoktur. `super-timeline`, `--assume-offset` ile her `Time` değerinden bir olay oluşturur: `PowerShell transcript start`, `PowerShell command (transcript)` ve `PowerShell transcript end`. Başlangıç zamanı olmayan komutlar olay oluşturmaz ve zamanı olmayan kayıtlar olarak sayılır.

Yalnızca çağrı başlığı kaldığında `PowerShell invocation header (command missing)` bu zamanı korur. Tek başına bu kayıt, hangi komutun çalıştığını veya işlemin başarılı olup olmadığını göstermez.

## İnceleme stratejisi { #investigation-strategy }

1. Transkriptleri her profilin Belgeler klasöründen, ilkenin çıktı dizininden ve `$Transcript` veya `-Path` ile belirtilen klasörlerden toplayın.
2. `-Command` ile çalıştırılan betikler için `HostApplication` alanını okuyun ve `-EncodedCommand` değerlerinin kodunu çözün.
3. Komutlarda indirmeleri, kodlanmış komutları, Defender ve diğer güvenlik ayarlarındaki değişiklikleri, kimlik bilgisi erişimini ve uzak oturumları arayın; neyin başarılı olup neyin başarısız olduğunu görmek için çıktıyı okuyun.
4. Bulguları PowerShell olay günlükleri (betik bloğu günlüğü, 4104 olayı), [PowerShell geçmişi](powershell-history.md), süreç oluşturma olayları ve Prefetch ile doğrulayın.

## Test edilen sürümler { #tested-versions }

Testler herkese açık dosyalar ve testler için yazılmış transkriptler kullanır:

- plaso'nun İngilizce ve Almanca Windows PowerShell 5.1 transkriptleri; plaso'nun kendi beklenen değerleriyle karşılaştırılmıştır: üst bilgi değerleri, komutlar ve çıktı.
- PowerShell 7.6.6'nın Linux'ta yazdığı transkriptler: çağrı üst bilgili etkileşimli bir oturum, bir `-Command` çalıştırması, ardından eklenmiş bir oturumun geldiği minimal bir üst bilgi, süreç sonlandırılarak bitirilmiş bir oturum ve ilkeyle transkript oluşturma.
- Testler için Windows PowerShell'in düzeninde yazılmış dosyalar: birden çok satıra yayılan komutlar, uzak ve iç içe istemler, var olmayan bir tarih taşıyan eklenmiş bir oturum, SYSTEM olarak çalıştırılan bir betiğin UTF-16LE ilke transkripti, Windows PowerShell 2.0 ile 4.0'ın üst bilgisi, başlangıcı eksik bir dosya ve üst bilgisinde yarıda kesilmiş bir dosya.

## Daha fazla ayrıntı { #further-details }

- [PowerShell geçmişi](powershell-history.md): yazılan komutların PSReadLine geçmişi
- [Microsoft — Start-Transcript](https://learn.microsoft.com/en-us/powershell/module/microsoft.powershell.host/start-transcript)
- [Microsoft — about_Group_Policy_Settings: Turn on PowerShell Transcription](https://learn.microsoft.com/en-us/powershell/module/microsoft.powershell.core/about/about_group_policy_settings)
- [Microsoft — about_PowerShell_Config: Transcription](https://learn.microsoft.com/en-us/powershell/module/microsoft.powershell.core/about/about_powershell_config)
- [Microsoft — about_Logging_Windows: betik bloğu günlüğü](https://learn.microsoft.com/en-us/powershell/module/microsoft.powershell.core/about/about_logging_windows)
- [plaso PowerShell transkript ayrıştırıcısı](https://github.com/log2timeline/plaso/blob/main/plaso/parsers/text_plugins/powershell_transcript.py)
