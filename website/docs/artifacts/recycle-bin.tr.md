# Geri Dönüşüm Kutusu { #recycle-bin }

## Geri Dönüşüm Kutusu neleri kaydeder { #what-the-recycle-bin-records }

Bir kullanıcı Dosya Gezgini'nde bir dosyayı veya klasörü sildiğinde Windows bu öğeyi bulunduğu birimin Geri Dönüşüm
Kutusu'na taşır ve yanına küçük bir indeks kaydı yazar: öğenin önceki yolu, boyutu ve silindiği zaman. Her kullanıcının
her birimde, kullanıcının SID'siyle adlandırılmış bir Geri Dönüşüm Kutusu klasörü vardır; bu nedenle klasör, öğeyi
hangi hesabın sildiğini de gösterir.

| Windows sürümü | İndeks | Silinen içerik |
|---|---|---|
| Vista ve sonrası | Öğe başına bir `$I…` dosyası (Vista ile 8.1 arasında biçim sürümü 1, Windows 10 ve sonrasında sürüm 2) | `$R…`; `$R` sonrasındaki ad aynıdır: dosya ya da içeriğiyle birlikte klasör |

<span class="evidence-strength">En iyi sonuç:</span> kaydın bulunduğu Geri Dönüşüm Kutusu klasörünün ait olduğu hesap,
özgün yoldaki öğeyi kaydedilen zamanda Geri Dönüşüm Kutusu'na taşımıştır. Shift+Delete ile, komut satırından veya çoğu
programdan yapılan silme işlemleri Geri Dönüşüm Kutusu'nu atlar ve hiçbir kayıt bırakmaz.

## Konumlar ve toplama { #locations-and-collection }

```text
C:\$Recycle.Bin\<SID>\$I…        Windows Vista and later (each volume has its own bin)
C:\$Recycle.Bin\<SID>\$R…        the deleted file or folder
```

Her birimin Geri Dönüşüm Kutusu'ndaki `$I` dosyalarını toplayın. `$R` dosyalarını da
toplamak, silinen öğelerden hangilerinin hâlâ orada olduğunu gösterir; bunlar olmadan `RecycledFileFound` her öğe için
`false` olur. Silinen içerik başlı başına bir kanıttır ve kötü amaçlı yazılım olabilir: onu buna göre ele alın.

## Analist için uyarılar { #analyst-cautions }

- `DeletedTime`, öğenin Geri Dönüşüm Kutusu'na taşındığı zamandır; sistem saatine göre alınır ve UTC FILETIME olarak
  saklanır. Geri Dönüşüm Kutusu'nun boşaltıldığı zaman değildir. Öğenin kendi oluşturma ve değiştirme zamanları `$MFT`
  ve `$R` dosyasında bulunur.
- SID, öğeyi silen hesabı gösterir; dosyanın sahibi olmak zorunda değildir. SOFTWARE kovanının `ProfileList` verisinde
  profili olmayan bir SID'nin (silinmiş bir hesap veya hiç oturum açmamış bir etki alanı hesabı) `User` değeri yoktur.
- Geri Dönüşüm Kutusu boşaltıldığında ya da bir öğe geri yüklendiğinde veya Geri Dönüşüm Kutusu'ndan silindiğinde,
  Windows öğenin `$I` ve `$R` dosyalarını siler. Bunların adları USN Günlüğü'nde, `$MFT` içinde ve `$I30` slack
  alanında kalabilir; Juntei bunlardan silinmiş `$I` kayıtlarını kurtarmaz.
- Bir `$I` dosyasındaki `FileSize`, öğenin boyutudur; klasörlerde içeriğinin toplam boyutudur.
- Bazı Windows Vista sistemleri, boyut alanı bir bayt eksik olan 543 baytlık `$I` dosyaları yazmıştır. Juntei bunların
  zamanını ve yolunu okur, `FileSize` alanını boş bırakır ve bir sorun bildirir.
- `RecycledFileFound` uç noktayı değil toplamayı tanımlar: `false`, toplayıcının `$R` dosyalarını almadığı ya da öğenin
  artık Geri Dönüşüm Kutusu'nda olmadığı anlamına gelebilir.
- Sistem dışı birimlerdeki kutular yalnızca aynı toplanan bilgisayarın profillerini kullanır; ilişki toplama meta verileri veya tanınan sürücü/birim klasör yapısıyla belirlenir. İlişki belirsizse kullanıcı bilinmez kalır; başka bir ana bilgisayarın profili kullanılmaz.

## Juntei ile ayrıştırma { #parse-with-juntei }

```text
Usage: juntei parse-file recycle-bin <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find $I files
  -f, --file <FILE>      Parse one $I file (told apart by its contents if renamed)

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json, or jsonl
```

