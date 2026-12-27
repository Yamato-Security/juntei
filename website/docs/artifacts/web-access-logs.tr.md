# Web Erişim Günlükleri { #web-access-logs }

## Günlüklerin kaydettikleri { #what-the-logs-record }

Apache httpd, Nginx ve Apache Tomcat, erişim günlüklerine her istek için bir satır yazar. Windows'ta
bu sunucular XAMPP veya WampServer ile, Apache Lounge ve nginx.org derlemelerinden ya da Tomcat'i
içinde barındıran Java uygulamalarının bir parçası olarak kurulur. Kurulumların çoğu varsayılan
biçimleri korur; bunların hepsi Common Log Format'ın türevleridir:

```text
203.0.113.10 - analyst [26/Dec/2026:23:06:35 +0900] "GET /private/ HTTP/1.1" 200 42
host ident user [time] "request line" status bytes
```

- **Common** (Apache ve Tomcat'te `common`): istemci adresi, ident (neredeyse her zaman `-`), HTTP
  kimlik doğrulama kullanıcısı, sunucunun UTC ofsetiyle birlikte zaman, istek satırı, durum kodu ve
  yanıt gövdesinin boyutu.
- **Combined** (üç sunucuda da `combined`): aynı alanlar, ardından tırnak içinde `Referer` ve
  `User-Agent` başlıkları.
- **Sanal ana bilgisayar**: Apache'nin `vhost_common` ve Debian'ın `vhost_combined` biçimleri satırın
  başına site adını veya `name:port` değerini koyar.
- **Ek alanlar**: özel bir biçimin bu alanlardan sonra eklediği her şey. Örnekler: isteğin ne kadar
  sürdüğü, mod_logio'nun bayt sayıları ve Nginx'in Windows sürümündeki `nginx.conf` dosyasında `main`
  biçiminin eklediği iletilen adres (`"$http_x_forwarded_for"`).

<span class="evidence-strength">En iyi sonuç:</span> kaydedilen adresteki bir istemci, kaydedilen
zamanda sunucuya kaydedilen istek satırını göndermiş, sunucu da kaydedilen durum kodu ve boyutla yanıt
vermiştir. Günlük, isteğin gövdesini veya uygulamanın istekle ne yaptığını göstermez.

## Konum ve toplama { #location-and-collection }

```text
C:\xampp\apache\logs\access.log
C:\xampp\tomcat\logs\localhost_access_log.<date>.txt
C:\wamp64\logs\access.log
C:\Apache24\logs\access.log
C:\Program Files\Apache Software Foundation\Apache2.4\logs\access.log
C:\nginx-<version>\logs\access.log
C:\Program Files\Apache Software Foundation\Tomcat <version>\logs\localhost_access_log.<date>.txt
```

Yöneticiler günlükleri çoğu zaman başka bir sürücüye taşır veya siteye göre adlandırır; bu nedenle
Juntei erişim günlüklerini içeriklerinden tanır. Dizin girdisi ve `auto-parse`, adı bir günlüğe benzeyen
her dosyanın ilk 16 KiB'ını okur: bir `.log` dosyası ve onun döndürülmüş kopyaları (`access.log.1`,
`access.log.2.gz`) ya da adında `access` geçen ve uzantısı olmayan, `.txt` uzantılı veya bir döndürme
numarası ya da tarihi taşıyan bir dosya (`access_log`, `ssl_access_log-20261226`,
`localhost_access_log.2026-12-26.txt`). Dosya, ilk 16 satırından en az biri erişim günlüğü satırıysa ve
bu satırların en az yarısı da öyleyse okunur; böylece hata günlükleri, IIS günlükleri ve diğer `.log`
dosyaları dışarıda kalır. Gzip ile sıkıştırılmış kopyalar da aynı şekilde okunur. Başka bir adı olan
günlük için `-f` kullanın.

Sunucu, dosya adından (`nginx_access.log`, `tomcat_access.log`, Tomcat'in
`<prefix>_access_log.<date>.txt` dosyası) veya dosyanın üstündeki dört klasörden bir sunucu adı taşıyan
en yakınından (`xampp\apache`, `Apache24`, `nginx-1.30.6`, `Tomcat 10.1`, `apache-tomcat-10.1.63`,
`wamp64`, `/var/log/nginx`, `/var/log/httpd`) belirlenir. Başka bir klasörde başka bir adla duran
günlük de okunur; yalnızca `Server` alanı boş kalır.

