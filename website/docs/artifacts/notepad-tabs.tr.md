# Not Defteri Sekmeleri { #notepad-tabs }

## Dosyaların kaydettikleri { #what-the-files-record }

Windows 11'in Microsoft Store uygulaması olan Not Defteri (Notepad), son kapatıldığında açık olan sekmelerle, kaydedilmemiş metin dahil, yeniden açılır. Bu oturumu paket klasöründeki iki klasörde tutar:

- **`TabState`**: her sekme için bir `<GUID>.bin` dosyası. Bir dosyadan açılan sekme, dosyanın yolunu, Not Defteri'nin dosyayı okuduğu veya kaydettiği andaki boyutunu ve son yazma zamanını, kodlamasını ve satır sonlarını tutar. Her sekme seçimi, ayarları (sözcük kaydırma, sağdan sola, Unicode denetim karakterleri ve Markdown desteği olan sürümlerde biçimlendirme) ve metni tutar. Not Defteri çalışırken her değişiklik metnin arkasına bir düzenleme parçası olarak eklenir: değişikliğin nerede başladığı, kaç karakter silindiği ve yazılan veya yapıştırılan karakterler. Not Defteri kapanırken değişmiş metni eski metnin üzerine yazar ve parçaları atar. Not Defteri bir sekme dosyasının yanında, o sekmenin daha yeni seçimini ve ayarlarını içeren iki küçük durum dosyası (`<GUID>.0.bin` ve `<GUID>.1.bin`) tutabilir.
- **`WindowState`**: her pencere için iki kopya, `<GUID>.0.bin` ve `<GUID>.1.bin`. Her kopya pencerenin sekmelerini kimlikleriyle sırayla, etkin sekmeyi ve pencerenin konumunu ve boyutunu listeler. Not Defteri kopyaları sırayla yazar; bu yüzden eski kopya bir değişiklik geridedir ve az önce kapatılmış bir sekmeyi hâlâ listeleyebilir.

Not Defteri kaydedilmemiş metni başka hiçbir yerde tutmaz: adsız bir sekmeye yazılmış bir not veya bir dosyada yapılıp hiç kaydedilmemiş değişiklikler yalnızca bu dosyalardadır. Dosyaların her bölümü bir CRC32 sağlama toplamıyla biter.

<span class="evidence-strength">En iyi sonuç:</span> Not Defteri oturumunu en son yazdığında, bu kullanıcının Not Defteri'nde bu sekmeler bu metinle açıktı ve bu dosyalar da onda açıktı. Dosyalar bir sekmenin ne zaman açıldığını veya metnin ne zaman yazıldığını söylemez.

## Konum ve toplama { #location-and-collection }

```text
C:\Users\<user>\AppData\Local\Packages\Microsoft.WindowsNotepad_8wekyb3d8bbwe\LocalState\TabState\
C:\Users\<user>\AppData\Local\Packages\Microsoft.WindowsNotepad_8wekyb3d8bbwe\LocalState\WindowState\
```

Her profil için iki klasörü de toplayın. Dizin girdisi ve `auto-parse`, `TabState` veya `WindowState` adlı bir klasördeki, adı bir GUID olan her dosyayı (`<GUID>.bin`, `<GUID>.0.bin` ve `<GUID>.1.bin`) okur ve aynı `LocalState` klasörü altındaki iki klasörü birlikte okur. Kullanıcı, paket klasörünün içinde bulunduğu profil klasörüdür.

Bir sekme kapatıldığında Not Defteri, kaydedilmemiş metnin kaydedilip kaydedilmeyeceğini sorduktan sonra sekmenin dosyalarını siler. Kapatılmış bir sekmenin dosyası `$MFT` içinde, USN Günlüğü'nde veya ayrılmamış alanda silinmiş bir dosya olarak kalabilir ve eski WindowState kopyası onu hâlâ anabilir. Not Defteri'nin ayarları paketin `Settings\settings.dat` dosyasındadır; bu komut o dosyayı okumaz. Windows 10 ve öncesinin klasik Not Defteri oturum tutmaz; Notepad++ gibi başka düzenleyiciler de oturumlarını başka yerlerde tutar.

## Analist için uyarılar { #analyst-cautions }

