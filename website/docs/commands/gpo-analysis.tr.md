# Grup İlkesi Analizi { #group-policy-analysis }

Bir etki alanını ele geçiren saldırganlar, tüm bilgisayarlara aynı anda ulaşmak için çoğu zaman Grup
İlkesi'ni kullanır: bir GPO'ya eklenen anlık zamanlanmış görev, başlangıç betiği veya yeni yerel yönetici,
GPO'nun uygulandığı her bilgisayarda bir sonraki ilke yenilemesinde çalışır. `juntei gpo-analysis`, Grup
İlkesi'ni bir etki alanı denetleyicisinin `ntds.dit` veritabanından, elinizde varsa SYSVOL ve toplanan
bilgisayarlarla birlikte çevrimdışı olarak yeniden oluşturur ve şu sorulara yanıt verir:

- hangi GPO'lar var, hangileri değişti, her ayar ne zaman ve hangi etki alanı denetleyicisinde değişti;
- ne yapıyorlar (zamanlanmış görevler, betikler, yerel gruplar, hizmetler, kayıt defteri değerleri,
  kullanıcı hakları);
- nereye bağlılar ve onları kimler düzenleyebilir;
- kimlere uygulanıyorlar ve toplanan her bilgisayar neyi uyguladığını söylüyor;
- bir kaynakta bulunup diğerinde bulunmayanlar (yalnızca SYSVOL'da bulunan bir GPO, eksik bir GPO'ya giden
  bir bağlantı, yalnızca kirli bir veritabanının işlem günlüklerinde bulunan bir GPO).

[Grup İlkesi kılavuzu](../artifacts/group-policy-ad.md) kanıtları, her tabloyu ve her değere ne ölçüde
güvenilebileceğini açıklar.

## Kullanım { #usage }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei gpo-analysis -f <NTDS.DIT> -o <DIR> [OPTIONS]

Input:
  -d, --directory <DIR>  Evidence directory: its ntds.dit databases, SYSVOL and collected computers are used
  -f, --file <FILE>      File path to one ntds.dit (the transaction logs beside it are searched as well)
      --sysvol <DIR>     SYSVOL: a Policies folder, the SYSVOL folder or a collection holding it
      --hosts <DIR>      Collected computers whose registry and Group Policy cache confirm what applied
      --no-log-replay    Read ntds.dit without replaying logs. Still search the logs for GPO GUIDs

Output:
  -o, --output <DIR>        Directory to save the tables in
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl
  -C, --clobber             Overwrite files when saving
      --affected-limit <N>  Save at most this many Affected rows per GPO (the counts in GPOs stay complete)
      --no-affected         Leave out the Affected table (the counts in GPOs stay complete)

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

## Örnekler { #examples }

```bash
# A domain controller's database alone
juntei gpo-analysis -f DC01/C/Windows/NTDS/ntds.dit -o gpo

# With SYSVOL and the collected computers
juntei gpo-analysis -f DC01/C/Windows/NTDS/ntds.dit --sysvol DC01/C/Windows/SYSVOL --hosts collection/ -o gpo

# A collection: the databases, SYSVOL and the computers are found in it
juntei gpo-analysis -d collection/ -o gpo -t jsonl

# A large domain: keep every count, save at most 1,000 Affected rows per GPO
juntei gpo-analysis -f ntds.dit -o gpo --affected-limit 1000
```

## Girdiler { #inputs }

- `-f` tek bir `ntds.dit` dosyasını okur, ilgili işlem günlüklerini ve denetim noktasını arar.
- `-d`, dizin altındaki her `ntds.dit` veritabanını (birden fazla varsa her veritabanı için çıktıda bir
  alt klasör), SYSVOL'un GPO klasörlerini (`Policies\{GUID}`, `SYSVOL_DFSR` altında olanlar da) ve
  toplanan her bilgisayarı okur; bunlar `auto-parse` komutunun bulduğu şekilde bulunur.
- `--sysvol`, SYSVOL başka bir yerdeyse onu belirtir: bir `Policies` klasörü, `SYSVOL` klasörü veya onu
  içeren bir koleksiyon. DFS Çoğaltma'nın özel klasörlerindeki (`DfsrPrivate`) kopyalar da okunur ve bu
  şekilde etiketlenir.
