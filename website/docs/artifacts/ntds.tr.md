# Active Directory Hesapları { #active-directory-accounts }

## Veritabanının kaydettikleri { #what-the-database-records }

Bir etki alanı denetleyicisi, Active Directory kopyasını bir ESE veritabanı olan `ntds.dit` içinde tutar. Etki
alanındaki her nesne, veritabanının `datatable` tablosunda bir satırdır: kullanıcılar, bilgisayarlar, gruplar,
yönetilen hizmet hesapları, güven hesapları ve diğer etki alanlarının hesaplarını ve iyi bilinen kimlikleri
temsil eden yabancı güvenlik sorumluları. Bir genel katalog, ormandaki diğer etki alanlarının salt okunur kısmi
bir kopyasını da tutar. Grup üyelikleri `link_table` tablosunun satırlarıdır; her grubun `member`
özniteliğindeki her değer için bir satır bulunur.

`parse-ese ntds`, silinmiş olanlar dahil veritabanındaki her güvenlik sorumlusunu şu bilgilerle listeler:

- kimliği: hesap adı, UPN, SID, RID, ayırt edici ad ve nesne GUID'i
- hesap durumu: adlarıyla `userAccountControl` bayrakları, `adminCount`, birincil grup, grup kapsamı ve türü,
  SPN'ler ve yetki devri (delegation)
- açıklaması, ana bilgisayar adı ve işletim sistemi
- zamanları: oluşturulma, değiştirilme, parolanın ayarlanması, iki tür son oturum açma, son hatalı parola, son
  kullanma ve silinme
- adları ve SID'leriyle doğrudan grup üyelikleri ve her birinin eklendiği zaman; ayrıca sonradan kaldırılan
  üyelikler ve kaldırılma zamanları

Şu gibi sorulara yanıt verir: bir izinsiz girişin çevresinde hangi hesaplar oluşturuldu veya silindi, hangi
hesaplar yetki devredebilir, hangileri `adminCount` ile korumalı olarak işaretlenmiş, hangi hesaplar bu etki
alanı denetleyicisinde ne zaman oturum açtı ve kim, ne zaman ayrıcalıklı bir gruba eklendi.

