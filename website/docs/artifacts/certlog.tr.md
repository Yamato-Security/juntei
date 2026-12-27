# AD CS Sertifika Yetkilisi Veritabanı { #ad-cs-certification-authority-database }

## Veritabanının kaydettikleri { #what-the-database-records }

Bir Active Directory Sertifika Hizmetleri (AD CS) sertifika yetkilisi (CA), aldığı her sertifika isteğini
CA'nın adını taşıyan bir ESE veritabanında tutar. Tablolarından dördü, kimin hangi sertifikayı istediğini ve
isteğin sonucunu gösterir:

- `Requests`: her istek için bir satır; sertifikanın verileceği hesap (`$RequesterName`), isteği gönderen
  hesap (`$CallerName`), CA'nın isteği ne zaman aldığı ve sonuçlandırdığı, isteğin sonucu (verildi,
  beklemede, reddedildi, başarısız veya iptal edildi), durum kodu ve iletisi, iptal zamanı ve nedeni.
- `Certificates`: verilen sertifika ve CA'nın bu sertifikanın alanlarından tuttuğu kopya (seri numarası,
  geçerlilik süresi, konu, şablon, anahtar uzunluğu, SHA-1 karması).
- `RequestAttributes`: istekle birlikte gelen ad-değer çiftleri; örneğin şablon, isteği yapan bilgisayar ve
  bir `SAN` özniteliği.
- `CertificateExtensions`: sertifikanın veya verilmemiş bir isteğin uzantıları ve her birini kimin eklediği
  (istek, ilke modülü, bir yönetici).

Juntei her istek için, diğer üç tabloyla birleştirilmiş bir kayıt yazar. Verilen sertifikayı çözerek seri
numarasını, geçerlilik süresini, konusunu ve vereni, konu alternatif adlarını (UPN, DNS adı, e-posta adresi,
URL ve diğerleri), gelişmiş anahtar kullanımlarını ve uygulama ilkelerini, şablonunu ve SID uzantısını
(`szOID_NTDS_CA_SECURITY_EXT`, 1.3.6.1.4.1.311.25.2) okur. İsteğin veya sertifikasının istek sahibinden
başka bir kimlik belirttiği durumları ve sertifikanın istemci kimlik doğrulamasına izin verip vermediğini
not eder. Örneğin ESC1 incelemesinde kullanıcı, etki alanı yöneticisinin adını taşıyan bir sertifika almış olabilir. Etki alanı denetleyicisindeki sertifika eşlemesini inceleyin ve kimlik doğrulamayı başka kayıtlardan doğrulayın.

<span class="evidence-strength">En iyi sonuç:</span> CA, isteği kaydedilen zamanda istekte bulunan hesaptan
almış ve kaydedildiği gibi vermiş, reddetmiş veya işleyememiştir; verilen bir sertifika kaydedilen kimlikleri
belirtir ve kaydedilen amaçlara izin verir.

## Konum ve toplama { #location-and-collection }

```text
C:\Windows\System32\CertLog\<CA name>.edb
C:\Windows\System32\CertLog\edb.chk, edb*.log, edbres*.jrs   (transaction logs)
```

`HKLM\SYSTEM\CurrentControlSet\Services\CertSvc\Configuration` altındaki `DBDirectory` ve
`DBLogDirectory` kayıt defteri değerleri, veritabanını ve günlüklerini başka bir klasöre taşıyabilir. CA
hizmeti çalıştığı sürece veritabanını açık tutar: `CertLog` klasörünün tamamını bir adli toplayıcıyla veya
bir birim gölge kopyasından toplayın ya da veritabanını ve günlüklerini içeren, `certutil -backupDB` ile
alınmış bir yedeği kullanın.

!!! warning "Kirli veritabanları"
    Çalışan bir CA'dan kopyalanan veritabanı genellikle kirlidir: en yeni istekler ve değişiklikler hâlâ
    yalnızca işlem günlüklerinde olabilir. Juntei veritabanının yanındaki günlükleri hiçbir dosyayı
    değiştirmeden bellekte yeniden oynatır ve bunu belirtir. `--no-log-replay` veritabanını toplandığı
    haliyle okur. Bkz. [ESE Günlüklerinin Yeniden Oynatılması](../commands/ese-recover.md).