```bash
juntei parse-file recycle-bin -d evidence/ -o recycle-bin.csv
juntei parse-file recycle-bin -f '$IABC123.docx' -t jsonl | jq .
```

`-d` ile Juntei, adı `$I` ve ardından altı harf veya rakamdan oluşan dosyaları (uzantıları ne olursa olsun) okur.
`-f` ile dosyayı adı ne olursa olsun okur.

## CSV çıktı alanları { #csv-output-fields }

| Alan | Anlamı |
|---|---|
| `SourceFile` | `$I` dosyası. |
| `DeletedTime` | Öğenin Geri Dönüşüm Kutusu'na taşındığı zaman (UTC). |
| `OriginalPath` | Öğenin bulunduğu yer. |
| `FileSize` | Öğenin bayt cinsinden boyutu (klasörlerde toplam boyut). Okunamadığında boştur. |
| `User`, `SID` | Geri Dönüşüm Kutusu klasörünün SID'si ve bu SID'ye ait `ProfileList` profiline adını veren kullanıcı. |
| `RecycledFile`, `RecycledFileFound` | İndeksin yanındaki silinen içeriğin yolu (`$R…`) ve bu içeriğin toplamada bulunup bulunmadığı. |
| `Format`, `FormatVersion` | `$I` ve sürüm olarak 1 (Vista ile 8.1 arası) veya 2 (Windows 10 ve sonrası). |
| `Problems` | Hasar: kesik veya fazla uzun bir dosya, geçerli UTF-16 olmayan bir yol, geçerli bir zaman olmayan bir silinme zamanı. |

JSON ve JSONL aynı alanlara sahiptir; sayılar ve boole değerleri kendi türleriyle, bir kayıtta bulunmayan değerler
`null` olarak ve `Problems` bir liste olarak verilir.

Kutu dizini listelenemiyorsa veya içerik adı belirsizse `RecycledFileFound` bilinmez olur (boş CSV hücresi veya JSON `null`); neden `Problems` alanındadır. Çıktı, sabit bağlantılar üzerinden bile Geri Dönüşüm Kutusu'ndaki içeriğin yerine yazılamaz ve Geri Dönüşüm Kutusu'na taşınmış bir klasörün içine yazılamaz. Hiçbir indeks okunamazsa var olan sonuçlar korunur.

## Otomatik ayrıştırma { #automatic-parsing }

`auto-parse`, `FileExistence/RecycleBin.csv` dosyasını (`-t json` veya `-t jsonl` ile `RecycleBin.json` ya da
`RecycleBin.jsonl`) `FileExistence/RecycleBin-logs.txt` ile birlikte yazar. Disk imajlarından `$I` dosyaları
kopyalanır; `$R` dosyaları boş yer tutuculardır, bu nedenle `RecycledFileFound` yine doldurulur. Birleştirilmiş `-j` zaman çizelgesi her satırı `Artifact` tanımlayıcısı
`recycle-bin` ile birlikte içerir; `-Z`, `DeletedTime` değerini dönüştürür ve
[`super-timeline`](../commands/super-timeline.md) her öğe için bir `Recycle Bin deletion (moved to the bin)`
olayı oluşturur.

## İnceleme stratejisi { #investigation-strategy }

1. Her kullanıcı için `DeletedTime` değerine göre sıralayın ve incelediğiniz etkinliğin zamanlarıyla karşılaştırın.
2. Öğenin silinmeden önce kullanılıp kullanılmadığını görmek için `OriginalPath` değerini LNK, Jump Lists, ShellBags
   ve RecentDocs içinde arayın.
3. USN Günlüğü'nde silme işlemi, yaklaşık `DeletedTime` zamanında `$Recycle.Bin` içine yapılan bir yeniden adlandırma
   olarak görünür; öğenin kendi zamanlarını `$MFT` verir.
4. `RecycledFileFound` `true` olduğunda `$R` içeriğinin karmasını alın ve inceleyin.
5. Geri Dönüşüm Kutusu boşaltıldıysa USN Günlüğü'nde ve `$MFT` içinde `$I` ve `$R` adlarını arayın.

## Daha fazla ayrıntı { #further-details }

- [libyal dtformats — Windows Recycle.Bin file formats](https://github.com/libyal/dtformats/blob/main/documentation/Windows%20Recycle.Bin%20file%20formats.asciidoc)
- [Plaso — Recycle Bin parser](https://github.com/log2timeline/plaso/blob/main/plaso/parsers/recycler.py)
- [Velociraptor — Windows.Forensics.RecycleBin](https://github.com/Velocidex/velociraptor/blob/master/artifacts/definitions/Windows/Forensics/RecycleBin.yaml)
- [rifiuti2](https://github.com/abelcheung/rifiuti2)