Parola karmaları, parola geçmişleri, Kerberos anahtarları, güven parolaları ve diğer sırlar hiçbir zaman
okunmaz. Bkz. [Sırlar](#secrets).

## Konum ve toplama { #location-and-collection }

```text
C:\Windows\NTDS\ntds.dit, edb.log, edbNNNNN.log, edb.chk
C:\Windows\Logs\edb*.log
C:\Windows\System32\config\SYSTEM
```

Veritabanının klasörü farklı olabilir: etki alanı denetleyicisinin `SYSTEM` kovanı bu klasörü, başka bir
birimde olabilecek işlem günlüklerinin ve denetim noktasının klasörleriyle birlikte
`Services\NTDS\Parameters` altında belirtir. Klasörün tamamını günlüklerle birlikte toplayın. Etki alanı
denetleyicisi çalışırken veritabanı açıktır; bu nedenle bir birim gölge kopyasından alınan kopya genellikle
kirlidir: en yeni değişiklikleri yalnızca günlüklerdedir. Juntei bunları
[ESE Günlüklerinin Yeniden Oynatılması](../commands/ese-recover.md) bölümünde anlatıldığı gibi bellekte yeniden
oynatır. Medyadan yükleme için alınmış bir kopya (`ntdsutil ifm`) zaten tutarlıdır.

Veritabanı, etki alanındaki tüm parola karmalarını `SYSTEM` kovanında tutulan bir anahtarla şifrelenmiş olarak
içerir. Juntei bunları hiçbir zaman okumaz, ancak dosya onları yine de içerir: dosyayı kanıtların en hassas
parçası olarak saklayın ve paylaşın.

Her etki alanı denetleyicisinin kendi kopyası vardır. Çoğaltılan öznitelikler, çoğaltma tamamlandığında
denetleyiciler arasında aynıdır; `lastLogon` ve `badPasswordTime` gibi çoğaltılmayan öznitelikler ise farklıdır.
Bu yüzden oturum açmalar önemliyse tüm etki alanı denetleyicilerini toplayın.

Bir AD LDS (ADAM) örneği dizinini `adamntds.dit` içinde tutar. Şemasında hesap öznitelikleri bulunmadığından
`parse-ese ntds` nesnelerini listelemek yerine onu okunmadı olarak bildirir.

## Analist için uyarılar { #analyst-cautions }

- **Zamanların anlamları farklıdır.** `Created`, `PasswordLastSet`, `LastLogonTimestamp`,
  `AccountExpiration` ve `DeletionTime` çoğaltılır: her etki alanı denetleyicisinde değer aynıdır.
  `LastLogon` ve `BadPasswordTime` yalnızca bu etki alanı denetleyicisine aittir; `Changed` ise bu etki alanı
  denetleyicisinin nesneyi en son yazdığı zamandır, değişiklik çoğaltma yoluyla gelmiş olsa bile.
- **`LastLogonTimestamp` geriden gelir.** Windows bu değeri yalnızca saklanan değer
  `msDS-LogonTimeSyncInterval` süresinden (varsayılan olarak 14 gün, eksi en fazla 5 günlük rastgele bir pay)
  daha eskiyse günceller; bu nedenle son oturum açmanın 14 güne kadar gerisinde olabilir. Eskimiş hesapları
  bulmak içindir, bir oturum açmayı tarihlemek için değil.
- **Boş bir zaman 0 anlamına gelebilir.** Windows, hiç gerçekleşmemiş bir oturum açma veya hatalı parola için ve
  hiç gelmeyecek bir `accountExpires` için 0 yazar; 0x7FFFFFFFFFFFFFFF de aynı anlama gelir. Juntei bunları
  1601 veya 30828 yazmak yerine boş bırakır. 0 olan bir `PasswordLastSet`, parolanın hiç ayarlanmadığı veya
  bir sonraki oturum açmada değiştirilmesi gerektiği anlamına gelir.
- **Silinen nesneler öznitelik kaybeder.** AD Geri Dönüşüm Kutusu yoksa silinen bir nesne, yalnızca bazı
  öznitelikleri (bunlar arasında SID'i, hesap adı ve son üst kapsayıcısı) koruyan bir mezar taşına (tombstone)
  dönüşür ve grup üyeliklerini kaybeder. Geri Dönüşüm Kutusu varsa silinen nesne, silinmiş nesne ömrü boyunca
  (varsayılan olarak 180 gün) özniteliklerini korur ve ardından mezar taşına dönüşür. Mezar taşları, mezar
  taşı ömrü (varsayılan olarak 180 gün) dolduktan sonra kaldırılır. `Deleted` her iki durumda da `true`
  olur.
- **Kısmi bir kopya kısmidir.** Bir genel katalogdaki başka bir etki alanının kopyası yalnızca kısmi öznitelik
  kümesindeki öznitelikleri tutar. Varsayılan olarak bu küme `PasswordLastSet`, `LastLogon`,
  `BadPasswordTime`, `AdminCount` ve işletim sistemini dışarıda bırakır ve üyelerini yalnızca evrensel gruplar
  korur. `PartialReplica` bu güvenlik sorumlularını işaretler; geri kalanı için diğer etki alanının kendi etki
  alanı denetleyicisini okuyun.
- **Üyelik zamanları bağlı değer çoğaltmasını gerektirir.** Orman bağlı değer çoğaltmasını (Windows Server
  2003 orman işlev düzeyi) kullanmaya başlamadan önce eklenen üyeliklerin zamanı yoktur. Kaldırılan bir
  üyelik, mezar taşı ömrü dolana kadar veritabanında kalır.
- **`adminCount` kendiliğinden temizlenmez.** Bir hesap korumalı bir grupta bulunduğunda 1 olarak ayarlanır ve
  hesap gruptan çıktığında Windows bu değeri temizlemez. Mevcut üyeliği değil, bir ipucunu gösterir.
- **Yetki devri ayarı bir yapılandırmadır.** Kerberos'un hesap için neye izin verdiğini söyler, yetki devrinin
  kullanıldığını değil. Kullanımı için etki alanı denetleyicilerinin Security olay günlüklerini (4769 ve 4624
  olayları) inceleyin.
- **Grup üyelikleri doğrudandır.** İç içe gruplar yoluyla gelen üyelikler ve birincil grup genişletilmez:
  `MemberOf` alanını izleyerek grupların kayıtlarına gidin ve `PrimaryGroup` alanını okuyun.

## Juntei ile ayrıştırma { #parse-with-juntei }

```text
Usage: juntei parse-ese ntds <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find ntds.dit
  -f, --file <FILE>      Parse one ntds.dit
      --no-log-replay    Read the database without replaying its transaction logs

Output:
  -o, --output <FILE>       Save every security principal
  -t, --output-type <TYPE>  csv, json or jsonl
  -C, --clobber             Overwrite an existing output
```

```bash
juntei parse-ese ntds -f NTDS/ntds.dit -o accounts.csv
juntei parse-ese ntds -d evidence/ -o accounts.jsonl -t jsonl
juntei parse-ese ntds -f NTDS/ntds.dit -t jsonl | jq 'select(.Delegation | index("unconstrained"))'
```

Varsayılan dosya biçimi CSV'dir. `-t json` veya `-t jsonl` verilip `-o` verilmezse kayıtlar stdout'a yazılır.
İki seçenek de verilmezse yalnızca bir özet gösterilir:

```text
Databases read: 1
Domain controllers: KINGSLANDING
Domains: sevenkingdoms.local, north.sevenkingdoms.local (partial replica)
Security principals: 183 (31 users, 1 computer, 2 domain controllers, 3 trust accounts, 102 groups, 44 foreign security principals)
Deleted: 3
From global catalog partial replicas: 72
Group memberships: 48 in effect, 1 removed
Problems: 0
```

Özet ayrıca günlüklerin yeniden oynatılıp oynatılmadığını belirtir ve AD LDS veritabanlarını, Active Directory
veritabanı olmayan dosyaları ve sorunları listeler. Var olan çıktının üzerine yazmak için `-C` ekleyin. Çıktı,
`-C` ile bile hiçbir zaman girdi dosyalarından birinin üzerine yazılmaz.

Juntei her güvenlik sorumlusu için bir kayıt yazar; veritabanlarını sırayla, her birinin içinde de
veritabanındaki sırayla işler. Tür, nesnenin sınıflarından ve hesaplar için `userAccountControl` değerinden
gelir: `server_trust_account` bayrağı olan bir bilgisayar etki alanı denetleyicisidir,
`partial_secrets_account` bayrağı olan bir bilgisayar salt okunur etki alanı denetleyicisidir ve
`interdomain_trust_account` bayrağı olan bir kullanıcı güven hesabıdır. Kişiler ve `trustedDomain` nesneleri
gibi diğer sınıflardaki nesneler güvenlik sorumlusu değildir ve dışarıda bırakılır.

Tamamen okunamayan bir veritabanında okunan kısım korunur: kesik veya hasarlı bir dosya, okunabilen
sayfalardaki güvenlik sorumlularını ya da dosyanın neden bir Active Directory veritabanı olmadığını açıklayan
bir mesajı verir. Juntei hasar yüzünden hiçbir zaman durmaz.

## Çıktı alanları { #output-fields }

Listeler CSV'de `|` ile birleştirilir; JSON ve JSONL'de dizidir. Zamanlar RFC 3339 biçiminde ve UTC'dir.

| Alan | Yorumlama |
|---|---|
| `Domain` | Güvenlik sorumlusunun ait olduğu etki alanının DNS adı. Yapılandırma bölümündeki iyi bilinen güvenlik sorumluları için boş. |
| `AccountName` | `sAMAccountName`. Bilgisayar, yönetilen hizmet ve güven hesaplarının adı `$` ile biter. Yabancı güvenlik sorumluları için boş. |
| `UserPrincipalName` | Ayarlanmışsa `userPrincipalName`. |
| `ObjectType` | `User`, `Computer`, `Domain controller`, `Read-only domain controller`, `Managed service account`, `Group managed service account`, `Delegated managed service account`, `Trust account`, `Group` veya `Foreign security principal`. |
| `ObjectClass` | Nesnenin en özel sınıfı; örneğin `user`, `inetOrgPerson`, `computer` veya `msDS-GroupManagedServiceAccount`. |
| `SID` | `objectSid`. |
| `RID` | İki veya daha fazla alt yetkilisi olan SID'ler için SID'in göreli tanımlayıcısı. |
| `DistinguishedName` | Veritabanının ağacından oluşturulan, virgülleri ve diğer özel karakterleri kaçışlanmış nesne DN'si. Silinmiş bir nesnenin DN'si `CN=Deleted Objects` altındadır ve adında `\0ADEL:<GUID>` bulunur. |
| `ObjectGUID` | `objectGUID`. |
| `Deleted` | Silinmiş bir nesne (`isDeleted`), yani bir mezar taşı veya Geri Dönüşüm Kutusu'ndaki bir nesne için `true`. |
| `Enabled` | `userAccountControl` içinde `disabled` varsa `false`. Gruplar ve yabancı güvenlik sorumluları için boş. |
| `UserAccountControlFlags` | Adlarıyla `userAccountControl` bayrakları: `script`, `disabled`, `home_directory_required`, `locked_out`, `password_not_required`, `password_cant_change`, `encrypted_text_password_allowed`, `temporary_duplicate_account`, `normal_account`, `interdomain_trust_account`, `workstation_trust_account`, `server_trust_account`, `dont_expire_password`, `mns_logon_account`, `smartcard_required`, `trusted_for_delegation`, `not_delegated`, `use_des_key_only`, `dont_require_preauth`, `password_expired`, `trusted_to_auth_for_delegation`, `no_auth_data_required`, `partial_secrets_account` ve `use_aes_keys`. Diğer bitler onaltılık olarak yazılır. Windows `locked_out` ve `password_expired` değerlerini sorgulandığında hesaplar ve saklanan değerde güncel tutmaz. |
| `UserAccountControl` | Saklanan değer, sayı olarak. |
| `AdminCount` | `adminCount`: hesap korumalı bir gruptaysa veya bulunmuşsa 1. |
| `PrimaryGroupID` | `primaryGroupID`: hesabın birincil grubunun RID'i (513 Domain Users, 515 Domain Computers, 516 Domain Controllers). |
| `PrimaryGroup` | Veritabanında bulunuyorsa birincil grubun adı. |
| `GroupType` | Bir grubun kapsamı ve türü: `builtin`, `global`, `domain_local` veya `universal` (ve `app_basic` ya da `app_query`), ardından `security` veya `distribution`. |
| `ServicePrincipalNames` | `servicePrincipalName`. SPN'si olan bir kullanıcı hesabı için herhangi bir etki alanı kullanıcısı hizmet bileti isteyebilir. |
| `Delegation` | `unconstrained` (`trusted_for_delegation`), `protocol_transition` (`trusted_to_auth_for_delegation`), `constrained` (`msDS-AllowedToDelegateTo` ayarlı) ve `resource_based` (`msDS-AllowedToActOnBehalfOfOtherIdentity` ayarlı). |
| `AllowedToDelegateTo` | `msDS-AllowedToDelegateTo` özniteliğinden, kısıtlı yetki devrinin hizmetleri. |
| `AllowedToActOnBehalfOf` | `msDS-AllowedToActOnBehalfOfOtherIdentity` içindeki doğrudan kaynak tabanlı temsil adayları `name (SID)` veya SID olarak gösterilir. Juntei denetim erişimi hakkını ve geçerli doğrudan retleri kontrol eder. Grup üyeliği ve koşullu izinler etkin erişimi değiştirebilir. |
| `Description` | `description`. |
| `HostName` | Bir bilgisayarın `dNSHostName` değeri. |
| `OperatingSystem`, `OperatingSystemVersion` | Bir bilgisayarın `operatingSystem` ve `operatingSystemVersion` değerleri, bilgisayarın bunları en son yazdığı haliyle. |
| `Created` | `whenCreated`: nesnenin, onu oluşturan etki alanı denetleyicisinde oluşturulduğu zaman (tam saniye). |
| `Changed` | `whenChanged`: bu etki alanı denetleyicisinin nesneyi en son yazdığı zaman (tam saniye). |
| `PasswordLastSet` | `pwdLastSet`. 0 için boş: parola hiç ayarlanmamış veya bir sonraki oturum açmada değiştirilmesi gerekiyor. |
| `LastLogon` | `lastLogon`: bu etki alanı denetleyicisinin işlediği son oturum açma. Çoğaltılmaz. |
| `LastLogonTimestamp` | `lastLogonTimestamp`: çoğaltılan, 14 güne kadar geride olabilen bir son oturum açma. |
| `BadPasswordTime` | `badPasswordTime`: bu etki alanı denetleyicisine karşı denenen son hatalı parola. Çoğaltılmaz. |
| `AccountExpiration` | Bir tarihse `accountExpires`. 0 ve "hiçbir zaman" (0x7FFFFFFFFFFFFFFF) için boş. |
| `DeletionTime` | Nesnenin silindiği zaman: nesnenin silindiği etki alanı denetleyicisinden gelen, `isDeleted` özniteliğinin çoğaltma meta verilerindeki zaman (tam saniye). |
| `LastKnownParent` | Silinmiş bir nesnenin silinmeden önceki kapsayıcısı. |
| `MemberOf`, `MemberOfSID` | Güvenlik sorumlusunun şu anda doğrudan üyesi olduğu gruplar, ad ve SID ile. Adlar, etki alanı güvenlik sorumluları için `DOMAIN\name`, yerleşik gruplar için `BUILTIN\name` biçimindedir; iyi bilinen kimlikler Windows'un gösterdiği gibi yazılır. |
| `MemberOfAddedTime` | `MemberOf` içindeki her grup için üyeliğin en son eklendiği zaman (`member` değerinin çoğaltma meta verileri). Bağlı değer çoğaltmasından önce eklenen bir üyelik için boş. |
| `RemovedFrom`, `RemovedFromSID` | Güvenlik sorumlusunun kaldırıldığı ve kaldırılan değerlerini veritabanının hâlâ tuttuğu gruplar. Hiçbir herkese açık örnekte bulunmayan devre dışı bırakılmış bir değer (`link_deactivetime`) de burada listelenir. |
| `RemovedFromAddedTime` | `RemovedFrom` içindeki her grup için üyeliğin ilk eklendiği zaman. |
| `RemovedFromTime` | `RemovedFrom` içindeki her grup için üyeliğin kaldırıldığı zaman. Devre dışı bırakılmış bir değer için boş. |
| `Members`, `MemberSID` | Bir grubun şu anki doğrudan üyeleri, ad ve SID ile. Başka bir etki alanından bir üye veya iyi bilinen bir kimlik, yabancı güvenlik sorumlusu olarak saklanır: Juntei onu, veritabanında aynı SID'e sahip bir hesap varsa (bir genel kataloğun kısmi kopyasında) o hesabın adıyla, yoksa iyi bilinen adıyla, o da yoksa SID'iyle adlandırır. |
| `PartialReplica` | Bir genel katalogdaki başka bir etki alanının salt okunur kısmi kopyasından gelen bir güvenlik sorumlusu için `true`. |
| `SourceDC` | Bu veritabanının ait olduğu etki alanı denetleyicisi. |
| `SourceFile` | Veritabanı, girdi dizinine göre göreli yoluyla. |
| `Problems` | Okunamayan bir değer; örneğin hasarlı bir yetki devri güvenlik tanımlayıcısı veya hasarlı çoğaltma meta verileri. Gizlemeyin. |

JSON ve JSONL aynı alanları tutar: `RID`, `UserAccountControl`, `AdminCount` ve `PrimaryGroupID` birer
sayı, `Deleted`, `Enabled` ve `PartialReplica` birer Boolean, listeler dizidir ve boş değerler `null`
olur.

## Sırlar { #secrets }

Juntei, herhangi bir değerin kodunu çözmeden önce, okuduğu her tabloda şu özniteliklerin sütunlarını dışarıda
bırakır ve her satırda bunları boşaltır: `unicodePwd`, `dBCSPwd`, `ntPwdHistory`, `lmPwdHistory`,
`supplementalCredentials`, `currentValue`, `priorValue`, `trustAuthIncoming`,
`trustAuthOutgoing`, `initialAuthIncoming`, `initialAuthOutgoing`, `pekList`,
`msDS-ExecuteScriptPassword`, `msDS-ManagedPassword`, `msFVE-RecoveryPassword`,
`msFVE-KeyPackage`, `msTPM-OwnerInformation`, `msTPM-OwnerInformationTemp`,
`msPKIDPAPIMasterKeys`, `msPKIAccountCredentials`, `userPassword`, `unixUserPassword` ve LAPS
parolaları (`ms-Mcs-AdmPwd`, `msLAPS-Password`, `msLAPS-EncryptedPassword`,
`msLAPS-EncryptedPasswordHistory`, `msLAPS-EncryptedDSRMPassword` ve
`msLAPS-EncryptedDSRMPasswordHistory`). Testler, bunların hiçbir değerinin CSV, JSON veya JSONL çıktısına
ya da özete ulaşmadığını denetler.

## Otomatik ayrıştırma { #automatic-parsing }

`auto-parse`, `ntds.dit` bulunan her toplanmış bilgisayarda `parse-ese ntds` komutunu çalıştırır ve kayıtları
[`gpo-analysis`](../commands/gpo-analysis.md) komutunun `GPO-<Table>` tablolarının yanına
`LateralMovement/NTDS.csv` (veya `.json`/`.jsonl`) olarak kaydeder. Bilgisayarın `SYSTEM` kovanı, toplanan
verilerin başka bir birimindeki bir veritabanını belirtiyorsa o veritabanı okunur. VHDX ve E01 imajlarında
veritabanı ve günlükleri hazırlık sırasında kopyalanır.

## Zaman çizelgesi davranışı { #timeline-behavior }

`super-timeline` her güvenlik sorumlusu için şu olayları oluşturur; kullanıcı olarak (hesaplar için) hesap
adını, yol olarak DN'yi kullanır, ayrıntılara da türünü, etki alanını, SID'ini, bayraklarını ve yetki devrini
yazar:

| Olay | Kaynak |
|---|---|
| `<kind> created (whenCreated)` | `Created` |
| `Password last set (pwdLastSet)` | `PasswordLastSet` |
| `Last logon on this domain controller (lastLogon)` | `LastLogon` |
| `Last logon, replicated (lastLogonTimestamp, up to 14 days behind)` | `LastLogonTimestamp` |
| `Account expires (accountExpires)` | `AccountExpiration`, yalnızca bir tarihse |
| `<kind> deleted (isDeleted replication metadata)` | `DeletionTime` |
| `Added to group <group> (member value metadata)` | `MemberOfAddedTime` |
| `First added to group <group> (member value metadata)` | `RemovedFromAddedTime` |
| `Removed from group <group> (member value metadata)` | `RemovedFromTime` |

`Changed` ve `BadPasswordTime` kayıtlarda kalır, ancak olay oluşturmaz. Son kullanma tarihi, gerçekleşmiş bir olay değil, yapılandırılmış
bir son tarihtir.

## İnceleme stratejisi { #investigation-strategy }

1. Olayın çevresinde `Created` ve `DeletionTime` alanlarına göre sıralayın: bir saldırganın oluşturup
   kaldırdığı hesaplar ve beklenmeyen bilgisayar hesapları (varsayılan olarak her etki alanı kullanıcısı on
   tane ekleyebilir).
2. Ayrıcalıklı grupların (Domain Admins, Enterprise Admins, Administrators, Backup Operators, DnsAdmins ve
   benzerleri) üyelik zamanlarını hem `MemberOfAddedTime` alanında hem de `RemovedFrom` sütunlarında okuyun:
   kısa süreli bir üyelik geride yalnızca kaldırılmış bir değer bırakır.
3. Yetki devrini denetleyin: etki alanı denetleyicileri dışındaki `unconstrained`, `protocol_transition` ve
   bilgisayarlardaki `AllowedToActOnBehalfOf`; bir saldırgan bu sonuncusunu bir bilgisayarı ele geçirmek için
   ayarlayabilir.
4. `ServicePrincipalNames` (Kerberoasting hedefleri), `dont_require_preauth` (AS-REP roasting),
   `password_not_required` ve `dont_expire_password` içeren kullanıcı hesaplarını denetleyin.
5. `LastLogon` değerini etki alanı denetleyicilerinin veritabanları arasında karşılaştırın ve oturum açmaları
   bu denetleyicilerin Security olay günlükleriyle (4624, 4768 ve 4769) doğrulayın.
6. Hesap değişikliklerini etki alanı denetleyicilerindeki 4720, 4726, 4728, 4732, 4756 ve 4738 olaylarıyla,
   aynı anda yapılan ilke değişiklikleri için de [Active Directory'de Grup İlkesi](group-policy-ad.md) ile
   ilişkilendirin.

## Test edilen sürümler { #tested-versions }

Testlerde herkese açık iki veritabanı bulunur: DFIR Artifact Museum'un Windows Server 2012 R2 etki alanı
denetleyicisi (kirli, işlem günlüğüyle birlikte) ve dissect.database testlerindeki GOAD laboratuvarı etki alanı
denetleyicisi (Windows Server 2019; bir alt etki alanının kısmi kopyasını tutan bir genel katalog, üç güven
ilişkisi, silinmiş nesneler ve kaldırılmış bir grup üyeliği). İkisindeki ve dissect.database'in `large` ile
`fve` örneklerindeki (41.439 güvenlik sorumlusu daha) her güvenlik sorumlusunun her sütunu, dissect.database ile
yapılan bağımsız bir okumayla eşleşir; `link_table` satırlarını impacket'in ESE okuyucusu ayrıca doğrular. Bir
AD LDS veritabanı ve hasarlı kopyalar da test edilir. Bkz.
[Ayrıştırıcı Doğrulaması](../resources/validation.md#active-directory-accounts).

Herkese açık hiçbir veritabanında kısıtlı veya kaynak tabanlı yetki devri, grup yönetilen hizmet hesabı
ya da son kullanma tarihi olan bir hesap yoktur. Birim testleri bunları sentetik değerlerle kapsar.

## Daha fazla ayrıntı { #further-details }

- [Active Directory'de Grup İlkesi](group-policy-ad.md): aynı veritabanındaki GPO'lar
- [ESE Günlüklerinin Yeniden Oynatılması](../commands/ese-recover.md): işlem günlüklerinin nasıl bulunup
  yeniden oynatıldığı
- [SAM Yerel Hesapları](sam.md): üye sunucuların ve iş istasyonlarının yerel hesapları
- [Microsoft: User-Account-Control attribute](https://learn.microsoft.com/en-us/windows/win32/adschema/a-useraccountcontrol)
- [Microsoft: \[MS-ADTS\] Active Directory Technical Specification](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-adts/d2435927-0999-4c62-8c6d-13ba31a52e1a)
- [Microsoft: \[MS-DRSR\] VALUE_META_DATA_EXT_V1](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-drsr/5c5dbe7f-a9d6-4f8b-ac41-5cfb5b0bb2a5)
- [Microsoft: Active Directory Recycle Bin](https://learn.microsoft.com/en-us/windows-server/identity/ad-ds/get-started/adac/active-directory-recycle-bin)
- [dissect.database](https://github.com/fox-it/dissect.database)