- **Yalnızca son oturum.** Kaydedilmiş, atılmış veya kapatılmış metin artık bu dosyalarda yoktur; Not Defteri'nin son kapanışında metne işlediği düzenlemeler de ayrı olarak kalmaz. Testlerde düzenleme parçaları dosyalarda yalnızca Not Defteri çalışırken bulundu; bu nedenle çalışan bir bilgisayardan toplanan dosyalarda olabilirler. Juntei bunları yeniden uygular; böylece `Text`, sekmenin gösterdiği metindir.
- **Değişiklik yapılmamış, kaydedilmiş bir dosyanın sekmesi metin tutmaz.** Son Not Defteri sürümleri böyle bir sekme için metin, boyut veya zaman tutmaz: metin dosyanın kendisindedir. 2024 sürümleri metni ve dosyanın SHA-256 değerini de tutuyordu. Kaydedilmemiş değişiklikleri olan bir sekmede `Text` değişiklikleri içerir ve diskteki dosya farklı olabilir.
- **`FileModified` kullanıcının değil, dosyanın zamanıdır.** Bu, Not Defteri'nin dosyayı okuduğu veya en son kaydettiği andaki son yazma zamanıdır (100 nanosaniye hassasiyetle); Not Defteri bunu dosyanın diskte değiştiğini fark etmek için tutar. Son sürümler bunu yalnızca sekmede kaydedilmemiş değişiklikler varken tutar. Dosyanın `$MFT` içindeki son yazma zamanı farklıysa, dosya Not Defteri onu okuduktan sonra değişmiştir.
- **Silinen metin bir yeniden yapılandırmadır.** `DeletedText`, düzenleme parçalarının kaldırdığı karakterleri sırayla listeler: art arda basılan Backspace veya Delete tuşları tek bir girdidir, seçilip üzerine yazılan metin de ayrı bir girdidir. Her yazım hatasını içerir ve yalnızca Not Defteri'nin son kapanışından bu yana yapılan düzenlemeleri kapsar. Markdown sekmelerinin düzenleme parçası yoktur: Not Defteri bunların tüm metnini yeniden yazar.
- **Satır kesmeleri ve konumlar.** Not Defteri satır kesmelerini sekmenin içinde CR olarak tutar; Juntei bunları LF olarak gösterir. Dosyanın kendi satır sonları `LineEndings` içindedir. Seçimler UTF-16 kod birimleriyle sayılır ve bir satır kesmesi bir birimdir. Testlerde, satır kesmeleri yalnızca CR olan bir dosya için `LineEndings` CRLF idi.
- **Pencere bir değişiklik geride olabilir.** Geçerli WindowState kopyası, bütün olan ve CRC32 denetiminden geçen daha yeni kopyadır. Hiçbir pencerenin listelemediği bir sekmenin konumu yoktur; tüm WindowState dosyalarının toplanıp toplanmadığını kontrol edin.
- **Hasar, okunabileni korur.** Yarıda kesilmiş veya CRC32 denetiminden geçemeyen bir sekme dosyası, hasardan önce okunan değerleri korur ve `Problems` neyin yanlış olduğunu belirtir. Hasarlı bir düzenleme parçası okunduğu gibi uygulanır. Böyle bir metni başka kaynaklarla karşılaştırın.
- **Kullanıcı klasörden gelir.** Bir profilin paket klasörü dışındaki bir kopyanın kullanıcısı yoktur.

## Juntei ile ayrıştırma { #parse-with-juntei }

```text
Usage: juntei parse-file notepad-tabs <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find Notepad's TabState and WindowState folders
  -f, --file <FILE>      Parse one tab or WindowState file and the files of the same tab or window

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json or jsonl
  -C, --clobber             Overwrite an existing output
```

```bash
juntei parse-file notepad-tabs -d evidence/ -o notepad-tabs.csv
juntei parse-file notepad-tabs -d evidence/ -t jsonl | jq 'select(.TabStatus == "Unsaved" or .TabStatus == "Modified")'
juntei parse-file notepad-tabs -f LocalState/TabState/a5fe7595-b7c3-4a7a-9c86-a14c41a5812d.bin -t json
```

Varsayılan dosya biçimi CSV'dir. `-t csv`, `-t json` veya `-t jsonl` verilip `-o` verilmezse kayıtlar stdout'a yazılır. İki seçenek de verilmezse yalnızca bir özet gösterilir: kullanıcılara göre Not Defteri klasörleri, türe ve duruma göre sekmeler, WindowState dosyaları ve kaydedilmemiş metni olan her sekme; bu sekmeler metinlerinin başı ve kaydedilmemiş düzenleme sayılarıyla birlikte listelenir. Var olan çıktının üzerine yazmak için `-C` ekleyin. Çıktı, `-C` ile bile hiçbir zaman girdi dosyalarından birinin üzerine yazılmaz.

`-f` ile Juntei, aynı klasördeki aynı sekmenin dosyalarını (veya aynı pencerenin diğer kopyasını) da okur; böylece bir sekme dosyası durum dosyalarını, bir durum dosyası da sekme dosyasını beraberinde getirir. Dışa aktarılmış bir kopya gibi başka adlı bir dosya içeriğinden tanınır. 128 MiB'den büyük dosyalar okunmaz. Hasar çalışmayı durdurmaz: Not Defteri'ne ait olmayan veya boş bir dosya okunmadı olarak listelenir, geri kalan her şey okunabilen kısmı korur.

