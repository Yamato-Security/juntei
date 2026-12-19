# Kebijakan Grup di Active Directory { #group-policy-in-active-directory }

## Cara Kebijakan Grup disimpan { #how-group-policy-is-stored }

Objek Kebijakan Grup (GPO) terdiri atas dua bagian:

- **kontainer Kebijakan Grup** (GPC), sebuah objek `groupPolicyContainer` di partisi domain Active Directory, di bawah
  `CN=Policies,CN=System,<domain>`. Objek ini menyimpan nama GPO (GUID-nya), nama tampilannya, statusnya (`flags`:
  1 menonaktifkan pengaturan pengguna, 2 menonaktifkan pengaturan komputer), versinya (`versionNumber`: versi pengguna
  di 16 bit atas, versi komputer di 16 bit bawah), ekstensi sisi klien yang dibutuhkan setiap bagian
  (`gPCMachineExtensionNames`, `gPCUserExtensionNames`), filter WMI-nya (`gPCWQLFilter`), dan izinnya;
- **templat Kebijakan Grup** (GPT), sebuah folder `Policies\{GUID}\` di SYSVOL, yang direplikasi ke setiap domain
  controller. Folder ini menyimpan `GPT.INI` (versi yang sama) dan pengaturannya: `Registry.pol`, skrip, templat
  keamanan `GptTmpl.inf`, berkas XML Preferensi Kebijakan Grup, dan paket instalasi perangkat lunak.

GPO tidak melakukan apa pun sampai ditautkan. Atribut `gPLink` pada domain, OU, atau site mencantumkan GPO-nya sebagai
entri `[LDAP://<GPO DN>;<options>]`: opsi 1 menonaktifkan link, opsi 2 memberlakukannya (enforce). Entri terakhir
memiliki urutan link 1, yaitu prioritas tertinggi. `gPOptions` bernilai 1 pada sebuah container memblokir pewarisan:
link dari container di atasnya tidak lagi berlaku, kecuali yang enforced. Komputer atau pengguna berada dalam cakupan
link pada domainnya dan pada setiap OU di atasnya; klien Kebijakan Grup tidak membaca link pada container `CN=`
seperti `CN=Users` dan `CN=Computers`.

GPO dalam cakupan hanya diterapkan pada sebuah akun jika izinnya memberikan kepada akun itu hak **Read** sekaligus
hak diperluas **Apply Group Policy** (security filtering), dan, bila GPO memiliki filter WMI, jika setiap kueri filter
itu menghasilkan sesuatu di komputer tersebut. Secara default, Authenticated Users memiliki kedua hak itu, dan Domain
Admins, Enterprise Admins, serta SYSTEM dapat mengedit GPO.

<span class="evidence-strength">Kesimpulan terbaik:</span> database menunjukkan GPO mana yang ada, bagaimana GPO itu
ditautkan, siapa yang dapat menerapkan dan mengeditnya, dan kapan setiap atribut terakhir berubah, sesuai kondisi saat
salinan dibuat. Database menunjukkan akun mana yang berada dalam cakupan menurut aturan ini; bahwa sebuah GPO
benar-benar berjalan di sebuah komputer ditunjukkan oleh bukti dari komputer itu sendiri.

## Apa yang dicatat komputer { #what-the-computers-record }

Setiap komputer mencatat hasil pemrosesan Kebijakan Grup terakhirnya di hive `SOFTWARE`, di bawah
`Microsoft\Windows\CurrentVersion\Group Policy`:

| Kunci | Isinya |
|---|---|
| `State\Machine` dan `State\<user SID>` | DN dan site akun pada pemrosesan terakhir, serta waktu mulai dan selesainya (`Extension-List\{00000000-…}`) |
| `State\…\GPO-List\<n>` | Setiap GPO yang diproses: GUID, nama tampilan, versi, dan link-nya, serta apakah GPO itu ditolak oleh security filtering (`AccessDenied`) atau oleh filter WMI-nya (`WQLFilterPass`) |
| `History\{CSE}\<n>` dan `Shadow\{CSE}\<n>` | GPO yang diterapkan oleh setiap ekstensi sisi klien pada komputer |
| `NTUSER.DAT`: `Software\Microsoft\Windows\CurrentVersion\Group Policy\History\{CSE}\<n>` | Hal yang sama untuk seorang pengguna |

Cache Kebijakan Grup (`C:\Windows\System32\GroupPolicy\DataStore\<n>\sysvol\<domain>\Policies\{GUID}\`)
menyimpan salinan folder GPO yang diterapkan sebuah komputer, dan `C:\Windows\System32\GroupPolicy\` menyimpan
kebijakan lokal. Juntei membacanya seperti SYSVOL.
[Panduan Kebijakan Grup tentang berkas dan status di registri](group-policy.md) menjelaskan kunci dan berkas ini;
`gpo-analysis` membacanya dengan parser yang sama. Padanannya di log peristiwa adalah log
`Microsoft-Windows-GroupPolicy/Operational`: peristiwa 5312 dan 5313 mencantumkan GPO yang diterapkan dan yang
tersaring beserta alasannya, seperti `Denied (WMI Filter)` atau `Denied (Security)`. Analisis log tersebut dengan
[Hayabusa](https://github.com/Yamato-Security/hayabusa); `gpo-analysis` tidak membaca log peristiwa.

## Lokasi dan pengumpulan { #location-and-collection }

```text
C:\Windows\NTDS\ntds.dit, edb.log, edbNNNNN.log, edb.chk
C:\Windows\Logs\edb*.log
C:\Windows\SYSVOL\domain\Policies\{GUID}\
C:\Windows\SYSVOL_DFSR\domain\Policies\{GUID}\
C:\Windows\System32\config\SOFTWARE
C:\Users\<user>\NTUSER.DAT
C:\Windows\System32\GroupPolicy\
```

Folder database bisa berbeda (path-nya ada di hive `SYSTEM` domain controller, di
`Services\NTDS\Parameters`). Kumpulkan seluruh folder: database terbuka selama domain controller berjalan, dan
perubahan terbarunya hanya ada di log transaksi sampai ditulis ke database. Kumpulkan SYSVOL dari domain controller
yang sama, dan dari komputer lain kumpulkan hive `SOFTWARE` dan `NTUSER.DAT` beserta log transaksinya serta folder
`System32\GroupPolicy`. Lihat [Database yang dirty](../commands/gpo-analysis.md#a-dirty-database) untuk salinan yang
log-nya belum diputar ulang.

Kunci yang sama juga menyebut folder log transaksi (`Database log files path`) dan folder checkpoint (`DSA Working Directory`), yang bisa berada di volume lain. Kumpulkan juga folder tersebut. Jika koleksi berisi hive `SYSTEM`, Juntei menemukan log di sana.

## Membaca tabel { #reading-the-tables }

### GPOs { #gpos }

- `Domain` adalah domain milik GPO. `PartialReplica` menandai salinan hanya-baca GPO domain lain di katalog global:
  GPO tersebut didaftar, tetapi hitungannya serta kolom SYSVOL dan host-nya tetap kosong (lihat batas interpretasi
  [gpo-analysis](../commands/gpo-analysis.md)).
- `Status`, `Flags`, `VersionNumber`, `UserVersion`, dan `ComputerVersion` sebagaimana disimpan AD. Bagian yang
  versinya 0 tidak memiliki pengaturan untuk klien (`HalfEmpty` menghitung akun yang tidak tercakup karena hal
  ini).
- `MachineExtensions` dan `UserExtensions` menyebutkan ekstensi sisi klien yang dibutuhkan kedua bagian. Klien
  biasanya hanya menjalankan ekstensi ini.
- `Created` dan `Changed` adalah `whenCreated` dan `whenChanged`. `VersionChanged`, `FlagsChanged`,
  `PermissionsChanged`, `MachineExtensionsChanged`, `UserExtensionsChanged`,
  `WMI-FilterLinkChanged`, `FileSysPathChanged`, dan `NameChanged` adalah perubahan terakhir setiap atribut dari
  metadata replikasi; `LastChangeDC` adalah domain controller yang membuat perubahan paling akhir di antaranya.
- `Links` menghitung link yang aktif dan `LinkedTo` mencantumkan setiap link. `InScopeUsers` dan
  `InScopeComputers` menghitung akun di bawah link; `AffectedUsers` dan `AffectedComputers` menghitung akun yang
  dikenai GPO. `DeniedBySecurityFiltering`, `NotGranted`, `HalfDisabled`, dan
  `HalfEmpty` menghitung sisanya; `WMI-FilterPass`, `WMI-FilterFail`, dan `WMI-FilterUnknown` menghitung perkiraan
  filter WMI.
- Dengan SYSVOL: `SysvolFolder`, `SysvolVersion` (beserta bagian-bagiannya), dan `VersionMismatch`; versi
  `GPT.INI` yang berbeda dari versi AD dapat berarti SYSVOL diedit tanpa alat Kebijakan Grup.
  `UnregisteredExtensions` mencantumkan ekstensi yang dibutuhkan isi SYSVOL tetapi tidak dicantumkan AD.
- Dengan komputer yang dikumpulkan: `CacheVersions` (versi di cache setiap komputer),
  `HostsApplied`, `HostsDenied`, `HostsNotListed`, dan `HostVersions`; `HostVersionDiffers` menghitung komputer yang
  menerapkan versi selain versi AD, yang membantu menentukan waktu sebuah perubahan.
- `Tags`: `VersionMismatch`, `NoSysvolFolder`, `Unlinked`, `UnexpectedEditor`, `Deleted`,
  `HostVersionDiffers`, `InTransactionLog`, `UnregisteredExtension`, `VersionZeroWithSettings`,
  `PartialReplica`.

### Links { #links }

Satu baris per entri `gPLink`, sesuai urutan penyimpanan (`Position`). `LinkOrder` adalah urutan yang ditampilkan
GPMC (1 = prioritas tertinggi, entri terakhir). `LinkEnabled`, `Enforced`, `BlockInheritance` (`gPOptions` milik
container), dan `Applies`, yang menyatakan apakah klien menggunakan link tersebut: link pada container yang terhapus,
pada container `CN=`, link yang dinonaktifkan, dan link ke GPO yang tidak ada atau terhapus tidak berlaku, dan link
site tidak dapat ditentukan secara offline. `DuplicateLink` menandai GPO yang tercantum lagi di `gPLink` yang sama
(hanya entri pertamanya yang dihitung). `PartialReplica` menandai link pada container dari salinan domain lain di
katalog global, atau link ke GPO dari salinan tersebut, yang tidak dianalisis; link ke GPO dari domain yang tidak
dimuat database memiliki target `GPO of another domain`. `LinksChanged`, `LinksChangedOn`, dan `LinksVersion` adalah
perubahan terakhir `gPLink` milik container; `BlockInheritanceChanged` adalah perubahan terakhir `gPOptions`-nya.

### Permissions { #permissions }

Satu baris per entri DACL, sesuai urutan, dan satu baris untuk pemilik. `ApplyGroupPolicy` dan `Read` menyatakan
apakah entri memberikan hak yang dibutuhkan security filtering; `CanEdit` dan `EditRights` menyatakan apakah entri
memungkinkan trustee mengubah GPO (menulis, membuat, menghapus, mengubah izin atau pemilik). `UnexpectedEditor`
menandai editor selain Domain Admins, Enterprise Admins, SYSTEM, dan CREATOR OWNER, atau pemilik selain mereka, grup
Administrators, Group Policy Creator Owners, dan anggotanya. Entri bertanda `Inherit only` tidak berlaku untuk GPO itu
sendiri. Mengedit pengaturan GPO juga membutuhkan akses tulis ke folder SYSVOL-nya, yang tidak dicatat oleh database.

### Affected { #affected }

Satu baris per bagian GPO dan akun: pengaturan komputer untuk komputer, pengaturan pengguna untuk pengguna. `Status`
bernilai `Applies`, atau `Denied (Apply Group Policy)` atau `Denied (Read)` bila entri deny mengecualikan akun
tersebut (akun yang sekadar tidak diberi hak hanya dihitung). `Precedence` memeringkat GPO yang berlaku untuk akun
tersebut (1 menang bila terjadi konflik). `Link`, `LinkOrder`, `LinkEnforced`, `Inheritance`, dan `AllLinks`
menyatakan bagaimana GPO mencapai akun tersebut; `AllowedBy` dan `AllowedChain` menyatakan trustee mana yang
memberikan Apply Group Policy dan melalui grup apa saja, seperti `alice -> CORP\Helpdesk -> CORP\IT`.
`WMI-FilterResult` bernilai `Pass (estimated from AD)`, `Fail (estimated from AD)`, `Unknown: <reason>`, atau
`No WMI filter`, dan `WMI-FilterBasis` mencantumkan nilai yang dibandingkan. `HostEvidence` bernilai
`Confirmed applied`, `Denied on host (security filtering)`, `Denied on host (WMI filter)`, `Disabled on host`,
`Applied earlier (extension history only)`, `Not in the host's applied list`, atau `No host evidence`, dengan
`HostVersion` dan `HostVersionStatus` dibandingkan dengan `AD-Version`.

### Changes { #changes }

Satu baris per atribut sebuah GPO, container yang menautkan (hanya `gPLink`, `gPOptions`), atau filter WMI.
`Version` menghitung perubahan atribut (1: tidak pernah berubah sejak ditetapkan). `Changed` dan `OriginatingDC`
menyatakan kapan dan di mana perubahan terakhir dibuat. `InvocationState` bernilai `retired` bila domain controller
tersebut kemudian diberi invocation ID baru (setelah restore atau setelah snapshot mesin virtual dikembalikan), beserta
`InvocationRetiredTime`.

### Settings dan Files { #settings-and-files }

`Settings` memuat record `parse-file group-policy` untuk setiap folder GPO, dengan kolom yang sama (lihat
[Berkas Kebijakan Grup](group-policy.md#files)), setelah `Host` (komputer pemilik cache atau kebijakan lokal) dan
`GPO` (nama GPO di AD), serta sebelum `Tags`. `RecordType` menyatakan apa yang dibaca: `Preference` (dengan item di
`Section` serta `Command` dan `Parameters` milik sebuah tugas), `Script`, `RegistryPolicy`, `SecurityTemplate`,
`PolicyMetadata`, dan seterusnya. `Changed` adalah waktu terakhir sebuah item preferensi diubah, dalam UTC menurut
MS-GPPREF. `Tags` menyebutkan jenis sebuah pengaturan (`ImmediateTask`, `ScheduledTask`, `Script`,
`LocalAdminChange`, `LocalAccount`, `LocalGroup`, `cpassword`, `UserRight`, `GroupMembership`, `Service`,
`FileCopy`, `Autostart`, `DefenderPolicy`, `FirewallPolicy`, `CredentialSetting`, `RemoteDesktop`, `Loopback`,
`Shortcut`, `DriveMap`); tag tidak mengatakan apa pun tentang niat. `Files` mencantumkan setiap berkas di
folder-folder tersebut, dengan `Source` (`SYSVOL`, `SYSVOL (DfsrPrivate copy)`, `GP cache on <computer>`, atau
`Local policy on <computer>`), SHA-256-nya, waktu salinan yang dikumpulkan, serta tag `ExecutableOrScript` dan
`SoftwareInstallation`; untuk waktu NTFS milik berkas itu sendiri, gunakan `$MFT` volume tersebut.

### AppliedOnHosts, Orphans, dan log transaksi { #appliedonhosts-orphans-and-the-transaction-logs }

`AppliedOnHosts` memiliki satu baris per GPO dalam daftar sebuah komputer, dari record
`parse-registry group-policy` (`List`: `State`, `History`, `Shadow`, `DataStore`, `User History`), dengan `Domain`
milik GPO, versi yang diterapkan dibandingkan dengan versi AD, link, site komputer, waktu tulis terakhir kunci, dan
waktu pemrosesan terakhir. `InAD` bernilai `Yes`, `Deleted`, `No`, atau, untuk GPO dari domain yang tidak dimuat
sepenuhnya oleh database, `Other domain (not analyzed)`. `Orphans` mencantumkan, dengan `Domain` milik GPO,
`SYSVOL folder without a GPO in ntds.dit`,
`SYSVOL folder of a deleted GPO`, `GPO without a SYSVOL folder`, `Link to a GPO that isn't in ntds.dit`,
`Link to a deleted GPO`, `Applied on a host but not in ntds.dit`, dan
`In a host's Group Policy cache but not in ntds.dit`. Untuk GPO berbahaya, baris seperti itu bisa menjadi satu-satunya
bukti. `TransactionLogHits` menghitung setiap GUID GPO di setiap log transaksi, dalam UTF-16 dan ASCII; untuk GUID yang
tidak dimiliki `ntds.dit`, objek GPO tersebut mungkin hanya ada di log yang belum diputar ulang.

## Peringatan bagi analis { #analyst-cautions }

- Tabel mencerminkan salinan database. Keanggotaan grup yang telah dihapus, link sebelumnya, dan nilai sebelumnya
  sudah hilang; metadata replikasi hanya menyimpan perubahan terakhir setiap atribut.
- Jam domain controller dan jeda replikasi memengaruhi setiap waktu direktori. `OriginatingDC` menyebutkan domain
  controller tempat perubahan dibuat, bukan akun yang membuatnya; log peristiwa Security (peristiwa 5136 dengan audit
  perubahan direktori) dapat menunjukkannya.
- `Affected` memperkirakan cakupan secara offline. Site, pemrosesan loopback, item-level targeting, dan sebagian besar
  filter WMI tidak dapat ditentukan, dan komputer yang mati atau offline tidak menerapkan apa pun.
- Nilai `cpassword` GPP dienkripsi dengan kunci yang telah dipublikasikan Microsoft (MS14-025): perlakukan setiap
  baris `cpassword` sebagai kredensial yang terekspos, berapa pun tanggalnya.
- GPO yang terhapus tetap berada di `CN=Deleted Objects` dengan sedikit atribut sampai dibersihkan (purge); folder
  SYSVOL-nya biasanya ikut terhapus bersamanya.
