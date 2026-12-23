# CryptnetUrlCache { #cryptneturlcache }

## Önbelleğin kaydettikleri { #what-the-cache-records }

CryptoAPI, URL üzerinden indirdiklerini diskteki bir önbellekte tutar: sertifika iptal listeleri
(CRL'ler), OCSP yanıtları, veren (issuer) sertifikaları ve Windows Update'in sertifika güven listeleri.
Her hesabın kendi önbelleği vardır. `certutil -urlcache` da aynı önbelleği kullanır; bu nedenle bir
saldırganın `certutil -urlcache -f <URL> <file>` ile indirdiği bir dosya, kaydedildiği yolun yanı sıra
burada da geldiği URL altında durur.

Her girdi aynı ada sahip iki dosyadan oluşur:

- **`MetaData\<name>`**: 116 baytlık bir başlık, ardından UTF-16LE olarak URL ve sunucunun ETag
  değeri. Başlık son eşitleme zamanını, içerik boyutunu ve Microsoft'un `wincrypt.h` içinde belgelediği
  üç yapıyı tutar: `CRYPTNET_URL_CACHE_PRE_FETCH_INFO` (nesne türü, bir ön getirme (pre-fetch) durumu ve
  bir CRL'nin veya OCSP yanıtının this-update ve next-update zamanları),
  `CRYPTNET_URL_CACHE_FLUSH_INFO` (girdinin ne zaman kaldırılabileceği) ve
  `CRYPTNET_URL_CACHE_RESPONSE_INFO` (HTTP Last-Modified zamanı, max-age ve ETag).
- **`Content\<name>`**: indirilen baytlar, olduğu gibi.

Ad, URL'nin UTF-16LE hâlinin büyük harfle yazılmış MD5 karmasıdır. Bir OCSP yanıtının adının önünde
ikinci bir karma bulunur: `<hash>_<MD5 of the URL>`.

<span class="evidence-strength">En iyi sonuç:</span> önbelleğin ait olduğu hesapla çalışan bir işlem,
son eşitleme zamanında URL'yi indirmiş veya önbellekteki kopyasının güncel olup olmadığını denetlemiştir.
Content dosyası, sunucunun döndürdüğü içeriktir. Önbellek, isteği hangi programın yaptığını kaydetmez.

## Konum ve toplama { #location-and-collection }

```text
C:\Users\<user>\AppData\LocalLow\Microsoft\CryptnetUrlCache\{MetaData,Content}
C:\Users\<user>\AppData\Local\Packages\<package>\AC\Microsoft\CryptnetUrlCache\{MetaData,Content}
C:\Windows\System32\config\systemprofile\AppData\LocalLow\Microsoft\CryptnetUrlCache\{MetaData,Content}
C:\Windows\SysWOW64\config\systemprofile\AppData\LocalLow\Microsoft\CryptnetUrlCache\{MetaData,Content}
C:\Windows\ServiceProfiles\LocalService\AppData\LocalLow\Microsoft\CryptnetUrlCache\{MetaData,Content}
C:\Windows\ServiceProfiles\NetworkService\AppData\LocalLow\Microsoft\CryptnetUrlCache\{MetaData,Content}
```

`Packages` yolu, bir Microsoft Store uygulamasının veya yerleşik bir uygulamanın uygulama kapsayıcısına (app container) ait önbellektir. Her önbelleğin iki alt klasörünü de toplayın. MetaData dosyaları
tek başına URL'leri ve zamanları verir, ancak indirilen içeriği vermez. Dizin girdisi ve `auto-parse`
her `CryptnetUrlCache` klasörünü bulur; başka bir adla kopyalanmış bir klasör de `MetaData`
veya `Content` alt klasörleri varsa okunur. Kumade, SYSTEM'in ve hizmet hesaplarınınkiler dahil olmak
üzere her profilin `AppData\LocalLow` önbelleğini varsayılan olarak toplar.

## Analist için uyarılar { #analyst-cautions }

- **Girdilerin çoğu Windows'un kendi sertifika denetimleridir.** CRL'ler, OCSP yanıtları, veren
  sertifikaları ve `ctldl.windowsupdate.com` adresinden gelen güven listesi CAB'leri her bilgisayarda
  bulunur. Önce içeriği sertifika verisi olmayan indirmelere bakın. Özet bunları listeler: ASN.1 (DER),
  PEM ve boş içerik ile güven listesi nesne türlerindeki CAB'ler dışındaki her şey.
- **Yalnızca son eşitleme saklanır.** Aynı URL yeniden indirildiğinde girdinin yerine yenisi yazılır;
  bu nedenle son eşitleme zamanı ilk indirmeyi değil, en son indirmeyi veya yeniden doğrulamayı
  gösterir. Sorgu dizesi farklı olan bir URL, farklı bir URL ve farklı bir girdidir.
- **Hesap, bir kullanıcının eylemini değil, önbelleğin sahibini gösterir.** Bir kullanıcının çalıştırdığı
  `certutil` o kullanıcının önbelleğine yazar. SYSTEM olarak çalıştırıldığında, örneğin bir hizmetten
  veya zamanlanmış bir görevden, `systemprofile` altına yazar. LocalService veya NetworkService olarak
  çalışan hizmetler kendi önbelleklerine yazar. Juntei hesabı `Profile` alanına, bir uygulama
  kapsayıcısının paketini de `Package` alanına yazar.
- **Girdiler silinebilir.** `certutil -urlcache <URL> delete` bir girdiyi,
  `certutil -urlcache * delete` ise tüm girdileri kaldırır. Windows, boş olanlar dahil her girdinin
  Content dosyasını yazar; bu nedenle Content dosyası olmayan bir MetaData dosyası, içeriğin sonradan
  (elle veya onu karantinaya alan bir antivirüs tarafından) kaldırıldığı anlamına gelir. Juntei bu tür
  girdileri korur ve durumu `Problems` alanında belirtir. MetaData dosyası olmayan bir Content dosyası
  da karmalarıyla birlikte raporlanır.
- **Sunucunun zamanları sunucudaki dosyayı tanımlar.** `LastModified`, ETag, `ThisUpdate`,
  `NextUpdate` ve `PublishTime` sunucudan veya indirilen nesneden gelir. Başka bir yerde barındırılan
  aynı yükü (payload) ilişkilendirmeye yarayabilirler, ancak bilgisayardaki etkinliği göstermezler.
- **Zamanlar UTC'dir.** Tüm zamanlar UTC olarak yazılmış FILETIME değerleridir.
- **URL'sinin MD5 karması olmayan bir ad**, dosyaların yeniden adlandırıldığını veya oraya CryptoAPI
  dışında bir şey tarafından konduğunu gösterir. `NameMatchesURL` `false` olur ve `Problems` bunu
  belirtir.

## Juntei ile ayrıştırma { #parse-with-juntei }

```text
Usage: juntei parse-file cryptnet-url-cache <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find CryptnetUrlCache folders
  -f, --file <FILE>      Parse one MetaData file (and its Content file)

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json, or jsonl
  -C, --clobber             Overwrite an existing output
```

```bash
juntei parse-file cryptnet-url-cache -d evidence/ -o cryptnet-url-cache.csv
juntei parse-file cryptnet-url-cache -d evidence/ -t jsonl | jq 'select(.ContentKind == "PE")'
juntei parse-file cryptnet-url-cache -f CryptnetUrlCache/MetaData/42144B09D3FB4C625C8B9515846C4CD0
```

Varsayılan dosya biçimi CSV'dir. `-t csv`, `-t json` veya `-t jsonl` verilip `-o` verilmezse kayıtlar
stdout'a yazılır. İki seçenek de verilmezse yalnızca bir özet gösterilir: hesaba göre sayılan
önbellekler ve girdiler, nesne türleri ve içerik türleri, sertifika verisi olmayan indirmeler ve Content
dosyası eksik olan girdiler. Var olan çıktının üzerine yazmak için `-C` ekleyin. Çıktı, `-C` ile bile
hiçbir zaman girdi dosyalarından birinin üzerine yazılmaz.

Juntei her girdi için bir kayıt yazar; önbellekleri yol sırasıyla, her önbelleğin girdilerini de dosya adına göre işler. `-f` ile Content dosyası,
MetaData klasörünün yanındaki `Content` klasöründen okunur. Hasar çalışmayı durdurmaz: başlığı için
fazla kısa bir MetaData dosyası, dosyanın sonunu aşan bir URL veya ETag ya da farklı bir düzene sahip
bir başlık, okunabilen her şeyi korur ve `Problems` neyin yanlış olduğunu belirtir.

## Çıktı alanları { #output-fields }

| Alan | Yorumlama |
|---|---|
| `LastSyncTime` | Windows'un URL'yi en son indirdiği veya önbellekteki kopyasını denetlediği zaman (UTC, RFC 3339). MetaData dosyası olmayan bir Content dosyası için boş. |
| `URL` | İstendiği hâliyle, sorgu dizesi dahil URL. |
| `Host` | URL'deki ana bilgisayar adı veya adres. |
| `Profile` | Önbelleğin ait olduğu hesap: `Users` veya `ServiceProfiles` altındaki klasör, `SYSTEM` ya da `SYSTEM (SysWOW64)`. Yol bir hesap göstermiyorsa boş. |
| `Package` | `Packages\<package>\AC` altındaki bir önbellek için uygulama kapsayıcısının paketi. |
| `ObjectType` | `None` (`certutil -urlcache` ile yapılan türden düz bir indirme), `Blob`, `CRL`, `OCSP`, `AutoRootCab`, `DisallowedCertCab` veya `PinRulesCab` (Windows Update'in güven listeleri) ya da `Unknown (n)`. |
| `ContentKind` | Content dosyasının ilk baytlarının gösterdiği tür: `PE`, `ELF`, `CAB`, `ZIP`, `7z`, `RAR`, `GZIP`, `OLE`, `PDF`, `PEM`, `ASN.1` (dosya boyutunda tek bir DER yapısı), `Text`, `Data` veya `Empty`. Content dosyası yoksa boş. |
| `ContentSize` | MetaData dosyasının verdiği içerik boyutu; MetaData dosyası yoksa Content dosyasının boyutu. |
| `MD5`, `SHA1`, `SHA256` | Content dosyasının karmaları. |
| `ETag` | Sunucunun gönderdiği hâliyle, tırnaklarıyla birlikte ETag. |
| `LastModified` | Sunucunun `Last-Modified` başlığı (UTC). |
| `MaxAge` | Sunucunun `Cache-Control: max-age` değeri, saniye cinsinden. |
| `ResponseType` | `HTTP` veya hiçbir HTTP yanıt ayrıntısı saklanmadıysa `None`. |
| `ResponseFlags` | Önbellekteki kopya sunucuya karşı denetlendiyse `Validated`; diğer bayraklar onaltılık olarak. |
| `ThisUpdate`, `NextUpdate` | Bir CRL'nin, OCSP yanıtının veya güven listesinin this-update ve next-update zamanları (UTC). |
| `PublishTime` | Bir güven listesinin yayımlanma zamanı (UTC). |
| `PreFetchStatus` | Windows'un bir CRL'yi, OCSP yanıtını veya güven listesini arka planda yenilemesinin durumu: `Pending`, `OCSP offline` (4304 hatası), `Unchanged` (4350 hatası), `Invalid content` (13 hatası) veya `Error n`. Düz bir indirme için boş. |
| `ExpireTime` | Windows'un girdiyi kaldırabileceği zaman (UTC). |
| `FlushExemptSeconds` | `Default` (`CryptnetDefaultFlushExemptSeconds` kayıt defteri değeri; değiştirilmediyse 28 gün), `Disabled` (hiçbir zaman kaldırılmaz) veya saniye cinsinden bir sayı. |
| `ProxyID` | Windows'un yanıtın `Via`, ETag ve `Last-Modified` başlıklarından hesapladığı MD5 karmasının bir bölümü, onaltılık olarak. Sıfırsa boş. |
| `NameMatchesURL` | Dosya adının (varsa `<hash>_` kısmından sonrasının) URL'nin MD5 karması olup olmadığı. |
| `SourceFile` | MetaData dosyası, girdi dizinine göre göreli yoluyla. |
| `ContentFile` | Content dosyası, girdi dizinine göre göreli yoluyla. |
| `Problems` | Eksik veya hasarlı bir dosya, uyuşmayan bir boyut veya ad ya da geçerli UTF-16 olmayan metin. Gizlemeyin. |

JSON ve JSONL aynı alanları tutar: `ContentSize` ve `MaxAge` birer sayı, `NameMatchesURL` bir
Boolean, `Problems` bir listedir ve boş değerler `null` olur.

## Zaman çizelgesi davranışı { #timeline-behavior }

`auto-parse`, kayıtları `NetworkActivity/CryptnetUrlCache.csv` (veya `.json`/`.jsonl`) olarak kaydeder
ve birleştirilmiş `-j` zaman çizelgesine ekler. `super-timeline`, her girdi için
`LastSyncTime` zamanında `CryptnetUrlCache download or revalidation` adlı bir olay oluşturur; yol olarak URL'yi,
kullanıcı olarak da önbelleğin hesabını kullanır. Sunucunun zamanları ayrıntılarda kalır.

## İnceleme stratejisi { #investigation-strategy }

1. Özetteki sertifika verisi olmayan indirmeler listesini okuyun: URL üzerinden getirilen yürütülebilir
   dosyalar, betikler, arşivler ve belgeler.
2. IP adreslerinden veya tanıdık olmayan ana bilgisayarlardan yapılan düz indirmeleri (`ObjectType`
   `None`) ve SYSTEM'in ve hizmet hesaplarının önbelleklerindeki girdileri arayın.
3. Karmaları tehdit istihbaratında ve diskte arayın: kaydedilen kopya yeniden adlandırılmış veya
   silinmiş olabilir, ancak önbellek onu hâlâ tutuyor olabilir.
4. Son eşitleme zamanlarını `certutil.exe` için işlem oluşturma olaylarıyla (Security 4688 veya Sysmon 1)
   ve Prefetch ile karşılaştırın; Content dosyası eksik olan girdileri de inceleyin.

## Test edilen sürümler { #tested-versions }

Herkese açık hiçbir koleksiyonda CryptnetUrlCache dosyası bulunmadığından testler, Windows'un kullandığı
düzende yazılmış sentetik önbellekler kullanır: kullanıcı, uygulama kapsayıcısı, SYSTEM ve
NetworkService önbellekleri, `certutil` tarzı indirmeler, CRL'ler, OCSP yanıtları, güven listesi
CAB'leri, Content dosyası olmayan bir girdi, MetaData dosyası olmayan bir Content dosyası ve hasarlı
MetaData dosyaları. AbdulRhman Alfaifi'nin CryptnetURLCacheParser aracı bu dosyalardan aynı URL'leri,
zamanları, boyutları, ETag'leri ve MD5 değerlerini okur. Düzen ayrıca herkese açık olmayan gerçek
önbelleklerle de karşılaştırılmıştır.

## Daha fazla ayrıntı { #further-details }

- [Ağlar](networks.md): ağ profilleri ve arabirimler
- [Prefetch](prefetch.md): `certutil.exe` dosyasının ne zaman çalıştığı
- [Microsoft: CRYPTNET_URL_CACHE_PRE_FETCH_INFO](https://learn.microsoft.com/en-us/windows/win32/api/wincrypt/ns-wincrypt-cryptnet_url_cache_pre_fetch_info)
- [Microsoft: CRYPTNET_URL_CACHE_FLUSH_INFO](https://learn.microsoft.com/en-us/windows/win32/api/wincrypt/ns-wincrypt-cryptnet_url_cache_flush_info)
- [Microsoft: CRYPTNET_URL_CACHE_RESPONSE_INFO](https://learn.microsoft.com/en-us/windows/win32/api/wincrypt/ns-wincrypt-cryptnet_url_cache_response_info)
- [Microsoft: certutil](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/certutil)
- [CryptnetURLCacheParser](https://github.com/AbdulRhmanAlfaifi/CryptnetURLCacheParser)
