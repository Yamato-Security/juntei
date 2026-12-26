# Akun Active Directory { #active-directory-accounts }

## Apa yang dicatat database { #what-the-database-records }

Domain controller menyimpan salinan Active Directory-nya di `ntds.dit`, sebuah database ESE. Setiap
objek domain adalah satu baris di `datatable`-nya: pengguna, komputer, grup, akun layanan terkelola
(managed service account), akun trust, dan foreign security principal, yang mewakili akun dari domain
lain dan identitas yang sudah dikenal (well-known). Katalog global juga menyimpan salinan parsial
hanya-baca dari domain-domain lain di forest. Keanggotaan grup adalah baris di `link_table`, satu baris
per nilai atribut `member` setiap grup.

`parse-ese ntds` mencantumkan setiap security principal dalam database, termasuk yang telah dihapus,
beserta:

- identitasnya: nama akun, UPN, SID, RID, distinguished name, dan GUID objek
- status akunnya: flag `userAccountControl` menurut nama, `adminCount`, grup utama, cakupan dan jenis
  grup, SPN, serta delegasi
- deskripsi, nama host, dan sistem operasinya
- waktu-waktunya: dibuat, diubah, kata sandi ditetapkan, kedua jenis logon terakhir, kata sandi salah
  terakhir, kedaluwarsa, dan penghapusan
- keanggotaan grup langsungnya menurut nama dan SID, beserta waktu setiap keanggotaan ditambahkan, serta
  keanggotaan yang sudah dicabut beserta waktu pencabutannya

Data ini menjawab pertanyaan seperti: akun mana yang dibuat atau dihapus di sekitar waktu intrusi, akun
mana yang boleh melakukan delegasi, akun mana yang ditandai sebagai terlindungi oleh `adminCount`, akun
mana yang logon ke domain controller ini dan kapan, serta siapa yang ditambahkan ke grup berhak istimewa
dan kapan.