## Çıktı alanları { #output-fields }

Her sekme dosyası (veya sekme dosyası olmayan bir durum dosyası) bir `Tab` satırı, her WindowState kopyası bir `Window` satırıdır. Tab satırları penceresinin sekme sırasını izler; Window satırları onlardan sonra gelir ve önce geçerli kopya yer alır.

| Alan | Yorumlama |
|---|---|
| `RecordType` | `Tab` veya `Window`. |
| `User`, `UserSource` | Klasörlerin bulunduğu profil ve `ProfilePath`. Profil dışındaki bir kopya için boş. |
| `TabID` | Sekmenin dosya adından alınan GUID'i. |
| `TabType` | `File` (bir dosyadan açılmış veya bir dosyaya kaydedilmiş) veya `Untitled`. Sekme dosyası olmayan bir durum dosyası için boş. |
| `TabStatus` | `Saved` (kaydedilmemiş değişikliği olmayan bir dosya sekmesi), `Modified` (kaydedilmemiş değişiklikleri olan bir dosya sekmesi), `Unsaved` (metin içeren adsız bir sekme) veya `Empty` (metin içermeyen adsız bir sekme). Dosya, Not Defteri'nin kaydedilmemiş bayrağından önce kesilmişse boş. |
| `FilePath` | Bir `File` sekmesinin dosyası, Not Defteri'nin yazdığı gibi. |
| `FileModified` | Not Defteri'nin dosyayı okuduğu veya kaydettiği andaki son yazma zamanı (UTC). Yukarıdaki uyarılara bakın. |
| `SavedFileSize` | Not Defteri'nin dosyayı okuduğu veya kaydettiği andaki boyutu (bayt). Not Defteri boyut ve zaman saklamadıysa boş. |
| `FileSHA256` | 2024 sürümlerinde dosyanın SHA-256 değeri; son sürümler bunu saklamaz. |
| `Encoding` | `ANSI`, `UTF-16LE`, `UTF-16BE`, `UTF-8 with BOM` veya `UTF-8`. |
| `LineEndings` | Not Defteri'nin dosya için kaydettiği şekliyle `CRLF`, `CR` veya `LF`. |
| `Text` | Kaydedilmemiş düzenlemeleri yeniden uygulanmış, satır kesmeleri LF olan sekme metni. Metin tutmayan kaydedilmiş bir dosya sekmesi için boş. |
| `UnsavedChunks` | Metinden sonraki düzenleme parçalarının sayısı: Not Defteri'nin son kapanışından bu yana yapılan düzenlemeler. |
| `DeletedText` | Düzenleme parçalarının kaldırdığı metin; art arda yapılan her silme dizisi için bir girdi, en fazla 65.536 karakter. |
| `SelectionStart`, `SelectionEnd` | UTF-16 kod birimleriyle seçim veya imleç konumu. |
| `WordWrap`, `RightToLeft`, `ShowUnicode` | Sekmenin sözcük kaydırma, sağdan sola okuma düzeni ve Unicode denetim karakterleri ayarları. |
| `Formatting` | Markdown desteği olan sürümlerde `Unformatted`, `Markdown` veya `Markdown syntax`. |
| `Options` | Ayarlardan sonraki seçenek baytları; saklandığı gibi, onaltılık olarak. |
| `WindowID` | Pencerenin GUID'i: bir Tab satırında, geçerli kopyası sekmeyi listeleyen pencere. |
| `TabPosition`, `IsActiveTab` | Sekmenin o penceredeki yeri (1'den başlayarak) ve etkin sekme olup olmadığı. |
| `TabCount`, `TabOrder` | Bir Window satırında: listelenen sekme sayısı ve sekmelerin sırayla kimlikleri. |
| `ActiveTabID`, `ActiveTabPosition` | Etkin sekme ve 1'den başlayarak yeri. |
| `MissingTabFiles` | Pencerenin listelediği, ancak onunla birlikte okunan `TabState` klasöründe sekme dosyası bulunmayan sekmeler; örneğin eski kopya yazıldıktan sonra kapatılmış bir sekme. |
| `WindowLeft`, `WindowTop`, `WindowRight`, `WindowBottom`, `WindowWidth`, `WindowHeight` | Pencerenin saklandığı gibi, piksel cinsinden konumu ve boyutu. Büyütülmüş bir pencere -8 gibi negatif değerlerden başlayabilir. |
| `Sequence` | Durum dosyasının veya WindowState kopyasının sıra numarası: en yüksek olan en yenidir. |
| `IsCurrent` | Bu WindowState kopyasının sekmeleri yerleştirmek için kullanılan kopya olup olmadığı. |
| `SlackBytes` | Bir WindowState kopyasının sağlama toplamından sonraki baytlar. Not Defteri dosyaları küçültmez, bu yüzden dosyalar eski sekme listelerinin parçalarını içerebilir; Juntei bu baytları sayar ama kodlarını çözmez. |
| `SourceFile` | Girdi dizinine göre sekme dosyası, durum dosyası veya WindowState kopyası. |
| `StateFile` | Seçimi ve ayarları gösterilen durum dosyası. Bunlar sekme dosyasından geliyorsa boş. |
| `Problems` | Başarısız CRC32 denetimleri, kesik dosyalar ve düzenleme parçaları, aralık dışı değerler, sekme dosyasının başka bir sürümüne ait durum dosyaları ve bir pencerenin listelediği ama dosyası olmayan sekmeler. Gizlemeyin. |

JSON ve JSONL aynı alanları tutar: sayaçlar, konumlar ve pencere değerleri sayıdır, ayarlar `true` veya `false` olur, `DeletedText`, `TabOrder`, `MissingTabFiles` ve `Problems` listedir ve boş değerler `null` olur.

## Zaman çizelgesi davranışı { #timeline-behavior }

`auto-parse`, kayıtları `FileAndFolderOpening/NotepadTabs.csv` (veya `.json`/`.jsonl`) olarak kaydeder ve birleştirilmiş `-j` zaman çizelgesine ekler. `super-timeline`, her sekmenin `FileModified` değerinden `Notepad tab stored file modification` etiketli bir olay oluşturur; yol olarak `FilePath` ve kullanıcı da olayda yer alır. Sekme dosyalarının kendilerinin yazıldığı zamanlar bu komuttan değil, `$MFT`'den ([`parse-ntfs mft`](mft.md)) gelir.

## İnceleme stratejisi { #investigation-strategy }

1. Özeti okuyun: kaydedilmemiş metni olan sekmeler ve her birinin metninin başı kullanıcıya göre listelenir.
2. `Unsaved` ve `Modified` sekmelerinin `Text` değerini, ardından Not Defteri'nin son kapanışından bu yana kaldırılanlar için `DeletedText` değerini okuyun.
3. `FilePath` değerini kullanıcının Not Defteri'nde açık tuttuğu dosyaların listesi olarak kullanın ve [Jump Lists](jump-lists.md), [LNK Kısayolları](lnk.md), [RecentDocs](recentdocs.md) ve `$MFT` ile karşılaştırın. `FileModified` değerini dosyanın kendi zamanlarıyla karşılaştırın.
4. Yakın zamanda kapatılmış bir sekme için eski WindowState kopyasına ve `MissingTabFiles` değerine, silinmiş `TabState` dosyaları ve Not Defteri'nin dosyaları yazdığı zamanlar için de `$MFT` ve USN Günlüğü'ne bakın.

## Test edilen sürümler { #tested-versions }

Testler, Not Defteri 11.2609'un bir laboratuvar sanal makinesinde Windows 11 (derleme 26300) üzerinde yazdığı dosyaları kullanır: her kodlamada, CRLF ve LF satır sonlarıyla, kaydedilmiş ve kaydedilmeden değiştirilmiş dosya sekmeleri; Backspace ve Delete düzenlemeleri ile Japonca bir satır içeren adsız bir sekme; kaydedilmeden kapatılmış bir sekme; bir Markdown sekmesi ve ikinci bir pencere. Dosyalar Not Defteri çalışırken ve kapandıktan sonra kopyalanmıştır. Herkese açık test dosyaları Not Defteri 11.2504'ü (ogmini'nin Notepad-State-Library'si), sağdan sola Arapça metin içeren 2024 sürümlerini ve Markdown içeren 26200 derlemesini (AbdulRhman Alfaifi'nin notepad_parser'ı) kapsar. Yapay ve hasarlı dosyalar geri kalanını kapsar. Bağımsız bir Python okuyucusu ve notepad_parser aynı değerleri verir. Bkz. [Ayrıştırıcı Doğrulaması](../resources/validation.md#notepad-tabs).

## Daha fazla ayrıntı { #further-details }

- [ogmini'nin Notepad-State-Library'si](https://github.com/ogmini/Notepad-State-Library) ve [Windows Notepad üzerine blog yazıları](https://ogmini.github.io/tags.html#Windows-Notepad)
- [AbdulRhman Alfaifi: Exploring Windows Artifacts: Notepad Files](https://u0041.co/posts/articals/exploring-windows-artifacts-notepad-files/) ve [notepad_parser](https://github.com/AbdulRhmanAlfaifi/notepad_parser)
- [Jump Lists](jump-lists.md) ve [LNK Kısayolları](lnk.md): kullanıcının açtığı dosyaların diğer izleri
- [$MFT](mft.md): sekme dosyalarının kendi zamanları ve silinmiş sekme dosyaları
