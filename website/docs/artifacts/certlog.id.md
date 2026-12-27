# Database Otoritas Sertifikasi AD CS { #ad-cs-certification-authority-database }

## Apa yang dicatat database { #what-the-database-records }

Otoritas sertifikasi (certification authority, CA) Active Directory Certificate Services (AD CS) menyimpan setiap
permintaan sertifikat yang diterimanya dalam database ESE yang dinamai sesuai nama CA tersebut. Empat tabelnya
menunjukkan siapa yang meminta sertifikat apa dan apa yang terjadi pada permintaan itu:

- `Requests`: satu baris per permintaan, berisi akun yang menjadi tujuan permintaan (`$RequesterName`), akun yang
  mengirimkannya (`$CallerName`), kapan CA menerima dan menyelesaikannya, disposisinya (diterbitkan, tertunda,
  ditolak, gagal, atau dicabut), kode dan pesan status, serta waktu dan alasan pencabutan.
- `Certificates`: sertifikat yang diterbitkan dan salinan field-nya yang disimpan CA (nomor seri, masa berlaku,
  subjek, templat, panjang kunci, hash SHA-1).
- `RequestAttributes`: pasangan nama-nilai yang menyertai permintaan, seperti templat, komputer pemohon, dan atribut
  `SAN`.
- `CertificateExtensions`: ekstensi sertifikat, atau ekstensi permintaan yang tidak diterbitkan, beserta pihak yang
  menambahkan setiap ekstensi (permintaan, modul kebijakan, administrator).

Juntei menulis satu catatan per permintaan, digabungkan dengan tiga tabel lainnya. Juntei mendekode sertifikat yang
diterbitkan untuk mengambil nomor seri, masa berlaku, subjek, dan penerbitnya, nama alternatif subjek (subject
alternative name: UPN, nama DNS, alamat e-mail, URL, dan lainnya), enhanced key usage dan kebijakan aplikasinya,
templatnya, serta ekstensi SID (`szOID_NTDS_CA_SECURITY_EXT`, 1.3.6.1.4.1.311.25.2). Juntei memberi keterangan bila
permintaan atau sertifikatnya menyebut identitas selain pemohon, dan menunjukkan apakah sertifikat itu mengizinkan
autentikasi klien. Dalam investigasi ESC1, pengguna mungkin memperoleh sertifikat atas nama administrator domain. Periksa pemetaan sertifikat pada pengontrol domain dan cari bukti autentikasi dari sumber lain.

<span class="evidence-strength">Kesimpulan terbaik:</span> CA menerima permintaan dari akun pemohon pada waktu yang
tercatat dan menerbitkan, menolak, atau menggagalkannya seperti yang tercatat; sertifikat yang diterbitkan menyebut
identitas yang tercatat dan mengizinkan tujuan penggunaan yang tercatat.

## Lokasi dan pengumpulan { #location-and-collection }

```text
C:\Windows\System32\CertLog\<CA name>.edb
C:\Windows\System32\CertLog\edb.chk, edb*.log, edbres*.jrs   (transaction logs)
```

Nilai registry `DBDirectory` dan `DBLogDirectory` di bawah
`HKLM\SYSTEM\CurrentControlSet\Services\CertSvc\Configuration` dapat memindahkan database dan log-nya ke folder lain.
Layanan Certificate Services terus membuka database selama berjalan: kumpulkan seluruh folder `CertLog` dengan
collector forensik atau dari volume shadow copy, atau gunakan cadangan yang dibuat dengan `certutil -backupDB`, yang
memuat database beserta log-nya.

!!! warning "Database dirty"
    Database yang disalin dari CA yang sedang berjalan biasanya dirty: permintaan dan perubahan terbaru mungkin masih
    hanya ada di log transaksinya. Juntei memutar ulang log di sebelah database di memori, tanpa mengubah berkas apa
    pun, dan menyatakannya. `--no-log-replay` membaca database apa adanya saat dikumpulkan. Lihat
    [Pemutaran Ulang Log ESE](../commands/ese-recover.md).