`logs` klasörünün tamamını, döndürülmüş ve sıkıştırılmış kopyalarıyla birlikte toplayın. Disk imajı
hazırlığı, sunucu klasörlerinden adında `access` geçen dosyaları ve yukarıdaki adlardan birini taşıyan,
başlangıcı erişim günlüğü olan diğer her dosyayı kopyalar.

Juntei, `access.log-20261226.gz` gibi tarihli döndürülmüş günlükleri de denetler. İlk istek örneğin tamamını kaplarsa önce başlangıcı denetler, ardından ayrıştırma sırasında kaydın tamamını doğrular.

## Analist için uyarılar { #analyst-cautions }

- **İstemci adresi bağlantının adresidir.** Ters proxy veya yük dengeleyicinin arkasında bu adres,
  sunucu iletilen adresi kaydedecek şekilde yapılandırılmadıysa (mod_remoteip, Nginx'in realip modülü
  veya Tomcat'in `RemoteIpValve` bileşeni) proxy'nin adresidir. İletilen adres, herhangi bir
  istemcinin gönderebileceği bir başlıktan gelir.
- **Zamanlar yazma zamanı değil, istek zamanıdır.** Apache ve Tomcat isteğin geldiği zamanı, Nginx ise
  isteğin bittiği zamanı kaydeder. Her satır istek bittiğinde yazılır; bu nedenle yavaş bir istek, daha
  erken bir zamanla, sonraki isteklerin ardından gelebilir. Bir olay sırası oluştururken satır sırasına
  göre değil, `Timestamp` alanına göre sıralayın.
- **Kullanıcı adı istemcinin gönderdiği addır.** `User`, HTTP kimlik doğrulama kullanıcısıdır. `401`
  durum koduyla birlikte görülüyorsa doğrulanmış bir hesap değil, istemcinin denediği addır.
- **Günlükte istek gövdeleri yoktur.** Bir web kabuğuna yapılan POST isteği yalnızca yolunu ve
  sorgusunu gösterir. Dosyaların kendilerini ve sunucu hesabının oluşturduğu işlemleri arayın.
- **Durum kodu ve boyut yanıtı tanımlar.** `404` veya `400`, hiçbir şey olmadığını değil, saldırının
  bir sayfaya ulaşmadığını gösterir. `BytesSent`, `common` ve `combined` biçimlerinde gövde boyutudur
  (gövde yoksa `-`); biçim `%O` kaydediyorsa başlıklarla birlikte boyuttur.
- **Kaçış dizilerinin kodu çözülür.** Sunucular tırnak işaretlerini, ters eğik çizgileri ve
  yazdırılabilir ASCII olmayan baytları kaçış dizileri olarak yazar: Apache `\"`, `\\` ve `\xhh`; Nginx
  `\xHH` (tırnak için `\x22`); Tomcat `\"`, `\\` ve `\uXXXX`. Juntei bunların kodunu çözer: UTF-8
  oluşturan kaçışlı baytlar karaktere dönüşür, denetim karakterleri ve UTF-8 olmayan baytlar ise `\xhh`
  olarak yazılır. Bu nedenle bir değerdeki `\x41`, istemcinin gönderdiği bir metin de olabilir, kodu
  çözülmüş bir bayt da. `Raw`, satırı kaydedildiği gibi tutar.
- **İkili istek satırları HTTP değildir.** `\x16\x03\x01...` gibi bir istek satırı, düz HTTP bağlantı
  noktasına gönderilmiş bir TLS el sıkışmasıdır: bir tarama aracı veya yanlış yapılandırılmış bir
  istemci.
- **Sunucu adı dosya ve klasör adlarından gelir.** Hangi sunucuya özgü Sigma kurallarının uygulanacağını
  bu ad belirler. Yeniden adlandırılmış veya taşınmış günlüklerde `Server` alanını kontrol edin.

## Juntei ile ayrıştırma { #parse-with-juntei }

```text
Usage: juntei parse-file web-access-logs <INPUT> -o <DIR> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find access logs
  -f, --file <FILE>      Parse one access log (plain text or gzip)
      --computer <NAME>  Computer name for the Comp column

Output:
  -o, --output <DIR>        Save the result tables
  -t, --output-type <TYPE>  csv, json or jsonl
  -C, --clobber             Replace existing result tables

Sigma:
      --sigma               Scan the requests with the bundled webserver rules
      --sigma-rules <PATH>  Also load webserver rules
      --rule-notices        Print the bundled rules' credits and licenses
```

```bash
juntei parse-file web-access-logs -d evidence/ -o web-logs --sigma
juntei parse-file web-access-logs -f access.log.2.gz -o web-logs -t jsonl
juntei parse-file web-access-logs -d C/nginx/logs -o web-logs --sigma-rules local-rules
```

Juntei, `WebAccessLogs-Requests` tablosunu ve `--sigma` veya `--sigma-rules` verildiğinde
`WebAccessLogs-SigmaAlerts` tablosunu çıktı dizinine yazar; varsayılan biçim CSV'dir, `-t` ile JSON veya
JSONL seçilebilir. Var olan tabloların yerine yenilerini yazmak için `-C` ekleyin. Çıktı, `-C` ile bile
hiçbir zaman bir girdi dosyasının üzerine yazılmaz. Özet; günlükleri sunucuya göre, istekleri, erişim
günlüğü satırı olmayan satırları ve tarama yapıldıysa kuralları ve eşleşmelerini sayar.

Her satır bir kayıt olur; dosyalar yol sırasıyla, her dosyanın satırları da sırayla işlenir. Tek bir
satır yetmediğinde, örneğin hem site hem de istemci birer ana bilgisayar adı olduğunda, satırların
sanal ana bilgisayarla başlayıp başlamadığına dosyanın ilk 64 satırı karar verir. Erişim günlüğü satırı
olmayan bir satır da kaydını korur: zamanı boş kalır, `Raw` doldurulur ve nedeni `Problems` alanına
yazılır. Bir sorunla okunan satırlar, örneğin sunucunun kaçış uygulamadığı tırnaklar içeren bir istek
veya kapanış tırnağı olmayan bir kullanıcı aracısı, okunabilenleri korur ve neyin yanlış olduğunu
belirtir. 1 MiB'tan uzun satırlar okunmaz, yalnızca bildirilir. Hasarlı bir gzip dosyasında hasardan
önceki satırlar korunur ve çalışma bir hatayla sona erer.

## Sigma kuralları { #sigma-rules }

`--sigma`, her isteği yerleşik [web sunucusu kurallarından](https://github.com/Yamato-Security/iis-sigma-rules)
yalnızca IIS'e özgü olmayanlarla tarar: `service` alanı olmayan kurallar veya hizmeti `apache`, `nginx`
ya da `tomcat` olan kurallar (o sunucunun günlüğü için). Yerleşik kurallardan 21'i uygulanır (20 tespit
ve bir korelasyon): SigmaHQ'nun genel web sunucusu kuralları (SQL enjeksiyonu, siteler arası betik
çalıştırma, şablon enjeksiyonu, dizin geçişi, Java ve JNDI yükleri, web kabuğu ve ReGeorg dizeleri,
Windows yolları, kaynak kodu ve kısa ad numaralandırması, keşif araçlarının kullanıcı aracıları ve F5
iControl uç noktası) ile topluluğun NemesIIS ve IIS2Bleed yol kuralları. Yamato Security'nin IIS dizin
geçişi, zorla gezinme ve parola tahmini kuralları gibi IIS hizmetine ait kurallar dışarıda bırakılır. Üç
kural, erişim günlüklerinde bulunmayan `sc-win32-status` alanını okur; bu nedenle burada hiç eşleşmezler
ve bunlardan birine dayanan IIS2Bleed korelasyonu hiçbir zaman tetiklenmez.