`-d`, `CertLog` altındaki `.edb` dosyalarını inceler ve diğer CA veritabanlarını `Requests` tablosundan tanır. Taşınan bir CA için toplanan `SYSTEM` kovanı dahil tüm makineyi belirtin. `auto-parse` aynı makinenin toplanan sürücülerinde veritabanını, günlükleri ve denetim noktasını `DBDirectory`, `DBLogDirectory` ve `DBSystemDirectory` ile bulur. Tek sürücü seçilirse arama onunla sınırlıdır. İmajda kayıtlı olmayan yedekler için ESE dosyasının ilk 4 MiB’ı incelenir. Bulunmayan bilinen dosyayı `-f` ile belirtin.

## Analist için uyarılar { #analyst-cautions }

- **Not bir ipucudur, hüküm değildir.** Web sunucusu sertifikaları ana bilgisayar adlarını belirtir, kayıt
  aracıları başka kullanıcılar için sertifika ister ve yeniden adlandırılan bir hesap sertifikalarını korur.
  Karar vermeden önce şablonu, göndereni ve istek özniteliklerini okuyun.
- **İstek sahibi ve gönderen.** `Requester` sertifikanın verildiği hesaptır; `Caller` isteği gönderendir.
  Bir kayıt aracısı başka bir kullanıcı adına kayıt yaptığında ikisi farklıdır (ESC3 bunu kötüye kullanır).
