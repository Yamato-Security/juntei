# Active Directory'de Grup İlkesi { #group-policy-in-active-directory }

## Grup İlkesi nasıl saklanır { #how-group-policy-is-stored }

Bir Grup İlkesi nesnesi (GPO) iki bölümden oluşur:

- **Grup İlkesi kapsayıcısı** (GPC): Active Directory'nin etki alanı bölümünde,
  `CN=Policies,CN=System,<domain>` altında bulunan bir `groupPolicyContainer` nesnesidir. GPO'nun adını
  (GUID'ini), görünen adını, durumunu (`flags`: 1 kullanıcı ayarlarını, 2 bilgisayar ayarlarını devre dışı
  bırakır), sürümünü (`versionNumber`: üst 16 bitte kullanıcı sürümü, alt 16 bitte bilgisayar sürümü), her
  yarının ihtiyaç duyduğu istemci tarafı uzantılarını (`gPCMachineExtensionNames`,
  `gPCUserExtensionNames`), WMI filtresini (`gPCWQLFilter`) ve izinlerini tutar;
- **Grup İlkesi şablonu** (GPT): SYSVOL içinde, her etki alanı denetleyicisine çoğaltılan bir
  `Policies\{GUID}\` klasörüdür. `GPT.INI` dosyasını (aynı sürüm) ve ayarları tutar: `Registry.pol`,
  betikler, `GptTmpl.inf` güvenlik şablonu, Grup İlkesi Tercihleri XML dosyaları ve yazılım yükleme
  paketleri.

Bir GPO bağlanana kadar hiçbir şey yapmaz. Bir etki alanının, OU'nun veya sitenin `gPLink` özniteliği,
GPO'larını `[LDAP://<GPO DN>;<options>]` girdileri olarak listeler: 1 seçeneği bir bağlantıyı devre dışı
bırakır, 2 seçeneği onu zorlar. Son girdinin bağlantı sırası 1'dir, yani önceliği en yüksektir. Bir
kapsayıcıda `gPOptions` 1 olması devralmayı engeller: üstteki kapsayıcıların bağlantıları, zorlananlar
dışında artık uygulanmaz. Bir bilgisayar veya kullanıcı, kendi etki alanındaki ve üzerindeki her OU'daki
bağlantıların kapsamındadır; Grup İlkesi istemcisi `CN=Users` ve `CN=Computers` gibi `CN=`
kapsayıcılarındaki bağlantıları okumaz.

Kapsamdaki bir GPO bir hesaba yalnızca izinleri o hesaba hem **Okuma** hakkını hem de **Grup İlkesini
Uygula** genişletilmiş hakkını veriyorsa (güvenlik filtrelemesi) ve bir WMI filtresi varsa filtrenin her
sorgusu bilgisayarda bir sonuç döndürüyorsa uygulanır. Varsayılan olarak Authenticated Users her iki
hakka da sahiptir; Domain Admins, Enterprise Admins ve SYSTEM ise GPO'yu düzenleyebilir.

<span class="evidence-strength">En iyi sonuç:</span> veritabanı, kopyanın alındığı an itibarıyla hangi
GPO'ların bulunduğunu, nasıl bağlandıklarını, onları kimlerin uygulayıp düzenleyebileceğini ve her
özniteliğin en son ne zaman değiştiğini söyler. Bu kurallara göre hangi hesapların kapsamda olduğunu
gösterir; bir GPO'nun bir bilgisayarda gerçekten çalıştığını ise o bilgisayarın kendi kanıtları gösterir.

## Bilgisayarlar neyi kaydeder { #what-the-computers-record }

Her bilgisayar son Grup İlkesi işlemesinin sonucunu `SOFTWARE` kovanında,
`Microsoft\Windows\CurrentVersion\Group Policy` altında kaydeder:

| Anahtar | İçerdiği |
|---|---|
| `State\Machine` ve `State\<user SID>` | Son işleme sırasında hesabın DN'si ve sitesi, işlemenin başlangıcı ve bitişi (`Extension-List\{00000000-…}`) |
| `State\…\GPO-List\<n>` | İşlenen her GPO: GUID'i, görünen adı, sürümü ve bağlantısı; güvenlik filtrelemesiyle (`AccessDenied`) veya WMI filtresiyle (`WQLFilterPass`) reddedilip reddedilmediği |
| `History\{CSE}\<n>` ve `Shadow\{CSE}\<n>` | Her istemci tarafı uzantısının bilgisayara uyguladığı GPO'lar |
| `NTUSER.DAT`: `Software\Microsoft\Windows\CurrentVersion\Group Policy\History\{CSE}\<n>` | Bir kullanıcı için aynı bilgi |

Grup İlkesi önbelleği (`C:\Windows\System32\GroupPolicy\DataStore\<n>\sysvol\<domain>\Policies\{GUID}\`),
bir bilgisayarın uyguladığı GPO klasörlerinin kopyalarını tutar; `C:\Windows\System32\GroupPolicy\` ise
yerel ilkeyi içerir. Juntei bunları SYSVOL gibi okur.
[Dosyalar ve kayıt defteri durumu için Grup İlkesi kılavuzu](group-policy.md) bu anahtarları ve dosyaları
açıklar; `gpo-analysis` bunları aynı ayrıştırıcılarla okur. Olay günlüğündeki karşılığı
`Microsoft-Windows-GroupPolicy/Operational` günlüğüdür: 5312 ve 5313 olayları uygulanan GPO'ları ve
filtrelenenleri `Denied (WMI Filter)` veya `Denied (Security)` gibi nedenleriyle listeler. Bu günlüğü
[Hayabusa](https://github.com/Yamato-Security/hayabusa) ile analiz edin; `gpo-analysis` olay günlüklerini
okumaz.

## Konum ve toplama { #location-and-collection }

```text
C:\Windows\NTDS\ntds.dit, edb.log, edbNNNNN.log, edb.chk
C:\Windows\Logs\edb*.log
C:\Windows\SYSVOL\domain\Policies\{GUID}\
C:\Windows\SYSVOL_DFSR\domain\Policies\{GUID}\
C:\Windows\System32\config\SOFTWARE
C:\Users\<user>\NTUSER.DAT
C:\Windows\System32\GroupPolicy\
```

Veritabanının klasörü farklı olabilir (yolu, etki alanı denetleyicisinin `SYSTEM` kovanında,
`Services\NTDS\Parameters` altındadır). Klasörün tamamını toplayın: etki alanı denetleyicisi çalışırken
veritabanı açıktır ve en yeni değişiklikleri veritabanına yazılana kadar yalnızca işlem günlüklerinde
bulunur. SYSVOL'u aynı etki alanı denetleyicisinden, diğer bilgisayarlardan da `SOFTWARE` ve `NTUSER.DAT`
kovanlarını işlem günlükleriyle birlikte ve `System32\GroupPolicy` klasörünü toplayın. Günlükleri yeniden
oynatılmamış bir kopya için bkz. [Kirli bir veritabanı](../commands/gpo-analysis.md#a-dirty-database).

Aynı anahtar, işlem günlüklerinin (`Database log files path`) ve denetim noktasının (`DSA Working Directory`) klasörlerini de belirtir; bunlar başka bir birimde olabilir. Bunları da toplayın. Toplanan verilerde `SYSTEM` kovanı varsa Juntei günlükleri orada bulur.

## Tabloları okuma { #reading-the-tables }

### GPOs { #gpos }

- `Domain`, GPO'nun etki alanıdır. `PartialReplica`, başka bir etki alanına ait bir GPO'nun genel
  katalogdaki salt okunur kopyasını işaretler: bu kopya listelenir, ancak sayıları ile SYSVOL ve bilgisayar
  sütunları boş kalır (bkz. [gpo-analysis](../commands/gpo-analysis.md) sayfasının yorumlama sınırları).
- `Status`, `Flags`, `VersionNumber`, `UserVersion` ve `ComputerVersion`, AD'de tutulduğu haliyledir.
  Sürümü 0 olan bir yarının istemci için ayarı yoktur (`HalfEmpty` bunun dışarıda bıraktığı hesapları
  sayar).
- `MachineExtensions` ve `UserExtensions`, yarıların ihtiyaç duyduğu istemci tarafı uzantılarının adlarını
  verir. Bir istemci normalde yalnızca bunları çalıştırır.
- `Created` ve `Changed`, `whenCreated` ve `whenChanged` değerleridir. `VersionChanged`, `FlagsChanged`,
  `PermissionsChanged`, `MachineExtensionsChanged`, `UserExtensionsChanged`,
  `WMI-FilterLinkChanged`, `FileSysPathChanged` ve `NameChanged`, çoğaltma meta verilerinden alınan her
  özniteliğin son değişikliğidir; bunların en sonuncusunu `LastChangeDC` yapmıştır.
- `Links` etkin bağlantıları sayar, `LinkedTo` her bağlantıyı listeler. `InScopeUsers` ve
  `InScopeComputers` bağlantıların altındaki hesapları, `AffectedUsers` ve `AffectedComputers` ise GPO'nun
  uygulandığı hesapları sayar. `DeniedBySecurityFiltering`, `NotGranted`, `HalfDisabled` ve `HalfEmpty`
  diğerlerini, `WMI-FilterPass`, `WMI-FilterFail` ve `WMI-FilterUnknown` ise WMI filtresi tahminlerini
  sayar.
- SYSVOL ile: `SysvolFolder`, `SysvolVersion` (yarılarıyla birlikte) ve `VersionMismatch`; AD'dekinden
  farklı bir `GPT.INI` sürümü, SYSVOL'un Grup İlkesi araçları kullanılmadan düzenlendiği anlamına gelebilir.
  `UnregisteredExtensions`, SYSVOL içeriğinin ihtiyaç duyduğu ama AD'nin listelemediği uzantıları listeler.
- Toplanan bilgisayarlarla: `CacheVersions` (her bilgisayarın önbelleğindeki sürüm), `HostsApplied`,
  `HostsDenied`, `HostsNotListed` ve `HostVersions`; `HostVersionDiffers`, AD'dekinden farklı bir sürümü
  uygulamış bilgisayarları sayar ve bir değişikliği tarihlendirmeye yardımcı olur.
- `Tags`: `VersionMismatch`, `NoSysvolFolder`, `Unlinked`, `UnexpectedEditor`, `Deleted`,
  `HostVersionDiffers`, `InTransactionLog`, `UnregisteredExtension`, `VersionZeroWithSettings`,
  `PartialReplica`.

### Bağlantılar (Links) { #links }

Her `gPLink` girdisi için, saklandığı sırayla (`Position`) bir satır. `LinkOrder`, GPMC'nin gösterdiği
sıradır (1 = en yüksek öncelik, son girdi). `LinkEnabled`, `Enforced`, `BlockInheritance` (kapsayıcının
`gPOptions` değeri) ve istemcinin bağlantıyı kullanıp kullanmadığını belirten `Applies`: silinmiş
kapsayıcılardaki ve `CN=` kapsayıcılarındaki bağlantılar, devre dışı bağlantılar ve eksik ya da silinmiş
GPO'lara giden bağlantılar uygulanmaz; site bağlantılarına ise çevrimdışı karar verilemez. `DuplicateLink`,
aynı `gPLink` içinde yeniden listelenen bir GPO'yu işaretler (yalnızca ilk girdisi geçerlidir).
`PartialReplica`, başka bir etki alanının genel katalogdaki kopyasına ait bir kapsayıcıdaki ya da böyle bir
kopyanın GPO'suna giden ve analiz edilmeyen bir bağlantıyı işaretler; veritabanının tutmadığı bir etki
alanının GPO'suna giden bağlantının hedefi `GPO of another domain` olur.
`LinksChanged`, `LinksChangedOn` ve `LinksVersion` kapsayıcının `gPLink` değerinin son değişikliğidir;
`BlockInheritanceChanged` ise `gPOptions` değerinin son değişikliğidir.

### İzinler (Permissions) { #permissions }

Her DACL girdisi için sırayla bir satır ve sahip için bir satır. `ApplyGroupPolicy` ve `Read`, girdinin
güvenlik filtrelemesinin ihtiyaç duyduğu hakları verip vermediğini; `CanEdit` ve `EditRights` ise hak
sahibinin (trustee) GPO'yu değiştirmesine (yazma, oluşturma, silme, izinleri veya sahibi değiştirme) izin
verip vermediğini söyler. `UnexpectedEditor`, Domain Admins, Enterprise Admins, SYSTEM ve CREATOR OWNER
dışındaki bir düzenleyiciyi veya bunlar, Administrators grubu, Group Policy Creator Owners ve onun üyeleri
dışındaki bir sahibi işaretler. `Inherit only` olarak işaretlenen girdiler GPO'nun kendisine uygulanmaz.
Bir GPO'nun ayarlarını düzenlemek, SYSVOL klasörüne yazma erişimi de gerektirir; veritabanı bunu kaydetmez.

### Etkilenenler (Affected) { #affected }

Her GPO yarısı ve hesap için bir satır: bilgisayarlar için bilgisayar ayarları, kullanıcılar için kullanıcı
ayarları. `Status`, `Applies` veya bir reddetme girdisi hesabı dışarıda bıraktığında
`Denied (Apply Group Policy)` ya da `Denied (Read)` olur (hak verilmemiş ama reddedilmemiş hesaplar
yalnızca sayılır). `Precedence`, hesaba uygulanan GPO'ları sıralar (çakışmalarda 1 kazanır). `Link`, `LinkOrder`,
`LinkEnforced`, `Inheritance` ve `AllLinks`, GPO'nun hesaba nasıl ulaştığını; `AllowedBy` ve
`AllowedChain` ise Grup İlkesini Uygula hakkını hangi hak sahibinin ve hangi gruplar üzerinden verdiğini
söyler, örneğin `alice -> CORP\Helpdesk -> CORP\IT`. `WMI-FilterResult`; `Pass (estimated from AD)`,
`Fail (estimated from AD)`, `Unknown: <reason>` veya `No WMI filter` değerlerinden biridir ve
`WMI-FilterBasis` karşılaştırılan değerleri listeler. `HostEvidence`; `Confirmed applied`,
`Denied on host (security filtering)`, `Denied on host (WMI filter)`, `Disabled on host`,
`Applied earlier (extension history only)`, `Not in the host's applied list` veya `No host evidence`
değerlerinden biridir ve `AD-Version` ile karşılaştırılan `HostVersion` ve `HostVersionStatus` ile
birlikte gelir.

### Değişiklikler (Changes) { #changes }

Bir GPO'nun, bağlayan bir kapsayıcının (yalnızca `gPLink`, `gPOptions`) veya bir WMI filtresinin her
özniteliği için bir satır. `Version`, özniteliğin değişiklik sayısını verir (1: ayarlandığından beri hiç
değişmemiştir). `Changed` ve `OriginatingDC`, son değişikliğin ne zaman ve nerede yapıldığını söyler.
Etki alanı denetleyicisine sonradan yeni bir çağırma kimliği (invocation ID) verilmişse (bir geri
yüklemeden veya bir sanal makine anlık görüntüsüne geri dönüldükten sonra) `InvocationState` değeri
`retired` olur ve `InvocationRetiredTime` ile birlikte gelir.

### Ayarlar (Settings) ve dosyalar (Files) { #settings-and-files }

`Settings`, her GPO klasörü için `parse-file group-policy` kayıtlarını aynı sütunlarla içerir (bkz.
[Grup İlkesi dosyaları](group-policy.md#files)); bu sütunlar `Host` (önbelleğin veya yerel ilkenin
bilgisayarı) ve `GPO` (GPO'nun AD'deki adı) sütunlarından sonra, `Tags` sütunundan önce gelir.
`RecordType` neyin okunduğunu söyler: `Preference` (öğe `Section` içinde, bir görevin `Command` ve
`Parameters` değerleriyle), `Script`, `RegistryPolicy`, `SecurityTemplate`, `PolicyMetadata` vb.
`Changed`, bir tercih öğesinin son değiştirildiği zamandır; MS-GPPREF'e göre UTC'dir. `Tags` bir ayarın
ne olduğunu adlandırır (`ImmediateTask`, `ScheduledTask`, `Script`, `LocalAdminChange`, `LocalAccount`,
`LocalGroup`, `cpassword`, `UserRight`, `GroupMembership`, `Service`, `FileCopy`, `Autostart`,
`DefenderPolicy`, `FirewallPolicy`, `CredentialSetting`, `RemoteDesktop`, `Loopback`, `Shortcut`,
`DriveMap`); niyet hakkında hiçbir şey söylemez. `Files`, klasörlerdeki her dosyayı `Source`
(`SYSVOL`, `SYSVOL (DfsrPrivate copy)`, `GP cache on <computer>` veya `Local policy on <computer>`),
SHA-256 değeri, toplanan kopyanın zamanları ve `ExecutableOrScript` ile `SoftwareInstallation`
etiketleriyle listeler; dosyaların kendi NTFS zamanları için birimin `$MFT` dosyasını kullanın.

### AppliedOnHosts, Orphans ve işlem günlükleri { #appliedonhosts-orphans-and-the-transaction-logs }

`AppliedOnHosts`, `parse-registry group-policy` kayıtlarından alınarak bir bilgisayarın listelerindeki
(`List`: `State`, `History`, `Shadow`, `DataStore`, `User History`) her GPO için bir satır içerir; GPO'nun
`Domain` değeri, AD'dekiyle karşılaştırılan uygulanmış sürüm, bağlantı, bilgisayarın sitesi, anahtarın son
yazılma zamanı ve son işleme zamanları da yer alır. `InAD` değeri `Yes`, `Deleted`, `No` ya da
veritabanının tam olarak tutmadığı bir etki alanına ait GPO için `Other domain (not analyzed)` olur.
`Orphans`, GPO'nun `Domain` değeriyle birlikte `SYSVOL folder without a GPO in ntds.dit`,
`SYSVOL folder of a deleted GPO`,
`GPO without a SYSVOL folder`, `Link to a GPO that isn't in ntds.dit`, `Link to a deleted GPO`,
`Applied on a host but not in ntds.dit` ve `In a host's Group Policy cache but not in ntds.dit`
durumlarını listeler. Kötü amaçlı bir GPO için böyle bir satır tek kanıt olabilir. `TransactionLogHits`,
her GPO GUID'ini her işlem günlüğünde UTF-16 ve ASCII olarak sayar; `ntds.dit` içinde bulunmayan bir GUID
için GPO'nun nesnesi yalnızca yeniden oynatılmamış günlükte bulunuyor olabilir.

## Analist için uyarılar { #analyst-cautions }

- Tablolar veritabanı kopyasını yansıtır. Kaldırılmış grup üyelikleri, önceki bağlantılar ve önceki
  değerler kaybolmuştur; çoğaltma meta verileri her özniteliğin yalnızca son değişikliğini saklar.
- Bir etki alanı denetleyicisinin saati ve çoğaltma gecikmesi tüm dizin zamanlarını etkiler.
  `OriginatingDC` değişikliği yapan hesabı değil, değişikliğin yapıldığı etki alanı denetleyicisini
  adlandırır; hesabı Security olay günlüğü (dizin değişikliklerinin denetimi açıkken 5136 olayı)
  gösterebilir.
- `Affected` kapsamı çevrimdışı olarak tahmin eder. Siteler, geri döngü işleme, öğe düzeyi hedefleme ve
  WMI filtrelerinin çoğu belirlenemez; kapalı veya çevrimdışı olan bir bilgisayar da hiçbir şey
  uygulamamıştır.
- GPP `cpassword` değerleri, Microsoft'un yayımladığı bir anahtarla şifrelenmiştir (MS14-025): tarihi ne
  olursa olsun her `cpassword` satırını açığa çıkmış bir kimlik bilgisi olarak değerlendirin.
- Silinen GPO'lar temizlenene kadar az sayıda öznitelikle `CN=Deleted Objects` içinde kalır; SYSVOL
  klasörleri genellikle onlarla birlikte silinir.
