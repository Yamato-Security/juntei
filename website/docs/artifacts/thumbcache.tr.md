# Küçük Resim Önbelleği { #thumbnail-cache }

## Küçük resim önbelleğinin kaydettikleri { #what-the-thumbnail-cache-records }

Explorer, resimler, videolar, belgeler, klasörler ve diğer dosyalar için gösterdiği küçük resimleri, bunları
yeniden oluşturmak zorunda kalmamak için her kullanıcının profilindeki bir önbellekte saklar. Aç ve Farklı
Kaydet iletişim kutuları ile kabuktan küçük resim isteyen diğer programlar da aynı önbelleği kullanır. Her
küçük resim, Windows'un oluşturduğu görüntü olarak (BMP, JPEG veya PNG) 64 bitlik bir önbellek kimliği altında
tutulur. Windows Search, dizine eklediği her dosya için aynı kimliği saklar (`System.ThumbnailCacheId`); bu da
bir küçük resmi dosyasının yoluna bağlar.

Bir küçük resim, dosyası silindikten veya taşındıktan ya da dosyayı barındıran sürücü çıkarıldıktan sonra da,
önbellek temizlenene (örneğin Disk Temizleme'nin *Küçük resimler* seçeneğiyle) veya Windows önbelleği yeniden
oluşturana kadar önbellekte kalır. Dosyanın, küçük resmin oluşturulduğu andaki görünümünü gösterir.

| Windows | Biçim sürümü | Önbellek dosyaları |
|---|---|---|
| Windows Vista | 20 | `thumbcache_32.db`, `_96`, `_256`, `_1024`, `_sr` |
| Windows 7 | 21 | Windows Vista ile aynı |
| Windows 8 | 30 | `thumbcache_16.db`, `_32`, `_48`, `_96`, `_256`, `_1024`, `_sr`, `_wide`, `_exif` |
| Windows 8.1 | 31 | Windows 8'inkilere ek olarak `_1600` ve `_wide_alternate` |
| Windows 10 ve 11 | 32 | `thumbcache_16.db`, `_32`, `_48`, `_96`, `_256`, `_768`, `_1280`, `_1920`, `_2560`, `_sr`, `_wide`, `_exif`, `_wide_alternate`, `_custom_stream` |

Sayı, o dosyadaki küçük resimlerin en büyük boyutudur: uzun kenarları en fazla o kadar pikseldir. Microsoft,
`sr`, `wide`, `exif`, `wide_alternate` ve `custom_stream` dosyalarının ne tuttuğunu belgelemez. Her sürümde
ayrıca `thumbcache_idx.db` bulunur: her önbellek kimliği için girdinin her önbellek dosyasındaki konumunu veren
bir indeks. Windows Vista'nın indeksi, her küçük resmin oluşturulduğu dosyanın son değiştirilme zamanını da
tutar. Aynı klasördeki `iconcache_*.db` dosyaları küçük resimleri değil simgeleri tutar ve Juntei bunları okumaz.

<span class="evidence-strength">En iyi sonuç:</span> kullanıcı olarak çalışan bir program, genellikle Explorer,
o sırada bu içeriğe sahip olan bir dosya veya klasörün küçük resmini istemiştir. Önbellek bunun ne zaman
olduğunu da, girdilerin çoğu için dosyanın nerede olduğunu da kaydetmez: yolu Windows Search dizini verebilir.

## Konumlar ve toplama { #locations-and-collection }

```text
%LOCALAPPDATA%\Microsoft\Windows\Explorer\thumbcache_*.db       the cache files
%LOCALAPPDATA%\Microsoft\Windows\Explorer\thumbcache_idx.db     the index
```

Her profilin `Explorer` klasörünün tamamını, birim gölge kopyalarından da toplayın: daha eski bir kopya, güncel
dosyalarda artık bulunmayan küçük resimleri içerebilir. Küçük resimleri yollara bağlamak için Windows Search
dizinini de (`Windows.edb` veya Windows 11 22H2 ve sonrasında `Windows.db`) birlikte toplayın. Explorer,
kullanıcı oturum açmışken bu dosyalara yazar.

## Analist için uyarılar { #analyst-cautions }

- Önbelleklerin zamanı yoktur. Yalnızca Windows Vista'nın indeksinde bir zaman bulunur: kaynak dosyanın son
  değiştirilme zamanı (`FileModified`). Bu, ne küçük resmin oluşturulduğu ne de gösterildiği zamandır. Önbellek
  dosyalarının `$MFT` ve USN Günlüğü kayıtları, dosyaların ne zaman değiştiğini gösterir.
- Önbellek kimliği bir görüntüyü değil, bir dosyayı tanımlar: Windows, bir dosyanın her boyuttaki küçük
  resimlerinin hepsine aynı kimliği verir. Kimlik, görüntünün karması değildir. Windows Search kimliği dizine
  eklenen dosya için saklar; bu nedenle hiç dizine eklenmemiş bir dosyanın küçük resmi bu yolla bir yola
  bağlanamaz.
- `Identifier` genellikle önbellek kimliğinin, baştaki sıfırlar olmadan küçük harfli onaltılık yazımıdır. Bazı
  öğeler için Windows başka bir şey yazar: bir sürücü (`C:\`), bir kabuk klasörünün sınıf tanımlayıcısı
  (`::{645FF040-5081-101B-9F08-00AA002F954E}` Geri Dönüşüm Kutusu'dur) ya da `?` ile ayrılmış olarak birimin
  etiketi, seri numarası ve dosyanın onaltılık NTFS dosya başvuru numarası (`?180b1e67?1000000006353`, etiketi
  olmayan ve seri numarası 180B-1E67 olan bir birimdeki, sıra numarası 1 olan 0x6353 numaralı MFT girdisidir).
  Yogesh Khatri, Windows 8 ve sonrasının çıkarılabilir sürücülerdeki ve ağ paylaşımlarındaki dosyalar ile bazı
  silinmiş dosyalar için bir dosya adı veya UNC yolu da yazabildiğini bulmuştur. Bu tanımlayıcılar, Windows
  Search'te hiçbir şey olmasa bile birer ipucudur.
- `HeaderChecksum` ve `DataChecksum`, Windows'un yazdığı CRC-64 sağlama toplamlarıdır. `invalid`, girdinin
  Windows yazdıktan sonra hasar gördüğü veya değiştirildiği anlamına gelir. 1.024 bayttan uzun verilerde
  Windows'un sağlama toplamı yalnızca ilk 1.024 baytı ve sonrasındaki her 400 baytın 4 baytını kapsar; bu
  nedenle `valid`, her baytın değişmediğini kanıtlamaz. `SHA256` görüntünün tamamını kapsar.
- `Width` ve `Height` görüntünün kendisinden gelir; Windows 8'den itibaren `StoredWidth` ve `StoredHeight`,
  girdinin başlığında yazan değerlerdir. Windows'un yazdığı ve test edilen her önbellekte bunlar aynıdır.
- `InIndex`, indeks girdiyi göstermediğinde `false` olur: örneğin dosyada kalmış daha eski bir küçük resim
  kopyası veya önbellek dosyasından farklı bir zamanda kopyalanmış bir indeks. `Cache` değeri olmayan bir satır,
  önbellek girdileri okunmamış bir indeks girdisidir: önbellek dosyaları toplanmamıştır ya da artık küçük resmi
  içermemektedir.
- Oyulmuş girdiler (`Carved` değeri `true`) bir önbellek dosyasının boş alanında veya bir hasarın ardından
  bulunmuştur: Windows'un artık kullanmadığı küçük resimlerdir. Windows'un yazdığı ve test edilen önbelleklerin
  hiçbirinde böyle bir girdi yoktu.
- Windows 8.1 ve sonrası, çoğu zaman kaynak görüntünün boyutunu tutan (900 × 600 bir resim için
  `0x0000000000384258`) ama buna güvenilemeyen `IndexFlags` değerleri yazar. Juntei bunları yazıldığı gibi
  gösterir.

## Juntei ile ayrıştırma { #parse-with-juntei }

```text
Usage: juntei parse-file thumbcache <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find thumbcache_*.db files
  -f, --file <FILE>      Parse one cache file (with the thumbcache_idx.db beside it) or an index

Output:
  -o, --output <FILE>       Save one record per entry
  -t, --output-type <TYPE>  csv, json, or jsonl
  -x, --extract <DIR>       Save each cached image, a folder per cache file
  -C, --clobber             Overwrite existing output and images
```

```bash
juntei parse-file thumbcache -d evidence/ -o thumbcache.csv --extract thumbnails/
juntei parse-file thumbcache -f Explorer/thumbcache_256.db -t jsonl
juntei parse-file thumbcache -d evidence/ -t jsonl | jq 'select((.Identifier // "") | test("[?:]"))'
```

Varsayılan dosya biçimi CSV'dir. `-t csv`, `-t json` veya `-t jsonl` verilip `-o` verilmezse kayıtlar
stdout'a yazılır. İki seçenek de verilmezse yalnızca bir özet gösterilir: okunan önbellek dosyaları ve
indeksler, görüntü verisi olan ve oyulan girdiler, önbellek girdisi olmayan indeks girdileri, sağlama toplamı
uyuşmayan girdiler ve kullanıcıya göre girdiler. Çıktı, `-C` ile bile hiçbir zaman girdi dosyalarından
birinin üzerine yazılmaz.

`-d` ile Juntei, `thumbcache_*.db` adlı dosyaları klasör klasör okur ve her klasörün önbellek dosyalarını o
klasördeki `thumbcache_idx.db` ile eşleştirir. Küçük resim önbelleği adını taşıyan ama önbellek olmayan bir
dosya özette sayılır ve atlanır. `-f` ile Juntei dosyayı adı ne olursa olsun okur; bir önbellek dosyası, varsa
yanındaki `thumbcache_idx.db` ile birlikte okunur.

Hasar çalışmayı durdurmaz. Juntei girdileri ilkinden başlayarak izler; bir girdinin izlenemediği yerde dosyanın
geri kalanında başlık sağlama toplamı uyan girdileri arar ve boş alanı da aynı şekilde tarar. Kesik bir girdi,
dosyada olandan fazla bayt bildiren bir girdi ya da tanımlayıcısı veya görüntüsü girdinin sonunu aşan bir girdi,
okunabilen her şeyi korur ve `Problems` neyin yanlış olduğunu belirtir. 4 GiB'tan büyük önbellek dosyaları,
64 MiB'tan büyük indeksler ve Windows 8'in yayın öncesi önbellekleri (26 ve 28 sürümleri) okunmaz.

### Görüntüler { #images }

`--extract`, görüntü verisi olan her önbellek dosyası için bir klasör oluşturur: `<DIR>/<user>/<cache file>/`
ya da yol bir kullanıcı adı içermiyorsa `<DIR>/<cache file>/`. İki önbellek dosyası aynı klasöre düşecek
olduğunda (örneğin bir önbellek dosyası ve onun bir birim gölge kopyasından alınmış kopyası) ikinci klasör
numaralandırılır (`thumbcache_256.db_2`). Her görüntü Windows'un sakladığı hâliyle kaydedilir ve önbellek
dosyasının adı ile `EntryIndex` değerine göre adlandırılır: `thumbcache_256.db_0007.jpg`. Uzantı, türüne göre
`.bmp`, `.jpg` veya `.png` olur; veri Juntei'nin tanıdığı bir görüntü değilse `.bin` olur. Verisi olmayan
girdiler hiçbir şey kaydetmez. Zaten var olan bir görüntü `-C` olmadan değiştirilmez ve bu durum ilgili
girdinin `Problems` alanında belirtilir. Önbellek dosyalarının kendisi `-C` ile bile asla değiştirilmez.

## Çıktı alanları { #output-fields }

| Alan | Anlamı |
|---|---|
| `SourceFile` | Önbellek dosyası ya da önbellek girdisi olmayan bir indeks girdisi için `thumbcache_idx.db`; girdi dizinine göre göreli yoluyla (`-f` ile adı). |
| `User` | Dosyanın bulunduğu profil klasörünün kullanıcısı; dosyanın yolundan alınır. |
| `Cache` | Girdinin bulunduğu önbellek, dosya başlığından alınır: `16` ile `2560` arası, `sr`, `wide`, `exif`, `wide_alternate` veya `custom_stream` (sürümün adlandırmadığı bir tür için `type 14`). İndeks girdisi için boş. |
| `EntryIndex` | Girdinin dosyadaki numarası; görüntüsünün adında olduğu gibi, dosya sırasıyla 0'dan sayılır. |
| `CacheID` | Önbellek kimliği, 16 onaltılık basamak. Bkz. [Küçük resmi dosyasına bağlama](#link-a-thumbnail-to-its-file). |
| `Identifier` | Girdinin tanımlayıcı dizesi. Yukarıdaki uyarılara bakın. |
| `ImageType` | Verinin imzasına göre `BMP`, `JPEG` veya `PNG` ya da `unknown`. Girdinin verisi yoksa boş. |
| `Width`, `Height` | Görüntünün başlığından alınan, piksel cinsinden boyutu. |
| `DataSize` | Girdinin başlığına göre görüntü verisinin bayt cinsinden boyutu. Küçük resmi olmayan bir girdi için 0. |
| `SHA256` | Görüntü verisinin SHA-256 değeri. |
| `ImageFile` | `--extract` ile: kaydedilen görüntü. |
| `FileModified` | Windows Vista: küçük resmin oluşturulduğu dosyanın indeksten alınan son değiştirilme zamanı (UTC). |
| `InIndex` | İndeks bu girdiyi gösteriyorsa `true`, göstermiyorsa `false`; önbellek dosyasının yanında aynı sürümden bir indeks okunmadıysa boş. |
| `IndexCaches` | İndeksin önbellek kimliği için adlandırdığı önbellekler, `; ` ile birleştirilmiş. |
| `IndexFlags` | Önbellek kimliğinin indeks girdisindeki bayraklar, yazıldığı gibi onaltılık olarak. |
| `HeaderChecksum`, `DataChecksum` | `valid` veya `invalid`: girdinin CRC-64 sağlama toplamlarının uyup uymadığı. Veri okunamadıysa `DataChecksum` boştur. |
| `Extension` | Windows Vista: girdinin tuttuğu dosya uzantısı. |
| `StoredWidth`, `StoredHeight` | Windows 8 ve sonrası: girdinin başlığında yazan küçük resim boyutu. |
| `FormatVersion`, `WrittenBy` | Biçim sürümü ve onu yazan Windows sürümleri: `Windows Vista`, `Windows 7`, `Windows 8`, `Windows 8.1` veya `Windows 10 or 11`. |
| `Offset` | Girdinin önbellek dosyasında başladığı konum ya da indeks girdisinin indeksteki konumu. |
| `Carved` | Boş alanda veya bir hasarın ardından bulunan bir girdi için `true`. |
| `Problems` | Hasar: kesik bir girdi, girdisinin sonunu aşan bir tanımlayıcı veya görüntü, girdinin sahip olamayacağı boyutlar, kaydedilemeyen bir görüntü, önbellek dosyasında aynı önbellek kimliğine sahip bir girdinin bulunmadığı bir konumu gösteren bir indeks girdisi. Gizlemeyin. |

JSON ve JSONL aynı alanlara sahiptir; sayılar ve boole değerleri kendi türleriyle, bir girdide bulunmayan
değerler `null` olarak, `IndexCaches` ve `Problems` ise liste olarak verilir. Tek bir girdiye ait olmayan
hasarlar, örneğin son girdiden sonra gelen veriler veya başlığı içerdiğinden fazla girdi sayan bir indeks,
çalıştırmanın mesajlarında bildirilir.

## Küçük resmi dosyasına bağlama { #link-a-thumbnail-to-its-file }

Windows Search dizini, her öğenin özellikleri arasında `System_ThumbnailCacheId` değerini tutar: CSV
çıktısında `OtherProperties` içinde, JSON ve JSONL'de ise `Properties` içinde. Hem
`parse-ese windows-search` (`Windows.edb`) hem de `parse-sqlite windows-search` (Windows 11 22H2 ve
sonrasının `Windows.db` dosyası) bu değeri ondalık bir sayı olarak gösterir; 16 basamaklı onaltılık olarak
yazıldığında `CacheID` değerini verir. Aşağıdaki betik, küçük resmi olan ve dizine eklenmiş her öğenin yolunu,
küçük resmi tutan önbellekle birlikte yazdırır:

```bash
juntei parse-file thumbcache -d evidence/ -t jsonl > thumbcache.jsonl
juntei parse-ese windows-search -d evidence/ -t jsonl > search.jsonl
python3 link-thumbnails.py thumbcache.jsonl search.jsonl
```

```python
import json, sys

thumbs = {}
for line in open(sys.argv[1], encoding="utf-8"):
    row = json.loads(line)
    thumbs.setdefault(row["CacheID"], []).append(row)

for line in open(sys.argv[2], encoding="utf-8"):
    item = json.loads(line)
    for prop in item.get("Properties") or []:
        if prop["Name"] == "System_ThumbnailCacheId" and isinstance(prop["Value"], int):
            cache_id = f"{prop['Value']:016X}"
            for row in thumbs.get(cache_id, []):
                print(item["ItemPath"], cache_id, row["Cache"], row["SourceFile"], sep="\t")
```

Önbellek kimliği dizinde bulunmayan bir küçük resim, yine de bir birim gölge kopyasındaki daha eski bir dizin
kopyasıyla, `Identifier` değeriyle ya da gözle eşleştirilebilir.

## Zaman çizelgesi davranışı { #timeline-behavior }

`auto-parse`, girdileri `FileExistence/Thumbcache.csv` (veya `.json`/`.jsonl`) olarak kaydeder ve
birleştirilmiş `-j` zaman çizelgesine ekler. Görüntüleri kaydetmez: bunlar için toplanan klasörlerde
`parse-file thumbcache --extract` komutunu çalıştırın. Disk imajlarından önbellek dosyaları ve indeksler
kopyalanır. `-Z` ile Windows Vista'nın `FileModified` zamanları belirtilen ofsette gösterilir.

`super-timeline`, her Windows Vista `FileModified` zamanından
`Thumbnail source file last modified (Windows Vista thumbnail index)` adlı bir olay oluşturur; olay önbellek
kimliğini, önbelleği ve görüntü ayrıntılarını içerir. Küçük resmi tutan her önbellek bir satır ve dolayısıyla
aynı zamana sahip bir olay verir. Windows 7 ve sonrasının önbelleklerinde zaman yoktur; bu nedenle
`super-timeline` bunlardan olay oluşturmaz.

## İnceleme stratejisi { #investigation-strategy }

1. Görüntüleri `--extract` ile kaydedip gözden geçirin: resimler, belgeler, klasör önizlemeleri ve video
   kareleri, o zamandan beri silinmiş içerikleri gösterebilir.
2. Önbellek kimliklerini, yukarıda anlatıldığı gibi Windows Search dizini ile yollara bağlayın. Bağlanamayan
   girdilerin `Identifier` değerine bakın: sürücüler, birimler, çıkarılabilir medya ve ağ yolları, bilgisayarın
   kendi disklerinin dışındaki dosyalara işaret eder.
3. `SHA256` değerlerini kullanıcılar arasında, bilgisayarlar arasında ve başka yerlerde bulunan görüntülerle
   karşılaştırın: iki profilde aynı küçük resmin bulunması, iki kullanıcının da aynı resmi gördüğünü düşündürür.
4. Küçük resimlerin ne zaman yazıldığını daraltmak için önbellek dosyalarının `$MFT` zamanlarını ve USN Günlüğü
   kayıtlarını, ayrıca bunların birim gölge kopyalarındaki kopyalarını kullanın.

## Test edilen sürümler { #tested-versions }

Testler şunları kullanır: DFIR Artifact Museum'un herkese açık Windows 11 önbellekleri ve aynı bilgisayarın
Windows Search veritabanı (önbellek kimliğiyle 7 bağlantı); Windows 11 sürüm 26H2'nin (derleme 26300) bir
laboratuvar sanal makinesinde testler için hazırlanan görüntülerden yazdığı ve önbellek kimliklerini Windows'un
küçük resim API'si ve Windows Search özelliği aracılığıyla bildirdiği önbellekler; hasarlı dosyalarla birlikte
her biçim sürümünün sentetik önbellekleri. fox-it'in Windows Vista, 7, 8.1, 10 ve 11 için dissect.thumbcache
test önbellekleri, Greendale örneklerinin Windows 7 önbellekleri ve müzenin Windows 10 önbellekleri de okunup
karşılaştırılmıştır, ancak testlerin parçası değildir. Windows 8'in yazdığı hiçbir önbellek (sürüm 30)
bulunamadı: bu sürüm yayımlanmış düzeni izler. Bkz. [Ayrıştırıcı Doğrulaması](../resources/validation.md#thumbnail-caches).

## Daha fazla ayrıntı { #further-details }

- [Windows Search Dizini](windows-search.md): küçük resimlerin ait olduğu dosyaların yolları
- [Geri Dönüşüm Kutusu](recycle-bin.md), [$MFT](mft.md) ve [USN Günlüğü](usn-journal.md): bu dosyaların hâlâ
  yerinde olup olmadığı
- [libwtcdb: Windows Explorer küçük resim önbelleği veritabanı biçimi](https://github.com/libyal/libwtcdb/blob/main/documentation/Windows%20Explorer%20Thumbnail%20Cache%20database%20format.asciidoc)
- [Thumbcache Viewer](https://github.com/thumbcacheviewer/thumbcacheviewer)
- [dissect.thumbcache](https://github.com/fox-it/dissect.thumbcache)
- [Velociraptor Artifact Exchange: Windows.Forensics.ThumbCache](https://github.com/Velocidex/velociraptor-docs/blob/master/content/exchange/artifacts/ThumbCache.yaml)
