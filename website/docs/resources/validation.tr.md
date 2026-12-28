# Ayrıştırıcı Doğrulaması { #parser-validation }

Juntei'nin sürdürülen ayrıştırıcı crate'leri herkese açık kanıtlara ve bağımsız uygulamalara karşı test
edilir. Bu karşılaştırmalar gerilemeleri ve yorumlama farklarını tespit etmeye yardımcı olur; hiçbir
ayrıştırıcıyı yanılmaz kılmaz. Kaynak kanıtı koruyun, her kaydın sorun veya hasar alanlarını inceleyin
ve önemli sonuçları başka bir artefakt veya uygulamayla doğrulayın.

Aşağıdaki ifadeler, daha önce Juntei'nin ana README dosyasında tutulan doğrulama bilgilerini korur.
Güncel test verileri (fixture) ve uygulama ayrıntıları için bağlantı verilen ayrıştırıcı depolarını
izleyin.

## Amcache { #amcache }

Juntei, Security Ronin'in
[amcache-forensic](https://github.com/SecurityRonin/amcache-forensic) projesinin Apache-2.0 lisanslı
bir çatalı olan [ys-amcache-parser](https://github.com/Yamato-Security/ys-amcache-parser) kullanır.
Onun [çıktı belgeleri](https://github.com/Yamato-Security/ys-amcache-parser/blob/main/docs/output.md)
her yürütülebilir dosya, aygıt, bulgu ve özet alanını tanımlar.

## BITS işleri { #bits-jobs }

`parse-ese bits`, `qmgr.db` dosyasını
[ys-srum-parser](https://github.com/Yamato-Security/ys-srum-parser) kütüphanesinin ESE okuyucusuyla okur; iş ve dosya
kayıtlarını ise kendisi çözümler, çünkü Microsoft bu kayıtları belgelemez. Herkese açık bir kuyruk
bulunmadığından testler, bir laboratuvar bilgisayarında bu amaçla oluşturulmuş 16 iş içeren ve hassas verileri
temizlenmiş gerçek bir Windows 11 kuyruğu (derleme 26300) kullanır. Bu işler için 568 değer, BITS kopyalanan
kuyruğu yükledikten hemen sonra Windows'un bildirdikleriyle (`Get-BitsTransfer -AllUsers` ve
`bitsadmin /info /verbose`) eşleşti: adlar, açıklamalar, türler, durumlar, öncelikler, bütünlük düzeyleriyle
birlikte sahipler, bildirim komut satırları ve bayrakları, işin üç zamanı, proxy'ler, ACL bayrakları, hatalar,
yeniden deneme ayarları, aktarım ilkeleri, HTTP yöntemleri, yanıt dosyaları ve her dosyanın URL'si, yerel yolu,
boyutu ve aktarılan bayt sayısı. Satırları Fox-IT'nin `dissect.esedb` kitaplığıyla okuyan bağımsız bir Python
çözümlemesi, oyulmuş kayıtlar dahil aynı 58 kaydı 2.552 değerin tamamıyla birlikte verdi. Mandiant'ın
[BitsParser](https://github.com/fireeye/BitsParser) aracı, düzeninin eriştiği yerlerde aynı adları,
açıklamaları, durumları, öncelikleri, sahipleri, bildirim komutlarını, oluşturma zamanlarını, yolları, URL'leri
ve boyutları okudu; karşıya yükleme işlerini ve karşıya yükleme dosyalarını, hata içeren bir işin zamanlarını da
okumaz ve onun `ModifiedTime` değeri, Windows'un bildirdiği değiştirilme zamanı değil, işte saklanan başka bir
zamandır.

Windows'un kendi ESE'siyle oluşturulmuş kirli bir kuyruk (onaylanmış değişiklikler, bir silme ve açık bir işlem),
günlüğü Windows'un `esentutl /r` komutunun kurtardığı gibi yeniden oynatılarak okunur: aynı 15 iş ve 18 dosya.
Günlüğündeki hassas veriler temizlenemediği için yayımlanmayan gerçek bir kirli kopya, Windows'un onu
kurtarmasıyla aynı satırları verdi. ANSSI'nin [bits_parser](https://github.com/ANSSI-FR/bits_parser) aracı
Windows Vista ile 8.1 arasındaki `qmgr0.dat` ve `qmgr1.dat` kuyruklarını okur; Juntei bunları henüz okumaz,
çünkü bir okuyucuyu aynı ölçütle doğrulamak için bunların herkese açık bir örneği bulunamadı.

## AD CS sertifika yetkilisi veritabanı { #ad-cs-certification-authority-database }

`parse-ese certlog`, CA veritabanını
[ys-srum-parser](https://github.com/Yamato-Security/ys-srum-parser) kütüphanesinin ESE okuyucusuyla okur ve
sertifikaların DER kodlamasını kendi okuyucusuyla çözer. Bağımsız bir okumayla karşılaştırıldı: satırlar
için `dissect.database` kütüphanesinin ESE okuyucusu, sertifikalar ve Microsoft uzantıları için Python'un
`cryptography` paketi ile `pyasn1`, adlar, kodlar ve kimlik notları için de belgelenmiş kurallar.
dissect.database testlerinde yer alan, bir Windows Server 2019 CA'sına ait herkese açık veritabanında 11
isteğin 528 alanının tamamı eşleşti. Windows 11'in kendi ESE'siyle aynı düzende yazılan sentetik bir
veritabanı, işlem günlükleriyle birlikte kirli bırakıldı: Juntei'nin bellekte yeniden oynatması,
`esentutl /r` ile kurtarılan kopyasıyla aynı 16 kaydı verdi ve 768 alanın tamamı bu kopyanın bağımsız
okumasıyla eşleşti (bunun için dissect.database, Windows 11 ESE'sinin LZ4 sıkıştırmasını `dissect.util`
kod çözücüsüyle okuyabilecek şekilde genişletildi). CA'nın sakladığı seri numaraları, karmalar ve geçerlilik süreleri iki
veritabanında da sertifikalarla eşleşti.

## CryptnetUrlCache { #cryptneturlcache }

`parse-file cryptnet-url-cache` dosyaları kendisi okur ve Microsoft'un `wincrypt.h` içinde belgelediği
yapıları izler. Herkese açık hiçbir koleksiyonda bu dosyalar bulunmadığından testler sentetik önbellekler
kullanır. AbdulRhman Alfaifi'nin [CryptnetURLCacheParser](https://github.com/AbdulRhmanAlfaifi/CryptnetURLCacheParser)
aracı, okuyabildiği her girdiden aynı URL'yi, son eşitleme zamanını, Last-Modified zamanını, içerik
boyutunu, ETag değerini ve Content MD5 karmasını okur. Düzen ayrıca herkese açık olmayan gerçek
önbelleklerle de karşılaştırılmıştır.

## DPAPI { #dpapi }

`parse-dpapi` dosyaları okur ve kriptografik işlemleri kendisi yapar: karmalar ve şifreleme algoritmaları için
RustCrypto'nun crate'lerini, etki alanı yedekleme anahtarlarının RSA adımı için `num-bigint` kullanır (`rsa`
crate'i, hâlâ açık olan zamanlama güvenlik bildirimi RUSTSEC-2023-0071 nedeniyle kullanılmadı). Her sır,
Fortra'nın impacket 0.13.1 sürümüyle karşılaştırıldı: ana anahtarlar, CREDHIST, kimlik bilgileri, kasalar ve
Wi-Fi anahtarları için `dpapi` modülü, `SYSTEM` ve `SECURITY` kovanlarındaki `DPAPI_SYSTEM` için
`secretsdump`; uygulamaya bağlı tarayıcı adımları (AES-GCM ve ChaCha20-Poly1305) ise ayrıca pycryptodome ile
yapıldı. Karşılaştırmada impacket yalnızca çalıştırıldı; Juntei'de impacket'e ait hiçbir kod yoktur.

| Test dosyaları | Anahtar malzemesi | Karşılaştırılan sırlar | Farklı |
|---|---|---:|---:|
| Sentetik toplama (`synthetic/C`) | Yerel parola, iki NT karması, kovanlardan alınan `DPAPI_SYSTEM` | 29 ve iki `DPAPI_SYSTEM` değeri | 0 |
| Sentetik etki alanı hesapları (`synthetic/C/Users`) | Etki alanı yedekleme anahtarı (`.pvk`) | 3 | 0 |
| Parola değişikliğinden sonra bir Windows 11 26H2 hesabı (`lab/after`) | CREDHIST zinciriyle birlikte yeni parola | 15 | 0 |
| Aynı hesabın değişiklikten önceki hali (`lab/before`) | Eski parola | 1 | 0 |

Sentetik sırlar, açıkta saklanan bir Wi-Fi anahtarı dışında toplamadaki sırların tamamıdır. Bunlar arasında
Windows Vista tarzı HMAC-SHA-1 ve 3DES ana anahtarı, yalnızca CREDHIST üzerinden açılan anahtarlar, etki alanı
hesaplarının iki NT karması biçimi ve geçerli ile eski `DPAPI_SYSTEM` altındaki makine ve SYSTEM kullanıcı
anahtarları bulunur. Laboratuvar bilgisayarında, bilgisayarın kendi `SYSTEM` ve `SECURITY` kovanları ve makine
anahtarlarıyla yapılan bir çalıştırma şunları da açtı: Windows'un hesap için sakladığı bir zamanlanmış görev
kimlik bilgisi, makine anahtarıyla korunan bir Wi-Fi anahtarı ve uygulamaya bağlı tarayıcı anahtarları. Bu
anahtarlarda iki DPAPI katmanını Windows (SYSTEM olarak ve hesap olarak) test için hazırlanmış içeriklerin
etrafına yazdı (1, 2 ve 3 bayrakları ve düz bir anahtar): impacket aynı 24 sırrı verdi. Bu dosyalar
bilgisayarın anahtarlarını içerdiğinden yayımlanmaz. Juntei'nin testleri ayrıca `--reveal` olmadan hiçbir
sırrın CSV, JSON veya JSONL çıktısına, özete, günlüğe veya birleşik zaman çizelgesine ulaşmadığını ve hasarlı
ya da kısa kesilmiş dosyaların çalışmayı durdurmadan bildirildiğini denetler. Ayrıntılar ve sağlama toplamları
`test_files/dpapi/README.md` içindedir.

## Ana Dosya Tablosu { #master-file-table }

[ys-ntfs-parser](https://github.com/Yamato-Security/ys-ntfs-parser) içindeki mft crate'i, Omer
Ben-Amram'ın [mft](https://github.com/omerbenamram/mft) crate'inin sürdürülen bir çatalıdır. Sekiz
`$MFT` dosyasında (crate'in örneği, NIST hacking vakası ve altı DFIR Artifact Museum dosyası)
1.048.733 CSV satırı ve sütunu bir referans ayrıştırıcıyla sırasıyla eşleşti. Karşılaştırmalar
varsayılan çıktıyı, `--all-times`, `--short-names` ve `--cutoff` seçeneklerini kapsadı; zaman damgası
gösterimi kasıtlı farktı.

## NTFS işlem günlüğü ($LogFile) { #ntfs-transaction-log-logfile }

[ys-ntfs-parser](https://github.com/Yamato-Security/ys-ntfs-parser) içindeki logfile crate'i,
[Sootmark ntfslog](https://github.com/Sootmark/ntfslog) temel alınarak sürdürülmektedir. Doğrulaması
altı eksiksiz DFIR Artifact Museum günlüğünü, herkese açık 1.1 ve 2.0 sürüm test verilerini, kodu
çözülmüş redo/undo meta verilerini ve bağımsız olarak ayrıştırılmış NTFS verilerine karşı
karşılaştırılan günlük yazmalarını kapsar. Ayrıntılı kapsam ve bilinen farklar için ayrıştırıcı
deposuna bakın.

Juntei, herkese açık go-ntfs test biriminde (2.129 kayıt) her CSV alanını JSON ve JSONL ile
karşılaştıran, ayrı redo/undo verilerini ve ham yük uzunluklarını doğrulayan, hasarlı günlükleri test
eden, kanıtların üzerine yazmayı reddeden ve güncel MFT yollarının yeniden kullanılmış kayıt
numaralarını izlemesini önleyen CLI testleri ekler. Gerileme senaryoları, etkilenen MFT kayıtlarını
üzerinden yazdıkları açık öznitelikten ayırır, düz dizin girdisi/veri özniteliği meta verilerini
denetler ve birimler arası MFT eşleştirmesini önler. Çok birimli `auto-parse` testleri, ayrı CSV
dosyalarını ve köken bilgisi içeren tek bir JSONL dosyasını kapsar.

Komut ayrıca özel olarak toplanmış altı Windows günlüğünde denetlendi: dışa aktarılan 708.465 CSV
kaydının tümü JSONL ile alan alan eşleşti ve ana bilgisayar başına `auto-parse` dışa aktarımları aynı
kayıt sayılarını korudu. Kaynak kanıtlar depoyla birlikte dağıtılmaz. Bu denetimler, günlüğe
kaydedilen her işlemin tamamlanmış bir kullanıcı eylemini temsil ettiğini değil, çıktı tutarlılığını
doğrular.

## PowerShell transkriptleri { #powershell-transcripts }

`parse-file powershell-transcript` dosyaları kendisi okur. plaso'nun İngilizce ve Almanca Windows PowerShell 5.1 transkriptleri, plaso'nun testlerinin beklediği üst bilgi değerlerini, komutları ve çıktıyı verir. PowerShell 7.6.6'nın yazdığı transkriptler (çağrı üst bilgili etkileşimli bir oturum, bir `-Command` çalıştırması, eklenmiş bir oturumla birlikte minimal bir üst bilgi, sonlandırılmış bir oturum ve ilkeyle transkript oluşturma) oturum oturum okunur.

## Unix kabuğu ve REPL geçmişleri { #unix-shell-and-repl-histories }

`parse-file shell-history` dosyaları, onları yazan ve okuyan her programın kodunu izleyerek kendisi okur: bash 5.3, zsh, fish, ksh93, CPython 3.14, libedit ile Node.js 22 ve 24. plaso'nun bash, zsh ve fish örnekleri, plaso'nun testlerinin beklediği girdileri ve zamanları verir. bash, zsh, fish, ksh93, Python, libedit ve Node.js testler için geçmiş dosyaları yazdı; her program kendi dosyasını geri okudu ve Juntei ile aynı komutları ve zamanları elde etti: `history -r` (bash, `HISTTIMEFORMAT` ile), `fc -R` (zsh), `history` (fish), `hist -l` (ksh93), `read_history_file` (Python'un yeni REPL'i), `read_history()` (libedit) ve `setupHistory()` (Node.js 24). Her test dosyasını ayrıca Python ile okumak, CSV'de de JSON'da da aynı satırları verir.

## Prefetch { #prefetch }

[ys-prefetch-parser](https://github.com/Yamato-Security/ys-prefetch-parser), ForensicRS'in
[frnsc-prefetch](https://github.com/ForensicRS/frnsc-prefetch) projesinin sürdürülen bir çatalıdır.
Kodu çözülmüş çıktısı, libyal'ın bağımsız Prefetch uygulaması olan
[libscca](https://github.com/libyal/libscca) ile karşılaştırıldı.

## Program Uyumluluk Yardımcısı günlükleri { #program-compatibility-assistant-logs }

`parse-file pca` dosyaları kendisi okur. DFIRArtifactMuseum'daki Windows 11 22H2 dosyalarında Andrew Rathbun'ın
[PCAParser](https://github.com/AndrewRathbun/PCAParser) aracının 231 satırının tümü alan alan aynıdır; plaso'nun
test dosyaları da plaso'nun PCA ayrıştırıcılarının beklediği değerleri verir.

## .NET CLR kullanım günlükleri { #net-clr-usage-logs }

`parse-file clr-usage-logs` günlükleri kendisi okur. Karşılaştırma için Python'da yazılan ve Juntei ile
hiçbir kodu paylaşmayan bağımsız bir okuma (değerler için Python'un `csv` modülü, çalışma zamanının üç
satır biçimi için düzenli ifadeler), test kümesindeki 31 günlüğün tamamında, CSV, JSON ve JSONL
çıktısında aynı şekilde, her sütunda aynı değeri bulur ve tam olarak Juntei'nin sorun bildirdiği
günlükler için sorun bildirir. Günlüklerin 19'u, `clr.dll` 4.8.10011.0 dosyasının bir Windows 11 sürüm
26H2 (ARM64) laboratuvar sanal makinesinde test programları ve Windows PowerShell için yazdığı
günlüklerdir; programlar bir kullanıcı, SYSTEM, LocalService ve NetworkService olarak x64, x86 ve ARM64
çalışma zamanlarında çalıştırıldı. Kalan 12'si sentetik günlüklerdir: boş, NUL ile doldurulmuş,
kesilmiş, dolgulu, UTF-16 ve bayt sırası işaretli UTF-8 dosyalar, LF satır sonları, UTF-8 olmayan
baytlar, 60.000 karakterlik bir satır, hatalı biçimlendirilmiş satırlar, karışık mimariler ve
paketlenmiş bir uygulamanın klasörü. Sanal makinedeki çalıştırmalar, çalışma zamanının bir günlüğü ne
zaman yazdığını da ortaya koydu: yalnızca normal bir kapanmada, 24 saatte en fazla bir kez, dosyanın
yerine yenisini yazarak, hiçbir zaman 32 KiB'ı aşmadan ve bu yapıda yalnızca
`AllowPotentiallyInsecureAutoNgenBehaviors` ayarlıyken.

## USN Günlüğü { #usn-journal }

[ys-ntfs-parser](https://github.com/Yamato-Security/ys-ntfs-parser) içindeki usn crate'i,
[Sootmark usn](https://github.com/Sootmark/usn) projesinin sürdürülen bir çatalıdır. Altı gerçek
günlükte Juntei'nin zamanı dikkate alan üst dizin yolları, bağımsız bir ayrıştırıcının yol çözümlediği her
yerde onunla eşleşti. Juntei ayrıca karşılaştırmanın çözümlenmemiş bıraktığı 4.321 kaydı da çözümledi.
Oyma bileşeni, 880 MB `$MFT` verisine karşı test edildiğinde hiçbir sahte kayıt üretmedi.

## Dizin İndeksleri ($I30) { #directory-indexes-i30 }

[ys-ntfs-parser](https://github.com/Yamato-Security/ys-ntfs-parser) mft crate'inin `i30` modülü INDX
kayıtlarını ve slack alanlarını okur. ntfs-3g ile oluşturulmuş bir birimin iki `$I30` akışında
(Juntei'nin `test_files/i30/` dizini) ve Windows tarafından yazılmış herkese açık üç `$I30` örneğinde,
kullanımdaki ve slack'teki girdileri Maxim Suhanov'un [dfir_ntfs](https://github.com/msuhanov/dfir_ntfs)
aracının girdileriyle aynı adlar ve zamanlarla eşleşti. dfir_ntfs'in 32 biti aşan bir üst dizin
başvurusu raporladığı yerlerde (üst dizin başvurusunun üzerine yazılmış baytlar), Juntei üst dizini
boş bırakır.

## Önyükleme Sektörü ($Boot) { #boot-sector-boot }

[ys-ntfs-parser](https://github.com/Yamato-Security/ys-ntfs-parser) içindeki boot crate'i Yamato
Security'nin kendi geliştirmesidir. DFIR Artifact Museum'un herkese açık beş `$Boot` dosyasında
(Windows 10, 11 ve Server 2012 R2) her alan bir referans ayrıştırıcıyla eşleşti. 512, 1.024 ve
4.096 baytlık sektörlere ve 4 KiB ile 64 KiB arası kümelere sahip `mkntfs` ile oluşturulmuş
birimlerde; boyutlar, `$MFT` ve `$MFTMirr` kümeleri ve seri numaraları The Sleuth Kit'in `fsstat`
aracıyla eşleşti. Museum'un Windows 11 `$Boot` dosyası, aynı ana bilgisayarın LNK dosyasının
kaydettiği birim seri numarasına sahiptir ve beş dosyanın önyükleme kodu aynıdır.

## Güvenlik Tanımlayıcıları ($Secure:$SDS) { #security-descriptors-securesds }

[ys-ntfs-parser](https://github.com/Yamato-Security/ys-ntfs-parser) içindeki secure crate'i Yamato
Security'nin kendi geliştirmesidir. Museum'un beş `$SDS` akışında (7.808 tanımlayıcı, 60.781 ACE)
güvenlik kimlikleri, karmalar, ofsetler, sahipler, gruplar, denetim bayrakları ve ACE sayıları bir
referans ayrıştırıcıyla eşleşti; her ACE'nin türü, bayrakları, maskesi, SID'i ve nesne türleri de
`dissect.ntfs` ile eşleşti. Kaydedilen her karma kendi tanımlayıcısına aittir, her ayna kopya kendi
girdisiyle eşleşir ve 3.384 geri çağırma (callback) ACE'sinin koşulları dahil her tanımlayıcının
SDDL'si vardır.

## SRUM { #srum }

[ys-srum-parser](https://github.com/Yamato-Security/ys-srum-parser), Sootmark'ın
[ese](https://github.com/Sootmark/ese) ve [srum](https://github.com/Sootmark/srum) crate'lerine
dayanır. 11 gerçek veritabanında, çıktıya yazılan 45.255 girdideki her sütun, `dissect.esedb`
tarafından sunulan değerlerin bağımsız bir kod çözümüyle eşleşti.

## Kullanıcı Erişim Günlüğü { #user-access-logging }

`parse-ese ual`, UAL veritabanlarını aynı ESE okuyucusuyla okur. 16 gerçek veritabanında (308 satır,
bunların 145'i istemci satırı), her değer `dissect.esedb` tarafından sunulan değerlerin bağımsız bir kod
çözümüyle eşleşti. Her istemci satırında, sayı bulunan günler `InsertDate` değerinin UTC gününden
`LastAccess` değerinin UTC gününe kadar uzandı ve toplamları `TotalAccesses` değerine eşit oldu.

## Active Directory hesapları { #active-directory-accounts }

`parse-ese ntds`, `ntds.dit` dosyasını `gpo-analysis` ile aynı ESE okuyucusuyla ve aynı işlem günlüğü yeniden
oynatmasıyla okur. Her güvenlik sorumlusunun dışa aktarılan her sütunu (`SourceFile` ve `Problems` dışındaki
tümü) bağımsız bir okumayla karşılaştırıldı: nesneler ve öznitelikleri için Fox-IT'in dissect.database 1.1
sürümü, `link_table` satırları için ise dissect'in ESE okuyucusu kullanıldı; impacket'in ESE okuyucusu (0.13.1)
bu satırları satır satır aynı okudu. Karşılaştırma betiği grup üyeliği meta verilerini, silme işlemlerinin
çoğaltma meta verilerini, LargeInteger zamanlarını ve hesap ile grup bayraklarını Microsoft'un belirtimlerine
dayanarak kendisi çözdü.

| Veritabanı | Güvenlik sorumluları | Karşılaştırılan değerler | Farklı |
|---|---:|---:|---:|
| DFIR Artifact Museum etki alanı denetleyicisi, olduğu haliyle (`--no-log-replay`) | 97 | 4.365 | 0 |
| Aynısı, günlükler yeniden oynatılmış olarak (dissect, `ese-recover` aracının yazdığı kopyayı okuyor) | 97 | 4.365 | 0 |
| GOAD etki alanı denetleyicisi (dissect.database testleri) | 183 | 8.235 | 0 |
| dissect.database'in `fve` örneği | 93 | 4.185 | 0 |
| dissect.database'in `large` örneği | 41.346 | 1.860.570 | 0 |

İki ESE okuyucusu `link_table` tablosunun her satırında uyuştu (84, 137, 90 ve 29.063 satır). GOAD veritabanında
kaldırılmış bir grup üyeliği vardır: değerin meta verileri kaldırma zamanını `link_deltime` ile aynı saniyeye
tarihler. Örneklerin hiçbirinde kısıtlı veya kaynak tabanlı yetki devri, grup yönetilen hizmet hesabı, son kullanma
tarihi olan bir hesap ya da devre dışı bırakılmış bir üyelik bulunmadığından birim testleri bunları sentetik
değerlerle kapsar. Testler ayrıca gizli bir özniteliğin hiçbir değerinin (parola karmaları, ek kimlik bilgileri,
güven ve LSA sırlarının değerleri, PEK) hiçbir çıktı biçimine ulaşmadığını denetler. AD LDS veritabanı bildirilir,
ancak okunmaz; kesik ve hasarlı kopyalar okunabilen kısımlarını korur. Ayrıntılar ve sağlama toplamları
`test_files/ntds/README.md` dosyasındadır.

## Web tarayıcıları { #web-browsers }

[ys-browser-parser](https://github.com/Yamato-Security/ys-browser-parser), Sootmark'ın browser, sqlite
ve plist crate'lerinin sürdürülen bir çatalıdır; başka bir Rust kütüphanesiyle ve aynı veritabanları
üzerinde Plaso, Velociraptor (SQLiteHunter) ve Hindsight ile karşılaştırıldıktan sonra seçilmiştir.
`parse-sqlite browser`, 38 herkese açık veritabanında, her veritabanının `-wal` dosyasıyla birlikte
bir kopyasını okuyan `sqlite3` kütüphanesiyle karşılaştırıldı: Plaso'nun test dosyaları (Chrome 8 ile
68 arası, Firefox 2 ile 118 arası), Chromium 150 ve Firefox 140 ile oluşturulan profiller ve
ys-browser-parser'ın form geçmişi test veritabanları. 293 ziyaretin, 21 indirmenin, 692 çerezin ve 41
form girdisinin tamamı eşleşti. Silinmiş girdiler yalnızca girdilerin silindiği yerlerde kurtarıldı:
Firefox 140 geçmişinden silinen iki sayfa ve iki ziyaret, zamanları, URL'leri ve başlıklarıyla birlikte,
ve test veritabanlarının silinmiş form girdileri.

## Windows Zaman Çizelgesi { #windows-timeline }

`parse-sqlite activities-cache`, `ActivitiesCache.db` dosyasını
[ys-browser-parser](https://github.com/Yamato-Security/ys-browser-parser) kütüphanesinin SQLite
okuyucusuyla okur ve `-wal` dosyasını uygular. DFIR Artifact Museum'un herkese açık üç veritabanında
(ikisi Windows 10'a, biri tabloları tamamen `-wal` dosyasında bulunan Windows 11'e ait) ve sentetik
veritabanlarında karşılaştırıldı:

- her veritabanının `-wal` dosyasıyla birlikte bir kopyasını okuyan Python `sqlite3` kütüphanesiyle,
  alanların kodu ayrıca çözülerek: 84 etkinliğin 2.637 değerinin tamamı ve sentetik kayıtların 285
  değerinin tamamı eşleşti;
- `dissect.database` kütüphanesinin kendi SQLite ve WAL okuyucusuyla: karşılaştırılan 1.255 değerin
  tamamı eşleşti;
- Plaso'nun `windows_timeline` ayrıştırıcısıyla: kullanımdaki uygulamalara ait 33 olayının başlangıç
  zamanları, uygulamaları ve süreleri, diğer 44 olayının ise başlangıç zamanları, görünen adları ve
  açıklamaları aynıdır (base64 yükleri Plaso'nun sorgusunu durduran ayar etkinlikleri çıkarılmış
  kopyalardan okunmuştur).

Müze veritabanlarının `-wal` dosyalarındaki işlenmiş (committed) her durum (57 ve 146 işleme) ayrıca
`sqlite3` ile okundu: bunlarda hiçbir etkinlik silinmemiştir ve Juntei de hiçbir satır kurtarmaz.
Günlüklerin tuttuğu eski satır sürümleri, tabloda hâlâ bulunan etkinliklerin önceki durumlarıdır.
Sentetik veritabanında Juntei'nin kurtardığı iki satır, silinmiş etkinlik ve karşıya yüklenmiş
işlemdir.

## Yetenek Erişim Yöneticisi { #capability-access-manager }

`parse-sqlite capability-access`, `CapabilityAccessManager.db` ve
`CapabilityConsentStorage.db` dosyalarını
[ys-browser-parser](https://github.com/Yamato-Security/ys-browser-parser) kütüphanesinin SQLite
okuyucusuyla okur ve `-wal` dosyalarını uygular. Depoya eklenmesine izin veren bir lisansla
yayımlanmış herkese açık bir veritabanı bulunamadığından, satırların anlamı Windows 11 çalıştıran bir
laboratuvar sanal makinesinde (derleme 26300) denetlendi: betikler zamanları günlüğe yazarken konum,
PowerShell ve bir test programı tarafından hem bir kullanıcı hem de SYSTEM olarak kullanıldı. Her
kullanım bittiğinde tek bir satır aldı ve başlangıç ile bitiş zamanları günlüğe yazılanlardan en fazla
0,05 saniye farklıydı. `FileID` dizeleri `0000` ve ardından program dosyalarının SHA-1 değerinden oluşur
(`sha1sum` ile denetlendi); 14 ayar, kayıt defterindeki `ConsentStore` anahtarlarının `Value`
değerleriyle eşleşir (1 `Allow`, 2 `Deny`, 3 `Prompt`).

- Her veritabanının `-wal` dosyasıyla birlikte bir kopyasını okuyan Python `sqlite3` kütüphanesi;
  arama tablolarındaki değerler, zamanlar, SHA-1 ve ayar adları ayrıca çözüldü: test veritabanlarındaki
  44 mevcut kaydın 434 değerinin tamamı eşleşti; sanal makinenin kendi veritabanlarından test sırasında
  alınan dört kopyanın (her biri en fazla 89 kayıt) her değeri de eşleşti.
- Her `-wal` dosyasının işlenmiş (committed) her durumu `sqlite3` ile okundu: Juntei'nin `-wal`
  çerçevelerinden kurtardığı silinmiş satırlar daha önceki bir durumda bulunur, son durumda bulunmaz;
  işlenmemiş satır ise hiçbir durumda bulunmaz.
- dissect.target'ın `cam` eklentisinin testi ve test veritabanı (yerel olarak kullanıldı, depoya
  eklenmedi): aynı Edge mikrofon kullanımı, Ses Kaydedici kullanımı ve kimlik satırı ile üç mevcut
  satırının 38 değerinin tamamı.

## Tanılama verileri { #diagnostic-data }

`parse-sqlite event-transcript`, `EventTranscript.db` dosyasını aynı SQLite okuyucusuyla okur. Plaso'nun
herkese açık veritabanında (Windows 10, 2.526 olay), Windows 11 çalıştıran bir laboratuvar sanal
makinesinin veritabanında (`-wal` dosyasıyla birlikte 22 olay) ve sentetik veritabanlarında
karşılaştırıldı:

- Plaso'nun testiyle: 2.526 olay ve ilk olayın adı, karması (hash), zamanı, anahtar sözcükleri, olayı
  günlüğe yazan ikili dosyaları, üreticisi, sağlayıcı grubu, yük boyutu, iKey değeri ve sürümü;
- her veritabanının `-wal` dosyasıyla birlikte bir kopyasını okuyan Python `sqlite3` kütüphanesiyle;
  zamanlar, arama tablolarındaki değerler, etiketler ve yükler ayrıca çözüldü: test veritabanlarındaki
  2.543 mevcut olayın 50.860 değerinin tamamı ve sanal makinenin 22 olayının 440 değerinin tamamı
  eşleşti;
- sentetik veritabanının `-wal` dosyasının işlenmiş her durumu `sqlite3` ile okundu: Juntei'nin bir
  `-wal` çerçevesinden kurtardığı silinmiş olay daha önceki bir durumda bulunur, son durumda bulunmaz;
  işlenmemiş olay ise hiçbir durumda bulunmaz.

Plaso'nun veritabanında her olayın `timestamp` değeri, yükündeki `time` değeridir. Laboratuvar sanal
makinesinde olay zamanları sistem saatinin 4 gün 10 saat gerisindeydi ve bu fark her olayda aynıydı;
bir `AppInteractivitySummary` yükündeki `AggregationStartTime` ise sistem saatini gösteriyordu.

## Windows bildirimleri { #windows-notifications }

`parse-sqlite notifications`, `wpndatabase.db` dosyasını
[ys-browser-parser](https://github.com/Yamato-Security/ys-browser-parser) kütüphanesinin SQLite
okuyucusuyla okur ve `-wal` dosyasını uygular. Plaso'nun herkese açık Windows 10 veritabanında ve testler
için hazırlanan veritabanlarında karşılaştırıldı: Windows 11 derleme 26300'ün bir laboratuvar sanal
makinesinde, PowerShell'den üç uygulama kimliği altında gönderilen uydurma toast bildirimleri için
sakladıklarını yeniden oluşturan iki veritabanı (biri tüm değişiklikleri hâlâ `-wal` dosyasındayken,
diğeri yoğunlaştırma, silmeler ve bir denetim noktasından sonra) ve her bildirim türünü, olağandışı
değerleri ve hasarlı yükleri içeren sentetik veritabanları.

- Juntei ile hiçbir kodu paylaşmayan bir Python betiği, her veritabanının bir kopyasını Python'un
  `sqlite3` kütüphanesiyle okudu, zamanları kendisi dönüştürdü ve yükleri ElementTree ile okudu: 122
  canlı kaydın 1.566 değerinin biri dışında tamamı eşleşti. Eşleşmeyen değer, sentetik bir yükün belge
  türü bildiriminin tanımladığı bir varlıktır (entity); ElementTree onu genişletir, Juntei ise yazıldığı
  gibi tutar. Laboratuvar sanal makinesinin kendi veritabanının, diğer uygulamaların gerçek bildirimlerini
  içeren dört kopyasında (yayımlanmamıştır) her birinde 263 ile 274 arasında kayıt ve 2.724'e kadar değer
  eşleşti.
- Her `-wal` dosyasının işlenmiş (committed) her durumu `sqlite3` ile okundu: Juntei'nin sorunsuz
  kurtardığı her silinmiş bildirim, önceki bir durumun aynı kimlik, tür, sıra, etiket, geliş zamanı ve
  yüke sahip bir satırıdır (iki yeniden oluşturmada 2'de 2 ve 34'te 33, sanal makineden alınan bir
  kopyada 79'da 77). Diğerleri bir satıra uyan ama geçerli bir zaman içermeyen yapılardır ve bunu
  `Problems` içinde belirtir.
- Plaso'nun kendi veritabanı için verdiği test değerleri (zamanlarıyla birlikte ilk işleyici ve ilk
  toast) aynıdır.
- Laboratuvar sanal makinesinde her toast bildiriminin geliş zamanı, betiğin bildirimi göndermeden hemen
  önce ve sonra kaydettiği zamanların arasına düştü; süre sonu betiğin ayarladığı zamandı (ayarlanmadıysa
  üç gün sonrası); önyükleme zamanı WMI'nin bildirdiği zamanla, bir işleyicinin oluşturulma zamanı da
  uygulamanın ilk toast bildirimiyle eşleşti.

## Internet Explorer ve eski Edge (WebCache) { #internet-explorer-and-legacy-edge-webcache }

`parse-ese webcache`, `WebCacheV01.dat` dosyasını
[ys-browser-parser](https://github.com/Yamato-Security/ys-browser-parser) ile okur. Plaso'nun herkese
açık iki WebCache veritabanında `dissect.database` kütüphanesinin ESE okuyucusuyla karşılaştırıldı: biri
Internet Explorer 11'e ait, diğeri ise eski Edge'in geçmişini, indirmelerini ve çerezlerini içeren, Windows
10'a ait kirli bir veritabanı. 4.156 satırın tamamı değer değer eşleşti: 44 kapsayıcı, 182 geçmiş girdisi,
6 indirme, 170 çerez ve 3.754 diğer girdi. Karşılaştırma, indirme kayıtlarının kodunu kendi başına çözdü.
Veritabanlarının silinmiş olarak işaretlediği kayıtlar her iki taraftan da çıkarıldı.

## Windows Search dizini { #windows-search-index }

`parse-ese windows-search`, `Windows.edb` dosyasını
[ys-srum-parser](https://github.com/Yamato-Security/ys-srum-parser) kütüphanesinin ESE okuyucusuyla okur.
Tümü kirli bırakılmış üç herkese açık dizinde libyal'ın `esedbexport` aracı ve Stroz Friedberg'in SIDR
aracıyla karşılaştırıldı: Plaso'nun Windows 7 dizini (`SystemIndex_0A`) ile DFIR Artifact Museum'un
Windows 10 ve Windows 11 dizinleri (`SystemIndex_PropertyStore`, ESE biçim revizyonları 110 ve 200). Her
yol, sahip, tür, bilgisayar adı, boyut ve zaman eşleşti: Windows 11 özellik deposunun 6.691 değeri
`esedbexport` ile, Windows 10 özellik deposunun 6.332 değeri SIDR ile ve Windows 7 dizeleri üç
kodlamasıyla `esedbexport` ile karşılaştırıldı. Windows 10 dizininin bir bölümü yalnızca dal
sayfalarının ulaşmadığı yaprak sayfalardadır; iki araç da bunları okur, Juntei de okur. Bir toplayıcı
sütunu tasarım gereği farklıdır: ESE, bir öğe tarandığında `Priority` değerini NULL olarak işaretler;
iki araç da bunu kayıtta kalan baytlardan yazdırır.

`parse-sqlite windows-search`, Windows 11 22H2 ve sonrasının SQLite dizinini
[ys-browser-parser](https://github.com/Yamato-Security/ys-browser-parser) kütüphanesinin SQLite
okuyucusuyla okur. DFIR Artifact Museum'un 22H2 çiftinde, `Windows-gather.db` dosyasını açmak için
toplayıcının dilsel karşılaştırma kuralının (collation) kaydedilmesini gerektiren Python'un `sqlite3`
modülüyle ve her değerin, meta veri satırının adlandırdığı varyant türüne göre bağımsız olarak kodunun
çözülmesiyle karşılaştırıldı. 572 öğenin tamamı, 20.646 özellik değerinin tamamı ve 572 toplayıcı
satırıyla birlikte eşleşti: 13.536 CSV değeri ve 25.954 JSON değeri. Yalnızca `Windows.db` dosyasını
okuyan Fox-IT'in dissect.target `search` eklentisi 3.736 yol, boyut, tür, özet ve zaman üzerinde
uyuştu (kayan noktalı dönüşümünün kaybettiği 2 mikrosaniye içinde). Bu eklentinin kendi SQLite
okuyucusu, iç B-ağacı hücrelerinde saklanan 227 değeri atlar; SQLite ve Juntei bunları okur. En yeni
satırları yalnızca önceden yazma günlüklerinde bulunan yapay bir çift, hiçbir dosya değiştirilmeden
SQLite'ın okuduğu gibi okundu.

## Outlook { #outlook }

`parse-file outlook`, PST, OST, `.msg` ve `.oft` dosyalarını
[ys-outlook-parser](https://github.com/Yamato-Security/ys-outlook-parser) ile okur. Bu ayrıştırıcının
PST ve OST okuyucusu Microsoft'un [outlook-pst-rs](https://github.com/microsoft/outlook-pst-rs)
projesinin bir çatalıdır; `.msg` okuyucusu ise Microsoft'un açık belirtimlerine dayanarak yazılmıştır.

- **PST ve OST**: Herkese açık 66 PST ve OST dosyası (Apache Tika, artemis, Aspose.Email örnekleri,
  DFIR Artifact Museum, Enron, GroupDocs örnekleri, java-libpst, libyal'ın test verileri,
  outlook-pst-rs ve pst-extractor) libpff ile özellik özellik karşılaştırıldı: her deponun, klasörün,
  iletinin, alıcının ve ekin her özelliği ve her ekin verisi. 324.175 veri noktası aynıydı ve hiçbiri
  açıklaması olmadan farklı değildi. Geri kalanlar şunlardır: yalnızca ys-outlook-parser'ın
  okuyabildikleri (libpff'in başarısız olduğu iletilere, alıcılara ve eklere ve onun açamadığı bir
  depoya ait 15.846 veri noktası; gizli öğelere ait 8.223 veri noktası), satırları yok olduklarını
  söylediği halde libpff'in boş veya sıfır olarak verdiği alıcı hücreleri (49.077), MAPI'nin yaptığı
  gibi hesaplanan klasör giriş kimlikleri ve türleri (2.004) ve libpff'in ham verileri olarak verdiği
  nesneler ve gömülü iletiler (480). Dosyalardan ikisini iki okuyucu da hiç okuyamaz.
- **`.msg` ve `.oft`**: 2.404 ileti, alıcı ve ek ile 41.002 özellik içeren herkese açık 214 dosya
  extract-msg ile karşılaştırıldı: 110.114 veri noktası aynıydı ve farklı olan 791 veri noktasının her
  birinin bir açıklaması var: 601'i extract-msg'nin zamanlarla ilgili hatalarıdır, 35'i onun yanlış kod
  sayfasıyla çözdüğü ANSI dosyalarından gelir, geri kalanlar ise onun dışarıda bıraktıkları veya
  ekledikleridir.
- **Hasarlı girdi**: 260.000'den fazla mutasyona uğratılmış `.msg` dosyası ve 160.000 mutasyona
  uğratılmış PST ile özel olarak hazırlanmış dosyalar çökme, takılma veya sınırsız bellek kullanımı
  olmadan okundu.

## LNK kısayolları { #lnk-shortcuts }

[ys-lnk-parser](https://github.com/Yamato-Security/ys-lnk-parser), Sootmark'ın
[shell](https://github.com/Sootmark/shell) crate'inin sürdürülen bir çatalıdır. Herkese açık 1.118
kısayol üzerinde karşılaştırıldı. Referans ayrıştırıcıyla paylaşılan 30 CSV sütununda 16 tekil değer
farklıydı: hasarlı, kesik, yer tutucu, MTP veya Denetim Masası öğeleri içeren 13 hedef yolu; bilinmeyen
veya kesik bloklar içeren iki ek veri bloğu listesi; ve referans ayrıştırıcının farklı baytlardan
okuduğu bir MFT başvurusu. Juntei, hasarlı yapıları sessizce normalleştirmek yerine raporlar.

## Jump Lists { #jump-lists }

[ys-jump-lists-parser](https://github.com/Yamato-Security/ys-jump-lists-parser), Sootmark'ın bileşik
dosya ve Jump List çalışmalarını kullanır; gömülü bağlantıların kodu `ys-lnk-parser` ile çözülür.
Herkese açık 77 Jump List'te, 100 ns'ye kadar zaman damgaları dahil paylaşılan 13.057 karşılaştırma
hücresinin tümü referans ayrıştırıcıyla eşleşti. Referansın reddettiği altı dosya (boş özel listeler,
eksik bir altbilgi veya Jump List olmayan bir dosya) Juntei tarafından ya kodu çözüldü ya da açıkça
raporlandı.

## Not Defteri sekmeleri { #notepad-tabs }

`parse-file notepad-tabs` dosyaları kendisi okur. Karşılaştırma için ogmini'nin ve AbdulRhman Alfaifi'nin biçim açıklamalarından yazılmış ve Juntei ile hiçbir kodu paylaşmayan bağımsız bir Python okuyucusu, laboratuvar, ogmini ve yapay test dosyalarının 63 kaydındaki 1.449 alanın tamamında ve laboratuvar oturumunun dört ek anlık görüntüsünde aynı değeri verir. Tek farklar, Juntei'nin okunabileni koruduğu, daha katı okuyucunun ise korumadığı hasarlı yapay dosyalardadır: kesik bir metin, kesik bir düzenleme parçasının okunabilen kısmı, sekme dosyası olmayan durum dosyalarının ve kesik bir pencere kopyasının kayıtları ve sekme listesi bütün olan tek pencere kopyasının (bu kopya CRC32 denetiminden geçemez) yerleştirdiği sekme. 9999 yılından sonraki bir dosya zamanı Juntei'de boştur ve bir sorun olarak bildirilir.

Alfaifi'nin kaynaktan derlenen [notepad_parser](https://github.com/AbdulRhmanAlfaifi/notepad_parser) 0.2.0 aracı 125 sekme dosyasını okur: oturumun sekiz noktasındaki laboratuvar dosyaları, ogmini'nin dosyaları, yapay dosyalar ve notepad_parser'ın kendi örnekleri; büyük olanlar Juntei'nin testlerine alınmamıştır. Karşılaştırılan 1.541 değerin tamamı Juntei'ninkilerle aynıdır: sekme türü, yol, boyut, dosya zamanı (notepad_parser'ın gösterdiği gibi saniyeye kadar), SHA-256, kodlama, satır sonları, düzenleme parçaları uygulanmış metin, parça sayısı ve durum dosyası olmayan sekmeler için seçim ve ayarlar.

Laboratuvar dosyaları, bir sanal makinede tuş vuruşlarıyla kullanılan Windows 11 üzerindeki Not Defteri 11.2609'dan alınmıştır. Her dosya sekmesinin saklanan zamanı, dosyanın son yazma zamanına 100 nanosaniyeye kadar eşittir: Not Defteri dosyayı açmadan önce ayarlanan zamana ya da Not Defteri'nin kendi kaydetmesinin bıraktığı zamana. Her sekmenin yeniden uygulanmış metni de yazılanla eşleşir.

## Geri Dönüşüm Kutusu { #recycle-bin }

`parse-file recycle-bin`, Juntei'nin kendi ayrıştırıcısıdır. [rifiuti2](https://github.com/abelcheung/rifiuti2)
projesinin herkese açık örneklerinde, rifiuti2'nin okuduğu her kaydın silinme zamanı (rifiuti2'nin gösterdiği gibi
saniyesine kadar), boyutu ve yolu aynıydı: Windows Vista ve Windows 10 `$I` dosyalarından oluşan üç klasörde 25 kayıt.
Juntei, rifiuti2'nin reddettiklerini de okur: her iki `$I` sürümünü karıştıran bir klasör, yolu olmayan bir `$I`
başlığı ve kesik kayıtlar; her birinin hasarı raporlanır. Plaso'nun test verilerindeki `$I` dosyaları, Plaso
testlerinin beklediği zamanları, boyutları ve yolları verir.

## RDP Bitmap Önbelleği { #rdp-bitmap-cache }

`parse-file rdp-cache`, Juntei'nin kendi ayrıştırıcısıdır. CODE BLUE 2026 CTF koleksiyonunun altı ana bilgisayarından
biri olan kofu'da, üç `Cache????.bin` dosyasındaki 1.911 karonun her biri, piksel piksel,
[bmc-tools](https://github.com/ANSSI-FR/bmc-tools) aracının oluşturduğu görüntünün aynısıdır. ApoorvCTF 2025'in
"Phantom Connection" görevindeki herkese açık `Cache0000.bin` dosyasının 1.980 karosu için de durum aynıdır; bunların
105'i 64 × 48 pikseldir. bmc-tools her karoyu 64 piksel genişliğinde okur, bu yüzden ekranın sağ kenarındaki daha dar
karolar çarpık çıkar; Juntei her karoyu kendi genişliğinde okur.

Karo içeren herkese açık bir `.bmc` önbelleği bulunamadı: yukarıdaki örnekler, Windows 10 ve sonrasındaki diğer
istemciler gibi, yalnızca boş bir `bcache24.bmc` içerir. Bu nedenle `.bmc` okuma, biçime uygun olarak oluşturulmuş
dosyalarla test edildi: dört renk derinliğinin hepsinde sıkıştırılmamış karolar, ardından daha önceki bir karonun sonu
gelen küçük karolar, hasarlı yuvalar ve MS-RDPBCGR 3.1.9'daki her komutu (order) kullanan, RLE ile sıkıştırılmış 3.000
rastgele 16 bitlik karo; bu karolarda hiçbir komut karonun ilk satırının sonunu aşmaz. Juntei ve bmc-tools 3.000
karonun hepsini aynı piksellere çözer. Bir komut ilk satırda başlayıp bu satırın ötesine geçtiğinde ikisi ayrışır:
Juntei, komutun tamamı boyunca ilk satırın kurallarını koruyan spesifikasyonu ve FreeRDP'nin kod çözücüsünü izler;
bmc-tools ise komutun ortasında kural değiştirir.

## Küçük resim önbellekleri { #thumbnail-caches }

`parse-file thumbcache`, Juntei'nin kendi ayrıştırıcısıdır. Karşılaştırma için Python ile yazılmış ve Juntei ile
hiçbir kodu paylaşmayan bağımsız bir okuma, her biçim sürümünden önbelleklerdeki 830 girdi ve indeks girdisinin
(18.234 alan) her alanında aynı değeri bulur. Bu önbellekler şunlardır: DFIR Artifact Museum'un Windows 10 ve
Windows 11 önbellekleri, [dissect.thumbcache](https://github.com/fox-it/dissect.thumbcache) aracının Windows Vista,
7, 8.1, 10 ve 11 test önbellekleri, dfirlabs'in [Greendale örneklerindeki](https://github.com/dfirlabs/greendale-specimens)
Windows 7 önbellekleri, Windows 11 sürüm 26H2'nin bir laboratuvar sanal makinesinde, testler için hazırlanan
görüntülerin küçük resimlerini oluşturmadan önce ve sonra yazdığı önbellekler ve Windows Vista'dan 11'e kadar
sentetik önbellekler. Windows'un yazdığı önbelleklerin her başlık ve veri sağlama toplamı uyar ve bunlardan hiçbir
girdi oyulmamıştır. Juntei'nin testleri müzenin Windows 11 önbelleklerini, laboratuvar sanal makinesindeki üç test
görüntüsünün girdilerini ve hasarlı dosyalarla birlikte sentetik önbellekleri içerir.

Ayrı bir program olarak çalıştırılan dissect.thumbcache, aynı 820 girdiyi aynı önbellek kimlikleri, tanımlayıcılar,
uzantılar ve görüntü SHA-256 değerleriyle okur; Windows 8 önbelleklerini (biçim sürümü 30) okumaz. Aynı indeks
girdilerini de okur; ancak Windows 8.1 indekslerinde her yuvayı 4 bayt geç okur: oradaki önbellek kimlikleri bayrak
baytları içerir ve kendi Windows 8.1 test indeksinden okuduğu 51 önbellek kimliğinin hiçbiri, yanındaki
önbelleklerde bulunan bir girdinin kimliği değildir. Juntei yuvaları, yuva sayısı ile dosya boyutunun yuvaları yerleştirdiği ve ofsetlerinin
aynı önbellek kimliklerine sahip girdileri gösterdiği yerden, yani 120. bayttan itibaren okur. Windows 8'in yazdığı
hiçbir önbellek bulunamadı; sentetik olanlar libwtcdb'nin açıklamasını izler.

Önbellek kimlikleri, Windows Search'ün tuttuğu kimliklerdir. Laboratuvar sanal makinesinde Windows'un küçük resim
API'si (`IThumbnailCache`) aracılığıyla döndürdüğü küçük resim kimlikleri ve dosyaların `System.ThumbnailCacheId`
değerleri, girdilerinin `CacheID` değerleriydi; sanal makinenin `Windows.db` dosyasındaki 13 öğe önbelleklerine
bağlanır. Müzenin Windows 11 ve Windows 10 dizinleri sırasıyla 7 ve 8 öğeyi (ikincisi temiz ve kirli kopyalarında
aynı şekilde), Greendale Windows 7 dizini ise 5 öğeyi bağlar; bu bağlantılar
[Küçük resmi dosyasına bağlama](../artifacts/thumbcache.md#link-a-thumbnail-to-its-file) bölümünde anlatıldığı gibi
kurulur.

## ShimCache { #shimcache }

[ys-shimcache-parser](https://github.com/Yamato-Security/ys-shimcache-parser), kayıt defteri kovanı
ve işlem günlüğü desteğiyle Security Ronin'in
[shimcache-forensic](https://github.com/SecurityRonin/shimcache-forensic) projesinin sürdürülen bir
çatalıdır. Herkese açık 20 `SYSTEM` kovanında (24 denetim kümesi ve 7.290 girdi) ve 17 bağımsız
AppCompatCache değerinde, her girdi referans ayrıştırıcının ürettiği yol, zaman, yürütme bayrağı,
bayraklar ve konumla eşleşti.

## Microsoft Defender karantinası { #microsoft-defender-quarantine }

[ys-defender-history-parser](https://github.com/Yamato-Security/ys-defender-history-parser),
Sootmark'ın [defender](https://github.com/Sootmark/defender) crate'inin sürdürülen bir çatalıdır.
Ayrıştırıcının test araçları tarafından Defender biçiminde yazılan bir karantina klasörünün kodu,
bağımsız `dissect.target` karantina okuyucusu tarafından tutarlı biçimde çözülür.

## Microsoft Defender koruma günlükleri { #microsoft-defender-protection-logs }

`parse-file defender-logs`, günlükleri aynı ayrıştırıcının `read_mplog` işleviyle okur.
DFIRArtifactMuseum'un herkese açık üç koruma günlüğünde ayrıştırıcı, Intrinsec'in
[mplog_parser](https://github.com/Intrinsec/mplog_parser) aracının okuduğu her satırı ve onun kaçırdığı
girdileri okur. Juntei'nin testleri, günlüklerin kendi metnindeki her türden girdiyi sayar ve
ayrıştırıcının okuduğu her değerin bir sütunda veya `Details` içinde olduğunu kontrol eder.

## Uzaktan erişim aracı günlükleri { #remote-access-tool-logs }

`parse-file remote-access`, araçların metin günlüklerini kendisi okur. DLEAPP'in laboratuvar
verilerinden Windows 11'de AnyDesk 9.8.3 ve Ubuntu'da AnyDesk 8.1.0, DLEAPP'in beklediği her bağlantı
satırını, aktarım satırını ve izleme olayını aynı satırlarda ve aynı zamanlarla verdi; yalnızca iki
komut satırı, Juntei'nin kaldırdığı sondaki boşluk kadar farklıdır. plaso'nun test dosyalarındaki
TeamViewer 15.50.5 bağlantı listeleri plaso'nun değerlerini, günlüğü ise plaso'nun 1.013 girdisini
verdi; günlükteki oturum, `Start:` satırlarının ofsetiyle dönüştürüldüğünde gelen bağlantının başlangıcı
ve bitişiyle eşleşir. Testler ayrıca AnyDesk'in bağlantı listesini aynı istekler için izleme
günlükleriyle karşılaştırır. Yayımlanabilecek gerçek Atera veya ScreenConnect dosyası
bulunamadı: bunların testleri, Synacktiv, JPCERT/CC ve Trend Micro'nun yayımladığı satırlardan (Atera) ve
.NET'in ayar biçiminden (ScreenConnect) yazılmış dosyalar kullanır.

## Zamanlanmış görev dosyaları { #scheduled-task-files }

`parse-file scheduled-tasks`, XML'i Microsoft'un Task Scheduler şemasını izleyerek kendisi okur. Karşılaştırma için Python'un ElementTree modülüyle yazılmış bağımsız bir okuma, DFIR Artifact Museum'un Windows 10 ve Windows Server 2022 makinelerindeki 204 görev dosyasının tamamında aynı kayıt ayrıntılarını, ayarları, tetikleyicileri (her sınırın dayanağıyla birlikte), sorumlu ve eylem değerlerini, toplam 5.976 alanı bulur; CSV çıktısı da JSONL ile aynı değerleri içerir. Yapay test dosyaları her tetikleyici ve eylem türünü, her ayarı, iki bayt sırasında UTF-16'yı, UTF-8'i, dolguyu, bilinmeyen öğeleri ve hasarlı dosyaları kapsar; ElementTree hasarlı dosyaları reddettiği için testler, Juntei'nin bu dosyalardan neyi koruduğunu denetler.

Görev Zamanlayıcı 1.0 `.job` dosyaları, Microsoft'un [MS-TSCH](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-tsch/96446df7-7683-40e0-a713-b01933b93b18) belgesinin 2.4. bölümüne göre okunur; plaso'nun `winjob` ayrıştırıcısı ikinci referanstır. Karşılaştırma için yalnızca spesifikasyondan yola çıkılarak Python'un `struct` modülüyle yazılmış bağımsız bir okuma, sabit uzunluklu bölümün her alanını, son çalıştırma zamanını, dizeleri, kullanıcı verilerini ve ayrılmış verileri, her tetikleyici değerini (her tetikleyici türünün günleri, haftaları ve aylarıyla birlikte) ve iş imzasını okur. `SCHED_*` adlarını Microsoft'un Task Scheduler hata ve başarı sabitleri listesinden alır; bu liste Juntei'nin tablosundaki 43 adın aynısını içerir. Bu okuma, plaso'nun Windows 7 test dosyası `wintask.job` ve `.job` içerikli 17 yapay dosya üzerinde 3.181 alanın tamamında aynı değerleri bulur; CSV çıktısı da JSONL ile aynı değerleri içerir (792 hücre). `wintask.job` ayrıca plaso'nun testlerinin beklediği değerleri verir: 2013-08-24 12:42:00.112'deki son çalıştırma, 2013-07-12 15:42'den itibaren geçerli, bitiş tarihi olmayan günlük bir tetikleyici, program, parametreler ve yazar `Brian`. Yapay dosyalar Windows Vista, 7, 8, 8.1 ve 10'un ürün sürümlerini, her alanı ve tetikleyici türünü, durum kodlarını, iş imzasını, bilinmeyen sürümleri ve değerleri, dosyanın dışını gösteren ofsetleri, dosyadan uzun dizeleri, dosyadan büyük tetikleyici sayılarını, 300 tetikleyiciyi ve yarıda kesilmiş dosyaları kapsar. Bu dosyaların rastgele baytları değiştirilmiş, eklenmiş veya kesilmiş 3.000 kopyasında iki okuma, hâlâ bir görev içeren 2.952 kopyanın 280.413 alanının tamamında uyuşur ve Juntei her kopyayı yarıda kalmadan okur. Juntei, spesifikasyonun tetikleyici dizisinin boyutu dediği alanı, Windows'un yazdığı ve plaso'nun okuduğu gibi tetikleyici sayısı olarak okur. Uyumlu lisanslı başka herkese açık `.job` dosyası bulunamadı (DFIR Artifact Museum'da yalnızca görev XML'i vardır).

## Windows Güvenlik Duvarı günlükleri { #windows-firewall-logs }

`parse-file firewall` günlükleri her günlüğün `#Fields` başlığına göre kendisi okur. Karşılaştırma için Python ile yazılmış ve Juntei ile hiçbir kodu paylaşmayan bağımsız bir okuma, 16 test günlüğündeki 530 kaydın tamamında her alanda aynı değeri bulur (11.660 alan); bu, CSV, JSON ve JSONL çıktısının hepsi için geçerlidir ve her kayıttaki sorun sayısı da aynıdır. Günlükler şunlardır: Windows 11 sürüm 26H2'nin bir laboratuvar sanal makinesinde yazdığı üç günlük (bir `INFO-EVENTS-LOST` satırı içeren geçerli günlük ve farklı döndürmelerden kalan, biri NUL dolgulu iki `pfirewall.log.old` dosyası; tüm adresler değiştirilmiştir), plaso'nun 17 alanlı düzendeki herkese açık test günlüğü ve Windows Vista ile Windows 10 arasındaki düzeni, farklı alan sıralarını ve zaman biçimlerini, tekrarlanan ve eksik başlıkları ve hasarlı satırları içeren yapay günlükler. plaso'nun günlüğü, plaso'nun testlerinin beklediği 15 girdiyi ve testlerin bunlardan biri için denetlediği on değerin tamamını verir: zaman, her iki adres ve bağlantı noktası, boyut, TCP bayrakları ile sıra, onay ve pencere numaraları. Juntei'nin testleri ayrıca Windows 11 günlüklerinin her kaydını kendi satırının alanlarıyla karşılaştırır.

## Web sunucusu erişim günlükleri { #web-server-access-logs }

`parse-file web-access-logs`, günlükleri Apache httpd'nin mod_log_config modülünün, Nginx'in günlük modülünün ve Tomcat'in AccessLogValve bileşeninin belgelenmiş biçimlerini izleyerek kendisi okur. Test günlükleri şunlardır: plaso'nun Apache test günlüğü; DFIR Artifact Museum'dan bir Nginx günlüğü; Apache httpd 2.4.71, Nginx 1.30.6 ve Apache Tomcat 10.1.63'ün testler için aynı 29 istekle yazdığı, aralarında saldırıların ve her sunucunun yazdığı kaçış dizilerinin bulunduğu günlükler (common ve combined biçimlerinde, Apache'nin `vhost_common`, Debian'ın `vhost_combined` ve Nginx'in `main` biçiminde ve ek alanlı biçimlerde on günlük); nadir varyantlar, hasarlı satırlar, döndürülmüş ve gzip kopyalar ve erişim günlüğü olmayan dosyalar içeren yapay dosyalar.

Karşılaştırma için Python ile yazılmış bağımsız bir okuma, her satırı belgelenmiş biçimlerden oluşturulan düzenli ifadelerle eşleştirir ve kaçış dizilerini her sunucunun kaynak kodundan alınan kurallarla çözer. Toplam 391 satırlık 23 erişim günlüğünde, erişim günlüğü satırı olmayan aynı 11 satırı ve diğer 380 satırın her birinde aynı 18 değeri (6.840 değer) bulur; CSV çıktısı da JSONL ile aynı değerleri içerir (9.384 hücre). plaso'nun Apache test günlüğü, plaso testlerinin beklediği 14 girdiyi ve değerleri verir; Juntei ayrıca plaso'nun bir uyarıyla atladığı 8. satırı korur ve plaso'nun olduğu gibi bıraktığı `\"` dizisinin kodunu çözer.

Sigma taraması için her dosyanın istekleri aynı alanlara sahip bir IIS W3C günlüğüne yazılmış ve `parse-file iis --sigma` ile taranmıştır. Her ikisine de uygulanan 20 yerleşik tespit kuralı, aynı 362 istekte aynı 148 uyarıyı vermiştir. Test dosyalarının rastgele baytları değiştirilmiş, eklenmiş veya kesilmiş 3.000 kopyasında Juntei her dosyayı yarıda kalmadan okumuştur.

## Kayıt defterinden türetilen artefaktlar { #registry-derived-artifacts }

[ys-registry-parser](https://github.com/Yamato-Security/ys-registry-parser); ayrılmış anahtarlar,
değerler, kirli kovan işlem yeniden oynatması, boş hücre kurtarma, hücre slack'i, kovan bin'lerinin
ötesindeki veriler ve yeniden oynatmayla kaldırılan veya değiştirilen kayıtlar için
[yarp](https://github.com/msuhanov/yarp) ile karşılaştırılır. Artefakta özgü karşılaştırmalar
şunları içerir:

- Windows 7 ve kirli Windows 11 `SYSTEM` kovanlarındaki hizmetler, değerler ve hata eylemleri;
- herkese açık dokuz `NTUSER.DAT` kovanında yarp ve libfwsi ile kodu çözülen RecentDocs;
- Windows 7–11, Server 2012 R2 ve Server 2022'yi kapsayan herkese açık yedi `SOFTWARE` kovanında yarp
  ile bağımsız olarak kodu çözülen zamanlanmış görevler; ve
- herkese açık yedi `SAM` kovanında `dissect.target` ile karşılaştırılan SAM hesap yapıları.

Referans araçların, biçim araştırmalarının, spesifikasyonların ve herkese açık kanıt kaynaklarının
tam listesi için [Teşekkürler](../acknowledgements.md) sayfasına bakın.

## WMI Deposu { #wmi-repository }

Windows 7, Windows 10 22H2, Windows 11 ve Windows Server 2016 ve 2019 verileriyle test edildi.

Üç genel Windows 7 deposundaki 5.936 dizinli örneğin tamamı düzeltilmiş python-cim sonuçlarıyla eşleşti. Ad alanı, sınıf, 24.356 özellik değeri ve iki başlık saati mikrosaniye hassasiyetinde karşılaştırıldı. Gömülü nesneler konumlarına göre karşılaştırıldı.

[Mandiant FLARE, Windows 7](https://github.com/mandiant/flare-wmi/tree/b0a5a094ff9ca7d7a1c4fc711dc00c74dec4b6b1/python-cim/tests/repos/win7) · [Sootmark WMI, python-cim](https://github.com/Sootmark/wmi/tree/68c85870619a2a081d96857ab4da584858ddf360/tests/oracle)

```bash
cargo test --locked --test wmi_repository_cli
```
