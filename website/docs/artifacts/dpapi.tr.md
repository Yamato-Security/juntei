# DPAPI Kimlik Bilgileri ve Anahtarları { #dpapi-credentials-and-keys }

## DPAPI'nin korudukları { #what-dpapi-protects }

Veri Koruma API'si (Data Protection API, DPAPI), Windows'un ve birçok programın sırları diskte saklama
yöntemidir: Kimlik Bilgileri Yöneticisi'nde ve kasada kayıtlı parolalar, Wi-Fi anahtarları, zamanlanmış görev
parolaları ve bir Chromium tarayıcısının kayıtlı parolalarını ve çerezlerini şifrelediği anahtar. Her sır, bir
ana anahtarla şifrelenmiş bir DPAPI "blob"udur. Her ana anahtar da yalnızca sahibinde bulunan bir şeyle
şifrelenmiş olarak saklanır: kullanıcının parolası ya da bilgisayarın kendi sırları için `DPAPI_SYSTEM` LSA
sırrı.

`juntei parse-dpapi` bu dosyaları birlikte okur, çünkü bir blob, belirttiği ana anahtar olmadan pek bir şey
ifade etmez:

- **Hiçbir anahtar olmadan**, açık olarak saklananları bildirir: her ana anahtarın sürümü, algoritmaları,
  tur sayısı ve bölümleri ile tercih edilen anahtar olup olmadığı (son kullanma tarihiyle birlikte), her
  CREDHIST girdisinin algoritmaları, her kasa kimlik bilgisinin şeması, kolay adı ve son yazılma zamanı, her
  Wi-Fi profilinin ağ adı ve güvenlik ayarları, her tarayıcının anahtar türü ve korunan her öğe için hangi ana
  anahtara ihtiyaç duyduğu ve bu anahtarın kime ait olduğu.
- **Bir parola, NT karması, etki alanı yedekleme anahtarı, ana anahtar veya `DPAPI_SYSTEM` ile**, ana
  anahtarları açar, daha eski parolalarla oluşturulmuş anahtarlara ulaşmak için CREDHIST zincirini izler ve
  korunan öğeleri okur: her kimlik bilgisinin hedefi, kullanıcı adı, türü, kalıcılığı ve son yazılma zamanı,
  her kasa kimlik bilgisinin hedefi ve kullanıcı adı.