Hash kata sandi, riwayat kata sandi, kunci Kerberos, kata sandi trust, dan rahasia lainnya tidak pernah
dibaca. Lihat [Rahasia](#secrets).

## Lokasi dan pengumpulan { #location-and-collection }

```text
C:\Windows\NTDS\ntds.dit, edb.log, edbNNNNN.log, edb.chk
C:\Windows\Logs\edb*.log
C:\Windows\System32\config\SYSTEM
```

Folder database bisa berbeda: hive `SYSTEM` milik domain controller menyebutkannya di
`Services\NTDS\Parameters`, beserta folder log transaksi dan checkpoint-nya, yang bisa berada di volume
lain. Kumpulkan seluruh folder beserta log-nya. Database terbuka selama domain controller berjalan,
sehingga salinan yang diambil dari volume shadow copy biasanya dirty: perubahan terbarunya hanya ada di
log. Juntei memutar ulang log tersebut di memori seperti dijelaskan dalam
[Pemutaran Ulang Log ESE](../commands/ese-recover.md). Salinan install-from-media (`ntdsutil ifm`)
sudah konsisten.

Database ini menyimpan setiap hash kata sandi di domain, terenkripsi dengan kunci yang disimpan di hive
`SYSTEM`. Juntei tidak pernah membacanya, tetapi berkas tersebut tetap memuatnya: simpan dan bagikan
berkas itu sebagai bagian bukti yang paling sensitif.

Setiap domain controller memiliki salinannya sendiri. Atribut yang direplikasi akan sama di semua domain
controller setelah replikasi tuntas; atribut yang tidak direplikasi, seperti `lastLogon` dan
`badPasswordTime`, berbeda, jadi kumpulkan setiap domain controller bila logon penting bagi investigasi.

Instans AD LDS (ADAM) menyimpan direktorinya di `adamntds.dit`. Skemanya tidak memiliki atribut akun,
sehingga `parse-ese ntds` melaporkannya sebagai tidak dibaca alih-alih mencantumkan objeknya.

## Peringatan bagi analis { #analyst-cautions }

- **Arti setiap waktu berbeda.** `Created`, `PasswordLastSet`, `LastLogonTimestamp`,
  `AccountExpiration`, dan `DeletionTime` direplikasi: setiap domain controller memiliki nilai yang
  sama. `LastLogon` dan `BadPasswordTime` hanya milik domain controller ini, dan `Changed` adalah waktu
  domain controller ini terakhir menulis objek tersebut, termasuk untuk perubahan hasil replikasi.
- **`LastLogonTimestamp` tertinggal.** Windows hanya memperbaruinya bila nilai yang tersimpan lebih lama
  daripada `msDS-LogonTimeSyncInterval` (14 hari secara default, dikurangi bagian acak hingga 5 hari),
  sehingga nilainya bisa tertinggal hingga 14 hari dari logon terbaru. Nilai ini berguna untuk menemukan
  akun yang sudah lama tidak dipakai, bukan untuk menentukan waktu sebuah logon.
- **Waktu kosong bisa berarti 0.** Windows menulis 0 untuk logon atau kata sandi salah yang tidak pernah
  terjadi dan untuk `accountExpires` yang tidak pernah tiba, yang juga dinyatakan dengan
  0x7FFFFFFFFFFFFFFF. Juntei mengosongkan nilai-nilai ini alih-alih menulis 1601 atau 30828.
  `PasswordLastSet` bernilai 0 berarti kata sandi tidak pernah ditetapkan atau harus diganti pada logon
  berikutnya.
- **Objek yang dihapus kehilangan atribut.** Tanpa AD Recycle Bin, objek yang dihapus menjadi tombstone
  yang hanya menyimpan sebagian atribut (di antaranya SID, nama akun, dan parent terakhirnya) dan
  kehilangan keanggotaan grupnya. Dengan Recycle Bin, objek yang dihapus mempertahankan atributnya selama
  deleted object lifetime (180 hari secara default), lalu menjadi tombstone. Tombstone dibuang setelah
  tombstone lifetime (180 hari secara default). `Deleted` bernilai `true` untuk keduanya.
- **Salinan parsial memang tidak lengkap.** Salinan domain lain di katalog global hanya menyimpan atribut
  yang termasuk partial attribute set. Secara default, `PasswordLastSet`, `LastLogon`,
  `BadPasswordTime`, `AdminCount`, dan sistem operasi tidak termasuk, dan hanya grup universal yang
  mempertahankan anggotanya. `PartialReplica` menandai principal ini; baca domain controller milik domain
  lain tersebut untuk atribut selebihnya.
- **Waktu keanggotaan memerlukan linked value replication.** Keanggotaan yang ditambahkan sebelum forest
  menggunakan linked value replication (tingkat fungsional forest Windows Server 2003) tidak memiliki
  waktu. Keanggotaan yang dicabut tetap ada di database sampai tombstone lifetime terlewati.
- **`adminCount` tidak hilang dengan sendirinya.** Nilainya ditetapkan menjadi 1 bila akun pernah
  berada di grup terlindungi, dan Windows tidak menghapusnya saat akun keluar dari grup tersebut. Nilai
  ini adalah petunjuk, bukan keanggotaan saat ini.
- **Pengaturan delegasi adalah konfigurasi.** Pengaturan ini menyatakan apa yang diizinkan Kerberos
  untuk akun tersebut, bukan bukti bahwa delegasi pernah digunakan. Periksa log peristiwa Security di
  domain controller (peristiwa 4769 dan 4624) untuk melihat penggunaannya.
- **Keanggotaan grup bersifat langsung.** Keanggotaan melalui grup bertingkat (nested) dan grup utama
  tidak diuraikan: telusuri `MemberOf` ke catatan grup-grup tersebut, dan baca `PrimaryGroup`.

## Mengurai dengan Juntei { #parse-with-juntei }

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

CSV adalah format berkas bawaan. Dengan `-t json` atau `-t jsonl` tanpa `-o`, catatan ditulis ke
stdout. Tanpa kedua opsi tersebut, hanya ringkasan yang ditampilkan:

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

Ringkasan juga menyebutkan apakah log telah diputar ulang, serta mencantumkan database AD LDS, berkas yang
bukan database Active Directory, dan masalah yang ditemukan. Tambahkan `-C` untuk menimpa keluaran yang
sudah ada. Keluaran tidak pernah ditulis menimpa salah satu berkas masukan, bahkan dengan `-C`.

Juntei menulis satu catatan per security principal, sesuai urutan di database, database demi database.
Jenisnya ditentukan dari class objek dan, untuk akun, dari `userAccountControl`: komputer dengan
`server_trust_account` adalah domain controller dan komputer dengan `partial_secrets_account` adalah
domain controller hanya-baca, sedangkan pengguna dengan `interdomain_trust_account` adalah akun trust.
Objek dari class lain, seperti kontak dan objek `trustedDomain`, bukan security principal dan tidak
disertakan.

Database yang tidak dapat dibaca sepenuhnya tetap mempertahankan apa yang terbaca: berkas yang terpotong
atau rusak menghasilkan principal pada halaman-halaman yang dapat dibaca, atau pesan yang menjelaskan
mengapa berkas itu bukan database Active Directory. Juntei tidak pernah berhenti karena kerusakan.

## Field keluaran { #output-fields }

Daftar digabungkan dengan `|` di CSV dan menjadi array di JSON dan JSONL. Waktu dalam UTC dengan format
RFC 3339.

| Field | Interpretasi |
|---|---|
| `Domain` | Nama DNS domain tempat principal berada. Kosong untuk well-known security principal di partisi konfigurasi. |
| `AccountName` | `sAMAccountName`. Akun komputer, akun layanan terkelola, dan akun trust diakhiri dengan `$`. Kosong untuk foreign security principal. |
| `UserPrincipalName` | `userPrincipalName`, bila ditetapkan. |
| `ObjectType` | `User`, `Computer`, `Domain controller`, `Read-only domain controller`, `Managed service account`, `Group managed service account`, `Delegated managed service account`, `Trust account`, `Group`, atau `Foreign security principal`. |
| `ObjectClass` | Class objek yang paling spesifik, seperti `user`, `inetOrgPerson`, `computer`, atau `msDS-GroupManagedServiceAccount`. |
| `SID` | `objectSid`. |
| `RID` | Relative identifier (RID) dari SID, untuk SID dengan dua subauthority atau lebih. |
| `DistinguishedName` | DN objek, disusun dari struktur pohon database, dengan koma dan karakter khusus lainnya di-escape. DN objek yang dihapus berada di bawah `CN=Deleted Objects` dengan `\0ADEL:<GUID>` dalam namanya. |
| `ObjectGUID` | `objectGUID`. |
| `Deleted` | `true` untuk objek yang dihapus (`isDeleted`), baik tombstone maupun objek di Recycle Bin. |
| `Enabled` | `false` bila `userAccountControl` memiliki `disabled`. Kosong untuk grup dan foreign security principal. |
| `UserAccountControlFlags` | Flag `userAccountControl` menurut nama: `script`, `disabled`, `home_directory_required`, `locked_out`, `password_not_required`, `password_cant_change`, `encrypted_text_password_allowed`, `temporary_duplicate_account`, `normal_account`, `interdomain_trust_account`, `workstation_trust_account`, `server_trust_account`, `dont_expire_password`, `mns_logon_account`, `smartcard_required`, `trusted_for_delegation`, `not_delegated`, `use_des_key_only`, `dont_require_preauth`, `password_expired`, `trusted_to_auth_for_delegation`, `no_auth_data_required`, `partial_secrets_account`, dan `use_aes_keys`. Bit lainnya ditulis dalam heksadesimal. Windows menghitung `locked_out` dan `password_expired` saat diminta dan tidak terus memperbaruinya di nilai yang tersimpan. |
| `UserAccountControl` | Nilai yang tersimpan, sebagai angka. |
| `AdminCount` | `adminCount`: 1 bila akun sedang atau pernah berada di grup terlindungi. |
| `PrimaryGroupID` | `primaryGroupID`: RID grup utama akun (513 Domain Users, 515 Domain Computers, 516 Domain Controllers). |
| `PrimaryGroup` | Nama grup utama, bila database menyimpannya. |
| `GroupType` | Cakupan dan jenis grup: `builtin`, `global`, `domain_local`, atau `universal` (serta `app_basic` atau `app_query`), lalu `security` atau `distribution`. |
| `ServicePrincipalNames` | `servicePrincipalName`. Setiap pengguna domain dapat meminta tiket layanan untuk akun pengguna yang memiliki SPN. |
| `Delegation` | `unconstrained` (`trusted_for_delegation`), `protocol_transition` (`trusted_to_auth_for_delegation`), `constrained` (`msDS-AllowedToDelegateTo` ditetapkan), dan `resource_based` (`msDS-AllowedToActOnBehalfOfOtherIdentity` ditetapkan). |
| `AllowedToDelegateTo` | Layanan untuk constrained delegation, dari `msDS-AllowedToDelegateTo`. |
| `AllowedToActOnBehalfOf` | Kandidat langsung delegasi berbasis sumber daya dalam `msDS-AllowedToActOnBehalfOfOtherIdentity`, sebagai `name (SID)` atau SID. Juntei memeriksa hak akses kontrol dan penolakan langsung yang berlaku. Keanggotaan grup dan izin bersyarat dapat mengubah akses efektif. |
| `Description` | `description`. |
| `HostName` | `dNSHostName` milik komputer. |
| `OperatingSystem`, `OperatingSystemVersion` | `operatingSystem` dan `operatingSystemVersion` milik komputer, sebagaimana terakhir ditulis oleh komputer tersebut. |
| `Created` | `whenCreated`: kapan objek dibuat, pada domain controller yang membuatnya (detik bulat). |
| `Changed` | `whenChanged`: kapan domain controller ini terakhir menulis objek tersebut (detik bulat). |
| `PasswordLastSet` | `pwdLastSet`. Kosong untuk 0: tidak pernah ditetapkan, atau harus diganti pada logon berikutnya. |
| `LastLogon` | `lastLogon`: logon terakhir yang ditangani domain controller ini. Tidak direplikasi. |
| `LastLogonTimestamp` | `lastLogonTimestamp`: logon terakhir yang direplikasi, tertinggal hingga 14 hari. |
| `BadPasswordTime` | `badPasswordTime`: kata sandi salah terakhir yang dicoba terhadap domain controller ini. Tidak direplikasi. |
| `AccountExpiration` | `accountExpires`, bila berupa tanggal. Kosong untuk 0 dan untuk "tidak pernah" (0x7FFFFFFFFFFFFFFF). |
| `DeletionTime` | Kapan objek dihapus: waktu dalam metadata replikasi atribut `isDeleted`-nya, dari domain controller tempat objek itu dihapus (detik bulat). |
| `LastKnownParent` | Container tempat objek yang dihapus berada sebelum penghapusan. |
| `MemberOf`, `MemberOfSID` | Grup yang saat ini beranggotakan principal secara langsung, menurut nama dan SID. Nama ditulis `DOMAIN\name` untuk principal domain, `BUILTIN\name` untuk grup bawaan, dan seperti yang ditampilkan Windows untuk identitas well-known. |
| `MemberOfAddedTime` | Untuk setiap grup di `MemberOf`, kapan keanggotaan terakhir kali ditambahkan (metadata replikasi nilai `member`). Kosong untuk keanggotaan yang ditambahkan sebelum linked value replication. |
| `RemovedFrom`, `RemovedFromSID` | Grup tempat principal telah dikeluarkan, yang nilai terhapusnya masih disimpan database. Nilai yang dinonaktifkan (`link_deactivetime`), yang tidak ada di sampel publik mana pun, juga dicantumkan di sini. |
| `RemovedFromAddedTime` | Untuk setiap grup di `RemovedFrom`, kapan keanggotaan pertama kali ditambahkan. |
| `RemovedFromTime` | Untuk setiap grup di `RemovedFrom`, kapan keanggotaan dicabut. Kosong untuk nilai yang dinonaktifkan. |
| `Members`, `MemberSID` | Anggota langsung grup saat ini, menurut nama dan SID. Anggota dari domain lain atau identitas well-known disimpan sebagai foreign security principal: Juntei menamainya sesuai akun dengan SID yang sama bila database menyimpannya (di salinan parsial katalog global), dengan nama well-known-nya, atau bila tidak ada keduanya, dengan SID-nya. |
| `PartialReplica` | `true` untuk principal dari salinan parsial hanya-baca domain lain di katalog global. |
| `SourceDC` | Domain controller pemilik database ini. |
| `SourceFile` | Database, relatif terhadap direktori masukan. |
| `Problems` | Nilai yang tidak dapat dibaca, seperti security descriptor delegasi atau metadata replikasi yang rusak. Jangan disembunyikan. |

JSON dan JSONL mempertahankan field yang sama: `RID`, `UserAccountControl`, `AdminCount`, dan
`PrimaryGroupID` adalah angka, `Deleted`, `Enabled`, dan `PartialReplica` adalah Boolean, daftar
menjadi array, dan nilai kosong menjadi `null`.

## Rahasia { #secrets }

Juntei mengecualikan kolom atribut-atribut berikut dari setiap tabel yang dibacanya dan mengosongkannya di
setiap baris, sebelum nilai apa pun didekode: `unicodePwd`, `dBCSPwd`, `ntPwdHistory`, `lmPwdHistory`,
`supplementalCredentials`, `currentValue`, `priorValue`, `trustAuthIncoming`,
`trustAuthOutgoing`, `initialAuthIncoming`, `initialAuthOutgoing`, `pekList`,
`msDS-ExecuteScriptPassword`, `msDS-ManagedPassword`, `msFVE-RecoveryPassword`,
`msFVE-KeyPackage`, `msTPM-OwnerInformation`, `msTPM-OwnerInformationTemp`,
`msPKIDPAPIMasterKeys`, `msPKIAccountCredentials`, `userPassword`, `unixUserPassword`, serta kata sandi
LAPS (`ms-Mcs-AdmPwd`, `msLAPS-Password`, `msLAPS-EncryptedPassword`,
`msLAPS-EncryptedPasswordHistory`, `msLAPS-EncryptedDSRMPassword`, dan
`msLAPS-EncryptedDSRMPasswordHistory`). Pengujian memastikan bahwa tidak satu pun nilainya masuk ke
keluaran CSV, JSON, atau JSONL, maupun ke ringkasan.

## Penguraian otomatis { #automatic-parsing }

`auto-parse` menjalankan `parse-ese ntds` pada setiap komputer yang dikumpulkan yang memiliki `ntds.dit`
dan menyimpan catatannya sebagai `LateralMovement/NTDS.csv` (atau `.json`/`.jsonl`), di samping tabel
`GPO-<Table>` dari [`gpo-analysis`](../commands/gpo-analysis.md). Bila hive `SYSTEM` komputer tersebut
menyebut database di volume lain dalam koleksi, database itulah yang dibaca. Dari image VHDX dan E01,
database beserta log-nya disalin terlebih dahulu.

## Perilaku timeline { #timeline-behavior }

`super-timeline` membuat peristiwa-peristiwa berikut untuk setiap principal, dengan nama akunnya sebagai
pengguna (untuk akun), DN-nya sebagai path, serta jenis, domain, SID, flag, dan delegasinya di detail:

| Peristiwa | Sumber |
|---|---|
| `<kind> created (whenCreated)` | `Created` |
| `Password last set (pwdLastSet)` | `PasswordLastSet` |
| `Last logon on this domain controller (lastLogon)` | `LastLogon` |
| `Last logon, replicated (lastLogonTimestamp, up to 14 days behind)` | `LastLogonTimestamp` |
| `Account expires (accountExpires)` | `AccountExpiration`, hanya bila berupa tanggal |
| `<kind> deleted (isDeleted replication metadata)` | `DeletionTime` |
| `Added to group <group> (member value metadata)` | `MemberOfAddedTime` |
| `First added to group <group> (member value metadata)` | `RemovedFromAddedTime` |
| `Removed from group <group> (member value metadata)` | `RemovedFromTime` |

`Changed` dan `BadPasswordTime` tetap ada di catatan. Tanggal kedaluwarsa adalah tenggat yang
dikonfigurasi, bukan peristiwa yang sudah terjadi.

## Strategi investigasi { #investigation-strategy }

1. Urutkan berdasarkan `Created` dan `DeletionTime` di sekitar waktu insiden: akun yang dibuat dan
   dihapus oleh penyusup, serta akun komputer yang tidak terduga (secara default, setiap pengguna domain
   dapat menambahkan sepuluh).
2. Baca waktu keanggotaan grup berhak istimewa (Domain Admins, Enterprise Admins, Administrators,
   Backup Operators, DnsAdmins, dan sejenisnya), baik `MemberOfAddedTime` maupun kolom `RemovedFrom`:
   keanggotaan yang berumur pendek hanya meninggalkan nilai yang sudah dicabut.
3. Periksa delegasi: `unconstrained` di luar domain controller, `protocol_transition`, dan
   `AllowedToActOnBehalfOf` pada komputer, yang dapat ditetapkan penyusup untuk mengambil alih komputer
   tersebut.
4. Periksa akun pengguna dengan `ServicePrincipalNames` (target Kerberoasting), `dont_require_preauth`
   (AS-REP roasting), `password_not_required`, dan `dont_expire_password`.
5. Bandingkan `LastLogon` di database semua domain controller, dan pastikan logon tersebut dengan log
   peristiwa Security milik domain controller itu (4624, 4768, dan 4769).
6. Korelasikan perubahan akun dengan peristiwa 4720, 4726, 4728, 4732, 4756, dan 4738 di domain
   controller, serta dengan [Kebijakan Grup di Active Directory](group-policy-ad.md) untuk perubahan
   kebijakan yang dilakukan pada waktu yang sama.

## Versi yang diuji { #tested-versions }

Dua database publik digunakan dalam pengujian: domain controller Windows Server 2012 R2 dari DFIR
Artifact Museum (dirty, beserta log transaksinya) dan domain controller lab GOAD dari pengujian
dissect.database (Windows Server 2019, sebuah katalog global dengan salinan parsial dari domain anak,
tiga trust, objek yang dihapus, dan satu keanggotaan grup yang dicabut). Setiap kolom dari setiap
principal di kedua database tersebut, serta di sampel `large` dan `fve` milik dissect.database
(41.439 principal tambahan), cocok dengan pembacaan independen menggunakan dissect.database, dengan
pembaca ESE milik impacket yang memeriksa silang baris-baris `link_table`. Database AD LDS dan salinan
yang rusak juga diuji. Lihat [Validasi parser](../resources/validation.md#active-directory-accounts).

Tidak ada database publik yang memuat constrained delegation atau resource-based delegation, group
managed service account, atau akun dengan tanggal kedaluwarsa. Pengujian unit mencakup hal-hal tersebut
dengan nilai sintetis.

## Detail lebih lanjut { #further-details }

- [Kebijakan Grup di Active Directory](group-policy-ad.md): GPO di database yang sama
- [Pemutaran Ulang Log ESE](../commands/ese-recover.md): cara log transaksi ditemukan dan diputar ulang
- [Akun lokal SAM](sam.md): akun lokal di server anggota dan workstation
- [Microsoft: User-Account-Control attribute](https://learn.microsoft.com/en-us/windows/win32/adschema/a-useraccountcontrol)
- [Microsoft: \[MS-ADTS\] Active Directory Technical Specification](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-adts/d2435927-0999-4c62-8c6d-13ba31a52e1a)
- [Microsoft: \[MS-DRSR\] VALUE_META_DATA_EXT_V1](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-drsr/5c5dbe7f-a9d6-4f8b-ac41-5cfb5b0bb2a5)
- [Microsoft: Active Directory Recycle Bin](https://learn.microsoft.com/en-us/windows-server/identity/ad-ds/get-started/adac/active-directory-recycle-bin)
- [dissect.database](https://github.com/fox-it/dissect.database)
