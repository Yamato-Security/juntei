# ESE Günlüklerinin Yeniden Oynatılması { #ese-log-replay }

SRUM (`SRUDB.dat`), Internet Explorer ile eski Edge'in WebCache'i (`WebCacheV01.dat`), Windows Search dizini
(`Windows.edb`) ve Kullanıcı Erişim Günlüğü (`Current.mdb` ve diğer `.mdb` dosyaları) Extensible Storage Engine
(ESE) veritabanlarıdır. ESE her değişikliği önce işlem günlüklerine, daha sonra veritabanı dosyasına yazar. Bu
nedenle Windows açık tutarken kopyalanan bir veritabanı genellikle *kirlidir*: başlığında Dirty Shutdown yazar ve
işlenmiş (commit edilmiş) işlemlerin en yeni değişiklikleri hâlâ yalnızca günlüklerdedir.

Juntei bu günlükleri okur ve Windows'un kendi yumuşak kurtarması (`esentutl /r`) gibi bellekte yeniden oynatır;
bunu yaparken veritabanını da günlükleri de değiştirmez.

## Bir günlük akışının dosyaları { #files-of-a-log-stream }

Günlükler veritabanının yanında bulunur ve üç karakterlik ortak bir temel adı paylaşır:

| Dosya | İçerik |
|---|---|
| `<base>.log` | Geçerli günlük nesli |
| `<base>XXXXX.log`, `<base>XXXXXXXX.log` | Tamamlanmış nesiller, onaltılık olarak numaralandırılır |
| `<base>.chk` | Denetim noktası: yeniden oynatmanın başladığı yer |
| `<base>res00001.jrs`, `<base>tmp.log` | Yedek günlükler, yeniden oynatma için gerekmez |