Her istek, kuralların kullandığı IIS W3C alan adlarıyla eşleştirilir: `c-ip`, `cs-username`,
`cs-method`, `cs-uri-stem`, `cs-uri-query`, `cs-version`, `sc-status` ve `sc-bytes`. Sanal ana
bilgisayar içeren satırlar `s-sitename` ve `s-port` alanlarını, combined satırlar ise `cs(Referer)` ve
`cs(User-Agent)` alanlarını ekler. Kaydedilmiş bir `-` boş (null) bir değerdir; biçimde bulunmayan bir
alan ise eksiktir. `parse-file iis` komutunun kodu çözülmüş URI görünümleri de eklenir; böylece kurallar
aynı istek için iki günlükte de aynı değerleri görür. `--sigma-rules` kendi kurallarınızı ve
korelasyonlarınızı ekler; başka bir sunucuya ait kurallar uygulanmaz, yalnızca IIS'e ait kurallar ise
hata verir. Korelasyonlar istekleri bilgisayara, sunucuya, sanal ana bilgisayara ve bağlantı noktasına
göre, sanal ana bilgisayar yoksa günlük klasörüne göre gruplar.

`--rule-notices`, `parse-file iis` komutunda olduğu gibi yerleşik kuralların kaynak bilgilerini ve
lisans metinlerini yazdırır.