- CA’nın `UPN` sütununu (`$UPN`) sertifikanın SAN alanıyla karşılaştırın. CA, kayıttan önce değişen adı kaydedebilir. İkisi eşleşse de istemci kimlik doğrulama sertifikalarında aynı hesabın önceki bir onaylı isteği farklıysa not eklenir. UPN hesap adından farklıysa ve etki alanı kısmı yoksa ya da bir bilgisayar hesabını, yerleşik Administrator hesabını veya bu CA’dan sertifika istemiş başka bir hesabı gösteriyorsa da not eklenir. E-posta biçimindeki UPN’ler gibi yalnızca hesap adından farklı olan UPN’lere not eklenmez. Etki alanı denetleyicisindeki [5136](https://learn.microsoft.com/en-us/windows/security/threat-protection/auditing/event-5136) olayında `userPrincipalName` değişikliklerini inceleyin. Veritabanı tek başına ESC9 veya ESC10’u doğrulamaz.
- **SID'ler veritabanı içinde karşılaştırılır.** Bir SID bir hesapla yalnızca o hesabın aynı veritabanındaki
  kendi sertifikaları üzerinden eşleştirilir. Bu sertifikalar yoksa yalnızca bir etki alanının yerleşik
  Administrator hesabı (RID 500) tanınır.
- **Reddedilen veya başarısız bir istek, neyin istendiğini gösterir.** Adları ve amaçları bir sertifikadan
  değil, `CertificateExtensions` içindeki kendi satırlarından gelir (`ExtensionSource` değeri
  `CertificateExtensions` olur).
- **CA'nın saati.** `SubmittedTime`, `ResolvedTime` ve `RevokedTime`, CA'nın UTC zamanlarıdır. Saat
  farklarını karşılamak için `NotBefore` genellikle gönderimden 10 dakika öncedir.
  `RevocationEffectiveTime` sertifikayı iptal eden yönetici tarafından seçilir ve geçmiş bir zamana
  ayarlanabilir.
- Yayımlanması, etki alanı denetleyicisinin listeyi kontrol ettiğini veya oturum açıldığını kanıtlamaz.
- **Boşluklar silme işleminin kanıtı değildir.** Yöneticiler satır silebilir (`certutil -deleterow`), ancak
  ESE de CA yeniden başlatıldıktan sonra bir `RequestID` değerini atlayabilir: Juntei'nin Windows'un kendi
  ESE'siyle yazılmış sentetik test veritabanında böyle bir boşluk vardır.

## Juntei ile ayrıştırma { #parse-with-juntei }

```text
Usage: juntei parse-ese certlog <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find CA databases (.edb in CertLog folders, or with the CA tables)
  -f, --file <FILE>      Parse one CA database, whatever its name
      --no-log-replay    Read a dirty database as it is

Output:
  -o, --output <FILE>       Save records
      --crl-output <FILE>   Also save certificate revocation lists in this format
  -t, --output-type <TYPE>  csv, json, or jsonl
  -C, --clobber             Overwrite an existing output
```

```bash
juntei parse-ese certlog -d CertLog -o certlog.csv --crl-output crls.csv
juntei parse-ese certlog -f EXAMPLE-CA.edb -t jsonl | jq 'select(.IdentityNotes | length > 0)'
juntei parse-ese certlog -f EXAMPLE-CA.edb -t jsonl \
  | jq 'select(.ClientAuthentication | length > 0) | {RequestID, Requester, SanUPN, Template}'
```

Varsayılan dosya biçimi CSV'dir. `-t json` veya `-t jsonl` verilip `-o` verilmezse kayıtlar stdout'a
yazılır. Bunun dışında `-o` verilmezse yalnızca bir özet gösterilir: sonuçlarına göre istekler, çözülen
sertifikalar, kimlik notu olan istekler ve sertifikası başka bir kimlik için istemci kimlik doğrulamasına izin
veren istekler. Var olan çıktının üzerine yazmak için `-C` ekleyin. Çıktı, `-C` ile bile hiçbir zaman girdi
dosyalarından birinin üzerine yazılmaz.

İstekler veritabanı yolu ve `RequestID` sırasındadır. İsteği bulunmayan sertifikalar korunur. Eksik kayıtlar ve kod çözme hataları için `Problems` alanına ve günlüğe bakın.

## Çıktı alanları { #output-fields }

| Alan | Yorumlama |
|---|---|
| `SubmittedTime` | CA'nın isteği aldığı zaman (`SubmittedWhen`, UTC). |
| `ResolvedTime` | CA'nın isteği verdiği, reddettiği veya başarısız saydığı zaman (`ResolvedWhen`, UTC); bekleyen istekler kuyruğundan verilen bir istek için verildiği zaman. |
| `RevokedTime` | İptalin kaydedildiği zaman (`RevokedWhen`, UTC). |
| `RevocationEffectiveTime` | İptalin hangi zamandan itibaren geçerli olduğu (`RevokedEffectiveWhen`, UTC), yöneticinin ayarladığı gibi. |
| `RequestID` | İsteğin veritabanındaki numarası. |
| `Disposition`, `DispositionValue` | İsteğin sonucu ve saklanan sayı (bkz. [İstek sonuçları](#dispositions)). |
| `Requester` | Sertifikanın verileceği hesap (`DOMAIN\user`; bilgisayar hesapları `$` ile biter). |
| `Caller` | İsteği gönderen hesap. |
| `RequestMachine` | İsteği yapan bilgisayarın `rmd` özniteliğindeki DNS adı veya `ccm` özniteliğindeki adı. |
| `Template` | Şablonun adı: `CertificateTemplate` özniteliği, sertifikanın şablon adı uzantısı ya da bir ad olduğunda CA'nın `$CertificateTemplate` değeri. |
| `TemplateOID` | Sürüm 2 ve sonraki şablonlar için şablonun nesne tanımlayıcısı. |
| `SubjectDN` | Sertifikanın konusu; CA'nın kaydettiği veya sertifikanın içerdiği hâliyle. |
| `RequestSubjectDN` | İsteğin talep ettiği konu. |
| `UPN` | CA'nın `$UPN` değeri (yukarıdaki uyarılara bakın). |
| `SanUPN`, `SanDNS`, `SanEmail`, `SanURL` | Bu türlerdeki konu alternatif adları. |
| `SanSID` | `tag:microsoft.com,2022-09-14:sid:<SID>` güçlü eşleme biçimindeki SAN URL'lerinde bulunan SID'ler. |
| `SanOther` | Diğer konu alternatif adları: `GUID={…}` (bir bilgisayarın dizin nesnesi GUID'i), `IP=`, `DirName=`, `RID=` ve diğer adlar için `<OID>=#<hex>`. |
| `ExtensionSID` | Windows'un güçlü sertifika eşlemesi için kullandığı SID uzantısındaki SID. |
| `ExtensionSource` | Adların, amaçların ve SID'nin okunduğu yer: `Certificate` veya sertifikası olmayan bir istek için `CertificateExtensions`. |
| `RequestedSAN` | İstek sahibinin gönderdiği hâliyle `SAN` istek özniteliği (`upn=…&dns=…`). CA bunu yalnızca `EDITF_ATTRIBUTESUBJECTALTNAME2` ayarlıysa kullanır (ESC6). |
| `EnhancedKeyUsage`, `ApplicationPolicies` | İki uzantıdaki amaçlar, adlarıyla (adı olmayan nesne tanımlayıcıları olduğu gibi kalır). |
| `ClientAuthentication` | Sertifikanın bir istemcinin kimliğini doğrulamasına izin veren amaçlar: `Client Authentication`, `Smart Card Logon`, `PKINIT Client Authentication` veya `Any Purpose`; iki uzantıdan hiçbiri olmayan bir sertifika için `No EKU (any purpose)`. Hiçbir sertifika çözülmediyse boş. |
| `IdentityNotes` | İsteğin veya sertifikasının başka bir kimlik belirttiği durumlar (bkz. [Kimlik notları](#identity-notes)). |
| `SerialNumber` | Sertifikanın seri numarası, küçük harfli onaltılık. |
| `NotBefore`, `NotAfter` | Sertifikanın geçerlilik süresi (UTC, tam saniye). |
| `CertificateHash` | Sertifikanın SHA-1 karması (parmak izi). |
| `KeyAlgorithm`, `KeyLength` | Ortak anahtarın algoritması ve bit cinsinden uzunluğu. |
| `IssuerDN` | Sertifikayı veren. |
| `RequestType`, `RequestTypeValue` | İsteğin biçimi ve nasıl geldiği (`PKCS10, Full Response`) ile saklanan sayı. |
| `RequestFlags`, `RequestFlagsValue` | Adlarıyla istek bayrakları (`Force UTF-8`, `Enroll on behalf of`, `Renewal`, `Publish error` ve diğerleri) ile saklanan sayı. |
| `StatusCode`, `Status` | HRESULT olarak sonuç ve adı (`CERTSRV_E_TEMPLATE_DENIED`). |
| `DispositionMessage` | CA'nın iletisi; örneğin nedeniyle birlikte `Denied by Policy Module` veya `Resubmitted by DOMAIN\admin`. |
| `RevocationReason`, `RevocationReasonValue` | Sertifikanın neden iptal edildiği (`Key compromise`, `Superseded`, `Certificate hold` ve diğerleri) ile saklanan sayı. Sertifika iptal edilmediyse boş. |
| `RequestAttributes` | Her istek özniteliği, `name=value` biçiminde. |
| `Extensions` | İsteğe ait `CertificateExtensions` satırlarının her biri: nesne tanımlayıcısı, ad, kimin eklediği ve kritik veya devre dışı olup olmadığı. |
| `SourceFile` | Veritabanı, girdi dizinine göre göreli yoluyla. |
| `Problems` | Okunamayanlar ve CA'nın sertifikayla uyuşmayan sütunları. Gizlemeyin. |

JSON ve JSONL aynı alanları aynı sırayla tutar: sayılar sayı olarak kalır, listeler dizidir ve boş değerler
`null` olur. CSV'de liste öğeleri `|` ile ayrılır.

## İstek sonuçları { #dispositions }

| Değer | `Disposition` | Anlamı |
|---:|---|---|
| 8 | `Active` | İşleniyor |
| 9 | `Pending` | Bir sertifika yöneticisinin vermesini veya reddetmesini bekliyor |
| 12 | `Foreign certificate` | Başka bir CA'dan içe aktarılmış bir sertifika |
| 15 | `CA certificate` | CA'nın kendi sertifikası |
| 16 | `CA certificate chain` | CA'nın zincirindeki bir sertifika |
| 17 | `KRA certificate` | Bir anahtar kurtarma aracısı sertifikası |
| 20 | `Issued` | Verildi |
| 21 | `Revoked` | Verildi, sonra iptal edildi |
| 30 | `Failed` | CA isteği işleyemedi; örneğin hiçbir şablon belirtmeyen bir istek |
| 31 | `Denied` | İlke modülü veya bir sertifika yöneticisi tarafından reddedildi |

## Kimlik notları { #identity-notes }

Her not, neyin bulunduğunu belirtir; notlar şu sırayla gelir:

| Not | Ne zaman |
|---|---|
| `Allows client authentication for an identity other than the requester: …` | Altındaki altı nottan biri (RID 500 notuna kadar olanlar) vardır ve sertifika istemci kimlik doğrulamasına izin verir (amaçlar listelenir). |
| `SAN UPN … does not match the requester …` | UPN'in kullanıcı kısmı istekte bulunan hesabın adı değildir ve UPN, CA'nın `$UPN` değeri değildir. |
| `SAN DNS name … does not match the requesting computer …` | Bir bilgisayar kendisine ait olmayan bir ana bilgisayar adı için sertifika istemiştir (kendi adının üst etki alanları not edilmez). |
| `SAN DNS name … is in a client authentication certificate requested by a user account` | Bir kullanıcı, bir ana bilgisayarı belirten bir istemci kimlik doğrulaması sertifikası istemiştir. |
| `SID … is in the SID extension of the certificate that … requested (request …)` | SID uzantısındaki veya bir SAN URL'sindeki SID, o hesabın veritabanındaki kendi sertifikasına göre başka bir hesaba aittir. |
| `SID … differs from SID … in the SID extension of the requester's certificate of request …` | İstek sahibinin kendi sertifikaları başka bir SID taşır. |
| `SID … is a domain's built-in Administrator account (RID 500)` | SID `-500` ile biter, istek sahibi `Administrator` adlı bir hesap değildir ve veritabanındaki hiçbir sertifika SID'nin kime ait olduğunu göstermez. |
| `SAN URL SID … differs from the SID extension …` | Sertifika iki farklı SID belirtir. |
| `The SAN request attribute asked for … (…)` | `SAN` özniteliği istek sahibine ait olmayan bir UPN, DNS adı veya SID URL'si istemiştir; not, verilen sertifikanın bunu içerip içermediğini de belirtir. |
| `Submitted by … on behalf of …` | Gönderen, istek sahibi değildir. |
| `SAN UPN … matches the CA record …` | SAN, CA’nın kaydettiği UPN ile eşleşir ancak aynı hesabın önceki isteğinden veya şüpheli bir şekilde hesap adından farklıdır (yukarıdaki uyarılara bakın). Kayıttan önceki UPN değişikliklerini inceleyin. |

## Sertifika iptal listeleri (CRL) { #crls }

`-o` ile birlikte `--crl-output` kullanıldığında `CRLs` tablosu aynı biçimde ayrı kaydedilir. Boş listeler dahil her liste bir satırdır. `auto-parse`, `Accounts/CertLog-CRLs.csv` veya eşdeğer JSON dosyasını yazar. `super-timeline` ilk yayını ve zamanı farklı olan son denemeyi gösterir, planlanan saatleri atlar.

| Alan | Yorumlama |
|---|---|
| `IssuerDN`, `CA-KeyID`, `CRL-RowID`, `PartitionIndex`, `CRL-Number`, `Kind`, `MinBase` | Veren kuruluş ile CA anahtarı, satır, bölüm, numara, tür ve en küçük temel numara. |
| `ThisUpdateTime`, `NextUpdateTime`, `EffectiveTime`, `PropagationCompleteTime` | Geçerlilik, yürürlüğe giriş ve tahmini yayılma zamanı. |
| `ThisPublishTime`, `LastPublishTime`, `NextPublishTime` | İlk yayın, son deneme ve sonraki planlı yayın. |
| `PublishAttempts`, `PublishFlags`, `PublishFlagsValue`, `PublishStatusCode`, `PublishError` | Denemeler, bayraklar, ham değer, durum ve ayrıntılar. Sıfır, CA’nın başarı bildirdiğini gösterir. |
| `EntryCount`, `SerialNumbers`, `RemovedSerialNumbers` | Kayıt sayısı, seri numaraları ve bunlardan listeden çıkarılanlar. |
| `SHA256`, `SourceFile`, `Problems` | Kodlanmış listenin özeti, kaynak veritabanı ve okuma hataları. |

Seri numarasını temel liste ve ilgili delta listeleriyle karşılaştırın. Listeden çıkarma (neden 8) askıya almayı kaldırabilir. Liste başına ilk 65.536 seri numarası gösterilir ve kesinti bildirilir. Juntei imzayı doğrulamaz. Uzun değerler satır başına 16 MiB ile sınırlıdır. Büyük bir listede seri numarası eksikse okuma hatalarını kontrol edin.

## Zaman çizelgesi davranışı { #timeline-behavior }

`auto-parse`, kayıtları `Accounts/CertLog.csv` (veya `.json`/`.jsonl`) olarak kaydeder ve birleştirilmiş
`-j` zaman çizelgesine ekler; `-Z`, `NotBefore` ve `NotAfter` dahil her zaman alanını dönüştürür.
`super-timeline` her istek için en fazla üç olay oluşturur; kullanıcı olarak istek sahibini, yol olarak da
ilk SAN UPN değerini, o yoksa ilk SAN DNS adını, o da yoksa konuyu kullanır:

| Alan | Olay |
|---|---|
| `SubmittedTime` | `AD CS certificate request submitted` |
| `ResolvedTime` | `AD CS certificate issued`, `AD CS certificate request denied`, `AD CS certificate request failed` veya diğer sonuçlar için `AD CS certificate request resolved` |
| `RevokedTime` | `AD CS certificate revoked` |

Geçerlilik süresi, iptalin geçerli olduğu zaman ve kimlik notları ayrıntılarda kalır.

## İnceleme stratejisi { #investigation-strategy }

1. Özetteki, başka bir kimlik için istemci kimlik doğrulamasına izin veren sertifika sayısından başlayın ve
   bu kayıtların `IdentityNotes`, `Template` ve `RequestAttributes` alanlarını okuyun.
2. Şüpheli bir sertifika için etki alanı denetleyicilerinin Security günlüklerinde bu sertifikayla yapılan
   Kerberos kimlik doğrulamalarını (sertifika alanlarını içeren 4768 olayı) ve Schannel oturum açmalarını
   arayın; seri numarasını ve parmak izini diğer kanıtlarda da arayın.
3. Hangi şablonların bir `SAN` özniteliğiyle veya istekte sağlanan bir konuyla kullanıldığını ve bunları hangi
   hesapların istediğini kontrol edin; Active Directory'deki şablon ayarlarıyla karşılaştırın.
4. Kayıt aracısı etkinliğini bulmak için `Caller` ile `Requester` alanlarını karşılaştırın; bir sertifika
   yöneticisinin yeniden gönderdiği istekler için de `DispositionMessage` alanına bakın.
5. Şüpheli sertifikaların iptal edilip edilmediğini (`RevokedTime`) ve o zamandan beri onları listeleyen bir
   CRL yayımlanıp yayımlanmadığını kontrol edin.

## Test edilen sürümler { #tested-versions }

Testler iki veritabanı kullanır: fox-it/dissect.database testlerinden alınan, üç ESC1 isteği içeren ve bir
Windows Server 2019 CA'sına ait herkese açık bir veritabanı ile Windows 11'in kendi ESE'siyle aynı düzende
yazılıp işlem günlükleriyle birlikte kirli bırakılan sentetik bir veritabanı. Her isteğin her alanı,
dissect.database ve Python'un `cryptography` paketiyle yapılan bir okumayla karşılaştırıldı; bkz.
[Ayrıştırıcı Doğrulaması](../resources/validation.md#ad-cs-certification-authority-database).

## Daha fazla ayrıntı { #further-details }

- [Microsoft: MS-CSRA, Certificate Services Remote Administration Protocol](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-csra/)
- [Microsoft: KB5014754, certificate-based authentication changes on Windows domain controllers](https://support.microsoft.com/en-us/topic/kb5014754-certificate-based-authentication-changes-on-windows-domain-controllers-ad2c23b0-15d8-4340-a468-4d4f3b188f16)
- [Microsoft: certutil](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/certutil)
- [SpecterOps: Certified Pre-Owned](https://specterops.io/wp-content/uploads/sites/3/2022/06/Certified_Pre-Owned.pdf)
- [fox-it/dissect.database](https://github.com/fox-it/dissect.database)
- [Velociraptor: Windows.ADCS.CertificateAuthority.EDB](https://docs.velociraptor.app/exchange/artifacts/pages/windows.adcs.certificateauthority.edb/)
- [Kullanıcı Erişim Günlüğü (UAL)](ual.md): CA rolünün istemcileri, günlere göre
- [Microsoft MS-CSRA §3.1.1.4.1](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-csra/57f94966-f12a-479b-8ba6-f085704f274e)
- [Microsoft MS-CSRA §3.1.1.4.2](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-csra/814bb512-c0be-4812-867c-c2603a12ac8c)
- [RFC 5280 §5.3.1](https://www.rfc-editor.org/rfc/rfc5280.html#section-5.3.1)
- [Microsoft AD CS · DBDirectory](https://learn.microsoft.com/en-us/troubleshoot/windows-server/certificates-and-public-key-infrastructure-pki/move-certificate-server-database-log-files)