| Veritabanı | Klasör | Temel ad |
|---|---|---|
| `SRUDB.dat` | `C:\Windows\System32\sru\` | `SRU` |
| `WebCacheV01.dat` | `%LOCALAPPDATA%\Microsoft\Windows\WebCache\` | `V01` |
| `Windows.edb` | `C:\ProgramData\Microsoft\Search\Data\Applications\Windows\` | `MSS`, `edb` (`*.jtx`, `*.jcp`) |
| `ntds.dit` | `C:\Windows\NTDS\`, `C:\Windows\Logs\` | `edb` |
| `Current.mdb`, `{GUID}.mdb`, `SystemIdentity.mdb` | `C:\Windows\System32\LogFiles\Sum\` | `Svc` |

`auto-parse --no-log-replay` hem tablolar hem JSONL zaman çizelgesi için özgün sayfaları kullanır. `-l` ile `ese-recover` yalnızca belirtilen dizini arar. `-C` ile bile kaynak veritabanı ve günlüklerinin üzerine yazılamaz.

Bir etki alanı denetleyicisi günlüklerini ve denetim noktasını `ntds.dit` dosyasından ayrı bir yerde tutabilir. `SYSTEM` kovanı bu klasörleri `Services\NTDS\Parameters` altında (`Database log files path` ve `DSA Working Directory`) belirtir. Toplanan verilerde bu kovan varsa ve `ntds.dit` kovanın belirttiği yoldaysa Juntei bu klasörleri aynı toplanan verilerin her biriminde arar ve yalnızca veritabanının günlük akışını içeren klasörü kullanır. Juntei, sürücü harfiyle adlandırılmış (`C`, `C:`, `C%3A` veya Velociraptor'ın `%5C%5C.%5CC%3A`) ya da numaralı (`Volume2` veya `Volume-2`) klasörleri birim olarak kabul eder. Kovan yoksa Juntei `Windows\Logs` içinde arar.

Klasörün tamamını toplayın. Juntei, temel adı ne olursa olsun, dosyaları veritabanının günlük imzasını taşıyan
günlük akışını kullanır ve başka herhangi bir akışın dosyalarını dışarıda bırakır.

## Ayrıştırıcılarda { #in-the-parsers }

`parse-ese srum`, `parse-ese ual`, `parse-ese webcache` ve `parse-ese windows-search`, bir veritabanı kirliyse ve
günlükleri ile denetim noktası yanındaysa günlükleri varsayılan olarak yeniden oynatır. Konsol neyin yeniden
oynatıldığını belirtir:

```text
SRUDB.dat: recovered the dirty database in memory with its transaction logs (SRU.chk and 12 log files): generations 0x7 to 0xC (2026-12-17 06:55:05.642 UTC to 2026-12-17 06:55:05.811 UTC), 3356 log records, 237 page changes redone (1415 already in the file), 61 transactions committed, 0 left open and rolled back.
```

Sonuç özeti, bu yolla kurtarılan veritabanlarını (`Recovered with transaction logs (in memory)`) ve hâlâ kirli
olanları sayar. [`auto-parse`](auto-parse.md) altında, her görevin `manifest.json` içindeki kaydı kirli
veritabanlarını `EseLogReplay` alanında listeler: kullanılan dosyalar, nesiller, kayıt ve işlem sayıları ya da
yeniden oynatmanın reddedilme nedeni. `--vhdx` veya `--e01` ile, kopyalanan bir veritabanının yanındaki günlük
akışı dosyaları da onunla birlikte kopyalanır.

`--no-log-replay`, kirli bir veritabanını Juntei'nin önceki sürümlerinin yaptığı gibi olduğu haliyle okur.
Dosyanın tek başına neler içerdiğini görmek, örneğin yeniden oynatılmış sonuçla karşılaştırmak için kullanın.

## Yeniden oynatmanın reddedildiği durumlar { #when-replay-is-refused }

Juntei tahmin yürütmek yerine reddeder. Bu durumda veritabanını olduğu haliyle okur, nedeni yazdırır, bunu bir
sorun olarak raporlar ve veritabanını kirli bırakılmış olarak sayar. Şu durumlarda reddeder:

- bir günlük nesli eksikse, hasarlıysa veya başka bir günlük akışından geliyorsa (her nesil, oluşturulma
  zamanları ve sağlama toplamları eşleşecek şekilde bir öncekini izlemelidir);
- veritabanı, bulunan en yeni günlükten daha yeni bir günlük nesline ihtiyaç duyuyorsa;
- bir günlük kaydı Juntei'nin yeniden oynatmadığı bir türdense: veritabanı küçültme, sayfa taşıma, temizleme
  (scrubbing) veya Windows 7'nin günlük biçimi;
- bir sayfa günlüklerin beklediği gibi değilse;
- yeniden oynatma 1 GiB'tan fazla değiştirilmiş sayfa tutacak, 50 milyondan fazla günlük kaydı okuyacak veya
  4 GiB'tan fazla günlük okuyacaksa.

Yanında kendine ait bir günlük akışı bulunmayan kirli bir veritabanı, önceden olduğu gibi olduğu haliyle okunur
ve kirli bırakılmış olarak sayılır.

## `ese-recover` { #ese-recover }

`juntei ese-recover`, yalnızca tutarlı veritabanlarını okuyan araçlar için kirli bir veritabanının kurtarılmış bir
kopyasını yazar: günlükleri yeniden oynatılmış ve başlığı Clean Shutdown olarak işaretlenmiş bir kopya.
Veritabanı ve günlükler yalnızca okunur; kopya, `-C` ile bile asla bunlardan biri olmaz.

```text
Version: 1.3.1 (IIS Armageddon Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei ese-recover -f <FILE> -o <FILE> [OPTIONS]

Input:
  -f, --file <FILE>  The dirty ESE database (SRUDB.dat, WebCacheV01.dat, Windows.edb, Current.mdb, ntds.dit, ...)
  -l, --logs <DIR>   Override log discovery with this folder (.log/.chk or .jtx/.jcp)

Output:
  -o, --output <FILE>  The recovered copy to write (never one of the inputs, which are only read)
  -C, --clobber        Overwrite the output file

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei ese-recover -f SRUDB.dat -o SRUDB-recovered.dat
juntei ese-recover -f evidence/WebCacheV01.dat -l evidence/WebCache -o WebCacheV01-recovered.dat
```

Konsol yeniden oynatılan dosyaları, nesilleri ve zamanlarını, sayıları ve veritabanı ile kopyanın SHA-256
değerini listeler. Zaten düzgün kapatılmış bir veritabanı değiştirilmeden kopyalanır. Veritabanının hiçbir
günlüğü bulunamazsa veya yeniden oynatma reddedilirse `ese-recover` 1 çıkış koduyla sonlanır ve hiçbir şey yazmaz.

## `esentutl /r` ile karşılaştırma { #comparison-with-esentutl-r }

| | Juntei | `esentutl /r` |
|---|---|---|
| Kanıt dosyaları | Yalnızca okunur: yeniden oynatma bellekte yapılır ya da `ese-recover` ile yeni bir dosyaya yazılır | Veritabanını ve günlükleri yerinde değiştirir, bu yüzden bir kopya üzerinde çalıştırın |
| Platform | Linux, macOS ve Windows | Yalnızca Windows |
| Veritabanı sürümleri | Windows 8 ve Windows Server 2012'den itibaren günlükler | Kendi ESE sürümünün desteklediği sürümler: eski bir Windows daha yeni bir veritabanını reddedebilir |
| Eksik veya hasarlı günlükler | Nedeniyle birlikte reddedilir; veritabanı olduğu haliyle okunur | Bir hatayla durur |
| Açık kalan işlemler | Geri alınır | Geri alınır |
| Windows 7 günlükleri | Reddedilir | Bunları destekleyen bir Windows sürümünde yeniden oynatılır |

## Doğrulama { #validation }

Yeniden oynatma, Microsoft'un Extensible Storage Engine'inin (MIT lisansı) kurtarma kodunun bir uyarlamasıdır ve
[ys-srum-parser](https://github.com/Yamato-Security/ys-srum-parser) içinde yer alır. Verdiği her tablo, dizin ve
uzun değer (long value), Windows 11'in ESE'siyle üretilmiş 19 senaryoda (eklemeler, sayfa bölünmeleri,
güncellemeler, silmeler ve birleştirmeler, uzun değerler, ikincil dizinler, emanet (escrow) güncellemeleri, açık
kalan işlemler, 4, 8 ve 32 KB'lık sayfalar ve eski veritabanı biçimleri) ve gerçek bir sistemden alınmış kirli bir
Windows 11 `SRUDB.dat` dosyasında Windows'un kendi kurtarmasıyla aynıdır. Windows 7 günlükleri, test edilecek
örnek bulunmadığı için reddedilir.
