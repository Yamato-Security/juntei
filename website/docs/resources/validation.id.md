# Validasi parser { #parser-validation }

Crate parser yang dikelola Juntei diuji terhadap bukti publik dan implementasi
independen. Perbandingan ini membantu mendeteksi regresi dan perbedaan interpretasi; perbandingan ini
tidak membuat parser mana pun bebas dari kesalahan. Simpan bukti sumber, tinjau field masalah atau
kerusakan pada setiap record, dan validasi temuan yang berdampak besar dengan artefak atau implementasi lain.

Pernyataan di bawah ini mempertahankan informasi validasi yang sebelumnya disimpan di README utama
Juntei. Ikuti repositori parser yang ditautkan untuk fixture uji dan detail implementasi terkini.

## Amcache { #amcache }

Juntei menggunakan [ys-amcache-parser](https://github.com/Yamato-Security/ys-amcache-parser), sebuah
fork berlisensi Apache-2.0 dari
[amcache-forensic](https://github.com/SecurityRonin/amcache-forensic) milik Security Ronin.
[Dokumentasi keluarannya](https://github.com/Yamato-Security/ys-amcache-parser/blob/main/docs/output.md)
mendefinisikan setiap field executable, device, finding, dan summary.

## Job BITS { #bits-jobs }

`parse-ese bits` membaca `qmgr.db` dengan pembaca ESE milik
[ys-srum-parser](https://github.com/Yamato-Security/ys-srum-parser) dan mendekode sendiri record job dan
berkas; Microsoft tidak mendokumentasikannya. Tidak ada antrean publik yang tersedia, sehingga pengujian
menggunakan antrean Windows 11 nyata (build 26300) berisi 16 job yang sengaja dibuat di komputer lab, lalu
disanitasi. Untuk job-job tersebut, 568 nilai cocok dengan apa yang dilaporkan Windows tepat setelah BITS
memuat antrean yang disalin (`Get-BitsTransfer -AllUsers` dan `bitsadmin /info /verbose`): nama, deskripsi,
jenis, status, prioritas, pemilik beserta integrity level-nya, baris perintah dan flag notifikasi, ketiga
waktu job, proxy, flag ACL, error, pengaturan retry, kebijakan transfer, metode HTTP, berkas balasan, serta
URL, path lokal, ukuran, dan byte yang telah ditransfer dari setiap berkas. Dekode Python independen, yang
membaca baris-baris database dengan `dissect.esedb` dari Fox-IT, menghasilkan 58 record yang sama dengan
seluruh 2.552 nilainya, termasuk record hasil carving.
[BitsParser](https://github.com/fireeye/BitsParser) milik Mandiant membaca nama, deskripsi, status,
prioritas, pemilik, perintah notifikasi, waktu pembuatan, path, URL, dan ukuran yang sama sejauh tata
letaknya menjangkau; alat itu tidak membaca job unggahan atau berkas unggahan, juga tidak membaca waktu job
yang memiliki error, dan `ModifiedTime` miliknya adalah waktu lain yang
tersimpan di job, bukan waktu modifikasi yang dilaporkan Windows.

Antrean dirty yang dibuat dengan ESE milik Windows sendiri (perubahan yang sudah di-commit, satu penghapusan,
dan satu transaksi terbuka) dibaca dengan log-nya diputar ulang, sama seperti `esentutl /r` milik Windows
memulihkannya: 15 job dan 18 berkas yang sama. Salinan dirty nyata, yang tidak dipublikasikan karena log-nya
tidak dapat disanitasi, menghasilkan baris yang sama dengan hasil pemulihan Windows atas salinan tersebut.
[bits_parser](https://github.com/ANSSI-FR/bits_parser) milik ANSSI membaca antrean `qmgr0.dat` dan
`qmgr1.dat` dari Windows Vista hingga 8.1, yang belum dibaca Juntei: tidak ada sampel publik dari berkas
tersebut untuk memvalidasi sebuah pembaca dengan standar yang sama.

## Database otoritas sertifikasi AD CS { #ad-cs-certification-authority-database }

`parse-ese certlog` membaca database CA dengan pembaca ESE milik
[ys-srum-parser](https://github.com/Yamato-Security/ys-srum-parser) dan mendekode sertifikat dengan pembaca
encoding DER miliknya sendiri. Hasilnya dibandingkan dengan pembacaan independen: pembaca ESE `dissect.database`
untuk baris-barisnya, paket `cryptography` Python dan `pyasn1` untuk sertifikat dan ekstensi Microsoft, serta
aturan yang terdokumentasi untuk nama, kode, dan keterangan identitas. Pada database publik dari CA Windows Server
2019 yang berasal dari pengujian dissect.database, seluruh 528 field dari 11 permintaannya cocok. Sebuah database
sintetis yang ditulis dengan ESE milik Windows 11 sendiri dalam tata letak yang sama dibiarkan dirty bersama log
transaksinya: pemutaran ulang Juntei di memori menghasilkan 16 catatan yang sama dengan salinannya yang
dipulihkan oleh `esentutl /r`, dan seluruh 768 field cocok dengan pembacaan independen atas salinan tersebut
(dissect.database diajari membaca kompresi LZ4 pada ESE Windows 11 dengan dekoder milik `dissect.util`). Nomor
seri, hash, dan masa berlaku yang disimpan CA cocok dengan sertifikat di kedua database.

## CryptnetUrlCache { #cryptneturlcache }

`parse-file cryptnet-url-cache` membaca sendiri berkas-berkas tersebut, mengikuti struktur yang didokumentasikan
Microsoft di `wincrypt.h`. Tidak ada koleksi publik yang memuat berkas ini, sehingga pengujian menggunakan cache
sintetis. [CryptnetURLCacheParser](https://github.com/AbdulRhmanAlfaifi/CryptnetURLCacheParser) karya AbdulRhman
Alfaifi membaca URL, waktu sinkronisasi terakhir, waktu Last-Modified, ukuran konten, ETag, dan MD5 Content yang
sama dari setiap entri yang dapat dibacanya. Tata letaknya juga telah diperiksa terhadap cache nyata yang tidak
bersifat publik.

## DPAPI { #dpapi }

`parse-dpapi` membaca berkas dan melakukan kriptografinya sendiri, dengan crate RustCrypto untuk hash dan cipher
serta `num-bigint` untuk langkah RSA pada kunci cadangan domain (crate `rsa` dihindari karena advisori timing attack
yang masih terbuka, RUSTSEC-2023-0071). Setiap rahasia dibandingkan dengan impacket 0.13.1 dari Fortra: modul
`dpapi`-nya untuk master key, CREDHIST, kredensial, vault, dan kunci Wi-Fi, serta `secretsdump` untuk `DPAPI_SYSTEM`
dari hive `SYSTEM` dan `SECURITY`, dengan langkah-langkah kunci browser yang terikat ke aplikasi (AES-GCM dan
ChaCha20-Poly1305) dikerjakan secara terpisah dengan pycryptodome. Perbandingan ini hanya menjalankan impacket;
tidak ada kode impacket di dalam Juntei.

| Berkas uji | Materi kunci | Rahasia yang dibandingkan | Berbeda |
|---|---|---:|---:|
| Koleksi sintetis (`synthetic/C`) | Kata sandi lokal, dua hash NT, `DPAPI_SYSTEM` dari hive | 29, serta kedua nilai `DPAPI_SYSTEM` | 0 |
| Akun domain sintetis (`synthetic/C/Users`) | Kunci cadangan domain (`.pvk`) | 3 | 0 |
| Akun Windows 11 26H2 setelah perubahan kata sandi (`lab/after`) | Kata sandi baru, dengan rantai CREDHIST | 15 | 0 |
| Akun yang sama sebelum perubahan (`lab/before`) | Kata sandi lama | 1 | 0 |

Rahasia sintetis mencakup semua rahasia dalam koleksi kecuali satu kunci Wi-Fi yang disimpan tanpa enkripsi. Di
antaranya terdapat master key bergaya Windows Vista dengan HMAC-SHA-1 dan 3DES, kunci yang hanya dapat dibuka melalui
CREDHIST, kedua bentuk hash NT akun domain, serta kunci mesin dan kunci pengguna SYSTEM di bawah `DPAPI_SYSTEM` saat
ini dan yang lama. Di komputer lab, proses yang dijalankan dengan hive `SYSTEM` dan `SECURITY` serta kunci mesin milik
komputer itu sendiri juga membuka kredensial scheduled task yang disimpan Windows untuk akun tersebut, kunci Wi-Fi
yang dilindungi dengan kunci mesin, dan kunci browser yang terikat ke aplikasi yang dua lapisan DPAPI-nya ditulis
Windows, sebagai SYSTEM dan sebagai akun tersebut, di sekitar isi yang dibuat untuk pengujian (flag 1, 2, dan 3 serta
satu kunci biasa): impacket memberikan 24 rahasia yang sama. Berkas-berkas tersebut memuat kunci komputer itu dan
tidak dipublikasikan. Pengujian Juntei juga memastikan bahwa tanpa `--reveal` tidak ada rahasia yang masuk ke
keluaran CSV, JSON, atau JSONL, ringkasan, log, maupun linimasa gabungan, dan bahwa berkas yang rusak atau terpotong
dilaporkan tanpa menghentikan proses. Detail dan checksum ada di `test_files/dpapi/README.md`.

## Master File Table { #master-file-table }

Crate mft dari [ys-ntfs-parser](https://github.com/Yamato-Security/ys-ntfs-parser) adalah fork yang dikelola dari crate
[mft](https://github.com/omerbenamram/mft) karya Omer Ben-Amram. Pada delapan berkas `$MFT`—sampel milik
crate tersebut, NIST hacking case, dan enam berkas dari DFIR Artifact Museum—1.048.733 baris dan kolom CSV
cocok dengan parser referensi secara berurutan. Perbandingan mencakup keluaran default, `--all-times`,
`--short-names`, dan `--cutoff`; penyajian timestamp merupakan perbedaan yang disengaja.

## Log transaksi NTFS ($LogFile) { #ntfs-transaction-log-logfile }

Crate logfile dari [ys-ntfs-parser](https://github.com/Yamato-Security/ys-ntfs-parser) dikelola dari
[Sootmark ntfslog](https://github.com/Sootmark/ntfslog). Validasinya mencakup enam log lengkap dari DFIR
Artifact Museum, fixture publik versi 1.1 dan 2.0, metadata redo/undo yang didekode, dan penulisan
jurnal yang dibandingkan dengan data NTFS yang diurai secara independen. Lihat repositori parser untuk cakupan
terperinci dan perbedaan yang diketahui.

Juntei menambahkan pengujian CLI yang membandingkan setiap field CSV dengan JSON dan JSONL pada volume uji
go-ntfs publik (2.129 record), memverifikasi data redo/undo yang terpisah dan panjang payload mentah, menguji log yang rusak,
menolak penimpaan bukti, dan menjaga agar path MFT saat ini tidak mengikuti nomor record yang digunakan ulang.
Kasus regresi membedakan record MFT yang terpengaruh dari atribut terbuka yang menjadi jalur penulisannya,
memeriksa metadata entri direktori/atribut data yang datar, dan mencegah pemasangan MFT lintas volume.
Pengujian `auto-parse` multivolume mencakup berkas CSV terpisah dan satu berkas JSONL dengan provenans.

Perintah ini juga diperiksa pada enam log Windows yang dikumpulkan secara privat: seluruh 708.465 record CSV
yang diekspor cocok dengan JSONL field demi field, dan ekspor `auto-parse` per host mempertahankan jumlah record
yang sama. Bukti sumbernya tidak didistribusikan bersama repositori. Pemeriksaan ini memverifikasi konsistensi
keluaran, bukan bahwa setiap transaksi yang tercatat merepresentasikan tindakan pengguna yang telah selesai.

## Transkrip PowerShell { #powershell-transcripts }

`parse-file powershell-transcript` membaca sendiri berkas-berkas tersebut. Transkrip Windows PowerShell 5.1 milik plaso dalam bahasa Inggris dan Jerman menghasilkan nilai header, perintah, dan keluaran yang diharapkan oleh pengujian plaso. Transkrip yang ditulis PowerShell 7.6.6 (sesi interaktif dengan header pemanggilan, eksekusi `-Command`, header minimal dengan sesi yang ditambahkan, sesi yang prosesnya dimatikan, dan transkripsi melalui kebijakan) dibaca sesi demi sesi.

## Riwayat shell Unix dan REPL { #unix-shell-and-repl-histories }

`parse-file shell-history` membaca sendiri berkas-berkas tersebut, mengikuti kode setiap program yang menulis dan membacanya: bash 5.3, zsh, fish, ksh93, CPython 3.14, libedit, serta Node.js 22 dan 24. Sampel bash, zsh, dan fish milik plaso menghasilkan entri dan waktu yang diharapkan oleh pengujian plaso. bash, zsh, fish, ksh93, Python, libedit, dan Node.js menulis riwayat untuk pengujian, dan setiap program membaca kembali berkasnya dengan perintah dan waktu yang sama seperti Juntei: `history -r` (bash, dengan `HISTTIMEFORMAT`), `fc -R` (zsh), `history` (fish), `hist -l` (ksh93), `read_history_file` (REPL baru Python), `read_history()` (libedit), dan `setupHistory()` (Node.js 24). Pembacaan terpisah dengan Python atas setiap berkas uji menghasilkan baris yang sama, baik dalam CSV maupun JSON.

## Prefetch { #prefetch }

[ys-prefetch-parser](https://github.com/Yamato-Security/ys-prefetch-parser) adalah fork yang dikelola dari
[frnsc-prefetch](https://github.com/ForensicRS/frnsc-prefetch) milik ForensicRS. Keluaran yang didekodenya
dibandingkan dengan [libscca](https://github.com/libyal/libscca), implementasi Prefetch independen
milik libyal.

## Log Asisten Kompatibilitas Program { #program-compatibility-assistant-logs }

`parse-file pca` membaca sendiri berkas-berkas tersebut. Pada berkas Windows 11 22H2 dari DFIRArtifactMuseum,
seluruh 231 baris [PCAParser](https://github.com/AndrewRathbun/PCAParser) milik Andrew Rathbun sama untuk
setiap field, dan berkas uji plaso menghasilkan nilai yang diharapkan oleh parser PCA milik plaso.

## Log Penggunaan .NET CLR { #net-clr-usage-logs }

`parse-file clr-usage-logs` membaca sendiri log-log tersebut. Pembacaan independen yang ditulis dengan Python untuk
perbandingan, yang tidak berbagi kode dengan Juntei (modul `csv` Python untuk nilai-nilainya dan ekspresi reguler
untuk tiga format baris runtime), menemukan nilai yang sama di setiap kolom dari seluruh 31 log dalam set uji, baik
di keluaran CSV, JSON, maupun JSONL, dan melaporkan masalah tepat pada log yang juga dilaporkan bermasalah oleh
Juntei. Log tersebut terdiri atas 19 log yang ditulis `clr.dll` 4.8.10011.0 di VM lab Windows 11 versi 26H2 (ARM64)
untuk program uji dan Windows PowerShell, yang dijalankan sebagai pengguna, SYSTEM, LocalService, dan NetworkService
di runtime x64, x86, dan ARM64, serta 12 log sintetis: kosong, berisi NUL, terpotong, ber-padding, UTF-16 dan UTF-8
dengan byte order mark, jeda baris LF, byte yang bukan UTF-8, baris sepanjang 60.000 karakter, baris yang salah
format, arsitektur campuran, dan folder aplikasi terpaket. Eksekusi di VM juga memastikan kapan runtime menulis log:
hanya saat berhenti secara normal, paling banyak sekali dalam 24 jam, dengan mengganti berkasnya, tidak pernah
melebihi 32 KiB, dan pada build tersebut hanya jika `AllowPotentiallyInsecureAutoNgenBehaviors` diatur.

## Jurnal USN { #usn-journal }

Crate usn dari [ys-ntfs-parser](https://github.com/Yamato-Security/ys-ntfs-parser) adalah fork yang
dikelola dari [Sootmark usn](https://github.com/Sootmark/usn). Pada enam jurnal nyata, path induk
Juntei yang memperhitungkan waktu cocok dengan parser independen di setiap tempat parser tersebut me-resolve path. Juntei
juga me-resolve 4.321 record yang tidak ter-resolve dalam perbandingan tersebut. Carver-nya tidak menghasilkan record
palsu saat diuji terhadap 880 MB data `$MFT`.

## Indeks direktori ($I30) { #directory-indexes-i30 }

Modul `i30` dari crate mft milik [ys-ntfs-parser](https://github.com/Yamato-Security/ys-ntfs-parser) membaca record INDX
beserta slack-nya. Pada dua stream `$I30` dari volume yang dibuat dengan ntfs-3g (`test_files/i30/` milik
Juntei) dan pada tiga sampel `$I30` publik yang ditulis Windows, entri yang digunakan dan entri di
slack cocok dengan entri dari [dfir_ntfs](https://github.com/msuhanov/dfir_ntfs) karya Maxim Suhanov, dengan
nama dan waktu yang sama. Ketika dfir_ntfs melaporkan referensi induk yang melampaui 32 bit (byte yang menimpa
induk), Juntei membiarkan induknya kosong.

## Sektor boot ($Boot) { #boot-sector-boot }

Crate boot dari [ys-ntfs-parser](https://github.com/Yamato-Security/ys-ntfs-parser) adalah buatan Yamato
Security sendiri. Pada lima berkas `$Boot` publik dari DFIR Artifact Museum (Windows 10, 11, dan
Server 2012 R2), setiap field cocok dengan parser referensi. Pada volume yang dibuat dengan `mkntfs` dengan sektor 512,
1.024, dan 4.096 byte serta cluster 4 KiB hingga 64 KiB, ukuran, cluster `$MFT` dan `$MFTMirr`,
serta serial number cocok dengan `fsstat` dari The Sleuth Kit. `$Boot` Windows 11 dari Museum
memiliki volume serial number yang dicatat oleh berkas LNK dari host yang sama, dan kelima berkas memiliki
kode boot yang sama.

## Deskriptor keamanan ($Secure:$SDS) { #security-descriptors-securesds }

Crate secure dari [ys-ntfs-parser](https://github.com/Yamato-Security/ys-ntfs-parser) adalah buatan Yamato
Security sendiri. Pada lima stream `$SDS` dari Museum (7.808 deskriptor, 60.781 ACE),
security ID, hash, offset, pemilik, grup, control flag, dan jumlah ACE cocok dengan parser
referensi, dan tipe, flag, mask, SID, serta object type setiap ACE cocok dengan `dissect.ntfs`. Setiap
hash yang tercatat adalah milik deskriptornya, setiap salinan mirror cocok dengan entrinya, dan setiap deskriptor memiliki
SDDL, termasuk kondisi dari 3.384 callback ACE-nya.

## SRUM { #srum }

[ys-srum-parser](https://github.com/Yamato-Security/ys-srum-parser) didasarkan pada crate
[ese](https://github.com/Sootmark/ese) dan [srum](https://github.com/Sootmark/srum) milik Sootmark. Pada
11 database nyata, setiap kolom dalam 45.255 entri yang dikeluarkan cocok dengan dekode independen atas
nilai-nilai yang diekspos oleh `dissect.esedb`.

## Pencatatan Akses Pengguna { #user-access-logging }

`parse-ese ual` membaca database UAL dengan pembaca ESE yang sama. Pada 16 database nyata (308 baris,
145 di antaranya baris klien), setiap nilai cocok dengan dekode independen atas nilai-nilai yang diekspos oleh
`dissect.esedb`. Pada setiap baris klien, hari-hari yang memiliki hitungan berlangsung dari hari UTC `InsertDate`
hingga hari UTC `LastAccess`, dan jumlah hitungannya sama dengan `TotalAccesses`.

## Akun Active Directory { #active-directory-accounts }

`parse-ese ntds` membaca `ntds.dit` dengan pembaca ESE yang sama dan pemutaran ulang log transaksi yang sama
seperti `gpo-analysis`. Setiap kolom yang diekspor dari setiap principal (semua kecuali `SourceFile` dan
`Problems`) dibandingkan dengan pembacaan independen: dissect.database 1.1 dari Fox-IT untuk objek beserta
atributnya, dan pembaca ESE milik dissect untuk baris-baris `link_table`, yang dibaca sama persis, baris demi
baris, oleh pembaca ESE milik impacket (0.13.1). Skrip perbandingan mendekode sendiri metadata keanggotaan grup,
metadata replikasi penghapusan, waktu LargeInteger, serta flag akun dan grup, berdasarkan spesifikasi Microsoft.

| Database | Principal | Nilai yang dibandingkan | Berbeda |
|---|---:|---:|---:|
| Domain controller DFIR Artifact Museum, apa adanya (`--no-log-replay`) | 97 | 4.365 | 0 |
| Database yang sama, dengan log diputar ulang (dissect membaca salinan yang ditulis `ese-recover`) | 97 | 4.365 | 0 |
| Domain controller GOAD (pengujian dissect.database) | 183 | 8.235 | 0 |
| Sampel `fve` milik dissect.database | 93 | 4.185 | 0 |
| Sampel `large` milik dissect.database | 41.346 | 1.860.570 | 0 |

Kedua pembaca ESE sepakat pada setiap baris `link_table` (84, 137, 90, dan 29.063 baris). Database GOAD
memiliki satu keanggotaan grup yang telah dicabut: metadata nilainya menempatkan pencabutan pada detik yang
sama dengan `link_deltime`-nya. Tidak satu pun sampel memuat constrained delegation atau resource-based
delegation, group managed service account, akun dengan tanggal kedaluwarsa, atau keanggotaan yang dinonaktifkan,
sehingga pengujian unit mencakup hal-hal tersebut dengan nilai sintetis. Pengujian juga memastikan bahwa tidak
ada nilai atribut rahasia (hash kata sandi, supplemental credentials, nilai rahasia trust dan LSA, PEK) yang
masuk ke format keluaran mana pun. Database AD LDS dilaporkan dan tidak dibaca, dan salinan yang terpotong atau
rusak tetap mempertahankan apa yang dapat dibaca. Detail dan checksum ada di `test_files/ntds/README.md`.

## Browser web { #web-browsers }

[ys-browser-parser](https://github.com/Yamato-Security/ys-browser-parser) adalah fork yang dikelola dari crate
browser, sqlite, dan plist milik Sootmark, yang dipilih setelah dibandingkan dengan pustaka Rust lain serta dengan
Plaso, Velociraptor (SQLiteHunter), dan Hindsight pada database yang sama. `parse-sqlite browser` dibandingkan
dengan pustaka `sqlite3` yang membaca salinan setiap database beserta berkas `-wal`-nya, pada 38 database
publik: berkas uji Plaso (Chrome 8 hingga 68, Firefox 2 hingga 118), profil yang dibuat oleh Chromium 150 dan
Firefox 140, serta database uji riwayat formulir milik ys-browser-parser. Seluruh 293 kunjungan, 21 unduhan,
692 cookie, dan 41 entri formulir cocok. Entri terhapus hanya dipulihkan di tempat entri memang telah dihapus:
dua halaman dan dua kunjungan yang dihapus dari riwayat Firefox 140, beserta waktu, URL, dan judulnya, serta
entri formulir terhapus pada database uji.

## Linimasa Windows { #windows-timeline }

`parse-sqlite activities-cache` membaca `ActivitiesCache.db` dengan pembaca SQLite milik
[ys-browser-parser](https://github.com/Yamato-Security/ys-browser-parser), dengan menerapkan berkas `-wal`.
Perintah ini dibandingkan pada tiga database publik milik DFIR Artifact Museum (dua dari Windows 10 dan satu
dari Windows 11, yang seluruh tabelnya berada di berkas `-wal`) serta pada database sintetis:

- dengan pustaka `sqlite3` milik Python yang membaca salinan setiap database beserta berkas `-wal`-nya, dan
  field yang didekode secara terpisah: seluruh 2.637 nilai dari 84 aktivitas cocok, begitu pula seluruh 285
  nilai dari catatan sintetis;
- dengan pembaca SQLite dan WAL milik `dissect.database` sendiri: seluruh 1.255 nilai yang dibandingkan cocok;
- dengan parser `windows_timeline` milik Plaso: 33 peristiwa penggunaan aplikasinya memiliki waktu mulai,
  aplikasi, dan durasi yang sama, dan 44 peristiwa lainnya memiliki waktu mulai, nama tampilan, dan deskripsi
  yang sama (dibaca dari salinan tanpa aktivitas pengaturan, yang payload base64-nya menghentikan kueri Plaso).

Setiap keadaan yang sudah di-commit dalam berkas `-wal` database museum tersebut (57 dan 146 commit) juga
dibaca dengan `sqlite3`: tidak ada aktivitas yang dihapus di dalamnya, dan Juntei tidak memulihkan satu pun.
Versi baris lama yang disimpan log adalah keadaan sebelumnya dari aktivitas yang masih ada di tabel. Pada
database sintetis, aktivitas yang dihapus dan operasi yang telah diunggah adalah dua baris yang dipulihkan
Juntei.

## Capability Access Manager { #capability-access-manager }

`parse-sqlite capability-access` membaca `CapabilityAccessManager.db` dan
`CapabilityConsentStorage.db` dengan pembaca SQLite milik
[ys-browser-parser](https://github.com/Yamato-Security/ys-browser-parser), dengan menerapkan berkas `-wal`.
Tidak ditemukan database publik dengan lisensi yang mengizinkannya di-commit, sehingga makna baris-barisnya
diperiksa di VM lab Windows 11 (build 26300): lokasi digunakan oleh PowerShell dan oleh program uji, sebagai
pengguna dan sebagai SYSTEM, sementara skrip mencatat waktunya. Setiap penggunaan menghasilkan satu baris saat
penggunaan itu berhenti, dengan waktu mulai dan berhenti yang selisihnya tidak lebih dari 0,05 detik dari waktu
yang dicatat; string `FileID` berupa `0000` diikuti SHA-1 berkas program (diperiksa dengan `sha1sum`); ke-14
pengaturan cocok dengan `Value` pada key `ConsentStore` registry (1 `Allow`, 2 `Deny`, 3 `Prompt`).

- Pustaka `sqlite3` milik Python, yang membaca salinan setiap database beserta berkas `-wal`-nya, serta lookup,
  waktu, SHA-1, dan nama pengaturan yang didekode secara terpisah: seluruh 434 nilai dari 44 record live pada
  database uji cocok, begitu pula setiap nilai dari empat salinan database milik VM itu sendiri yang diambil
  selama pengujian (masing-masing hingga 89 record).
- Setiap keadaan yang sudah di-commit dalam setiap berkas `-wal` dibaca dengan `sqlite3`: baris terhapus yang
  dipulihkan Juntei dari frame `-wal` ada di keadaan sebelumnya dan tidak ada di keadaan terakhir, dan baris
  yang belum di-commit tidak ada di keadaan mana pun.
- Pengujian plugin `cam` milik dissect.target beserta database ujinya (digunakan secara lokal, tidak
  di-commit): penggunaan mikrofon oleh Edge, penggunaan Sound Recorder, dan baris identitas yang sama, serta
  seluruh 38 nilai dari tiga baris live-nya.

## Data diagnostik { #diagnostic-data }

`parse-sqlite event-transcript` membaca `EventTranscript.db` dengan pembaca SQLite yang sama. Perintah ini
dibandingkan pada database publik milik Plaso (Windows 10, 2.526 peristiwa), database VM lab Windows 11
(22 peristiwa, beserta berkas `-wal`-nya), dan database sintetis:

- dengan pengujian Plaso: 2.526 peristiwa, serta nama, hash, waktu, keyword, biner pencatat, producer, provider
  group, ukuran payload, iKey, dan versi peristiwa pertama;
- dengan pustaka `sqlite3` milik Python yang membaca salinan setiap database beserta berkas `-wal`-nya, serta
  waktu, lookup, tag, dan payload yang didekode secara terpisah: seluruh 50.860 nilai dari 2.543 peristiwa live
  pada database uji cocok, begitu pula seluruh 440 nilai dari 22 peristiwa milik VM;
- setiap keadaan yang sudah di-commit dalam berkas `-wal` database sintetis dibaca dengan `sqlite3`:
  peristiwa terhapus yang dipulihkan Juntei dari frame `-wal` ada di keadaan sebelumnya dan tidak ada di
  keadaan terakhir, dan peristiwa yang belum di-commit tidak ada di keadaan mana pun.

Dalam database Plaso, `timestamp` setiap peristiwa sama dengan `time` milik payload-nya. Di VM lab, waktu
peristiwa tertinggal 4 hari 10 jam dari jam sistem, dengan selisih yang sama untuk setiap peristiwa;
`AggregationStartTime` milik payload `AppInteractivitySummary` menunjukkan jam sistem.

## Notifikasi Windows { #windows-notifications }

`parse-sqlite notifications` membaca `wpndatabase.db` dengan pembaca SQLite milik
[ys-browser-parser](https://github.com/Yamato-Security/ys-browser-parser), dengan menerapkan berkas `-wal`.
Perintah ini dibandingkan pada database publik Windows 10 milik Plaso dan pada database yang dibuat untuk
pengujian: dua database yang memutar ulang apa yang disimpan Windows 11 build 26300 di VM lab untuk toast
karangan yang dimunculkan dari PowerShell dengan tiga ID aplikasi (satu dengan setiap perubahan masih berada
di berkas `-wal`, satu lagi setelah peringkasan, penghapusan, dan checkpoint), serta database sintetis dengan
setiap tipe notifikasi, nilai yang tidak lazim, dan payload yang rusak.

- Skrip Python yang tidak berbagi kode dengan Juntei membaca salinan setiap database dengan pustaka `sqlite3`
  milik Python, mengonversi waktunya sendiri, dan membaca payload dengan ElementTree: seluruh 1.566 nilai dari
  122 catatan live cocok kecuali satu, yaitu sebuah entity yang didefinisikan oleh deklarasi tipe dokumen
  dalam salah satu payload sintetis, yang diekspansi oleh ElementTree dan dipertahankan Juntei sebagaimana
  tertulis. Pada empat salinan database milik VM lab itu sendiri, yang berisi notifikasi nyata dari aplikasi
  lain (tidak dipublikasikan), 263 hingga 274 catatan dan hingga 2.724 nilai di setiap salinan cocok.
- Setiap keadaan yang sudah di-commit dari setiap berkas `-wal` dibaca dengan `sqlite3`: setiap notifikasi
  terhapus yang dipulihkan Juntei tanpa masalah adalah baris dari keadaan sebelumnya, dengan ID, tipe, urutan,
  tag, waktu kedatangan, dan payload yang sama (2 dari 2 dan 33 dari 34 pada kedua database putar ulang, 77
  dari 79 pada salinan dari VM). Sisanya adalah bentuk yang cocok dengan sebuah baris tetapi tidak memuat waktu
  yang valid, dan hal itu disebutkan di `Problems`.
- Nilai uji Plaso untuk database-nya (handler dan toast pertama beserta waktunya) sama.
- Di VM lab, waktu kedatangan setiap toast jatuh di antara waktu yang dicatat skrip sebelum dan sesudah
  memunculkannya, waktu kedaluwarsanya adalah yang ditetapkan skrip (atau jika tidak, tiga hari kemudian),
  waktu boot cocok dengan yang dilaporkan WMI, dan waktu pembuatan sebuah handler cocok dengan toast pertama
  aplikasi tersebut.

## Internet Explorer dan Edge lama (WebCache) { #internet-explorer-and-legacy-edge-webcache }

`parse-ese webcache` membaca `WebCacheV01.dat` dengan
[ys-browser-parser](https://github.com/Yamato-Security/ys-browser-parser). Perintah ini dibandingkan dengan
pembaca ESE milik `dissect.database` pada dua database WebCache publik milik Plaso: satu dari Internet
Explorer 11, dan satu database dirty dari Windows 10 yang berisi riwayat, unduhan, dan cookie Edge lama.
Seluruh 4.156 baris cocok, nilai demi nilai: 44 kontainer, 182 entri riwayat, 6 unduhan, 170 cookie, dan
3.754 entri lainnya. Perbandingan tersebut mendekode record unduhan secara mandiri. Record yang ditandai
terhapus oleh database dikecualikan dari keduanya.

## Indeks Windows Search { #windows-search-index }

`parse-ese windows-search` membaca `Windows.edb` dengan pembaca ESE milik
[ys-srum-parser](https://github.com/Yamato-Security/ys-srum-parser). Perintah ini dibandingkan dengan
`esedbexport` milik libyal dan SIDR milik Stroz Friedberg pada tiga indeks publik, yang semuanya dibiarkan
dirty: indeks Windows 7 milik Plaso (`SystemIndex_0A`) serta indeks Windows 10 dan Windows 11 milik DFIR
Artifact Museum (`SystemIndex_PropertyStore`, revisi format ESE 110 dan 200). Setiap path, pemilik, tipe,
nama komputer, ukuran, dan waktu cocok saat dibandingkan: 6.691 nilai dari property store Windows 11
terhadap `esedbexport`, 6.332 nilai dari property store Windows 10 terhadap SIDR, dan string Windows 7 dalam
ketiga pengodeannya terhadap `esedbexport`. Sebagian indeks Windows 10 hanya ada di halaman daun (leaf
page) yang tidak dijangkau oleh halaman cabangnya (branch page); kedua alat membacanya, begitu pula Juntei.
Satu kolom gatherer berbeda memang karena rancangannya: ESE menandai `Priority` NULL setelah sebuah item
dirayapi, yang dicetak kedua alat tersebut dari byte yang tersisa dalam record.

`parse-sqlite windows-search` membaca indeks SQLite Windows 11 22H2 dan yang lebih baru dengan pembaca SQLite
milik [ys-browser-parser](https://github.com/Yamato-Security/ys-browser-parser). Pada pasangan 22H2 milik DFIR
Artifact Museum, perintah ini dibandingkan dengan modul `sqlite3` milik Python, yang memerlukan collation
linguistik milik gatherer didaftarkan terlebih dahulu agar dapat membuka `Windows-gather.db`, serta dengan
pendekodean independen atas setiap nilai berdasarkan tipe varian yang disebutkan oleh baris metadatanya. Seluruh
572 item cocok, beserta seluruh 20.646 nilai properti dan 572 baris gatherer: 13.536 nilai CSV dan 25.954 nilai
JSON. Plugin `search` milik dissect.target dari Fox-IT, yang hanya membaca `Windows.db`, sepakat pada 3.736 path,
ukuran, tipe, ringkasan, dan waktu (dalam batas 2 mikrodetik yang hilang akibat konversi floating-point-nya).
Pembaca SQLite milik plugin itu sendiri melewatkan 227 nilai yang disimpan di sel interior b-tree, yang dibaca
oleh SQLite dan Juntei. Pasangan sintetis yang baris-baris terbarunya hanya ada di write-ahead log-nya dibaca
sebagaimana SQLite membacanya, tanpa mengubah satu berkas pun.

## Outlook { #outlook }

`parse-file outlook` membaca berkas PST, OST, `.msg`, dan `.oft` dengan
[ys-outlook-parser](https://github.com/Yamato-Security/ys-outlook-parser), yang pembaca PST dan OST-nya
merupakan fork dari [outlook-pst-rs](https://github.com/microsoft/outlook-pst-rs) milik Microsoft dan
pembaca `.msg`-nya ditulis berdasarkan spesifikasi terbuka Microsoft.

- **PST dan OST**: 66 berkas PST dan OST publik (Apache Tika, artemis, contoh Aspose.Email, DFIR
  Artifact Museum, Enron, contoh GroupDocs, java-libpst, data uji libyal, outlook-pst-rs, dan
  pst-extractor) dibandingkan dengan libpff, properti demi properti: setiap properti dari setiap
  store, folder, pesan, penerima, dan lampiran, serta data setiap lampiran. 324.175 fakta sama dan
  tidak ada yang berbeda tanpa penjelasan. Sisanya adalah apa yang hanya dibaca oleh ys-outlook-parser
  (15.846 fakta dari pesan, penerima, dan lampiran yang gagal dibaca libpff, serta dari sebuah store
  yang tidak dapat dibukanya; 8.223 dari item tersembunyi), sel penerima yang diberikan libpff sebagai
  kosong atau nol padahal barisnya menyatakan nilai itu tidak ada (49.077), entry id dan tipe folder
  yang dihitung seperti yang dilakukan MAPI (2.004), serta objek dan pesan tertanam yang diberikan
  libpff sebagai data mentahnya (480). Dua dari berkas tersebut sama sekali tidak dapat dibaca oleh
  kedua pembaca.
- **`.msg` dan `.oft`**: 214 berkas publik, dengan 2.404 pesan, penerima, dan lampiran serta 41.002
  properti, dibandingkan dengan extract-msg: 110.114 fakta sama, dan masing-masing dari 791 fakta yang
  berbeda dapat dijelaskan: 601 adalah kesalahan extract-msg terkait waktu, 35 berasal dari berkas ANSI
  yang didekodenya dengan code page yang salah, dan sisanya adalah apa yang dihilangkan atau
  ditambahkannya.
- **Input rusak**: lebih dari 260.000 berkas `.msg` hasil mutasi dan 160.000 PST hasil mutasi, serta
  berkas yang dibuat khusus, dibaca tanpa crash, hang, atau penggunaan memori yang tak terbatas.

## Pintasan LNK { #lnk-shortcuts }

[ys-lnk-parser](https://github.com/Yamato-Security/ys-lnk-parser) adalah fork yang dikelola dari crate
[shell](https://github.com/Sootmark/shell) milik Sootmark. Parser ini dibandingkan pada 1.118 pintasan
publik. Dari 30 kolom CSV yang sama dengan parser referensi, 16 nilai individual berbeda:
13 path target yang melibatkan item rusak, terpotong, placeholder, MTP, atau Control Panel; dua
list extra data block yang melibatkan blok yang tidak dikenal atau terpotong; dan satu referensi MFT yang
dibaca parser referensi dari byte yang berbeda. Juntei melaporkan struktur yang rusak alih-alih menormalisasinya
secara diam-diam.

## Jump Lists { #jump-lists }

[ys-jump-lists-parser](https://github.com/Yamato-Security/ys-jump-lists-parser) menggunakan karya compound file
dan Jump List milik Sootmark, dengan tautan tertanam yang didekode oleh `ys-lnk-parser`. Pada 77 Jump Lists
publik, seluruh 13.057 sel perbandingan bersama—termasuk timestamp hingga 100 ns—cocok dengan
parser referensi. Enam berkas yang ditolak parser referensi (custom list kosong, footer yang hilang, atau berkas
yang bukan Jump List) didekode atau dilaporkan secara eksplisit oleh Juntei.

## Tab Notepad { #notepad-tabs }

`parse-file notepad-tabs` membaca berkas-berkas itu sendiri. Sebuah pembaca Python independen yang ditulis untuk
perbandingan ini berdasarkan deskripsi format dari ogmini dan AbdulRhman Alfaifi, dan tidak berbagi kode dengan
Juntei, memberikan nilai yang sama pada seluruh 1.449 field dari 63 catatan dalam berkas uji lab, ogmini, dan
sintetis, serta pada empat snapshot tambahan dari sesi lab. Satu-satunya perbedaan ada pada berkas sintetis yang
rusak, tempat Juntei mempertahankan apa yang dapat dibaca sedangkan pembaca yang lebih ketat tidak: teks yang
terpotong, bagian yang masih terbaca dari potongan edit yang terpotong, catatan berkas status tanpa berkas tab dan
salinan jendela yang terpotong, serta tab yang ditempatkan oleh satu-satunya salinan jendela dengan daftar tab yang
utuh (yang gagal dalam pemeriksaan CRC32-nya). Waktu berkas setelah tahun 9999 kosong di Juntei, disertai masalah
yang dilaporkan.

[notepad_parser](https://github.com/AbdulRhmanAlfaifi/notepad_parser) 0.2.0 karya Alfaifi, yang dibangun dari kode
sumber, membaca 125 berkas tab: berkas lab pada delapan titik sesi, berkas ogmini, berkas sintetis, dan sampel milik
notepad_parser sendiri, dengan sampel yang besar tidak dimasukkan ke dalam pengujian Juntei. Seluruh 1.541 nilai yang
dibandingkan cocok dengan nilai Juntei: jenis tab, path, ukuran, waktu berkas (hingga detik, sebagaimana ditampilkan
notepad_parser), SHA-256, encoding, akhir baris, teks dengan potongan edit diterapkan, jumlah potongan, dan, untuk
tab tanpa berkas status, seleksi dan pengaturannya.

Berkas lab berasal dari Notepad 11.2609 di Windows 11, yang dioperasikan dengan ketukan tombol pada sebuah VM. Waktu
tersimpan setiap tab berkas sama dengan waktu tulis terakhir berkasnya, hingga ketelitian 100 nanodetik, sebagaimana
diatur sebelum Notepad membukanya atau sebagaimana ditinggalkan oleh penyimpanan Notepad sendiri, dan teks hasil
penerapan ulang setiap tab cocok dengan apa yang diketik.

## Keranjang Sampah (Recycle Bin) { #recycle-bin }

`parse-file recycle-bin` adalah parser milik Juntei sendiri. Pada sampel publik
[rifiuti2](https://github.com/abelcheung/rifiuti2), setiap record yang dibaca rifiuti2 memiliki waktu
penghapusan (hingga detik, sebagaimana ditampilkan rifiuti2), ukuran, dan path yang sama: 25 record di
tiga folder berisi berkas `$I` Windows Vista dan Windows 10. Juntei juga membaca apa yang ditolak
rifiuti2: folder yang mencampur kedua versi `$I`, header `$I` tanpa path, dan record yang terpotong,
masing-masing dengan kerusakan yang dilaporkan. Berkas `$I` dari data uji Plaso menghasilkan waktu,
ukuran, dan path yang diharapkan pengujian Plaso.

## Cache Bitmap RDP { #rdp-bitmap-cache }

`parse-file rdp-cache` adalah parser milik Juntei sendiri. Pada kofu, salah satu dari enam host dalam koleksi
CODE BLUE 2026 CTF, setiap tile dari 1.911 tile di tiga berkas `Cache????.bin`-nya sama, piksel demi piksel,
dengan gambar yang dibuat [bmc-tools](https://github.com/ANSSI-FR/bmc-tools). Begitu pula 1.980 tile dari
`Cache0000.bin` publik milik tantangan "Phantom Connection" ApoorvCTF 2025, 105 di antaranya berukuran
64 × 48 piksel. bmc-tools membaca setiap tile selebar 64 piksel, sehingga tile yang lebih sempit di tepi kanan
layar tampak miring; Juntei membaca setiap tile sesuai lebarnya sendiri.

Tidak ditemukan cache `.bmc` publik yang berisi tile: sampel di atas, seperti klien Windows 10 dan yang lebih
baru lainnya, hanya memiliki `bcache24.bmc` yang kosong. Karena itu, pembacaan `.bmc` diuji dengan berkas yang
dibuat sesuai format: tile tanpa kompresi dari keempat kedalaman warna, tile kecil yang diikuti bagian akhir
tile sebelumnya, slot yang rusak, dan 3.000 tile 16-bit acak terkompresi RLE yang menggunakan setiap order
MS-RDPBCGR 3.1.9, tanpa ada order yang berlanjut melewati akhir baris pertama tile. Juntei dan bmc-tools
mendekode seluruh 3.000 tile tersebut menjadi piksel yang sama. Ketika sebuah order dimulai di baris pertama
dan berlanjut melewatinya, hasil keduanya berbeda: Juntei mengikuti spesifikasi dan dekoder FreeRDP, yang
mempertahankan aturan baris pertama untuk seluruh order, sedangkan bmc-tools mengganti aturan di tengah
order tersebut.

## Cache thumbnail { #thumbnail-caches }

`parse-file thumbcache` adalah parser milik Juntei sendiri. Sebuah pembacaan independen yang ditulis dalam
Python khusus untuk perbandingan ini, dan tidak berbagi kode dengan Juntei, menemukan nilai yang sama di setiap
field dari 830 entri dan entri indeks (18.234 field) dalam cache dari setiap versi format: cache Windows 10 dan
Windows 11 milik DFIR Artifact Museum, cache uji Windows Vista, 7, 8.1, 10, dan 11 milik
[dissect.thumbcache](https://github.com/fox-it/dissect.thumbcache), cache Windows 7 dari
[spesimen Greendale](https://github.com/dfirlabs/greendale-specimens) milik dfirlabs, cache yang ditulis
Windows 11 versi 26H2 di sebuah VM lab sebelum dan sesudah membuat thumbnail dari gambar yang dibuat untuk
pengujian, serta cache sintetis Windows Vista hingga 11. Setiap checksum header dan data dari cache yang ditulis
Windows cocok, dan tidak ada entri yang di-carve dari cache tersebut. Pengujian Juntei mencakup cache Windows 11
milik museum, entri ketiga gambar uji dari VM lab, dan cache sintetis, termasuk berkas yang rusak.

dissect.thumbcache, yang dijalankan sebagai program terpisah, membaca 820 entri yang sama, dengan ID cache,
pengenal, ekstensi, dan SHA-256 gambar yang sama; alat ini tidak membaca cache Windows 8 (versi format 30).
Alat ini juga membaca entri indeks yang sama, kecuali di indeks Windows 8.1, tempat alat ini membaca setiap slot
4 byte terlambat: ID cache-nya di sana berisi byte flag, dan tak satu pun dari 51 ID cache yang dibacanya dari indeks uji
Windows 8.1 miliknya sendiri merupakan ID sebuah entri di cache yang ada di sampingnya. Juntei membaca slot mulai dari byte
120, tempat jumlah slot dan ukuran berkas menempatkannya dan tempat offset-nya menunjuk ke entri dengan ID cache
yang sama. Tidak tersedia cache yang ditulis Windows 8; cache sintetisnya mengikuti deskripsi libwtcdb.

ID cache tersebut adalah ID yang disimpan Windows Search. Di VM lab, ID thumbnail yang dikembalikan Windows
melalui API thumbnail-nya (`IThumbnailCache`) dan `System.ThumbnailCacheId` milik berkas-berkasnya adalah nilai
`CacheID` dari entri-entrinya, dan 13 item di `Windows.db` milik VM tersebut terkait dengan cache-nya. Indeks
Windows 11 dan Windows 10 milik museum mengaitkan 7 dan 8 item (yang terakhir sama di salinan bersih maupun
salinan dirty-nya), dan indeks Windows 7 Greendale 5 item, seperti dijelaskan di
[Mengaitkan thumbnail dengan berkasnya](../artifacts/thumbcache.md#link-a-thumbnail-to-its-file).

## ShimCache { #shimcache }

[ys-shimcache-parser](https://github.com/Yamato-Security/ys-shimcache-parser) adalah fork yang dikelola
dari [shimcache-forensic](https://github.com/SecurityRonin/shimcache-forensic) milik
Security Ronin, dengan dukungan hive registry dan
log transaksi. Pada 20 hive `SYSTEM` publik (24 control set dan 7.290 entri) ditambah 17
nilai AppCompatCache mandiri, setiap entri cocok dengan path, waktu, flag eksekusi, flag, dan
posisi yang dikeluarkan oleh parser referensi.

## Karantina Microsoft Defender { #microsoft-defender-quarantine }

[ys-defender-history-parser](https://github.com/Yamato-Security/ys-defender-history-parser) adalah
fork yang dikelola dari crate
[defender](https://github.com/Sootmark/defender) milik Sootmark. Folder karantina yang ditulis dalam format
Defender oleh tooling pengujian parser didekode secara konsisten oleh pembaca karantina
`dissect.target` yang independen.

## Log perlindungan Microsoft Defender { #microsoft-defender-protection-logs }

`parse-file defender-logs` membaca log dengan `read_mplog` dari parser yang sama. Pada tiga log perlindungan
publik dari DFIRArtifactMuseum, parser membaca setiap baris yang dibaca
[mplog_parser](https://github.com/Intrinsec/mplog_parser) milik Intrinsec, ditambah entri yang terlewat
olehnya. Pengujian Juntei menghitung entri setiap jenis dalam teks log itu sendiri dan memeriksa bahwa setiap
nilai yang dibaca parser ada di sebuah kolom atau di `Details`.

## Log alat akses jarak jauh { #remote-access-tool-logs }

`parse-file remote-access` membaca sendiri log teks milik alat-alat tersebut. AnyDesk 9.8.3 di Windows 11 dan
AnyDesk 8.1.0 di Ubuntu, dari data lab DLEAPP, menghasilkan setiap baris koneksi, baris transfer, dan peristiwa
trace yang diharapkan DLEAPP, pada baris dan waktu yang sama; hanya dua baris perintah yang berbeda, karena spasi
di akhir yang dihapus Juntei. Daftar koneksi TeamViewer 15.50.5, dari berkas uji plaso, menghasilkan nilai yang
sama dengan plaso, dan log-nya menghasilkan 1.013 entri seperti plaso; setelah dikonversi dengan offset dari baris
`Start:`-nya, sesi dalam log cocok dengan waktu mulai dan selesai koneksi masuk. Pengujian juga memeriksa daftar
koneksi AnyDesk terhadap trace-nya untuk permintaan yang sama. Tidak ditemukan berkas Atera atau ScreenConnect
asli yang boleh dipublikasikan: pengujiannya memakai berkas yang ditulis dari baris-baris yang dipublikasikan Synacktiv,
JPCERT/CC, dan Trend Micro (Atera) serta dari format pengaturan .NET (ScreenConnect).

## Berkas tugas terjadwal { #scheduled-task-files }

`parse-file scheduled-tasks` membaca sendiri XML tersebut, mengikuti skema Task Scheduler milik Microsoft. Pembacaan
independen yang ditulis dengan ElementTree milik Python untuk perbandingan menemukan nilai detail registrasi,
pengaturan, pemicu (beserta dasar waktu setiap batas), principal, dan tindakan yang sama di semua 204 berkas tugas
dari mesin Windows 10 dan Windows Server 2022 di DFIR Artifact Museum, total 5.976 field, dan keluaran CSV memuat
nilai yang sama dengan JSONL. Berkas uji sintetis mencakup setiap jenis pemicu dan tindakan, setiap pengaturan,
UTF-16 dalam kedua urutan byte, UTF-8, padding, elemen tak dikenal, dan berkas rusak; ElementTree menolak berkas
yang rusak, sehingga pengujian memeriksa apa yang dipertahankan Juntei dari berkas-berkas tersebut.

Berkas `.job` Task Scheduler 1.0 dibaca mengikuti bagian 2.4 dari
[MS-TSCH](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-tsch/96446df7-7683-40e0-a713-b01933b93b18)
milik Microsoft, dengan parser `winjob` milik plaso sebagai referensi kedua. Untuk perbandingan, pembacaan
independen yang ditulis dengan modul `struct` milik Python hanya dari spesifikasi membaca setiap field di bagian
berpanjang tetap, waktu eksekusi terakhir, string, data pengguna dan data cadangan, setiap nilai pemicu (beserta
hari, minggu, dan bulan untuk setiap jenis pemicu), serta tanda tangan job. Pembacaan ini mengambil nama
`SCHED_*` dari daftar konstanta kesalahan dan keberhasilan Task Scheduler milik Microsoft, yang memuat 43 nama
yang sama dengan tabel Juntei. Pada berkas uji Windows 7 milik plaso, `wintask.job`, dan 17 berkas sintetis
berisi konten `.job`, pembacaan ini menemukan nilai yang sama di semua 3.181 field, dan keluaran CSV memuat nilai
yang sama dengan JSONL (792 sel). `wintask.job` juga menghasilkan nilai yang diharapkan pengujian plaso: eksekusi
terakhir pada 2013-08-24 12:42:00.112, pemicu harian mulai 2013-07-12 15:42 tanpa tanggal akhir, program,
parameter, dan penulis `Brian`. Berkas sintetis mencakup versi produk Windows Vista, 7, 8, 8.1, dan 10,
setiap field dan jenis pemicu, kode status, tanda tangan job, versi dan nilai yang tidak dikenal, offset di luar
berkas, string yang lebih panjang dari berkasnya, jumlah pemicu yang lebih besar dari berkasnya, 300 pemicu, dan
berkas yang terpotong. Pada 3.000 salinan berkas-berkas ini yang byte-nya diubah, disisipi, atau dipotong secara
acak, kedua pembacaan sepakat pada semua 280.413 field dari 2.952 salinan yang masih memuat tugas, dan Juntei
membaca setiap salinan tanpa berhenti. Juntei membaca field yang oleh spesifikasi disebut ukuran array pemicu
sebagai jumlah pemicu, sebagaimana Windows menulisnya dan plaso membacanya. Tidak ditemukan berkas `.job` publik
lain dengan lisensi yang kompatibel (DFIR Artifact Museum hanya memiliki XML tugas).

## Log Windows Firewall { #windows-firewall-logs }

`parse-file firewall` membaca log-nya sendiri, menurut header `#Fields` milik setiap log. Pembacaan independen
yang ditulis dengan Python untuk perbandingan, yang tidak berbagi kode dengan Juntei, menemukan nilai yang sama
di setiap field dari semua 530 catatan pada 16 log uji (11,660 field), baik di keluaran CSV, JSON, maupun JSONL,
serta jumlah masalah yang sama pada setiap catatan. Log tersebut terdiri atas tiga log yang ditulis Windows 11
versi 26H2 di VM lab (log aktif dengan satu baris `INFO-EVENTS-LOST`, dan dua berkas
`pfirewall.log.old` dari rotasi yang berbeda, salah satunya dengan padding NUL; setiap alamat diganti), log uji publik milik plaso dalam tata letak 17 field, dan log
sintetis dengan tata letak Windows Vista hingga Windows 10, urutan field dan format waktu lain, header yang
berulang dan hilang, serta baris rusak. Log milik plaso menghasilkan 15 entri yang diharapkan pengujian plaso,
dan kesepuluh nilai yang diperiksa pengujian tersebut untuk salah satu entri: waktu, kedua alamat dan port,
ukuran, flag TCP, serta nomor sequence, acknowledgment, dan window. Pengujian Juntei juga membandingkan setiap
catatan dari log Windows 11 dengan field pada barisnya.

## Log akses server web { #web-server-access-logs }

`parse-file web-access-logs` membaca log-nya sendiri, mengikuti format terdokumentasi dari mod_log_config milik
Apache httpd, modul log Nginx, dan AccessLogValve milik Tomcat. Log ujinya adalah log uji Apache milik plaso, log
Nginx dari DFIR Artifact Museum, log yang ditulis Apache httpd 2.4.71, Nginx 1.30.6, dan Apache Tomcat 10.1.63
untuk pengujian (sepuluh log dalam format common dan combined, `vhost_common` milik Apache, `vhost_combined` milik
Debian, `main` milik Nginx, dan format dengan field tambahan) dengan 29 permintaan yang sama, di antaranya serangan dan escape yang
ditulis setiap server, serta berkas sintetis berisi varian langka, baris rusak, salinan rotasi dan gzip, dan
berkas yang bukan log akses.

Pembacaan independen yang ditulis dengan Python untuk perbandingan mencocokkan setiap baris dengan ekspresi
reguler yang dibangun dari format terdokumentasi dan mendekode escape dengan aturan setiap server, yang diambil
dari kode sumbernya. Pada 23 log akses, 391 baris, pembacaan ini menemukan 11 baris yang sama yang bukan baris
log akses dan 18 nilai yang sama di setiap 380 baris lainnya (6,840 nilai), dan keluaran CSV memuat nilai yang
sama dengan JSONL (9,384 sel). Log uji Apache milik plaso menghasilkan 14 entri dan nilai yang diharapkan
pengujian plaso; Juntei juga mempertahankan baris 8, yang dilewati plaso dengan peringatan, dan mendekode `\"`
yang dibiarkan plaso apa adanya.

Untuk pemindaian Sigma, permintaan dari setiap berkas ditulis ke log IIS W3C dengan field yang sama dan dipindai
dengan `parse-file iis --sigma`. 20 aturan deteksi bawaan yang berlaku untuk keduanya menghasilkan 148
peringatan yang sama pada 362 permintaan yang sama. Pada 3,000 salinan berkas uji yang byte-nya diubah,
disisipi, atau dipotong secara acak, Juntei membaca setiap berkas tanpa berhenti.

## Artefak turunan registry { #registry-derived-artifacts }

[ys-registry-parser](https://github.com/Yamato-Security/ys-registry-parser) dibandingkan dengan
[yarp](https://github.com/msuhanov/yarp) untuk key dan nilai yang teralokasi, pemutaran ulang transaksi pada hive dirty,
pemulihan free cell, cell slack, data di luar hive bin, dan record yang dihapus atau diganti oleh pemutaran ulang.
Perbandingan yang spesifik untuk artefak mencakup:

- layanan, nilai, dan failure action dari hive `SYSTEM` Windows 7 dan Windows 11 yang dirty;
- RecentDocs yang didekode dengan yarp dan libfwsi pada sembilan hive `NTUSER.DAT` publik;
- tugas terjadwal yang didekode secara independen dengan yarp pada tujuh hive `SOFTWARE` publik yang mencakup
  Windows 7–11, Server 2012 R2, dan Server 2022; serta
- struktur akun SAM yang dibandingkan dengan `dissect.target` pada tujuh hive `SAM` publik.

Lihat [Ucapan terima kasih](../acknowledgements.md) untuk daftar lengkap alat referensi, riset
format, spesifikasi, dan sumber bukti publik.

## Repositori WMI { #wmi-repository }

Diuji dengan Windows 7, Windows 10 22H2, Windows 11, serta Windows Server 2016 dan 2019.

Pada tiga repositori publik Windows 7, seluruh 5.936 instans terindeks cocok dengan hasil acuan python-cim yang telah dikoreksi, termasuk ruang nama, kelas, 24.356 nilai properti, dan kedua waktu header hingga mikrodetik. Objek tertanam dibandingkan melalui offset.

[Mandiant FLARE, Windows 7](https://github.com/mandiant/flare-wmi/tree/b0a5a094ff9ca7d7a1c4fc711dc00c74dec4b6b1/python-cim/tests/repos/win7) · [Sootmark WMI, python-cim](https://github.com/Sootmark/wmi/tree/68c85870619a2a081d96857ab4da584858ddf360/tests/oracle)

```bash
cargo test --locked --test wmi_repository_cli
```