`auto-parse` ile iki ayrıştırıcı aynı özel kural yolunu kullanır. Özel kurallar yalnızca diğer sunucu türüne uygulansa bile bu ayrıştırıcı yerleşik kuralları çalıştırır.

## Çıktı alanları { #output-fields }

`WebAccessLogs-Requests`:

| Alan | Yorumlama |
|---|---|
| `Comp` | `--computer` ile verilen bilgisayar adı (`auto-parse` tarafından ayarlanır). |
| `Timestamp` | UTC'ye dönüştürülmüş kayıtlı zaman (RFC 3339). Erişim günlüğü satırı olmayan bir satır için boş. |
| `TimeZoneOffset` | Kaydedildiği hâliyle sunucunun UTC ofseti, örneğin `+09:00`. |
| `SourceFile`, `SourceLine` | Girdi dizinine göre göreli yoluyla günlük ve günlükteki satır numarası (sıkıştırma açıldıktan sonra). |
| `Server` | Dosya veya klasör adından belirlenen `Apache`, `Nginx` veya `Tomcat`. Adlar bunu göstermiyorsa boş. |
| `Site` | Bağlantı noktası olmadan sanal ana bilgisayar. |
| `ClientIP` | Kaydedildiği hâliyle istemci adresi veya ana bilgisayar adı. |
| `Method`, `URIStem`, `URIQuery` | İstek satırının yöntemi, yolu ve sorgusu (ilk `?` işaretinden sonrası); URL kodlamaları kaydedildiği gibi korunur. İstek satırı bölünemediyse boş. |
| `Status` | HTTP durum kodu. |
| `ServerPort` | Satırın başındaki `name:port` içindeki bağlantı noktası. |
| `BytesSent` | Kaydedilen boyut. `-` için boş. |
| `User`, `Ident` | HTTP kimlik doğrulama kullanıcısı ve ident alanı. |
| `UserAgent`, `Referer` | Combined bir satırdaki başlıklar. |
| `HTTPVersion` | Protokol, örneğin `HTTP/1.1`. HTTP/0.9 isteği için boş. |
| `RequestLine` | Kodu çözülmüş tam istek satırı. |
| `LogFormat` | `common`, `combined`, `vhost_common` veya `vhost_combined`. |
| `ExtraFields` | Common veya combined alanlardan sonra gelen alanlar; kodu çözülmüş ve tırnakları kaldırılmış olarak. |
| `Problems` | Bir satırın neden erişim günlüğü satırı olmadığı veya okunan bir satırda neyin yanlış olduğu. Gizlemeyin. |
| `Raw` | Kaydedildiği hâliyle satır. |

`WebAccessLogs-SigmaAlerts`, her kural eşleşmesi için bir kayıt içerir: isteğin `Comp`, `Timestamp`,
`TimeZoneOffset`, `SourceFile`, `SourceLine`, `Server`, `Site`, `ClientIP`, `Method`, `URIStem`,
`URIQuery` ve `Status` alanları, ardından `RuleTitle`, `RuleID`, `Level`, `RuleAuthor` ve `RuleSource`.