- **Sırların kendileri** (parolalar, Wi-Fi anahtarları, tarayıcı anahtarları, ana anahtarlar) yalnızca
  `--reveal` ile yazılır. Aksi halde çıktı her sırrın yalnızca uzunluğunu gösterir. Bkz.
  [Sırlar ve `--reveal`](#reveal).

<span class="evidence-strength">En iyi sonuç:</span> bu hesap, bu hedef için bu kullanıcı adıyla bir kimlik
bilgisi kaydetmiştir ve kimlik bilgisi en son bu zamanda yazılmıştır; ya da bilgisayar bu Wi-Fi ağı için bir
anahtar saklamıştır. Kayıtlı bir kimlik bilgisi, birinin onu o profilde kaydettiğini gösterir; kullanıldığını
ya da ne zaman kullanıldığını göstermez.

## Dosyalar ve her birinin kanıtladıkları { #files-and-what-each-proves }

| Kayıt | Dosya | Neyi kanıtlar |
|---|---|---|
| `MasterKey` | `Protect\<SID>\<GUID>` | Hesabın DPAPI anahtarları vardı ve hangi anahtar ne zamana kadar tercih edilen anahtardı. Anahtarın algoritmaları, onu oluşturan Windows kuşağını gösterir (Windows 7'den beri SHA-512 ve AES-256; öncesinde SHA-1 HMAC ve 3DES). Bir `DomainKey` bölümü etki alanı hesabını gösterir; `Preferred` son kullanma tarihinden 90 gün çıkarıldığında geçerli anahtarın yaklaşık oluşturulma zamanı bulunur. |
| `MasterKey` | `Preferred` | Hangi ana anahtarın geçerli olduğu ve Windows'un ne zaman yenisini oluşturacağı. Son kullanma tarihi o anahtarın satırında bildirilir. `-f` ile kullanıldığında, belirttiği anahtar aynı klasörden okunur. |
| `CredHist` | `Protect\CREDHIST` | Hesabın parolası değiştirilmiştir: önceki her parola için bir girdi bulunur. Açıldığında her girdi o eski parolanın karmalarını verir; bunlar hâlâ o parolayla şifrelenmiş ana anahtarları açar. |
| `Credential` | `Microsoft\Credentials\<32 hex digits>` | Bir Kimlik Bilgileri Yöneticisi girdisi: kayıtlı Uzak Masaüstü, ağ paylaşımı ve diğer Windows kimlik bilgileri (`cmdkey`, "Kimlik bilgilerimi anımsa") ve SYSTEM profilinde, başka bir hesap olarak çalışacak şekilde ayarlanmış zamanlanmış görevlerin parolaları. Anahtarlar olmadan yalnızca ana anahtarı ve açıklaması okunabilir. |
| `VaultPolicy` | `Vault\<GUID>\Policy.vpol` | Kasa (`Web Credentials` veya `Windows Credentials`) ve kasanın iki anahtarını açan ana anahtar. |
| `VaultCredential` | `Vault\<GUID>\<GUID>.vcrd` | Bir kasa girdisi: Internet Explorer ve eski Edge web parolaları ile uygulamaların Windows `PasswordVault` ile kaydettiği parolalar. Şeması, kolay adı ve son yazılma zamanı açıktır; hedef, kullanıcı adı ve sır için kasanın anahtarları gerekir. |
| `WifiProfile` | `Wlansvc\Profiles\Interfaces\<interface>\<profile>.xml` | Bilgisayar bu kablosuz ağı biliyordu: adını, kimlik doğrulamasını ve şifrelemesini. Ağın anahtarı SYSTEM'in makine anahtarıyla korunur. |
| `BrowserKey` | `User Data\Local State` | Chromium tarayıcısında (Chrome, Edge, Brave, Opera, Vivaldi ve diğerleri) bu kullanıcı için bir profil vardı; ayrıca tarayıcının kayıtlı parolaları ve çerezleri şifrelediği anahtar (`encrypted_key` ve Chrome 127'den itibaren uygulamaya bağlı `app_bound_encrypted_key`). |

`parse-dpapi` yalnızca tarayıcıların anahtarlarını okur. `Login Data` veya `Cookies` dosyalarının şifresini
çözmez; bu dosyaların şifrelenmemiş alanlarını [Web Tarayıcıları](browser.md) sayfası okur.

## Konum ve toplama { #location-and-collection }

```text
%APPDATA%\Microsoft\Protect\<SID>\<GUID>, Preferred       each user's master keys
%APPDATA%\Microsoft\Protect\CREDHIST                       each user's password history
%APPDATA%\Microsoft\Credentials\                           roaming credentials (Enterprise)
%LOCALAPPDATA%\Microsoft\Credentials\                      local credentials (Local machine)
%LOCALAPPDATA%\Microsoft\Vault\<GUID>\, %APPDATA%\Microsoft\Vault\<GUID>\
%LOCALAPPDATA%\<vendor>\<browser>\User Data\Local State   (Opera: %APPDATA%\Opera Software\Opera Stable\Local State)
C:\Windows\System32\Microsoft\Protect\S-1-5-18\            machine keys
C:\Windows\System32\Microsoft\Protect\S-1-5-18\User\       SYSTEM's user keys
C:\Windows\System32\config\systemprofile\AppData\...       SYSTEM's credentials and vaults
C:\Windows\ServiceProfiles\LocalService\..., NetworkService\...
C:\ProgramData\Microsoft\Vault\
C:\ProgramData\Microsoft\Wlansvc\Profiles\Interfaces\<interface GUID>\<profile GUID>.xml
C:\Windows\System32\config\SYSTEM, SECURITY                DPAPI_SYSTEM (with their logs)
```

Bir kullanıcının `Protect` klasörünün tamamını kimlik bilgileri ve kasalarla birlikte toplayın: bir blob, ana
anahtarı olmadan açılamaz ve eski bir parolayla oluşturulmuş bir ana anahtar için `CREDHIST` gerekir.
`Protect` klasörleri gizlidir ve makine anahtarlarını yalnızca SYSTEM okuyabilir. Dizin girdisi bu dosyaları
Windows'un onları sakladığı yere göre, herhangi bir derinlikte bulur; bu nedenle bir toplamanın veya bağlanmış
bir imajın klasörleri olduğu gibi verilebilir. `DPAPI_SYSTEM`, aynı klasördeki bir `SYSTEM` ve bir `SECURITY` kovanından ya da yalnızca birer `SYSTEM` ve
`SECURITY` kovanı bulunduysa bunlardan okunur; kovanların işlem günlükleri yeniden oynatılır. `-f` herhangi bir adı taşıyan tek bir dosyayı okur ve dosyayı adından veya içeriğinden tanır;
`--master-keys <DIR>` başka bir yerde toplanmış ana anahtarların bulunduğu bir klasörü ekler.

## Anahtar malzemesi { #key-material }

Hangi anahtar neyi açar:

| Anahtar malzemesi | Açtıkları |
|---|---|
| `--password [USER=]PASSWORD` | O kullanıcının ana anahtarları. Yerel hesaplar bunları parolanın SHA-1'iyle korur; etki alanı hesapları NT karmasıyla, Windows 10 sürüm 1607'den itibaren de NT karmasından türetilen bir PBKDF2 anahtarıyla. Juntei üç biçimi de dener. |
| `--ntlm-hash [USER=]HASH` | Bir etki alanı hesabının ana anahtarları, iki NT karması biçimiyle de. Yerel bir hesabın anahtarlarını açmaz; bunlar için parolanın kendisi gerekir. |
| `--pvk FILE` | Parolaları ne olursa olsun tüm etki alanı kullanıcılarının ana anahtarları, ana anahtarın `DomainKey` bölümü aracılığıyla. Dosya, etki alanının DPAPI yedekleme anahtarıdır: şifrelenmemiş bir `.pvk` dosyası (bir RSA özel anahtarı); yaygın araçlar anahtarı bu biçimde dışa aktarır. |
| `--dpapi-system HEX` | SYSTEM'in makine ve kullanıcı anahtarları ile LOCAL SERVICE ve NETWORK SERVICE anahtarları: Wi-Fi anahtarları, SYSTEM'in kimlik bilgileri (zamanlanmış görev parolaları) ve uygulamaya bağlı tarayıcı anahtarlarının SYSTEM katmanı. Yalnızca SYSTEM'in `Protect` klasöründeki (`Windows\System32\Microsoft\Protect\S-1-5-18` ve onun `User` klasörü) ve LOCAL SERVICE ile NETWORK SERVICE profillerindeki, toplamanın hiçbir `Users` klasörü altında bulunmayan ana anahtarlarda ve `-f` ile verilen, SID'i bilinmeyen veya bir hizmete ait olan bir ana anahtarda denenir. Önce makine anahtarını, sonra kullanıcı anahtarını verin (ikisi birlikte onaltılık olarak 40 bayt; `0x`, `:` ve boşluklar yok sayılır, sürümüyle birlikte 44 baytlık sır da kabul edilir). Bu seçenek verilmezse değer, `-d` ile bulunan `SYSTEM` ve `SECURITY` kovanlarından okunur: hem geçerli hem eski değer. |
| `--master-key GUID:HEX` | O ana anahtarla korunan öğeler; anahtar 64 baytlık haliyle veya 20 baytlık SHA-1'i olarak verilir, örneğin bir bellek imajından. Her öğe anahtarın imzasıyla denetlenir, bu nedenle yanlış bir anahtar `Wrong password or key` sonucunu verir. Ana anahtarın kendi satırında `GivenKey` yazar ve anahtar tekrarlanmaz. |
| `CREDHIST` (`-d` ile bulunur) | Geçerli parola veya karmayla açıldığında en yeni girdisi önceki parolanın karmalarını verir, bunlar bir sonraki girdiyi açar ve bu böyle sürer. Ardından bu parolalardan herhangi biriyle hâlâ şifrelenmiş ana anahtarlar da açılır (`KeySource` `CredHist`). |

Bir parola veya karma `USER=` ile bir kullanıcıya bağlanır. Burada `USER`, `--password analyst=...`
örneğindeki gibi bir profil klasörü adı veya `--ntlm-hash S-1-5-21-...-1105=...` örneğindeki gibi bir SID'dir.
`USER=` içermeyen bir değer her kullanıcı için denenir. Windows kullanıcı adları `=` içeremez, bu nedenle ilk
`=` kullanıcı kısmını bitirir; `=` içeren bir parolayı her kullanıcı için denemek üzere `*=PASSWORD` olarak
verin. Her seçenek yinelenebilir. `Protect\<SID>` klasörü dışındaki bir ana anahtar yalnızca bir SID için
verilen değerlerle denenir, çünkü SID anahtarın bir parçasıdır.

Windows her 90 günde bir yeni bir ana anahtar oluşturur ve eskilerini saklar; böylece eski bloblar açılmaya
devam eder. Bir kullanıcı parolasını değiştirdiğinde Windows mevcut ana anahtarları yeni parolayla yeniden
şifreler ve eski parolayı CREDHIST'e ekler. Değişiklikten önceki bir ana anahtar dosyası, örneğin bir gölge
kopyadaki veya daha önceki bir toplamadaki dosya, hâlâ eski parolayla şifrelidir ve CREDHIST onu açar. Bir
yönetici parolayı sıfırladığında eski parola CREDHIST'e eklenmez, çünkü Windows eski parolayı bilmez: o
parolayla şifrelenmiş anahtarlar yalnızca eski parolanın kendisiyle veya etki alanı yedekleme anahtarıyla
açılır.

## Sırlar ve `--reveal` { #reveal }

`-o` için kanıt dizin ağacının dışında, erişimi kısıtlı bir klasör seçin. Juntei, rapor hedefi olarak sembolik bağlantıları kabul etmez. `-C` kullanıldığında önceki raporu yalnızca yeni dosya başarıyla yazıldıktan sonra değiştirir. Linux ve macOS üzerinde varsayılan olarak yalnızca dosya sahibi erişebilir. Windows üzerinde klasör izinlerini kontrol edin. Standart çıktıyı yönlendirirseniz dosyanın oluşturulmasını kabuk yönetir.

`--reveal` olmadan çıktıda aynı sütunlar bulunur, ancak `Secret` ve `SecretFormat` boştur ve `SecretLength`
sırrın bayt cinsinden uzunluğunu verir. Bir sırdan türetilen hiçbir karma veya başka bir değer yazılmaz.
`--reveal` ile Juntei, stderr'e çıktının şifresi çözülmüş parolalar ve anahtarlar içerdiğini belirten tek satırlık bir uyarı
yazar ve `Secret` şunları içerir:

- bir kimlik bilgisinin veya kasa kimlik bilgisinin sırrı; denetim karakteri içermeyen geçerli bir metinse
  metin olarak, değilse onaltılık olarak (`Hex`). Etki alanı parolaları (`CredentialType` `Domain password` ve
  `Domain visible password`) ve kasa kimlik bilgileri UTF-16LE olarak okunur (`SecretFormat` `UTF-16LE`). Diğer
  kimlik bilgileri, onları kaydeden program ne yazdıysa onu içerir: Windows'un kendi araçlarından UTF-16LE, Git
  kimlik bilgisi yardımcıları gibi diğer programlardan çoğunlukla UTF-8. Juntei bunları geçerli bir UTF-8
  metniyse UTF-8 olarak, değilse UTF-16LE olarak gösterir. Bazı baytlar iki biçimde de metin olarak okunur
  (UTF-16LE metni `東山`, UTF-8 metni olarak `qgq\` olur); bu durumda `Problems`, sırrın UTF-16LE metni olarak
  da okunabildiğini belirtir;
- bir Wi-Fi anahtarı, profilde yazıldığı biçimde (parola ifadesi metin olarak, ham anahtar onaltılık olarak);
- onaltılık olarak: ana anahtarlar (64 bayt), kasa ilkesinin art arda yazılan iki anahtarı, tarayıcı
  anahtarları (32 bayt) ve bir CREDHIST girdisindeki eski parolanın önce SHA-1'i, sonra NT karması (36 bayt).

Komut satırında verilen parolalar, karmalar ve anahtarlar hiçbir zaman çıktıya, günlüğe, `Problems` alanına
veya hata iletilerine yazılmaz. Değeri hatalı olan bir seçenekte değer değil, seçeneğin adı belirtilir. Yine de
bunlar kabuğun geçmişinde ve analiz bilgisayarının süreç günlüklerinde kalabilir. Açığa çıkarılmış bir çıktıyı,
geldiği kanıt kadar özenle saklayın. `auto-parse` hiçbir zaman sırları açığa çıkarmaz ve parola almaz.

## Yasal ve etik kullanım { #legal-and-ethical-use }

Kanıt elinizde olsa bile bir kimlik bilgisinin şifresini çözmek için yasal yetki gerekebilir: örneğin bir
mahkeme kararı, sahibinin onayı veya kurumunuzun politikası. Yalnızca kullanma yetkiniz olan parolaları,
karmaları ve anahtarları kullanın, yalnızca incelemenin gerektirdiğini açın ve açığa çıkardıklarınızı kanıt
olarak ele alın. Açıkça yetkilendirilmedikçe kurtarılan bir kimlik bilgisini bir sistemde veya hizmette oturum
açmak için kullanmayın.

## Analist için uyarılar { #analyst-cautions }

- **Zamanlar yalnızca dosyaların içeriğinden gelir.** Ana anahtarlar ve CREDHIST girdileri zaman içermez; bir
  Kimlik Bilgileri Yöneticisi dosyasının son yazılma zamanı ise şifreli bölümün içindedir, bu nedenle yalnızca
  dosya açıldığında görünür. Bir kasa kimlik bilgisinin son yazılma zamanı açıktır. Dosya sistemi zamanları
  hiçbir zaman kullanılmaz.
- **Kimlik bilgisi, oturum açma değildir.** Kayıtlı bir kimlik bilgisi, profilin onu kaydettiğini kanıtlar.
  Kullanıldığını söylemeden önce iki taraftaki oturum açma olaylarını, RDP ve SMB günlüklerini denetleyin.
- **`Wrong password or key` birkaç nedeni kapsar:** yanlış parola, başka bir hesabın parolası, NT karması
  verilmiş yerel bir hesap, CREDHIST'i olmadan eski bir parolayla oluşturulmuş bir anahtar veya başka bir
  bilgisayardan gelen bir ana anahtar. `Master key missing`, öğenin bulunamayan bir ana anahtarı belirttiği
  anlamına gelir: sahibinin `Protect` klasörünü toplayın veya `--master-keys` ile verin.
- **Kullanıcı** aynı profildeki profil klasöründen ve `Protect\<SID>` klasöründen gelir (`UserSource`). Ana
  anahtarı bulunan bir öğe, profil hiçbir kullanıcı vermediğinde veya başka bir kullanıcı verdiğinde o anahtarın
  sahibini alır (`Master key`): SYSTEM'in anahtarlarıyla açılan Wi-Fi anahtarları veya iki SID'in anahtarlarını
  barındıran bir profil klasöründeki öğeler. Bir CREDHIST girdisi ait olduğu SID'i belirtir.
- **Uygulamaya bağlı tarayıcı anahtarları.** Chrome 127 ve sonrası anahtarı üç katmanda şifreler: önce
  Chrome'un yükseltme hizmetinin bir bayrakla işaretlenen adımı, sonra kullanıcının DPAPI anahtarı, en son da
  SYSTEM'in kullanıcı anahtarı. Juntei bu katmanları ters sırayla açar. `1` (AES-256-GCM) ve `2`
  (ChaCha20-Poly1305) bayrakları açılır; `3` bayrağı ise anahtarı Windows'un CNG anahtar deposundaki bir
  anahtarla şifreler. Juntei bu depoyu okumaz; böyle bir anahtar `Not supported` olarak bildirilir ve bayrak
  `Flags` alanına yazılır. Bayrak adımı olmadan saklanan bir anahtar (32 bayt) olduğu gibi okunur.
- **Hasar** bildirilir, çalışmayı durdurmaz: kısa kesilmiş veya hasarlı bir dosyadan okunabilenler korunur ve
  `Problems` neyin yanlış olduğunu söyler. Hasarlı bir CREDHIST girdisi zinciri o girdide durdurur, bu nedenle
  daha eski parolalara ulaşılamaz. PBKDF2 tur sayısı 100.000'den fazla olan ana anahtarlar ve CREDHIST girdileri
  denenmez (Windows 10 ve 11 8.000 tur yazar); ayrıca yerleştirilmiş dosyalar çalışmayı oyalayamasın diye bir
  çalıştırma, 100.000.000 PBKDF2 turundan (yaklaşık bir dakika) sonra anahtar denemeyi bırakır: her iki durum da
  `Not tried` olarak bildirilir. Bir çalıştırma bu sınıra ulaşırsa her parolayı veya karmayı yalnızca kendi
  kullanıcısı için verin (`USER=`) ya da daha az dosya ayrıştırın.

## Juntei ile ayrıştırma { #parse-with-juntei }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-dpapi <-d <DIR>|-f <FILE>> [OPTIONS]

Input:
  -d, --directory <DIR>    Directory to search recursively for master keys, CREDHIST, credentials, vaults, Wi-Fi profiles, Chromium Local State files and SYSTEM and SECURITY hives
  -f, --file <FILE>        File path to one master key, Preferred, CREDHIST, credential, vault (.vpol, .vcrd), Wi-Fi profile (.xml) or Local State file
      --master-keys <DIR>  Directory to search for master keys as well (repeatable)

Keys:
      --password <[USER=]PASSWORD>  A user's password: [USER=]PASSWORD, USER a profile folder name or SID; without USER= it is tried for every user, and *=PASSWORD tries a password containing = for every user (repeatable)
      --ntlm-hash <[USER=]HASH>     A user's NT hash: [USER=]HASH, 32 hexadecimal digits (repeatable)
      --pvk <FILE>                  Domain backup key: an unencrypted .pvk file, for domain users' master keys (repeatable)
      --master-key <GUID:HEX>       A decrypted master key: GUID:HEX, the 64-byte key or its 20-byte SHA-1 (repeatable)
      --dpapi-system <HEX>          DPAPI_SYSTEM: the machine key then the user key in hexadecimal (repeatable). Read from SYSTEM and SECURITY hives that -d finds

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
  -C, --clobber             Overwrite files when saving
      --reveal              Write decrypted passwords and keys to the Secret column (otherwise only their length)

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
# What is there, without keys (and what the collected hives' DPAPI_SYSTEM opens)
juntei parse-dpapi -d evidence/HOST1 -o dpapi.csv
# A user's password, with the secrets
juntei parse-dpapi -d evidence/HOST1 --password 'analyst=<password>' --reveal -o dpapi-revealed.csv
# Every domain user, with the domain backup key
juntei parse-dpapi -d evidence/ --pvk backupkey.pvk -t jsonl
# One credential file, with its owner's Protect folder collected elsewhere
juntei parse-dpapi -f Credentials/<FILE> --master-keys Protect/ --ntlm-hash '<SID>=<hash>'
```

`-o` veya `-t` olmadan yalnızca bir özet görüntülenir: bulunan dosyalar, ana anahtarlar, kovanların kaç
`DPAPI_SYSTEM` değeri verdiği ve her türdeki kayıtlarla bunlardan kaçının şifresinin çözüldüğü. `-t csv`,
`-t json` veya `-t jsonl` verilip `-o` verilmezse kayıtlar stdout'a gider. Var olan bir çıktının üzerine
yazmak için `-C` ekleyin. Hiçbir dosya bulunamazsa Juntei `No DPAPI files (...) were found in <DIR>` yazdırır.
16 MiB'tan büyük dosyalar (`Local State` için 64 MiB) bildirilir ve okunmaz.

## Çıktı alanları { #output-fields }

| Alan | Yorumlama |
|---|---|
| `RecordType` | `MasterKey`, `CredHist`, `Credential`, `VaultPolicy`, `VaultCredential`, `WifiProfile` veya `BrowserKey`. |
| `Decrypted` | Korunan bölüm açıldığında (veya Wi-Fi anahtarı açıkta olduğunda) `Yes`, aksi halde `No`. |
| `KeySource` | Neyin açtığı: `Password`, `NTLMHash`, `CredHist` (CREDHIST'ten alınan eski bir parola), `DomainBackupKey`, `DPAPISystem`, `GivenKey` veya `Unprotected` (açıkta saklanan bir Wi-Fi anahtarı). Uygulamaya bağlı bir tarayıcı anahtarında her katmanın kaynağı listelenir. |
| `Reason` | Neden açılamadığı: `No key given`, `Wrong password or key`, `Master key missing`, `Master key damaged`, `Vault policy missing`, `Damaged`, `Not supported`, `Not tried` veya `No secret stored`. |
| `MasterKeyGUID` | Ana anahtarın GUID'i veya bir öğenin ihtiyaç duyduğu ana anahtar (uygulamaya bağlı bir anahtar için iki tane: önce SYSTEM'inki, sonra kullanıcınınki). |
| `User`, `UserSID`, `UserSource` | Sahip ve bunu neyin belirttiği: `Profile folder`, `Protect folder`, `System profile`, `Master key` veya `CREDHIST entry`. |
| `LastWritten` | Bir kimlik bilgisinin (açıldıktan sonra) veya kasa kimlik bilgisinin son yazılma zamanı, UTC. |
| `PreferredExpiryTime`, `Preferred` | Bir ana anahtar için: `Preferred` dosyasının ona verdiği son kullanma tarihi (UTC) ve bu dosyanın onu belirtip belirtmediği. |
| `Version`, `Flags` | Ana anahtarın veya CREDHIST girdisinin sürümü ve ana anahtarın bayrakları; bir kimlik bilgisinin bayrakları; uygulamaya bağlı bir anahtarın bayrağı. |
| `HashAlgorithm`, `CipherAlgorithm`, `Rounds` | Ana anahtarın veya CREDHIST girdisinin nasıl korunduğu; örneğin `SHA-512`, `AES-256` ve `8000`. |
| `Sections` | Ana anahtar dosyasının bölümleri: `MasterKey`, `BackupKey`, `CredHist` ve `DomainKey`. |
| `CredHistGUID`, `DomainKeyGUID` | Ana anahtarın veya girdinin bağlandığı CREDHIST girdisi ve etki alanı yedekleme anahtarının GUID'i. |
| `Description` | Blobun açıklaması; örneğin `Local Credential Data`, `Enterprise Credential Data` veya `Google Chrome`. |
| `Name` | Kasanın adı, kasa kimlik bilgisinin kolay adı veya Wi-Fi profilinin adı. |
| `Target`, `TargetAlias`, `Identity` | Bir kimlik bilgisinin ne için olduğu (örneğin `Domain:target=TERMSRV/rdp.example.test` veya `LegacyGeneric:target=...`), takma adı ve onunla birlikte kaydedilen kullanıcı adı. Kasa kimlik bilgilerinde kaynak ve kullanıcı adı. |
| `CredentialType`, `Persist` | `Generic`, `Domain password`, `Domain certificate`, `Domain visible password` vb.; `Session`, `Local machine` veya `Enterprise` (profille birlikte dolaşır). |
| `Comment`, `CredentialAttributes` | Bir kimlik bilgisinin yorumu ve özniteliklerinin adları. Öznitelik değerleri sır içerebileceğinden yazılmaz. |
| `Schema` | Bir kasa kimlik bilgisinin `.vsch` dosyasından veya Windows'un bilinen şemalarından alınan şema adı, bulunamazsa şemanın GUID'i. |
| `SSID`, `Authentication`, `Encryption`, `KeyType` | Bir Wi-Fi ağının adı ve güvenlik ayarları ile anahtarın türü (`passPhrase` veya `networkKey`); bir tarayıcı anahtarı için `encrypted_key` veya `app_bound_encrypted_key`. |
| `Browser`, `ProfilePath` | `Local State` yolundan belirlenen tarayıcı ve onun `User Data` klasörü. |
| `Secret`, `SecretLength`, `SecretFormat` | Bkz. [Sırlar ve `--reveal`](#reveal). |
| `SourceFile` | Girdi dizinine göre dosya yolu. |
| `Problems` | Kısa kesilmiş veya hasarlı bir dosya, imzası ana anahtarıyla eşleşmeyen bir blob, bilinmeyen bir düzen ve benzeri notlar. Gizlemeyin. |

JSON ve JSONL aynı alanları korur: sayılar sayı olarak yazılır, `Problems` bir listedir ve boş değerler `null`
olur.

## Otomatik ayrıştırma { #automatic-parsing }

`auto-parse`, toplanan her bilgisayarda `parse-dpapi -d` komutunu çalıştırır ve kayıtları `DPAPI-logs.txt` ile
birlikte `Accounts/DPAPI.csv` (veya `.json`/`.jsonl`) olarak kaydeder. Hiç parola vermez ve hiçbir zaman
sırları açığa çıkarmaz: kayıtlar yukarıdaki meta verileri ve bilgisayarın kendi `DPAPI_SYSTEM` değerinin
açtıklarını (Wi-Fi profilleri, SYSTEM'in kimlik bilgileri ve makine anahtarları) yalnızca sır uzunluklarıyla
içerir. Geri kalanı için `parse-dpapi` komutunu anahtar malzemesiyle kendiniz çalıştırın. VHDX ve E01
imajlarında DPAPI dosyaları, kasa şemaları ve `SYSTEM` ile `SECURITY` kovanları hazırlık sırasında kopyalanır.

## Zaman çizelgesi davranışı { #timeline-behavior }

`super-timeline` üç tür olay oluşturur; ayrıntılara kullanıcıyı, ana anahtarı, anahtar kaynağını ve kimlik
bilgisinin hedefini, kullanıcı adını, türünü ve yorumunu yazar. `--reveal` ile oluşturulmuş bir çıktıdan bile
hiçbir olay sır içermez.

| Olay | Kaynak | Yol |
|---|---|---|
| `Credential Manager credential last written` | Açılmış bir kimlik bilgisinin `LastWritten` değeri | Hedef, yoksa dosya |
| `Vault credential last written` | `LastWritten` | Hedef, yoksa dosya |
| `DPAPI preferred master key expires` | `PreferredExpiryTime` | Ana anahtarın GUID'i |

Son kullanma tarihi gerçekleşmiş bir olay değil, bir son tarihtir; yine de geçerli anahtarın
tarihini verir: Windows bu tarihi anahtarı oluşturduktan 90 gün sonrasına ayarlar, bu nedenle tarih, o profilde
son kullanma tarihinden yaklaşık 90 gün önce DPAPI'nin kullanılmakta olduğunu gösterir.

## İnceleme stratejisi { #investigation-strategy }

1. Önce `parse-dpapi` komutunu anahtarsız çalıştırın veya `Accounts/DPAPI.csv` dosyasını okuyun: hangi
   profillerde kimlik bilgileri ve kasalar bulunduğunu, bilgisayarın hangi Wi-Fi ağlarını bildiğini ve
   bilgisayarın kendi anahtarlarının neyi açtığını hiçbir sırra dokunmadan gösterir.
2. Açılmış SYSTEM kimlik bilgilerini okuyun: `Domain:batch=TaskScheduler:Task:{GUID}` hedefleri parolayla
   saklanmış zamanlanmış görevlerdir ve kullanıcı adı, görevin hangi hesap olarak çalıştığını gösterir. Bunları
   [Zamanlanmış Görev Dosyaları](scheduled-tasks.md) ve [TaskCache](taskcache.md) ile karşılaştırın.
3. Yetkiniz ve anahtar malzemeniz varsa kullanıcıların kimlik bilgilerini açın. `TERMSRV/<host>` hedefleri
   kayıtlı Uzak Masaüstü oturum açma bilgileridir, `Domain:target=<host>` hedefleri ise ağ paylaşımları ve diğer
   Windows oturum açma bilgileridir: bunları [Uzaktan Erişim (Kullanıcı Tarafı)](remote-access.md),
   [RDP Bitmap Önbelleği](rdp-cache.md) ve uzak bilgisayarların oturum açma olaylarıyla karşılaştırın.
4. Kimlik bilgilerinin ne zaman kaydedildiğini zaman çizelgesine yerleştirmek için `LastWritten` değerini ve
   tercih edilen anahtarın son kullanma tarihini, parola değişikliklerini saymak için de CREDHIST girdilerini
   kullanın.

## Test edilen sürümler { #tested-versions }

Testler, Juntei'nin kendi üretecinin yazdığı sentetik bir toplama kullanır (`test_files/dpapi/`): üç parolası
olmuş bir yerel hesap, Vista tarzı HMAC-SHA-1 ve 3DES ana anahtarı, bir CREDHIST zinciri, sekiz Kimlik
Bilgileri Yöneticisi dosyası, bir web kimlik bilgisi ve bir uygulama kimlik bilgisi içeren bir kasa, uygulamaya
bağlı 1, 2 ve 3 bayraklarını taşıyan Chrome, Edge, Brave ve Chromium anahtarları, bir etki alanı yedekleme
anahtarıyla birlikte iki etki alanı hesabı, `DPAPI_SYSTEM` içeren SYSTEM ve SECURITY kovanları, makine ve
SYSTEM kullanıcı anahtarları, bir zamanlanmış görev kimlik bilgisi, Wi-Fi profilleri ve 16 hasarlı dosya.
Windows 11 sürüm 26H2'nin (derleme 26300) geçici bir yerel hesap için yazdığı dosyalar gerçek bir parola
değişikliğini kapsar: değişiklikten önceki ve sonraki ana anahtarlar, CREDHIST, altı kimlik bilgisi, iki kimlik
bilgisi içeren bir kasa ve Edge 159 ile Brave 1.101'in (Chromium 159)
anahtarları. Impacket'in `dpapi` modülü ve `secretsdump`
bu sırların her birini aynı şekilde açar; bkz. [Ayrıştırıcı Doğrulaması](../resources/validation.md#dpapi).
Laboratuvar bilgisayarındaki Edge ve Brave uygulamaya bağlı anahtar yazmadı; bu nedenle bayrak adımları testler
için hazırlanmış içerikler üzerinde denendi: sentetik dosyalarda ve laboratuvar bilgisayarında Windows'un
yazdığı iki DPAPI katmanının içinde. Chrome'un kendisinin yazdığı bir anahtar elde edilemedi.

## Daha fazla ayrıntı { #further-details }

- [LSA Sırları](lsa-secrets.md): bilgisayarın `DPAPI_SYSTEM` tutup tutmadığı ve bu sırrın ne zaman ayarlandığı
- [SAM Yerel Hesapları](sam.md) ve [Active Directory Hesapları](ntds.md): SID'lerin arkasındaki hesaplar
- [Web Tarayıcıları](browser.md): tarayıcıların geçmişi, indirmeleri ve çerezleri
- [Ağlar](networks.md): bilgisayarın bir Wi-Fi ağına ne zaman bağlandığı
- [Microsoft: CryptProtectData](https://learn.microsoft.com/en-us/windows/win32/api/dpapi/nf-dpapi-cryptprotectdata)
- [Microsoft: Data Protection API sorunlarını giderme](https://learn.microsoft.com/en-us/troubleshoot/windows-server/certificates-and-public-key-infrastructure-pki/troubleshoot-dpapi)
- [Microsoft: CREDENTIALW yapısı](https://learn.microsoft.com/en-us/windows/win32/api/wincred/ns-wincred-credentialw)
- [impacket'in DPAPI modülü](https://github.com/fortra/impacket/blob/master/impacket/dpapi.py)