`-d` memeriksa berkas `.edb` di `CertLog` dan mengenali basis data CA lain dari tabel `Requests`. Jika basis data dipindahkan, pilih seluruh hasil pengumpulan host termasuk hive `SYSTEM`. `auto-parse` memakai `DBDirectory`, `DBLogDirectory`, dan `DBSystemDirectory` untuk menemukan basis data, log, dan titik pemeriksaan pada drive yang dikumpulkan dari host itu. Jika hanya satu drive dipilih, pencarian terbatas pada drive tersebut. Untuk cadangan yang tidak terdaftar dalam citra, 4 MiB pertama berkas ESE diperiksa. Gunakan `-f` untuk berkas yang terlewat.

## Peringatan bagi analis { #analyst-cautions }

- **Keterangan adalah petunjuk, bukan vonis.** Sertifikat server web menyebut nama host, agen pendaftaran
  (enrollment agent) meminta sertifikat untuk pengguna lain, dan akun yang diganti namanya tetap memiliki
  sertifikatnya. Baca templat, pengirim, dan atribut permintaan sebelum memutuskan.
- **Pemohon dan pengirim.** `Requester` adalah akun pemilik sertifikat; `Caller` adalah akun yang mengirimkan
  permintaan. Keduanya berbeda ketika agen pendaftaran mendaftarkan sertifikat atas nama pengguna lain (ESC3
  menyalahgunakan hal ini).