JSON ve JSONL aynı alanları tutar: `SourceLine` bir sayı, `ExtraFields` ve `Problems` birer listedir ve
boş değerler `null` olur. Alanlar herhangi bir metin içerebildiğinden CSV'de `Problems` öğeleri `; `
ile birleştirilir, `ExtraFields` ise bir JSON listesi olarak yazılır.

## Zaman çizelgesi davranışı { #timeline-behavior }

`auto-parse`, tabloları `NetworkActivity/WebAccessLogs-Requests.csv` ve
`NetworkActivity/WebAccessLogs-SigmaAlerts.csv` (veya `.json`/`.jsonl`) olarak kaydeder ve
birleştirilmiş `-j` zaman çizelgesine ekler. `--sigma` ve `--sigma-rules` seçenekleri IIS günlüklerinin
yanı sıra bu günlükleri de tarar. `super-timeline`, her Sigma eşleşmesini isteğin zamanında ekler; zaman
damgası türü kural başlığıdır. Yoğun bir sunucu milyonlarca istek kaydettiğinden isteklerin kendileri
yalnızca `--include-web-requests` ile, `Apache HTTP request`, `Nginx HTTP request` veya
`Tomcat HTTP request` olarak eklenir.

## İnceleme stratejisi { #investigation-strategy }

1. `--sigma` ile çalıştırın ve uyarılardan başlayın: uyarıları `ClientIP` ve kurala göre gruplayın,
   ardından bu adreslerden gelen tüm istekleri ilk uyarının öncesi ve sonrasıyla birlikte okuyun.
2. Yükleme klasörlerindeki betik dosyalarına ve tanımadığınız sayfalara yapılan başarılı (`200`)
   istekleri ve her seferinde farklı bir sorguyla tekrar tekrar istenen tek bir yolu arayın: bunlar
   kullanımdaki bir web kabuğunun işaretleridir.
3. `Problems` alanını ve HTTP olmayan istek satırlarını filtreleyin: tarama araçları ve istismar
   kodları çoğu zaman sunucunun okuyamadığı satırlar gönderir.
4. Zamanları web kök dizinindeki dosyaların oluşturulmasıyla (`$MFT` ve USN Günlüğü) ve sunucu hesabının
   başlattığı işlemlerle karşılaştırın.

## Test edilen sürümler { #tested-versions }

Testlerde şunlar kullanılır: Apache httpd 2.4.71, Nginx 1.30.6 ve Apache Tomcat 10.1.63'ün bu testler
için tüm varsayılan biçimlerde, Apache'nin `vhost_common` ve Debian'ın `vhost_combined` biçimlerinde ve
ek alanlarla yazdığı günlükler; plaso'nun herkese açık Apache test günlüğü; DFIR Artifact Museum'dan
herkese açık bir Nginx günlüğü ve nadir varyantlar, hasarlı satırlar, döndürülmüş ve sıkıştırılmış
kopyalar ve erişim günlüğü olmayan dosyalar içeren sentetik günlükler. Python ile yazılmış bağımsız bir
okuma ve plaso'nun beklenen değerleri Juntei ile uyuşur; aynı istekler IIS W3C günlüğü olarak
yazıldığında da `parse-file iis --sigma` aynı uyarıları verir. Bkz.
[Ayrıştırıcı Doğrulaması](../resources/validation.md).

## Daha fazla ayrıntı { #further-details }

- [IIS W3C ve HTTPERR günlükleri](../commands/execution.md#parse-file-iis): IIS için aynı istek
  sütunları ve kurallar
- [Birleşik zaman çizelgesi](../commands/super-timeline.md): istekleri `--include-web-requests` ile
  ekleme
- [Apache httpd: Log Files](https://httpd.apache.org/docs/2.4/logs.html) ve
  [mod_log_config](https://httpd.apache.org/docs/2.4/mod/mod_log_config.html)
- [Nginx: ngx_http_log_module](https://nginx.org/en/docs/http/ngx_http_log_module.html)
- [Apache Tomcat: Access Log Valve](https://tomcat.apache.org/tomcat-10.1-doc/config/valve.html#Access_Log_Valve)