- `--hosts` bir bilgisayar koleksiyonunu belirtir. Juntei her bilgisayarın `SOFTWARE` kovanını,
  kullanıcılarının `NTUSER.DAT` dosyalarını, Grup İlkesi önbelleğini ve yerel ilkesini
  (`System32\GroupPolicy`) okur; kovanların işlem günlükleri yeniden oynatılır.

`ntds.dit` ve SYSVOL farklı sürücülerde olsa bile `auto-parse`, `Netlogon\Parameters\SysVol` içinde kayıtlı SYSVOL yolunu izler. Etki alanı denetleyicisinin birimlerini içeren klasörü seçin. `gpo-analysis -d` diğer kopyaları `Files` ve `Settings` tablolarında listeler ve karşılaştırmaya alınmama nedenlerini `Problems` tablosunda açıklar. Belirli bir çifti karşılaştırmak için `-f` ile `--sysvol` seçeneklerini birlikte kullanın.

İlke dosyaları ve bilgisayarların Grup İlkesi durumu, `parse-file group-policy` ve
`parse-registry group-policy` komutlarının ayrıştırıcılarıyla okunur; bkz.
[dosyalar ve kayıt defteri durumu için Grup İlkesi kılavuzu](../artifacts/group-policy.md).

Hiçbir şeyin şifresi çözülmez: parola karmaları ve veritabanının şifreleme anahtarı hiçbir zaman okunmaz,
Grup İlkesi Tercihleri'ndeki bir `cpassword` ise değeri olmadan, yalnızca var olduğu bildirilerek
raporlanır. Girdiler yalnızca okunur ve çıktı dizini bunların dışında olmalıdır.

## Çıktı tabloları { #output-tables }

Her çalıştırma, biri boş olsa bile aynı 13 tabloyu `GPO-<Table>.csv` (veya `.json` ya da `.jsonl`)
olarak yazar (istek üzerine yalnızca Affected tablosu dışarıda bırakılabilir):

| Tablo | Her satır |
|---|---|
| `GPOs` | Bir GPO: durum, sürümler, uzantılar, WMI filtresi, sahip, her önemli özniteliğin son değişiklik zamanları, bağlantılar, kimlere uygulandığına dair sayılar, SYSVOL ve bilgisayar karşılaştırmaları, etiketler |
| `Links` | Bir etki alanı, OU veya site üzerindeki bir `gPLink` girdisi: bağlantı sırası, etkin, zorlanan, devralmayı engelleme, istemcinin bunu uygulayıp uygulamadığı ve kapsayıcının bağlantılarının son değiştiği zaman |
| `Permissions` | Bir GPO'nun DACL'sindeki bir girdi ve sahibi: Grup İlkesini Uygula, Okuma, GPO'yu düzenleyebilen haklar ve varsayılanlar dışındaki düzenleyiciler |
| `WMIFilters` | Bir WMI filtresi: ad, yazar, sorgular, zamanlar, onu kullanan GPO'lar |
| `Affected` | Bir GPO yarısı ve uygulandığı (veya bir reddetme girdisinin dışarıda bıraktığı) kullanıcı ya da bilgisayar; bağlantı, uygulamayı sağlayan grup zinciri, WMI filtresi tahmini ve bilgisayarın doğrulaması ile birlikte |
| `Changes` | Bir GPO'nun, bağlayan bir kapsayıcının (`gPLink`, `gPOptions`) veya bir WMI filtresinin özniteliği, çoğaltma meta verilerinden: son değiştiği zaman, sürümü ve kaynak etki alanı denetleyicisi |
| `Settings` | SYSVOL'un, bir bilgisayarın Grup İlkesi önbelleğinin veya yerel ilkenin bir GPO klasörü için bir `parse-file group-policy` kaydı; GPO'nun adı ve etiketleriyle birlikte |
| `Files` | Bu klasörlerdeki bir dosya: boyutu, bulunduğu haliyle zamanları ve SHA-256 değeri |
| `AppliedOnHosts` | Toplanan bir bilgisayarın, bilgisayar veya bir kullanıcı için uygulanmış ya da reddedilmiş olarak listelediği bir GPO |
| `Orphans` | Bir kaynakta bulunup diğerinde bulunmayan bir GPO GUID'i |
| `TransactionLogs` | Veritabanının yanındaki işlem günlüğü kümesinden bir dosya |
| `TransactionLogHits` | Bir işlem günlüğünde bulunan bir GPO GUID'i |
| `Problems` | Karşılaşılan bir sorun: veritabanının durumu, eksik günlükler, hasarlı kayıtlar, okunamayan dosyalar |