- Bandingkan kolom `UPN` pada CA (`$UPN`) dengan SAN sertifikat. CA dapat mencatat nama yang diubah sebelum pendaftaran. Sekalipun cocok, sertifikat autentikasi klien diberi catatan jika permintaan terdahulu yang disetujui untuk akun itu berbeda. Catatan juga diberikan jika UPN berbeda dari nama akun dan tidak memiliki bagian domain, atau menunjuk akun komputer, akun Administrator bawaan, atau akun lain yang pernah meminta sertifikat dari CA ini. UPN yang hanya berbeda dari nama akun, seperti UPN berformat e-mail, tidak diberi catatan. Periksa perubahan `userPrincipalName` pada peristiwa [5136](https://learn.microsoft.com/en-us/windows/security/threat-protection/auditing/event-5136) di pengontrol domain. Basis data saja tidak memastikan ESC9 atau ESC10.
- **SID hanya dibandingkan di dalam database.** Sebuah SID dicocokkan dengan sebuah akun hanya melalui sertifikat
  milik akun itu sendiri di database yang sama. Tanpa sertifikat tersebut, hanya akun Administrator bawaan domain
  (RID 500) yang dikenali.
- **Permintaan yang ditolak atau gagal menunjukkan apa yang diminta.** Nama dan tujuan penggunaannya berasal dari
  barisnya di `CertificateExtensions` (`ExtensionSource` bernilai `CertificateExtensions`), bukan dari sertifikat.
- **Jam CA.** `SubmittedTime`, `ResolvedTime`, dan `RevokedTime` adalah waktu CA dalam UTC. `NotBefore` biasanya
  10 menit sebelum pengajuan, untuk mengantisipasi selisih jam. `RevocationEffectiveTime` dipilih oleh administrator
  yang mencabut sertifikat dan dapat diatur ke waktu lampau.
- Publikasi tidak membuktikan bahwa pengontrol domain memeriksa daftar atau bahwa proses masuk berhasil.
- **Celah bukan bukti penghapusan.** Administrator dapat menghapus baris (`certutil -deleterow`), tetapi ESE juga
  dapat melompati sebuah `RequestID` setelah CA dimulai ulang: database uji sintetis Juntei, yang ditulis dengan ESE
  milik Windows sendiri, memiliki celah seperti itu.

## Mengurai dengan Juntei { #parse-with-juntei }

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

CSV adalah format berkas bawaan. Dengan `-t json` atau `-t jsonl` tanpa `-o`, catatan ditulis ke stdout. Selain itu,
tanpa `-o`, hanya ringkasan yang ditampilkan: permintaan menurut disposisi, sertifikat yang berhasil didekode,
permintaan dengan keterangan identitas, dan permintaan yang sertifikatnya mengizinkan autentikasi klien untuk
identitas lain. Tambahkan `-C` untuk menimpa keluaran yang sudah ada. Keluaran tidak pernah ditulis menimpa salah
satu berkas masukan, bahkan dengan `-C`.

Permintaan diurutkan menurut jalur basis data dan `RequestID`. Sertifikat tanpa permintaan tetap disimpan. Lihat `Problems` dan log untuk data yang hilang dan kegagalan dekode.

## Field keluaran { #output-fields }

| Field | Interpretasi |
|---|---|
| `SubmittedTime` | Kapan CA menerima permintaan (`SubmittedWhen`, UTC). |
| `ResolvedTime` | Kapan CA menerbitkan, menolak, atau menggagalkannya (`ResolvedWhen`, UTC); untuk permintaan yang diterbitkan dari antrean tertunda, kapan permintaan itu diterbitkan. |
| `RevokedTime` | Kapan pencabutan dicatat (`RevokedWhen`, UTC). |
| `RevocationEffectiveTime` | Sejak kapan pencabutan berlaku (`RevokedEffectiveWhen`, UTC), sebagaimana diatur administrator. |
| `RequestID` | Nomor permintaan di database. |
| `Disposition`, `DispositionValue` | Apa yang terjadi pada permintaan, dan angka yang tersimpan (lihat [Disposisi](#dispositions)). |
| `Requester` | Akun yang menjadi tujuan permintaan (`DOMAIN\user`; akun komputer berakhiran `$`). |
| `Caller` | Akun yang mengirimkan permintaan. |
| `RequestMachine` | Nama DNS komputer pemohon dari atribut `rmd`, atau namanya dari `ccm`. |
| `Template` | Nama templat: atribut `CertificateTemplate`, ekstensi nama templat di sertifikat, atau `$CertificateTemplate` milik CA bila berupa nama. |
| `TemplateOID` | Pengenal objek (OID) templat, untuk templat versi 2 dan yang lebih baru. |
| `SubjectDN` | Subjek sertifikat sebagaimana dicatat CA, atau sebagaimana termuat di sertifikat. |
| `RequestSubjectDN` | Subjek yang diminta dalam permintaan. |
| `UPN` | `$UPN` milik CA (lihat peringatan di atas). |
| `SanUPN`, `SanDNS`, `SanEmail`, `SanURL` | Nama alternatif subjek dari jenis-jenis ini. |
| `SanSID` | SID dalam URL SAN berbentuk strong mapping `tag:microsoft.com,2022-09-14:sid:<SID>`. |
| `SanOther` | Nama alternatif subjek lainnya: `GUID={…}` (GUID objek direktori milik sebuah komputer), `IP=`, `DirName=`, `RID=`, dan `<OID>=#<hex>` untuk nama lain. |
| `ExtensionSID` | SID dalam ekstensi SID, yang digunakan Windows untuk strong certificate mapping. |
| `ExtensionSource` | Dari mana nama, tujuan penggunaan, dan SID dibaca: `Certificate`, atau `CertificateExtensions` untuk permintaan tanpa sertifikat. |
| `RequestedSAN` | Atribut permintaan `SAN`, sebagaimana dikirim pemohon (`upn=…&dns=…`). CA hanya memakainya bila `EDITF_ATTRIBUTESUBJECTALTNAME2` diaktifkan (ESC6). |
| `EnhancedKeyUsage`, `ApplicationPolicies` | Tujuan penggunaan dalam kedua ekstensi tersebut, menurut namanya (pengenal objek tanpa nama dibiarkan apa adanya). |
| `ClientAuthentication` | Tujuan penggunaan yang memungkinkan sertifikat mengautentikasi klien: `Client Authentication`, `Smart Card Logon`, `PKINIT Client Authentication`, atau `Any Purpose`, atau `No EKU (any purpose)` untuk sertifikat yang tidak memiliki kedua ekstensi tersebut. Kosong bila tidak ada sertifikat yang didekode. |
| `IdentityNotes` | Tempat permintaan atau sertifikatnya menyebut identitas lain (lihat [Keterangan identitas](#identity-notes)). |
| `SerialNumber` | Nomor seri sertifikat, dalam heksadesimal huruf kecil. |
| `NotBefore`, `NotAfter` | Masa berlaku sertifikat (UTC, detik bulat). |
| `CertificateHash` | Hash SHA-1 (thumbprint) sertifikat. |
| `KeyAlgorithm`, `KeyLength` | Algoritme kunci publik dan panjangnya dalam bit. |
| `IssuerDN` | Penerbit sertifikat. |
| `RequestType`, `RequestTypeValue` | Format permintaan dan cara permintaan itu masuk (`PKCS10, Full Response`), serta angka yang tersimpan. |
| `RequestFlags`, `RequestFlagsValue` | Flag permintaan menurut namanya (`Force UTF-8`, `Enroll on behalf of`, `Renewal`, `Publish error`, dan lainnya), serta angka yang tersimpan. |
| `StatusCode`, `Status` | Hasilnya sebagai HRESULT, dan namanya (`CERTSRV_E_TEMPLATE_DENIED`). |
| `DispositionMessage` | Pesan CA, seperti `Denied by Policy Module` beserta alasannya, atau `Resubmitted by DOMAIN\admin`. |
| `RevocationReason`, `RevocationReasonValue` | Alasan sertifikat dicabut (`Key compromise`, `Superseded`, `Certificate hold`, dan lainnya), serta angka yang tersimpan. Kosong kecuali sertifikat dicabut. |
| `RequestAttributes` | Setiap atribut permintaan sebagai `name=value`. |
| `Extensions` | Setiap baris `CertificateExtensions` untuk permintaan tersebut: pengenal objek, nama, pihak yang menambahkannya, dan apakah ekstensi itu kritis atau dinonaktifkan. |
| `SourceFile` | Database, relatif terhadap direktori masukan. |
| `Problems` | Apa yang tidak dapat dibaca, dan kolom CA yang tidak cocok dengan sertifikat. Jangan disembunyikan. |

JSON dan JSONL mempertahankan field yang sama dengan urutan yang sama: angka tetap angka, daftar menjadi array, dan
nilai kosong menjadi `null`. Di CSV, item daftar dipisahkan dengan `|`.

## Disposisi { #dispositions }

| Nilai | `Disposition` | Arti |
|---:|---|---|
| 8 | `Active` | Sedang diproses |
| 9 | `Pending` | Menunggu pengelola sertifikat (certificate manager) menerbitkan atau menolaknya |
| 12 | `Foreign certificate` | Sertifikat yang diimpor dari CA lain |
| 15 | `CA certificate` | Sertifikat milik CA sendiri |
| 16 | `CA certificate chain` | Sertifikat dalam rantai CA |
| 17 | `KRA certificate` | Sertifikat agen pemulihan kunci (key recovery agent) |
| 20 | `Issued` | Diterbitkan |
| 21 | `Revoked` | Diterbitkan, lalu dicabut |
| 30 | `Failed` | CA tidak dapat memprosesnya, misalnya permintaan yang tidak menyebut templat apa pun |
| 31 | `Denied` | Ditolak oleh modul kebijakan atau pengelola sertifikat |

## Keterangan identitas { #identity-notes }

Setiap keterangan menyebutkan apa yang ditemukan, dengan urutan berikut:

| Keterangan | Kapan |
|---|---|
| `Allows client authentication for an identity other than the requester: …` | Salah satu dari enam keterangan di bawahnya, sampai keterangan RID 500, muncul dan sertifikat mengizinkan autentikasi klien (tujuan penggunaannya dicantumkan). |
| `SAN UPN … does not match the requester …` | Bagian pengguna dari UPN bukan nama akun pemohon, dan UPN tersebut bukan `$UPN` milik CA. |
| `SAN DNS name … does not match the requesting computer …` | Sebuah komputer meminta sertifikat untuk nama host yang bukan miliknya (domain induk dari namanya sendiri tidak diberi keterangan). |
| `SAN DNS name … is in a client authentication certificate requested by a user account` | Seorang pengguna meminta sertifikat autentikasi klien yang menyebut sebuah host. |
| `SID … is in the SID extension of the certificate that … requested (request …)` | SID dalam ekstensi SID atau URL SAN adalah milik akun lain, menurut sertifikat milik akun itu sendiri di database. |
| `SID … differs from SID … in the SID extension of the requester's certificate of request …` | Sertifikat milik pemohon sendiri memuat SID lain. |
| `SID … is a domain's built-in Administrator account (RID 500)` | SID berakhiran `-500`, pemohon bukan akun bernama `Administrator`, dan tidak ada sertifikat di database yang menunjukkan milik siapa SID tersebut. |
| `SAN URL SID … differs from the SID extension …` | Sertifikat menyebut dua SID yang berbeda. |
| `The SAN request attribute asked for … (…)` | Atribut `SAN` meminta UPN, nama DNS, atau URL SID yang bukan milik pemohon, beserta apakah sertifikat yang diterbitkan memuatnya. |
| `Submitted by … on behalf of …` | Pengirim bukan pemohon. |
| `SAN UPN … matches the CA record …` | SAN cocok dengan UPN pada CA, tetapi berbeda dari permintaan sebelumnya untuk akun yang sama atau berbeda dari nama akun dengan cara yang mencurigakan (lihat peringatan di atas). Periksa perubahan UPN sebelum pendaftaran. |

## Daftar pencabutan sertifikat (CRL) { #crls }

Tambahkan `--crl-output` bersama `-o` untuk menyimpan tabel `CRLs` secara terpisah dalam format yang sama, satu baris per daftar termasuk daftar kosong. `auto-parse` menulis `Accounts/CertLog-CRLs.csv` atau padanannya dalam JSON. `super-timeline` menampilkan publikasi pertama dan percobaan terakhir jika waktunya berbeda. Waktu terjadwal dilewati.

| Field | Interpretasi |
|---|---|
| `IssuerDN`, `CA-KeyID`, `CRL-RowID`, `PartitionIndex`, `CRL-Number`, `Kind`, `MinBase` | Penerbit dan kunci CA, baris, partisi, nomor, jenis, dan nomor dasar minimum. |
| `ThisUpdateTime`, `NextUpdateTime`, `EffectiveTime`, `PropagationCompleteTime` | Masa berlaku, waktu efektif, dan perkiraan selesainya penyebaran. |
| `ThisPublishTime`, `LastPublishTime`, `NextPublishTime` | Publikasi pertama, percobaan terakhir, dan jadwal publikasi berikutnya. |
| `PublishAttempts`, `PublishFlags`, `PublishFlagsValue`, `PublishStatusCode`, `PublishError` | Percobaan, bendera, nilai mentah, status, dan detail. Nol berarti CA melaporkan keberhasilan. |
| `EntryCount`, `SerialNumbers`, `RemovedSerialNumbers` | Jumlah entri, nomor seri, dan nomor yang dihapus dari daftar. |
| `SHA256`, `SourceFile`, `Problems` | Hash daftar terenkode, basis data sumber, dan kesalahan baca. |

Bandingkan nomor seri dengan daftar dasar dan delta yang sesuai. Penghapusan (alasan 8) dapat membatalkan penangguhan. Hingga 65.536 nomor seri pertama per daftar ditampilkan dan pemotongan dilaporkan. Juntei tidak memverifikasi tanda tangan. Nilai panjang dibatasi 16 MiB per baris. Periksa kesalahan baca jika nomor seri tidak ditemukan dalam daftar besar.

## Perilaku timeline { #timeline-behavior }

`auto-parse` menyimpan catatan sebagai `Accounts/CertLog.csv` (atau `.json`/`.jsonl`) dan menambahkannya ke
timeline gabungan `-j`; `-Z` mengonversi setiap field waktu, termasuk `NotBefore` dan `NotAfter`. `super-timeline`
membuat hingga tiga peristiwa per permintaan, dengan pemohon sebagai pengguna dan, sebagai path, SAN UPN pertama,
atau bila tidak ada, nama DNS SAN pertama, atau bila keduanya tidak ada, subjeknya:

| Field | Peristiwa |
|---|---|
| `SubmittedTime` | `AD CS certificate request submitted` |
| `ResolvedTime` | `AD CS certificate issued`, `AD CS certificate request denied`, `AD CS certificate request failed`, atau `AD CS certificate request resolved` untuk disposisi lainnya |
| `RevokedTime` | `AD CS certificate revoked` |

Masa berlaku, waktu efektif pencabutan, dan keterangan identitas tetap berada di detail.

## Strategi investigasi { #investigation-strategy }

1. Mulailah dari jumlah sertifikat autentikasi klien untuk identitas lain dalam ringkasan, lalu baca
   `IdentityNotes`, `Template`, dan `RequestAttributes` dari catatan-catatan tersebut.
2. Untuk sertifikat yang mencurigakan, cari autentikasi Kerberos dengan sertifikat itu (peristiwa 4768 dengan field
   sertifikat) dan logon Schannel di log Security domain controller, lalu cari nomor seri dan thumbprint-nya di
   bukti lain.
3. Periksa templat mana yang dipakai dengan atribut `SAN` atau subjek yang diberikan pendaftar, dan akun mana yang
   memintanya; bandingkan dengan pengaturan templat tersebut di Active Directory.
4. Bandingkan `Caller` dan `Requester` untuk melihat aktivitas agen pendaftaran, dan periksa `DispositionMessage`
   untuk permintaan yang diajukan ulang oleh pengelola sertifikat.
5. Periksa apakah sertifikat yang mencurigakan telah dicabut (`RevokedTime`) dan apakah CRL yang mencantumkannya
   telah diterbitkan sejak itu.

## Versi yang diuji { #tested-versions }

Pengujian menggunakan database publik dari CA Windows Server 2019 yang berasal dari pengujian
fox-it/dissect.database, dengan tiga permintaan ESC1, serta database sintetis yang ditulis dengan ESE milik
Windows 11 sendiri dalam tata letak yang sama dan dibiarkan dirty bersama log transaksinya. Setiap field dari setiap
permintaan dibandingkan dengan pembacaan oleh dissect.database dan paket `cryptography` Python; lihat
[Validasi parser](../resources/validation.md#ad-cs-certification-authority-database).

## Detail lebih lanjut { #further-details }

- [Microsoft: MS-CSRA, Certificate Services Remote Administration Protocol](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-csra/)
- [Microsoft: KB5014754, perubahan autentikasi berbasis sertifikat pada domain controller Windows](https://support.microsoft.com/en-us/topic/kb5014754-certificate-based-authentication-changes-on-windows-domain-controllers-ad2c23b0-15d8-4340-a468-4d4f3b188f16)
- [Microsoft: certutil](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/certutil)
- [SpecterOps: Certified Pre-Owned](https://specterops.io/wp-content/uploads/sites/3/2022/06/Certified_Pre-Owned.pdf)
- [fox-it/dissect.database](https://github.com/fox-it/dissect.database)
- [Velociraptor: Windows.ADCS.CertificateAuthority.EDB](https://docs.velociraptor.app/exchange/artifacts/pages/windows.adcs.certificateauthority.edb/)
- [Pencatatan Akses Pengguna (UAL)](ual.md): klien role CA, per hari
- [Microsoft MS-CSRA §3.1.1.4.1](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-csra/57f94966-f12a-479b-8ba6-f085704f274e)
- [Microsoft MS-CSRA §3.1.1.4.2](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-csra/814bb512-c0be-4812-867c-c2603a12ac8c)
- [RFC 5280 §5.3.1](https://www.rfc-editor.org/rfc/rfc5280.html#section-5.3.1)
- [Microsoft AD CS · DBDirectory](https://learn.microsoft.com/en-us/troubleshoot/windows-server/certificates-and-public-key-infrastructure-pki/move-certificate-server-database-log-files)