## İnceleme iş akışı { #investigation-workflow }

1. Önce `GPO-Problems` tablosunu okuyun. Kirli kapatma durumundaki bir veritabanında en son değişiklikler
   eksik olabilir: bkz. [Kirli bir veritabanı](#a-dirty-database).
2. `GPOs` tablosunda yeni ve yakın zamanda değişmiş GPO'ları bulmak için `Created`, `Changed` ve
   `*Changed` sütunlarına göre sıralayın. `Tags` alanını okuyun: `VersionMismatch`, `UnexpectedEditor`,
   `UnregisteredExtension`, `VersionZeroWithSettings`, `InTransactionLog` ve `NoSysvolFolder`
   incelenmeye değer.
3. `Changes` tablosunda önemli öznitelikleri (bir kapsayıcının `gPLink` değeri, `versionNumber`,
   `nTSecurityDescriptor`, `gPCMachineExtensionNames`) her değişikliği yapan etki alanı denetleyicisiyle
   birlikte izleyin.
4. `Permissions` tablosunda `UnexpectedEditor` satırlarını arayın: bir GPO'yu düzenleyebilen ancak
   varsayılan düzenleyiciler arasında olmayan hesaplar.
5. `Settings` tablosunu `ImmediateTask`, `ScheduledTask`, `Script`, `LocalAdminChange`,
   `cpassword`, `UserRight`, `Autostart` ve `DefenderPolicy` etiketlerine göre süzün ve `Changed`
   değerini `Changes` içindeki zamanlarla karşılaştırın.
6. `Orphans` ve `TransactionLogHits` tablolarında yalnızca SYSVOL'un, bir bilgisayarın veya işlem
   günlüklerinin bildiği GPO'ları arayın.
7. `Affected` tablosunda bir GPO'nun kimlere uygulandığına bakın; ardından bunu `HostEvidence` ve
   `AppliedOnHosts` ile ve bilgisayarların Grup İlkesi olay günlükleriyle
   ([Hayabusa](https://github.com/Yamato-Security/hayabusa) ile analiz edilmiş) doğrulayın.
8. GPO oluşturmayı, bağlantı değişikliklerini ve tercih değişikliklerini diğer kanıtlar arasına
   yerleştirmek için bir [birleşik zaman çizelgesi](super-timeline.md) oluşturun.

## Yorumlama sınırları { #interpretation-limits }

- Grup üyelikleri, hesap durumu ve bağlantılar, bir GPO'nun uygulandığı zamana göre değil, veritabanı
  kopyasının alındığı zamana göredir.
- Çoğaltma meta verileri her özniteliğin yalnızca son değişikliğini, sürümüyle (kaç kez değiştiğiyle)
  birlikte verir.
- Bilgisayarların siteleri etki alanı bölümünde kaydedilmez: site bağlantıları listelenir ancak
  çözümlenmez; bu nedenle bir siteye bağlı GPO'nun `Affected` satırı yoktur.
- Geri döngü işleme çözümlenmez. Geri döngü ayarı `Settings` içinde `Loopback` olarak etiketlenir.
- WMI filtreleri yalnızca `Win32_OperatingSystem` ve `Win32_ComputerSystem` üzerindeki basit sorgular için
  bilgisayar nesnesinden tahmin edilir; sonuç bunu belirtir ve kullanıcılar `Unknown` alır. `Fail`
  tahmini olan satır korunur.
- Güvenlik filtrelemesi hesabı, gruplarını (iç içe gruplar, birincil grup), Everyone, Authenticated Users
  gruplarını ve etki alanı denetleyicileri için ENTERPRISE DOMAIN CONTROLLERS ile etki alanının BUILTIN
  gruplarını modeller. Oturum SID'leri (INTERACTIVE, NETWORK, This Organization) modellenmez.
- İstemciler normalde yalnızca GPO'nun AD'deki uzantı listelerinde adı geçen istemci tarafı uzantılarını
  işler; SYSVOL'unda listelenmemiş bir uzantıya ait ayarlar bulunan bir GPO hiç çalışmamış olabilir. Buna
  bilgisayar kanıtları ve Grup İlkesi olay günlükleri karar verir.
- Genel katalog olan bir etki alanı denetleyicisi, ormandaki diğer etki alanlarının yalnızca kısmi öznitelik
  kümesindeki öznitelikleri içeren salt okunur kopyalarını da tutar. Bunların GPO'ları, kapsayıcıları ve
  bağlantıları `PartialReplica` ayarlanmış olarak listelenir, ancak SYSVOL ile veya bilgisayarlarla
  karşılaştırılmaz; kullanıcıları ve bilgisayarları da çözümlenmez. Her etki alanını, kendi etki alanı
  denetleyicilerinden birinin veritabanıyla analiz edin.
- Her etki alanının kendi Default Domain Policy ve Default Domain Controllers Policy GPO'ları vardır ve
  bunların GUID'leri her etki alanında aynıdır; bu nedenle GPO klasörleri ve bilgisayarların girdileri etki
  alanı ve GUID ile eşleştirilir. `SYSVOL\domain\Policies`, etki alanı denetleyicisinin kendi etki alanı
  olarak kabul edilir; `SYSVOL\<domain>\Policies` ve önbellekteki `sysvol\<domain>\Policies` etki alanını
  adlandırır. Bir bilgisayarın girdisi etki alanını GPO'nun `DSPath` değerinden, SYSVOL yolundan veya
  bağlantısından, bunlar yoksa bilgisayarın kendi DN'sinden alır. Veritabanının tam olarak tutmadığı etki
  alanlarına ait girdiler `AppliedOnHosts` içinde `Other domain (not analyzed)` olarak listelenir; bunlar
  sayılmaz ve yetim (orphan) kabul edilmez.

## Kirli bir veritabanı { #a-dirty-database }

Son Grup İlkesi değişiklikleri yalnızca günlüklerde bulunabilir. Juntei önce etki alanı denetleyicisinin kayıt defterinde (`NTDS\Parameters`) belirtilen klasörleri, ardından `ntds.dit` dosyasının bulunduğu klasörü (genellikle `Windows\NTDS`) denetler. Eşleşen bir kayıt defteri yapılandırması yoksa `Windows\Logs` klasörünü de kullanabilir. Kanıtları değiştirmeden günlükleri bellekte yeniden yürütür. Bu işlem güvenli değilse veya `--no-log-replay` kullanırsanız özgün sayfaları okur. Günlüklerde GPO GUID'lerini aramaya devam eder. Bir GUID tek başına işlemin onaylandığını (commit) kanıtlamaz.

Tutarlı bir kopya elde etmek için klasörün tamamının bir kopyasını bir Windows bilgisayarında kurtarın. Bunu
asla özgün kanıt üzerinde çalıştırmayın:

```bat
:: a copy of the NTDS folder: ntds.dit, every edb*.log and edb.chk
esentutl /mh C:\Case\NTDS\ntds.dit
esentutl /r edb /l C:\Case\NTDS /s C:\Case\NTDS /d C:\Case\NTDS
esentutl /mh C:\Case\NTDS\ntds.dit
```

İkinci başlık dökümünde `State: Clean Shutdown` yazmalıdır. Ardından `gpo-analysis` komutunu kurtarılan
kopya üzerinde çalıştırın. Günlükler toplanmadıysa yalnızca onlarda bulunan değişiklikler bu yöntemle geri
getirilemez.

## auto-parse ve super-timeline içinde { #in-auto-parse-and-super-timeline }

[`auto-parse`](auto-parse.md), `ntds.dit` içeren toplanan her bilgisayarda `gpo-analysis` komutunu
`--hosts` tüm kanıtı gösterecek şekilde çalıştırır; böylece toplanan her bilgisayar neyin uygulandığını
doğrular. Tablolar `LateralMovement` içinde `GPO-<Table>.csv` olarak (JSON için
`LateralMovement/GPO/` içinde) `GPO-logs.txt` ile birlikte bulunur. [`super-timeline`](super-timeline.md),
GPO ve WMI filtresi oluşturma ve değiştirme olaylarını ve her özniteliğin son değişikliğini etiketler.
Tercih düzenlemeleri ve her bilgisayarın Grup İlkesi işlemesi, `auto-parse` komutunun her bilgisayar için
ayrıca ayrıştırdığı ilke dosyalarından ve kayıt defteri durumundan gelir.
