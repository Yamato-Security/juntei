# Analisis otomatis hasil pengumpulan { #automatic-collection-parsing }

`auto-parse` adalah cara tercepat untuk mengubah hasil pengumpulan triase Windows dari banyak komputer menjadi
direktori analisis yang terstruktur. Berikan root bukti dan sebuah direktori keluaran baru. Perintah ini menemukan
sistem-sistem yang dikumpulkan, mengidentifikasi nama komputernya, dan menjalankan setiap parser Juntei yang kompatibel secara
paralel.

```bash
juntei auto-parse -d <EVIDENCE> -o <OUTPUT>
```

Keluaran default adalah CSV. Tambahkan timeline JSONL untuk `jq` atau impor SIEM dengan tetap mempertahankan hasil
CSV tersebut:

```bash
juntei auto-parse -d <EVIDENCE> -o <OUTPUT> -j <OUTPUT>/timeline.jsonl
```

!!! warning "Pisahkan pohon direktori keluaran dan bukti"
    Juntei menolak direktori keluaran yang berada di dalam `<EVIDENCE>` atau berisi `<EVIDENCE>`. Hal ini
    mencegah data yang dihasilkan ditemukan kembali sebagai bukti dan mencegah `--clobber`
    menyentuh berkas di koleksi sumber.

## Image disk VHDX { #vhdx-disk-images }

Pada volume NTFS dalam image VHDX, E01, dan Ex01, Juntei membaca berkas Windows Overlay Filter (WOF) lokal per blok (XPRESS4K, XPRESS8K, XPRESS16K, dan LZX). Juntei memeriksa isi setelah dekompresi, melewati alias eksekusi aplikasi dan junction direktori, serta melaporkan berkas yang tidak dapat dibaca di `ImageErrors`. Berkas OneDrive yang sudah diunduh dan folder OneDrive dibaca seperti berkas dan folder lain. Tautan simbolis dan berkas yang hanya tersedia online tidak memiliki data lokal, sehingga menjadi placeholder kosong dan hanya dilaporkan di `ImageErrors` jika parser perlu membacanya.

Dengan `--vhdx`, `auto-parse` membaca VHDX secara native di **Linux, macOS, dan Windows** melalui [ys-vhdx-parser](https://github.com/Yamato-Security/ys-vhdx-parser). Tidak perlu mount OS, FUSE, atau hak administrator.

```bash
# A directory of images, searched recursively
juntei auto-parse -d /cases/vhdx --vhdx -o parsed
# One image
juntei auto-parse -d host1.vhdx --vhdx -o parsed -j timeline.jsonl
```

Dengan `--image-layout auto`, volume yang memiliki direktori `Windows` di akarnya dan tidak memiliki penanda koleksi diperlakukan sebagai disk untuk pemulihan indeks direktori. Gunakan `--image-layout collection` untuk koleksi logis, terutama jika koleksi itu telah diratakan ke akar volume; opsi ini hanya membaca indeks yang telah diekspor. Gunakan `--image-layout disk` untuk memulihkan indeks asli secara eksplisit. Sumber asli berakhiran `:$INDEX_ALLOCATION:$I30`.

Juntei menyalin berkas yang diperlukan parser dari volume NTFS dalam citra ke ruang kerja privat. Contohnya meliputi hive registri, metadata NTFS, basis data, log IIS dan server web lain, log Windows Firewall, transkrip PowerShell, riwayat shell, cache thumbnail, serta tugas terjadwal. Untuk basis data ESE, Juntei juga menyalin log transaksi dan berkas titik pemeriksaan dari folder yang sama untuk [Pemutaran Ulang Log ESE](ese-recover.md). Berkas biasa lainnya umumnya diwakili oleh berkas kosong dengan waktu modifikasi asli. Jika `persistence-hunter` memerlukan isi berkas, misalnya program yang dijalankan saat sistem dimulai, isinya dibaca langsung dari citra.

**Sediakan ruang untuk berkas yang disalin**, selain untuk hasil. Wilayah nol ditulis sebagai lubang jika didukung. Nama, struktur, hard link, dan waktu modifikasi dipertahankan. Waktu modifikasi sumber riwayat PowerShell serta waktu pembuatan/modifikasi/akses sumber LNK dan Jump List berasal dari snapshot metadata NTFS asli, bukan salinan sementara. Penyelesaian normal, termasuk kesalahan parser, menghapus salinan; penghentian paksa dapat meninggalkannya. Sumber tetap hanya-baca; log VHDX tertunda diterapkan hanya di memori.

Penemuan komputer, keluaran per host, CSV/JSON/JSONL, dan `-j` memakai alur penguraian yang sama seperti direktori bukti biasa. `Image` dalam `manifest.json` menunjukkan image asli, dan `EvidenceRoot` menunjukkan jalur relatif di dalam pohon image yang disiapkan. Image, volume, dan berkas yang tidak dapat dibaca, serta nama berkas yang tidak dapat direpresentasikan dengan aman, dilaporkan dalam `ImageErrors` dan baris gagal `manifest.csv`. Bukti yang dapat dibaca tetap diurai, dan proses keluar dengan status 1 jika ada masukan image yang tidak lengkap. Nama yang tidak aman atau ambigu ditolak, bukan diganti namanya diam-diam. Selain indeks direktori di atas, stream NTFS bernama seperti alternate data stream `Zone.Identifier` tidak diekstrak; artefak yang sudah dikumpulkan sebagai berkas biasa tetap tersedia.

Perintah [`mount` terpisah](mount.md) menyediakan sistem berkas bagi program lain dan tetap memerlukan Linux FUSE. `auto-parse --vhdx` tidak memakainya.

Staging secara default memakai direktori privat pada sistem berkas keluaran. Gunakan `--temp-dir` untuk memilih direktori staging yang sudah ada di disk lain. Metadata sumber asli disimpan terpisah pada sistem berkas keluaran, sehingga disk staging yang penuh tidak menghalangi parsing berkas yang sudah terbaca. Sediakan ruang untuk berkas staging dan hasil; jika sistem berkas keluaran itu sendiri penuh, hasil tidak dapat disimpan. Ctrl+C menghentikan proses parser, membersihkan ruang privat, dan keluar dengan kode 130. Penghentian paksa seperti SIGKILL atau listrik padam masih dapat meninggalkan salinan. Subdirektori yang tak dapat dibaca dilewati saat pencarian image; root input yang tak terbaca tetap merupakan kesalahan.

Direktori staging harus berada di luar direktori keluaran. Di Linux dan macOS, SIGTERM dan SIGHUP juga menghentikan proses parser dan membersihkan ruang kerja.

```bash
juntei auto-parse --vhdx -d evidence.vhdx -o parsed --temp-dir /large-disk/work
```

## Image disk E01 dan Ex01 { #e01-and-ex01-disk-images }

`--e01` membaca image fisik EWF1 (`.E01`) dan EWF2 (`.Ex01`) secara native di **Linux, macOS dan Windows**, tanpa FUSE, mount OS, atau hak administrator. Fitur ini menggunakan [ys-e01-parser](https://github.com/Yamato-Security/ys-e01-parser) dan alur parsing NTFS yang sama seperti di atas.

Berikan segmen pertama untuk image terpisah. Simpan semua berkas pendamping, termasuk `.E02`, di sampingnya dengan nama asli. Disk penuh (MBR/GPT) dan volume NTFS tunggal didukung. Gunakan `--vhdx --e01` untuk direktori campuran.

Persyaratan ruang sementara dan metadata sumber tetap sama. Image E01 biasanya berisi seluruh disk, dan semua image di-staging sebelum parsing dimulai, tetapi hanya berkas yang dibaca parser yang disalin, biasanya sebagian kecil dari ruang terpakai. Image hanya dibaca. Celah akuisisi dan kerusakan saat membuka atau membaca dilaporkan dalam `ImageErrors` dan `manifest.csv`; hasil yang terbaca dipertahankan dengan kode keluar 1. Hanya data yang diakses yang diperiksa, bukan semua chunk atau hash seluruh media. Berkas logis `.L01` dan `.Lx01` ditolak; tidak ada opsi kata sandi.

Perintah terpisah `mount` tetap memerlukan Linux FUSE; parsing otomatis native tidak.

```bash
juntei auto-parse --e01 -d evidence -o parsed
juntei auto-parse --e01 -d disk.E01 -o parsed
juntei auto-parse --vhdx --e01 -d evidence -o parsed -j timeline.jsonl
```

Untuk image VHDX dan E01, Juntei mencocokkan `SYSTEM\MountedDevices` dengan GUID partisi GPT atau dengan signature disk MBR dan offset awal dalam byte. Hanya kecocokan yang unik yang diberi huruf drive. Ini membantu menemukan database Active Directory dan log-nya di volume yang berbeda. Lihat `ImageDriveMappings` di `manifest.json` untuk memeriksa setiap pemetaan dan sumbernya.

Saat menganalisis satu image, jika bukti lain menunjukkan bahwa volume NTFS ketiga yang dapat dibaca adalah drive D, periksa offset byte yang ditampilkan lalu gunakan `--map-drive D=Volume-3`. Ulangi opsi ini untuk drive lain tanpa mengulang huruf atau volume. Pemetaan manual diprioritaskan.

```bash
juntei auto-parse --e01 -d disk.E01 --map-drive D=Volume-3 -o parsed
```

## Zona waktu keluaran { #output-time-zone }

Timestamp yang diurai secara default menggunakan UTC, terlepas dari zona waktu lokal komputer analis. UTC
menggunakan bentuk log peristiwa Windows `2026-10-20T08:46:38.2001668Z`: tanggal/waktu ISO 8601, `T`
di antara tanggal dan waktu, dan `Z` untuk UTC. Digit pecahan yang tersedia dipertahankan.
`GeneratedUTC` di `manifest.json` juga menggunakan bentuk ini. `Start time` dan `End time` pada konsol
menggunakan waktu lokal komputer analis, seperti `2026-11-04 09:15:02`, apa pun zona waktu
keluarannya.

Pilih offset tampilan tetap dengan `-Z, --timezone`:

```bash
juntei auto-parse -d evidence/ -o parsed-jst/ --timezone "+09:00"
juntei auto-parse -d evidence/ -o parsed-offset/ -Z "-01:00"
juntei auto-parse -d evidence/ -o parsed-half-hour/ -Z "+02:30"
```

Offset adalah nilai `HH:MM` dua digit bertanda (jam `00–23`, menit `00–59`). Nama seperti
`JST`, nilai yang disingkat seperti `+9`, dan rentang yang tidak valid menghasilkan error beserta contoh sintaksis.
Hilangkan opsi ini atau gunakan `--timezone "+00:00"` untuk UTC. Offset tetap tidak menerapkan aturan
daylight saving.

Opsi ini berlaku untuk timestamp yang diurai dalam hasil CSV, JSON, dan JSONL per artefak serta
ekspor JSONL `-j` tambahan. Misalnya, `2026-10-20T08:46:38.2001668Z` menjadi
`2026-10-20T17:46:38.2001668+09:00`; keduanya mendeskripsikan saat yang sama.

Nama field tetap stabil, termasuk nama yang sudah ada yang berakhiran `UTC`. Nilai yang dikonversi secara eksplisit
membawa offset yang dipilih. `OutputTimeZone` di kedua manifest mencatat offset tampilan
yang diminta, sedangkan `GeneratedUTC` tetap berupa metadata eksekusi dalam UTC. Log per parser mempertahankan ringkasan UTC asli dari parser.

Angka FILETIME/epoch mentah, dictionary nilai registry, konfigurasi zona waktu sumber, metadata
teks, nilai yang hanya berisi tanggal, dan nilai jam lokal tanpa offset yang diketahui dipertahankan. Juntei
tidak menambahkan `Z` ke waktu lokal yang tidak diketahui. Jam shell item yang berasal dari FAT (`Item*UTC` di
ShellBags/OpenSaveMRU dan `TargetItems` LNK/Jump List) tidak memiliki offset yang tercatat; label
UTC lama atau sufiks `Z` yang ditampilkan tidak membuktikan UTC, sehingga opsi offset mempertahankannya.
Kolom CSV yang berisi ringkasan teks bebas mempertahankan
teks yang tercatat; JSON/JSONL mempertahankan timestamp terurai yang bersarang sebagai field terstruktur.

UTC menggunakan keluaran parser yang ada secara langsung. Offset eksplisit yang bukan nol menambahkan tahap
pemformatan streaming di dalam setiap worker parser; ini mengubah nilai tampilan tanpa mengubah bukti.

Jika sebuah offset akan memindahkan timestamp ke luar tahun `0000–9999`, nilai tersebut mempertahankan offset
eksplisit aslinya. Nilai dengan lebih dari sembilan digit pecahan juga tetap tidak berubah alih-alih
dibulatkan. Juntei mencatat peringatan di berkas `*-logs.txt` milik parser dan mengonversi timestamp
lainnya. CSV/JSON yang rusak atau error keluaran tetap menggagalkan tugas dan membiarkan berkas hasil
asli yang terpengaruh tidak berubah.

## Apa yang ditemukannya { #what-it-discovers }

Juntei mencari secara rekursif direktori bernama `Windows` yang berisi direktori `System32`, `Prefetch`,
atau `AppCompat`, tanpa membedakan huruf besar/kecil. Pengenalan dua yang terakhir juga mendukung pengumpulan
terarah yang hanya berisi Prefetch atau Amcache. Ini mengecualikan direktori profil pengguna seperti
`AppData\Roaming\Microsoft\Windows`. Instalasi lama yang bersarang seperti
`C:\Windows.old\Windows` ditetapkan ke volume luar yang dikumpulkan alih-alih menjadi komputer
duplikat. Kedalaman maksimum default adalah 10. Ini mencakup path Velociraptor yang umum seperti:

```text
<EVIDENCE>/<collection>/uploads/auto/C%3A/Windows
```

Ubah batas ini hanya jika koleksi bersarang lebih dalam:

```bash
juntei auto-parse -d evidence -o parsed --max-depth 15
```

Untuk setiap sistem yang ditemukan, nama komputer dipilih dengan urutan berikut:

1. `hostname` di `client_info.json` pada direktori leluhur terdekat (dengan nilainya dipertahankan sebagai `FQDN` di manifest).
2. `ComputerName` di hive registry `SYSTEM` yang dikumpulkan.
3. Nama direktori koleksi terdekat yang berguna, dengan melewati drive dan struktur `uploads/auto` Velociraptor
   serta menghapus sufiks seperti `_F.…`.

Nama dibuat aman untuk digunakan sebagai nama direktori. Nama duplikat menerima sufiks numerik baik di
direktori keluarannya maupun nilai `Comp` sehingga sistem yang berbeda tetap dapat dibedakan di JSON.
Manifest menyimpan nama host persis seperti yang ditemukan dalam field `Hostname` terpisah.

Setelah mencantumkan sistem-sistem tersebut, `auto-parse` mencetak satu baris `Timezone:` tepat di atas
`Parser tasks`. Baris ini menampilkan zona waktu keluaran yang dipilih: `UTC` secara default, atau nilai seperti
`UTC+09:00` ketika `--timezone "+09:00"` digunakan. Labelnya berwarna hijau dan nilainya menggunakan
warna teks default terminal, seperti nilai ringkasan lainnya. `-K, --no-color` membuat baris tersebut polos.
Konfigurasi zona waktu sistem yang dikumpulkan tersedia di hasil
[Informasi sistem](../artifacts/system-info.md).

## Parser yang dijalankannya { #parsers-it-runs }

[**295 artefak dalam 72 kelompok**](../overview/supported-evidence.md#individual-artifacts)

Kegagalan satu parser tidak menghentikan parser lainnya. `auto-parse` menjalankan tugas-tugas ini untuk setiap komputer
yang ditemukan. Tugas-tugas ini menggunakan perintah yang dikelompokkan berdasarkan sumber yang sama seperti penguraian manual, seperti
`parse-ntfs mft`, `parse-registry amcache`, `parse-ese srum`, dan `parse-file prefetch`:

- Amcache
- [Berkas Kebijakan Grup](../artifacts/group-policy.md#files) (`parse-file group-policy`)
- [Status Kebijakan Grup di registri](../artifacts/group-policy.md#registry) (`parse-registry group-policy`)
- `$MFT`
- Record redo/undo NTFS `$LogFile`
- Record Prefetch dan timeline eksekusi Prefetch terpisah
- Jurnal USN
- Indeks direktori `$I30`
- Sektor boot `$Boot` dan deskriptor keamanan `$Secure:$SDS`
- SRUM
- Pencatatan Akses Pengguna (UAL)
- [Database Otoritas Sertifikasi AD CS](../artifacts/certlog.md): setiap permintaan sertifikat ke
  sebuah CA, beserta sertifikatnya dan keterangan bila permintaan itu menyebut identitas selain pemohon
- [Daftar pencabutan sertifikat](../artifacts/certlog.md#crls)
- Analisis Kebijakan Grup atas `ntds.dit` milik domain controller, bersama SYSVOL dan setiap komputer yang dikumpulkan
- Akun Active Directory di `ntds.dit` milik domain controller: pengguna, komputer, grup, akun layanan
  terkelola, dan akun trust, beserta flag, delegasi, waktu, dan keanggotaan grupnya
- Linimasa Windows (`ActivitiesCache.db`): aktivitas, unggahan tertunda, dan baris terhapus yang dipulihkan
- [Capability Access Manager](../artifacts/capability-access.md) (`CapabilityAccessManager.db`,
  `CapabilityConsentStorage.db`): penggunaan kamera, mikrofon, lokasi, dan kapabilitas lainnya, permintaan
  izin, serta pengaturan privasi
- [Data Diagnostik](../artifacts/event-transcript.md) (`EventTranscript.db`): peristiwa yang disimpan Windows
  untuk Diagnostic Data Viewer
- Notifikasi Windows (`wpndatabase.db`): toast, tile, badge, dan notifikasi raw beserta teksnya, aplikasi yang
  terdaftar untuk notifikasi, channel push, dan notifikasi terhapus yang dipulihkan
- Riwayat, unduhan, cookie, dan riwayat formulir browser web (browser berbasis Chromium dan Firefox)
- WebCache milik Internet Explorer dan Edge lama: riwayat, unduhan, cookie, dan entri cache
- Job BITS (`qmgr.db`): setiap unduhan dan unggahan dalam antrean beserta URL, path lokal, pemilik,
  status, error, dan baris perintah notifikasinya, serta record lama yang di-carve dari database
- Indeks Windows Search: setiap berkas, folder, e-mail, dan halaman web yang diindeks beserta metadata dan
  cuplikan teksnya, dari `Windows.edb` dan dari database SQLite pada Windows 11 22H2 dan yang lebih baru,
  dalam satu tabel
- Berkas PST, OST, MSG, dan OFT Outlook: folder, item, penerima, lampiran, kontak, item kalender, dan tugas
- Pintasan LNK
- Jump Lists
- [Tab Notepad](../artifacts/notepad-tabs.md): tab Notepad Windows 11 beserta berkas, pengaturan, dan teksnya (edit
  yang belum disimpan diterapkan ulang) serta urutan tab di jendela-jendelanya
- Recycle Bin: path asli, ukuran, waktu penghapusan, dan pengguna dari item yang dihapus
- [Cache thumbnail](../artifacts/thumbcache.md): setiap thumbnail yang di-cache Explorer, dengan ID cache,
  tipe gambar, ukuran, dan SHA-256-nya (gambarnya tidak disimpan)
- Berkas tugas terjadwal (`Windows\System32\Tasks` dan `Windows\Tasks\*.job`): tindakan, akun, pemicu, pengaturan,
  dan detail registrasi setiap tugas, serta eksekusi terakhir berkas `.job`
- Cache bitmap RDP: tile dari layar jarak jauh yang dilihat pengguna, dengan gambar kolase untuk setiap
  berkas cache
- Log AnyDesk, TeamViewer, Splashtop, RustDesk, Atera, dan ScreenConnect: koneksi, permintaan sesi, ID dan
  alamat jarak jauh, autentikasi, transfer berkas, perintah, dan akhir sesi
- ShimCache
- Persistence Hunter (131 pemeriksaan persistensi lintas sumber dengan profil allow/block)
- Riwayat deteksi Defender: setiap deteksi beserta status, pengguna, proses, dan resource-nya,
  termasuk ancaman yang tidak pernah dikarantina
- Metadata karantina Defender
- Riwayat dialog Open dan Save As
- semua key dan nilai registry, termasuk data terhapus yang dapat dipulihkan
- layanan, RecentDocs, TaskCache, akun SAM, lokasi autostart registry, UserAssist, BAM,
  program terinstal, MuiCache, ShellBags, dan perangkat USB
- informasi sistem: nama, versi Windows, zona waktu, shutdown terakhir, profil, dan SID
- kebijakan audit: peristiwa keamanan mana yang diatur untuk dicatat oleh sistem
- konfigurasi boot (BCD dan BCD-Template)
- profil jaringan, antarmuka, share, port proxy, dan route
- nama dan waktu LSA secrets, serta cached domain logon yang sedang digunakan (tidak ada yang didekripsi)
- [Kredensial dan Kunci DPAPI](../artifacts/dpapi.md): master key, CREDHIST, berkas Credential Manager, vault,
  profil Wi-Fi, dan kunci browser Chromium, beserta apa yang dibuka oleh `DPAPI_SYSTEM` milik komputer itu sendiri
  (tidak ada kata sandi yang diterima dan tidak ada rahasia yang diungkap)
- [Log Asisten Kompatibilitas Program](../artifacts/pca.md)
- [Log Penggunaan .NET CLR](../artifacts/clr-usage-logs.md)
- [Repositori WMI](../artifacts/wmi-repository.md)
- [Riwayat PowerShell](../artifacts/powershell-history.md), [Transkrip PowerShell](../artifacts/powershell-transcripts.md), [Riwayat shell Unix dan REPL](../artifacts/shell-history.md)
- [CryptnetUrlCache](../artifacts/cryptnet-url-cache.md)
- [Log Windows Firewall](../artifacts/firewall.md)
- [Log IIS W3C dan HTTPERR](execution.md#parse-file-iis)
- [Log akses web](../artifacts/web-access-logs.md) (Apache, Nginx, dan Tomcat)
- [Log Perlindungan Defender](../artifacts/defender-logs.md)
- [Kompatibilitas aplikasi](../artifacts/appcompat.md), [FeatureUsage, RecentApps, dan item yang disematkan di taskbar](../artifacts/featureusage.md), [Riwayat aplikasi](../artifacts/app-history.md)
- [Daftar MRU (Most-Recently-Used)](../artifacts/mru.md), [Microsoft Office](../artifacts/office.md), [Pengaturan keamanan](../artifacts/security-settings.md)

Persistence Hunter mempertahankan setiap tingkat keparahan (`--min-severity info`), termasuk kecocokan allow parsial.
`LOW` adalah klasifikasi untuk diselidiki; metadata signature yang tidak ada juga dapat menghasilkannya untuk perintah
berbahaya. Inventaris otomatis tidak membuang entri-entri ini dengan menggunakan ambang batas medium
default dari perintah manual.

Hunter menggunakan satu worker di dalam setiap proses parser otomatis. Ini mencegah `auto-parse -T <N>`
melipatgandakan anggaran prosesnya dengan pool lain seukuran jumlah CPU di setiap proses anak. `persistence-hunter -T <N>`
yang dijalankan secara mandiri mengendalikan thread worker milik hunter itu sendiri.

Keluaran CSV `$MFT` menyertakan semua timestamp dan nama pendek. Keluaran registry menyertakan data mentah dan
interpretasi FILETIME untuk nilai `REG_QWORD`. Keluaran SRUM JSON dan JSONL menyertakan metadata
value-state. Berkas Defender dan stream `$MFT` residen **tidak diekstrak** secara otomatis.

Dengan `--mft-slack`, keluaran `$MFT` juga menyertakan nama berkas yang tersisa di slack record FILE, sama seperti yang ditulis oleh [`parse-ntfs mft -x`](../artifacts/mft.md): baris bertanda `FromSlack` dalam CSV, dan `SlackFileNames` dalam JSON dan JSONL. `--code-page` berlaku untuk berkas LNK, Jump List, ShellBags, dan OpenSaveMRU.

Artefak yang tidak dikumpulkan merupakan tugas `skipped` yang normal, bukan kegagalan.

## Tata letak keluaran { #output-layout }

Hasil diorganisasikan berdasarkan komputer dan kategori investigasi. Direktori kategori menggunakan
PascalCase, seperti `Accounts` dan `FileAndFolderOpening`. Tabel Amcache dan Jump Lists berada
langsung di kategorinya dengan prefiks nama berkas. Nama direktori komputer mempertahankan ejaan sebagaimana ditemukan. Direktori keluaran
yang sudah ada tidak dimigrasikan; pilih direktori keluaran baru saat beralih dari penamaan yang lama. Setiap parser menulis
berkas `<artifact>-logs.txt` di samping hasilnya, termasuk ketika artefak tidak dikumpulkan.
CSV menyimpan tabel terpisah karena setiap artefak memiliki kolom yang berbeda:

```text
<OUTPUT>/
├── manifest.json
├── manifest.csv
├── HOST1/
│   ├── Accounts/
│   │   ├── CertLog.csv
│   │   ├── CertLog-CRLs.csv
│   │   ├── CertLog-logs.txt
│   │   ├── DPAPI.csv
│   │   ├── DPAPI-logs.txt
│   │   ├── Registry-LsaSecrets.csv
│   │   ├── Registry-LsaSecrets-logs.txt
│   │   ├── Registry-SAM.csv
│   │   └── Registry-SAM-logs.txt
│   ├── Applications/
│   │   ├── Registry-AppHistory.csv
│   │   ├── Registry-AppHistory-logs.txt
│   │   ├── Registry-InstalledPrograms.csv
│   │   └── Registry-InstalledPrograms-logs.txt
│   ├── BrowserActivity/
│   │   ├── Browser-Cookies.csv
│   │   ├── Browser-Downloads.csv
│   │   ├── Browser-FormHistory.csv
│   │   ├── Browser-History.csv
│   │   ├── Browser-logs.txt
│   │   ├── WebCache-Containers.csv
│   │   ├── WebCache-Cookies.csv
│   │   ├── WebCache-Downloads.csv
│   │   ├── WebCache-Entries.csv
│   │   ├── WebCache-History.csv
│   │   └── WebCache-logs.txt
│   ├── Communication/
│   │   ├── Notifications.csv
│   │   ├── Notifications-logs.txt
│   │   ├── Outlook-Attachments.csv
│   │   ├── Outlook-Calendar.csv
│   │   ├── Outlook-Contacts.csv
│   │   ├── Outlook-Files.csv
│   │   ├── Outlook-Folders.csv
│   │   ├── Outlook-Items.csv
│   │   ├── Outlook-Recipients.csv
│   │   ├── Outlook-Tasks.csv
│   │   └── Outlook-logs.txt
│   ├── ExternalDevices/
│   │   ├── Registry-USB.csv
│   │   └── Registry-USB-logs.txt
│   ├── FileAndFolderOpening/
│   │   ├── JumpLists-AutomaticDestinations.csv
│   │   ├── JumpLists-CustomDestinations.csv
│   │   ├── JumpLists-logs.txt
│   │   ├── LNK.csv
│   │   ├── LNK-logs.txt
│   │   ├── NotepadTabs.csv
│   │   ├── NotepadTabs-logs.txt
│   │   ├── Registry-Office.csv
│   │   ├── Registry-Office-logs.txt
│   │   ├── Registry-MRU.csv
│   │   ├── Registry-MRU-logs.txt
│   │   ├── Registry-OpenSaveMRU.csv
│   │   ├── Registry-OpenSaveMRU-logs.txt
│   │   ├── Registry-RecentDocs.csv
│   │   ├── Registry-RecentDocs-logs.txt
│   │   ├── Registry-ShellBags.csv
│   │   └── Registry-ShellBags-logs.txt
│   ├── FileExistence/
│   │   ├── RecycleBin.csv
│   │   ├── RecycleBin-logs.txt
│   │   ├── Registry-Amcache-Devices.csv
│   │   ├── Registry-Amcache-Files.csv
│   │   ├── Registry-Amcache-Summary.csv
│   │   ├── Registry-Amcache-logs.txt
│   │   ├── Registry-ShimCache.csv
│   │   ├── Registry-ShimCache-logs.txt
│   │   ├── Thumbcache.csv
│   │   ├── Thumbcache-logs.txt
│   │   ├── WindowsSearch.csv
│   │   └── WindowsSearch-logs.txt
│   ├── FileSystem/
│   │   ├── Boot.csv
│   │   ├── Boot-logs.txt
│   │   ├── I30.csv
│   │   ├── I30-logs.txt
│   │   ├── LogFile.csv
│   │   ├── LogFile-logs.txt
│   │   ├── MFT.csv
│   │   ├── MFT-logs.txt
│   │   ├── SecureSDS.csv
│   │   ├── SecureSDS-logs.txt
│   │   ├── UsnJournal.csv
│   │   └── UsnJournal-logs.txt
│   ├── NetworkActivity/
│   │   ├── BitsJobs.csv
│   │   ├── BitsJobs-logs.txt
│   │   ├── CryptnetUrlCache.csv
│   │   ├── CryptnetUrlCache-logs.txt
│   │   ├── FirewallLogs.csv
│   │   ├── FirewallLogs-logs.txt
│   │   ├── IIS-Requests.csv  # when IIS logs are found
│   │   ├── IIS-SigmaAlerts.csv  # with --sigma or --sigma-rules
│   │   ├── IIS-logs.txt
│   │   ├── Registry-Networks.csv
│   │   ├── Registry-Networks-logs.txt
│   │   ├── SRUM-NetworkConnections.csv
│   │   ├── SRUM-NetworkUsages.csv
│   │   ├── SRUM-PushNotifications.csv
│   │   ├── WebAccessLogs-Requests.csv
│   │   ├── WebAccessLogs-SigmaAlerts.csv
│   │   └── WebAccessLogs-logs.txt
│   ├── LateralMovement/
│   │   ├── GPO-GPOs.csv  # and the other GPO-<Table>.csv tables, from a domain controller
│   │   ├── GPO-logs.txt
│   │   ├── NTDS.csv  # accounts, computers and groups, from a domain controller
│   │   ├── NTDS-logs.txt
│   │   ├── RdpCache/  # collages; also every tile with --extract-rdp-tiles
│   │   ├── RdpCache.csv
│   │   ├── RdpCache-logs.txt
│   │   ├── Registry-RemoteAccess.csv
│   │   ├── Registry-RemoteAccess-logs.txt
│   │   ├── RemoteAccessLogs.csv
│   │   ├── RemoteAccessLogs-logs.txt
│   │   ├── UAL-Clients.csv
│   │   ├── UAL-RoleAccess.csv
│   │   ├── UAL-SystemIdentity.csv
│   │   └── UAL-logs.txt
│   ├── Persistence/
│   │   ├── PersistenceHunter.csv
│   │   ├── PersistenceHunter-logs.txt
│   │   ├── Registry-BCD.csv
│   │   ├── Registry-BCD-logs.txt
│   │   ├── Registry-Persistence.csv
│   │   ├── Registry-Persistence-logs.txt
│   │   ├── Registry-Services.csv
│   │   ├── Registry-Services-logs.txt
│   │   ├── Registry-TaskCache.csv
│   │   ├── Registry-TaskCache-logs.txt
│   │   ├── ScheduledTasks.csv
│   │   ├── ScheduledTasks-logs.txt
│   │   ├── WMIRepository.csv
│   │   └── WMIRepository-logs.txt
│   ├── ProcessExecution/
│   │   ├── ActivitiesCache.csv
│   │   ├── ActivitiesCache-logs.txt
│   │   ├── CapabilityAccess.csv
│   │   ├── CapabilityAccess-logs.txt
│   │   ├── Registry-AppCompat.csv
│   │   ├── Registry-AppCompat-logs.txt
│   │   ├── Registry-FeatureUsage.csv
│   │   ├── Registry-FeatureUsage-logs.txt
│   │   ├── Registry-BAM.csv
│   │   ├── Registry-BAM-logs.txt
│   │   ├── Registry-MuiCache.csv
│   │   ├── Registry-MuiCache-logs.txt
│   │   ├── Prefetch.csv
│   │   ├── Prefetch-logs.txt
│   │   ├── PrefetchTimeline.csv
│   │   ├── PrefetchTimeline-logs.txt
│   │   ├── PCA.csv
│   │   ├── PCA-logs.txt
│   │   ├── CLRUsageLogs.csv
│   │   ├── CLRUsageLogs-logs.txt
│   │   ├── SRUM-AppResourceUseInfo.csv
│   │   ├── SRUM-AppTimelineProvider.csv
│   │   ├── Registry-UserAssist.csv
│   │   └── Registry-UserAssist-logs.txt
│   ├── Registry/
│   │   ├── Registry-Dump.csv
│   │   └── Registry-Dump-logs.txt
│   ├── SecurityProducts/
│   │   ├── Registry-SecuritySettings.csv
│   │   ├── Registry-SecuritySettings-logs.txt
│   │   ├── DefenderHistory.csv
│   │   ├── DefenderHistory-logs.txt
│   │   ├── DefenderLogs.csv
│   │   ├── DefenderLogs-logs.txt
│   │   ├── DefenderQuarantine.csv
│   │   ├── DefenderQuarantine-logs.txt
│   │   └── DefenderQuarantined/  # only with -x
│   ├── ShellHistory/
│   │   ├── PowerShellHistory.csv
│   │   ├── PowerShellHistory-logs.txt
│   │   ├── PowerShellTranscripts.csv
│   │   ├── PowerShellTranscripts-logs.txt
│   │   ├── ShellHistory.csv
│   │   └── ShellHistory-logs.txt
│   └── SystemInformation/
│       ├── EventTranscript.csv
│       ├── EventTranscript-logs.txt
│       ├── GroupPolicy.csv
│       ├── GroupPolicy-logs.txt
│       ├── Registry-AuditPolicy.csv
│       ├── Registry-AuditPolicy-logs.txt
│       ├── Registry-GroupPolicy.csv
│       ├── Registry-GroupPolicy-logs.txt
│       ├── Registry-SystemInfo.csv
│       ├── Registry-SystemInfo-logs.txt
│       ├── SRUM-IdentityMap.csv
│       ├── SRUM-VfuProvider.csv
│       └── SRUM-logs.txt
└── HOST2/
    └── …
```

| Kategori | Artefak |
|---|---|
| `Accounts` | Akun lokal SAM, nama dan waktu LSA secrets, master key, kredensial, vault, profil Wi-Fi, dan kunci browser DPAPI, permintaan sertifikat AD CS |
| `Applications` | Riwayat aplikasi (jejak alat pihak ketiga) |
| `Applications` | Program terinstal |
| `BrowserActivity` | Riwayat, unduhan, cookie, dan riwayat formulir browser web, termasuk entri terhapus yang dipulihkan; WebCache milik Internet Explorer dan Edge lama |
| `Communication` | Berkas PST, OST, MSG, dan OFT Outlook: folder, item, penerima, lampiran, kontak, item kalender, dan tugas; notifikasi Windows (`wpndatabase.db`) |
| `ExternalDevices` | Perangkat dan volume USB |
| `FileAndFolderOpening` | Jump Lists, pintasan LNK, Microsoft Office, daftar MRU, tab Notepad, dialog Open dan Save As, RecentDocs, ShellBags |
| `FileExistence` | Amcache, Recycle Bin, ShimCache, cache thumbnail, indeks Windows Search |
| `FileSystem` | `$Boot`, `$I30`, `$LogFile`, `$MFT`, `$Secure:$SDS`, Jurnal USN |
| `NetworkActivity` | Job BITS (unduhan dan unggahan dalam antrean); cache URL CryptoAPI (unduhan `certutil -urlcache`, CRL, dan respons OCSP); log Windows Firewall (koneksi yang diizinkan dan paket yang dibuang); permintaan IIS dan, dengan `--sigma`, peringatan Sigma-nya; profil jaringan, antarmuka, share, port proxy, dan route; koneksi, lalu lintas, dan push notification SRUM; log akses Apache, Nginx, dan Tomcat beserta peringatan Sigma-nya |
| `LateralMovement` | Koneksi keluar Remote Desktop, PuTTY, dan WinSCP milik pengguna, mapped drive, dan share; log AnyDesk, TeamViewer, Splashtop, RustDesk, Atera, dan ScreenConnect; cache bitmap RDP (tile dari layar jarak jauh); Pencatatan Akses Pengguna (klien dari role-role sebuah server); Kebijakan Grup dari `ntds.dit` dan SYSVOL milik domain controller; akun, komputer, dan grup Active Directory dari `ntds.dit` |
| `Persistence` | Temuan Persistence Hunter, konfigurasi boot (BCD), autostart registry, layanan, TaskCache, berkas tugas terjadwal (`Windows\System32\Tasks` dan `Windows\Tasks\*.job`), Repositori WMI |
| `ProcessExecution` | Kompatibilitas aplikasi, BAM dan DAM, Capability Access Manager (penggunaan kamera, mikrofon, dan lokasi), log penggunaan .NET CLR, FeatureUsage dan item yang disematkan, MuiCache, Prefetch, timeline Prefetch, aktivitas aplikasi/CPU SRUM, UserAssist, Linimasa Windows (`ActivitiesCache.db`) |
| `Registry` | Key dan nilai hive umum, termasuk record yang dipulihkan |
| `SecurityProducts` | Riwayat deteksi Defender; metadata karantina Defender dan konten hasil ekstraksi opsional; pengaturan keamanan (Defender, UAC, perlindungan kredensial, RDP, firewall, logging) |
| `ShellHistory` | Riwayat perintah PowerShell PSReadLine; waktu modifikasi berkas adalah metadata, tanpa waktu eksekusi perintah; riwayat shell Unix (Git Bash dan WSL) serta prompt Python dan Node.js |
| `SystemInformation` | Nama, versi Windows, zona waktu, shutdown terakhir, profil, SID, dan kebijakan audit; data diagnostik (`EventTranscript.db`); energi/kapasitas SRUM, identity map, dan provider yang tidak dikenal |

Kategori membantu mengorganisasikan investigasi; kategori bukan bukti adanya aktivitas tertentu. Misalnya,
entri Amcache dan ShimCache saja tidak menetapkan adanya eksekusi. SRUM mencatat penggunaan sumber daya;
lihat panduan artefak sebelum menarik kesimpulan bahwa sebuah program telah berjalan.

CSV, JSON, dan JSONL menggunakan kategori yang sama. Satu berkas `<artifact>-logs.txt` per tugas parser berisi
perintah persis dan pesan-pesannya; misalnya, `HOST1/FileSystem/MFT-logs.txt` dan
`HOST1/ProcessExecution/Prefetch-logs.txt`. JSON dan JSONL menggunakan nama berkas log yang sama.
Amcache dan Jump Lists masing-masing memiliki satu log bersama di samping tabel-tabelnya yang berprefiks. Tabel provider SRUM ditempatkan langsung
di `NetworkActivity`, `ProcessExecution`, dan `SystemInformation`, dengan berkas
`SystemInformation/SRUM-logs.txt` bersama. Tidak ada subdirektori `logs/` yang dibuat.

Nama berkas CSV default adalah `Registry-SAM.csv`, `LNK.csv`, `RecycleBin.csv`, `RdpCache.csv`, `Registry-RecentDocs.csv`, `Registry-ShimCache.csv`, `LogFile.csv`,
`I30.csv`, `MFT.csv`, `UsnJournal.csv`, `Boot.csv`, `SecureSDS.csv`, `Registry-Networks.csv`, `Registry-Persistence.csv`, `Registry-Services.csv`, `Registry-TaskCache.csv`, `Registry-BCD.csv`,
`PersistenceHunter.csv`,
`PCA.csv`,
`CLRUsageLogs.csv`,
`BitsJobs.csv`,
`CryptnetUrlCache.csv`,
`FirewallLogs.csv`,
`NotepadTabs.csv`,
`WebAccessLogs-Requests.csv`, `WebAccessLogs-SigmaAlerts.csv`,
`NTDS.csv`,
`PowerShellHistory.csv`, `PowerShellTranscripts.csv`,
`ShellHistory.csv`,
`ScheduledTasks.csv`, `WMIRepository.csv`,
`Registry-LsaSecrets.csv`,
`DPAPI.csv`,
`GroupPolicy.csv`, `Registry-GroupPolicy.csv`,
`PrefetchTimeline.csv`, `Prefetch.csv`, `Registry-UserAssist.csv`, `Registry-AppCompat.csv`, `Registry-Office.csv`, `Registry-FeatureUsage.csv`, `Registry-AppHistory.csv`, `Registry-MRU.csv`, `Registry-SystemInfo.csv`, `Registry-RemoteAccess.csv`, `RemoteAccessLogs.csv`, `Registry-OpenSaveMRU.csv`, `Registry-InstalledPrograms.csv`, `Registry-BAM.csv`, `Registry-MuiCache.csv`, `Registry-ShellBags.csv`, `Registry-USB.csv`, `Registry-SecuritySettings.csv`, `Registry-AuditPolicy.csv`, `Registry-Dump.csv`,
`DefenderHistory.csv`, `DefenderLogs.csv`, `DefenderQuarantine.csv`, `Thumbcache.csv`, `WindowsSearch.csv`, `ActivitiesCache.csv`, `Notifications.csv`, `CapabilityAccess.csv`, dan `EventTranscript.csv`. Tabel yang berasal dari registry menggunakan prefiks `Registry-`, termasuk
`Registry-ShimCache.csv`, `Registry-UserAssist.csv`, `Registry-BAM.csv`, dan `Registry-SystemInfo.csv`.
Key dan nilai hive umum ada di `Registry-Dump.csv`. Tabel Amcache adalah
`FileExistence/Registry-Amcache-Devices.csv`, `Registry-Amcache-Files.csv`,
dan `Registry-Amcache-Summary.csv`. Jump Lists menggunakan
`FileAndFolderOpening/JumpLists-AutomaticDestinations.csv` dan
`JumpLists-CustomDestinations.csv`. Tidak ada subdirektori Amcache atau Jump Lists.
Tabel SRUM menggunakan nama berkas `SRUM-` langsung di bawah kategorinya, misalnya
`NetworkActivity/SRUM-NetworkConnections.csv`.
Permintaan IIS berada di `NetworkActivity/IIS-Requests.csv`, beserta `IIS-logs.txt`. Dengan `--sigma` atau
`--sigma-rules`, kecocokan aturan berada di `IIS-SigmaAlerts.csv`; lihat
[Log IIS W3C dan HTTPERR](execution.md#parse-file-iis).
Tabel Pencatatan Akses Pengguna berada di `LateralMovement`, satu berkas per tabel, seperti
`UAL-Clients.csv` dan `UAL-SystemIdentity.csv`, beserta `UAL-logs.txt`; lihat
[Pencatatan Akses Pengguna (UAL)](../artifacts/ual.md#automatic-parsing).
Tabel Kebijakan Grup berada di `LateralMovement`, satu berkas per tabel, seperti `GPO-GPOs.csv` dan
`GPO-Affected.csv`, beserta `GPO-logs.txt`; lihat
[Analisis Kebijakan Grup](gpo-analysis.md#in-auto-parse-and-super-timeline).
Akun Active Directory berada di `LateralMovement/NTDS.csv`, di samping tabel Kebijakan Grup, beserta
`NTDS-logs.txt`; lihat [Akun Active Directory](../artifacts/ntds.md#automatic-parsing).
Record DPAPI berada di `Accounts/DPAPI.csv`, beserta `DPAPI-logs.txt`. Record ini berisi metadata dan apa yang
dibuka oleh `DPAPI_SYSTEM` milik komputer itu sendiri, hanya dengan panjang rahasianya; lihat
[Kredensial dan Kunci DPAPI](../artifacts/dpapi.md#automatic-parsing).
Record cache bitmap RDP berada di `LateralMovement/RdpCache.csv`, dan kolase setiap berkas cache berada di
`LateralMovement/RdpCache/<user>/<cache file>/`, dengan setiap tile di sampingnya bila
`--extract-rdp-tiles` diberikan; lihat [Cache Bitmap RDP](../artifacts/rdp-cache.md#automatic-parsing).
Tabel browser web berada di `BrowserActivity`: `Browser-History.csv`, `Browser-Downloads.csv`,
`Browser-Cookies.csv`, dan `Browser-FormHistory.csv`, beserta `Browser-logs.txt`; lihat
[Browser web](../artifacts/browser.md#automatic-parsing). Tabel WebCache milik Internet Explorer dan Edge
lama juga berada di sana: `WebCache-History.csv`, `WebCache-Downloads.csv`,
`WebCache-Cookies.csv`, `WebCache-Entries.csv`, dan `WebCache-Containers.csv`, beserta
`WebCache-logs.txt`; lihat [Internet Explorer dan Edge lama](../artifacts/webcache.md#automatic-parsing).
Tabel Outlook berada di `Communication`: `Outlook-Files.csv`, `Outlook-Folders.csv`,
`Outlook-Items.csv`, `Outlook-Recipients.csv`, `Outlook-Attachments.csv`, `Outlook-Contacts.csv`,
`Outlook-Calendar.csv`, dan `Outlook-Tasks.csv`, beserta `Outlook-logs.txt`; lihat
[Outlook](../artifacts/outlook.md#automatic-parsing). Notifikasi Windows berada di
`Communication/Notifications.csv`, beserta `Notifications-logs.txt`; lihat
[Notifikasi Windows](../artifacts/notifications.md#timeline-behavior).
Lihat [tabel penempatan SRUM selengkapnya](../artifacts/srum.md#categorized-auto-parse-output).

Log sesuai dengan nama artefak yang ditulis dengan huruf kapital, seperti `Registry-SAM-logs.txt`, `PrefetchTimeline-logs.txt`,
dan `Registry-UserAssist-logs.txt`. Berkas JSON/JSONL menggunakan stem yang sama, misalnya `MFT.jsonl`; pengenal
`Artifact` record adalah `mft` untuk query. Keluaran multitabel memiliki
`Registry-Amcache-logs.txt` atau `JumpLists-logs.txt` di samping tabel-tabelnya. Log SRUM bersama berada
di `SystemInformation`.


`manifest.json` mencatat `Hostname` asli yang ditemukan, identitas `Comp` keluaran/record yang unik,
provenans nama host, path bukti, `Category` artefak, command line, durasi, exit
code, path hasil, path log, timeline JSONL yang diminta dan error ekspor apa pun, apakah ekstraksi Defender diminta,
serta apakah setiap tugas
berhasil, menghasilkan data parsial, dilewati, atau gagal. Tugas yang membaca basis data ESE yang dirty mencantumkannya di
`EseLogReplay`, beserta log transaksi yang diputar ulang atau alasan log tersebut tidak diputar ulang.

Auto-parse tidak menulis path absolut apa pun, sehingga hasil dapat dibagikan tanpa memperlihatkan lokasi bukti,
hasil, atau Juntei di sistem analisis:

- Path bukti relatif terhadap direktori bukti. Terminal mencantumkan setiap komputer beserta
  direktorinya di dalam bukti (`HOST1: ./HOST1_F`), dan parser dijalankan di direktori bukti serta
  diberi path semacam itu. Kolom path sumber pada hasil (`SourceFile`, `SourcePath`, …), log,
  serta `EvidenceRoot` dan `WindowsDirectories` di manifest menunjukkan letak setiap berkas di dalam
  bukti (`./HOST1_F/C/Windows/Prefetch/CMD.EXE-6D6290C5.pf`).
- Path hasil di manifest dan log (`Output`, `OutputFiles`, `Log`, `JSON-Timeline`, path
  keluaran di `Command`) serta `ExtractedFile` milik Defender relatif terhadap direktori keluaran
  (`./HOST1/ProcessExecution/Prefetch.csv`, `../siem.jsonl` untuk timeline di sampingnya). `Command`
  dimulai dengan nama program (`juntei`); path buktinya relatif terhadap direktori bukti
  dan path keluarannya relatif terhadap direktori keluaran.
- `EvidenceDirectory` dan `OutputDirectory` adalah nama kedua direktori tersebut. `ManifestVersion` 2
  menandai manifest yang mencatat path hasil dari direktori keluaran; manifest yang lebih lama tidak memiliki
  `ManifestVersion` dan mencatatnya sebagaimana diberikan ke `-o`. Eksekusi ulang dengan `-C` membaca keduanya.
- Terminal menampilkan path keluaran atau timeline sebagaimana diberikan jika path tersebut relatif, dan dari
  direktori saat ini jika path tersebut absolut (`../results/`).

Setelah jumlah proses paralel, terminal menampilkan ukuran total berkas dari
sistem Windows yang ditemukan (`Total filesize: 26.1 MiB`).

Pesan progres menampilkan komputer dan artefak yang sedang aktif diikuti dengan perkiraan ukuran
input, misalnya `HOST1 / prefetch (~2.0 MiB)`. Sekelompok berkas menggunakan ukuran gabungannya; setiap
tugas MFT, LogFile, atau Jurnal USN menampilkan ukuran inputnya masing-masing. Perkiraan tidak menyertakan log transaksi
tambahan dan berkas pengayaan serta tidak memprediksi ukuran keluaran yang diurai.

`manifest.csv` menyediakan indeks tugas yang sama dalam bentuk tabel yang ramah spreadsheet, dengan satu baris per
tugas parser. Isinya mencakup `Comp`, `Hostname` asli, `FQDN`, `HostnameSource`, `EvidenceRoot`,
`Artifact`, `Category`, `OutputType`, `Purpose`, `Status`, `DurationMs`, `ExitCode`, `Output`, `OutputFiles`, `Log`,
`Error`, dan `Command`. `Purpose` bernilai `artifact` untuk hasil yang dikategorikan atau `json_timeline` untuk
tahap JSONL native tambahan yang digunakan bersama CSV. `OutputType` adalah format keluaran parser yang sebenarnya.
`Command` adalah array JSON berisi executable dan argumennya, dengan mempertahankan spasi dan tanda kutip.
Untuk SRUM, `Output` adalah direktori komputer, `OutputFiles` adalah array JSON berisi path keluaran
provider yang persis, dan `Category` menyebutkan lokasi log bersama (`SystemInformation`).
Berkas dikategorikan secara individual; `OutputFiles` juga muncul di manifest JSON.

Filter `Status` ke `skipped` atau `failed` untuk menemukan tugas yang perlu ditinjau; `Error` milik tugas yang dilewati
dapat kosong, dengan penjelasannya ada di berkas `Log`-nya.

Periksa juga tugas WMI berstatus `partial`. Jika ada data yang gagal didekode atau diperlukan generasi yang lebih lama, `auto-parse` menyimpan baris yang terbaca, menyertakannya dalam ekspor JSONL gabungan jika diminta, dan keluar dengan kode 1. Pemulihan lengkap dari salinan lain pada generasi yang sama hanya menghasilkan peringatan.

Ringkasan terminal menyertakan jumlah total dan ukuran berkas reguler yang saat ini berada di bawah
direktori keluaran, termasuk kedua manifest, log parser, dan berkas hasil ekstraksi. Symbolic link tidak
diikuti. Ukuran diskalakan secara otomatis menggunakan pemformat yang sama dengan `Total filesize`, dengan
satuan seperti `KiB`, `MiB`, dan `GiB`:

```text
Results saved: output/ ( 125 files / 40.5 MiB )
```

Tabel Amcache dan SRUM menggunakan `-Source1`, `-Source2`, dst. ketika beberapa database sumber
dikumpulkan. Log parser bersama mencatat path dari asli ke akhir, dan record JSON/JSONL
mempertahankan provenans sumber. Tugas CSV Amcache/Jump Lists mencantumkan path tabel persisnya di
`OutputFiles` manifest; `Output` miliknya adalah direktori kategori investigasi. Ekspor JSON dan JSONL
Amcache dan Jump Lists sudah berupa berkas tunggal bernama `Registry-Amcache.json[l]` dan
`JumpLists.json[l]`. Timeline gabungan `-j` mempertahankan isi record dan nilai `Artifact` yang sama.
`--clobber` menggunakan manifest sebelumnya untuk menghapus keluaran yang tercatat, termasuk nama-nama sebelumnya,
dengan tetap mempertahankan berkas kategori yang tidak terkait. Koleksi volume tunggal yang normal menulis record `$MFT` dan Jurnal USN langsung ke
`FileSystem/MFT.csv` dan `FileSystem/UsnJournal.csv`. Volume tambahan yang dikumpulkan menggunakan berkas
saudara bernomor seperti `FileSystem/MFT-2.csv` dan `FileSystem/MFT-2-logs.txt`.

## Salinan bayangan Kumade { #kumade-shadow-copies }

Berikan seluruh hasil ekspor Kumade ke `-d`. Simpan `Plan.json` atau `Manifest.jsonl` bersama folder
volume. Juntei membacanya tanpa membuat atau memasang snapshot. Tata letak lama `C/VSS1_…`
membutuhkan ruang sementara di direktori keluaran untuk memisahkan salinan berkas terkini.

Setiap sumber memiliki inventaris sendiri. `SourceVolume` dan `KumadeSourceID` menunjukkan volume
dan folder sumber. `SourceKind` membedakan akuisisi langsung (`Live`), snapshot yang dibuat saat
akuisisi (`CollectorSnapshot`), dan snapshot terdahulu (`Historical`). `ShadowCopyID` dan
`ShadowCopyCreatedUTC` menunjukkan ID dan waktu pembuatan jika diketahui.

Buka `SystemInformation/ShadowCopyFindings.csv` di folder sumber terdahulu untuk melihat rekaman
EVTX dan kunci registri yang hanya ada di salinan lama, serta nilai yang hilang atau berubah.
`ComparisonUnavailable` menandai bagian yang tidak dapat dibandingkan. Retensi, rotasi log, dan
cakupan akuisisi juga bisa menyebabkan perbedaan. Waktu peristiwa atau penulisan terakhir kunci
tidak memastikan kapan data hilang.

## Ingesti JSON dan SIEM { #json-and-siem-ingestion }

Setiap record JSON atau JSONL menerima dua field tingkat teratas:

- `Comp`: sistem sumber.
- `Artifact`: parser Juntei yang menghasilkan record, seperti `mft` atau `prefetch-timeline`.

`-j, --json-timeline <FILE>` membuat satu berkas JSONL tambahan, terlepas dari format hasil
individual. Semua keluaran yang dikategorikan beserta log-nya tetap dipertahankan:

```bash
# Default CSV tables plus a SIEM timeline
juntei auto-parse -d evidence -o parsed -j parsed/timeline.jsonl

# Pretty JSON results plus a SIEM timeline
juntei auto-parse -d evidence -o parsed-json -t json -j parsed-json/timeline.jsonl

# Individual JSONL results plus a consolidated JSONL timeline
juntei auto-parse -d evidence -o parsed-jsonl -t jsonl -j parsed-jsonl/timeline.jsonl
```

Nama berkas digunakan sebagaimana diberikan; path relatif bersifat relatif terhadap direktori kerja saat ini.
Berkas dapat berada di root keluaran, subdirektori keluaran lain yang tidak dicadangkan, atau di luar direktori
keluaran. Bukti, manifest, hasil/log per komputer, dan direktori parser sementara tidak dapat
digunakan sebagai tujuan. Berkas yang sudah ada memerlukan `-C`; ekspor yang gagal membiarkannya utuh.

Dalam **mode CSV**, Juntei menjalankan tahap JSONL native tambahan sehingga berkas SIEM mempertahankan
tipe numerik dan boolean, data bersarang, field mentah, dan metadata yang dapat dihilangkan oleh tabel CSV.
Tugas tambahan ini berbagi batas konkurensi `-T` yang sama, tidak mengekstrak konten karantina lagi, dan
memiliki log sidecar `*-json-timeline-logs.txt` tersendiri. Kedua manifest membedakan tujuan dan
format keluarannya. Berkas JSONL sementara dihapus setelah eksekusi berhasil; berkas tersebut dipertahankan jika sebuah
parser atau ekspor gagal. Perhitungkan waktu pemrosesan tambahan dan ruang disk sementara.

Dalam **mode JSON**, Juntei mengalirkan hasil yang ada ke JSONL ringkas tanpa mengurai ulang
bukti. Laporan Amcache diperluas menjadi record summary, file, dan device individual yang sama
seperti JSONL native. Dalam **mode JSONL**, record beranotasi yang ada digabungkan secara langsung.
Semua mode menggunakan struktur record SIEM yang sama. Dataset mempertahankan timestamp dan field artefak
native; dataset tidak menciptakan timestamp peristiwa bersama atau mengurutkan artefak yang heterogen secara global.

Tabel `Findings` dipertahankan hanya jika ada dalam laporan lama; keluaran parser baru tidak membuatnya.

```bash
jq -c 'select(.Comp == "HOST1" and .Artifact == "prefetch")' parsed/timeline.jsonl
jq -r 'select(.Artifact == "mft") | .FullPath? // empty' parsed/timeline.jsonl
```

`manifest.json` mencatat path `JSON-Timeline` yang diminta dan `JSON-TimelineError` apa pun. Record
tugasnya, serta `manifest.csv`, tetap menunjuk ke keluaran artefak yang dipertahankan. Tugas CSV khusus timeline
yang berhasil merujuk ke berkas JSONL akhir alih-alih berkas sementara yang telah dihapus. Jika ada parser yang gagal,
eksekusi berakhir dengan status tidak berhasil dan timeline hanya berisi hasil yang berhasil; periksa manifest
dan log kategori sebelum menganggapnya lengkap. Ringkasan jumlah/ukuran berkas mencakup berkas di dalam
direktori keluaran; timeline eksternal dilaporkan secara terpisah sebagai `JSONL timeline: <FILE>`.

## Performa { #performance }

Tugas parser merupakan proses terpisah, sehingga artefak yang berat bagi CPU dapat berjalan bersamaan dan kerusakan pada
satu parser tidak dapat menghentikan seluruh eksekusi. Secara default, Juntei menggunakan jumlah CPU logis. Batasi
konkurensi ketika bukti berada di disk yang lambat atau sistem memiliki sedikit memori:

```bash
juntei auto-parse -d evidence -o parsed -T 4
```

## Penggunaan { #usage }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei auto-parse -d <EVIDENCE> -o <OUTPUT> [OPTIONS]

Web Server Sigma:
      --sigma               Scan IIS, Apache, Nginx and Tomcat requests with the bundled webserver Sigma rules
      --sigma-rules <PATH>  Also load webserver rules from a YAML file or directory (enables the scan)

Input:
  -d, --directory <EVIDENCE>       Evidence directory containing one or more collected Windows systems
      --max-depth <DEPTH>          Maximum directory depth at which to discover a Windows directory [default: 10]
      --vhdx                       Parse VHDX images natively on Linux, macOS and Windows (read-only; temporary disk space required)
      --e01                        Parse E01/Ex01 images natively (split images from their first segment; temporary disk space required)
      --temp-dir <DIR>             Directory for private image staging (default: output filesystem)
      --image-layout <LAYOUT>      Source layout for native directory indexes (auto detects Windows at the volume root) [default: auto] [possible values: auto, disk, collection]
      --map-drive <LETTER=VOLUME>  Assign a drive letter in one image, e.g. D=Volume-3 (repeatable)
      --no-log-replay              Read ESE databases without replaying transaction logs

Output:
  -o, --output <DIR>                  New directory in which to create per-computer results
  -t, --output-type <TYPE>            Output type: csv (default), json, or jsonl [default: csv]
  -j, --json-timeline <FILE>          Create a single JSONL timeline to import into a SIEM
  -Z, --timezone <OFFSET>             Display parsed timestamps using a fixed UTC offset (UTC by default) [default: +00:00]
  -C, --clobber                       Overwrite outputs in an existing directory (never deletes unrelated files)
  -x, --extract-defender-quarantined  Extract Defender-quarantined files
      --extract-rdp-tiles             Save each RDP bitmap cache tile as a BMP image too, not only the collages

Performance:
  -T, --threads <N>  Parser processes to run at once (default: logical CPU count)

Parsing:
      --code-page <NUMBER>  Windows code page for ANSI strings in LNK files, Jump Lists, ShellBags and OpenSaveMRU [default: 1252]
      --mft-slack           Recover the file names left in the slack of $MFT records

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

Gunakan direktori keluaran baru jika memungkinkan. `-C` hanya menghapus atau menimpa target
yang dihasilkan secara persis untuk eksekusi ini, sehingga artefak yang kini tidak ada tidak dapat meninggalkan hasil usang. Opsi ini tidak menghapus
berkas yang tidak terkait atau seluruh pohon keluaran. Opsi ini juga menghapus direktori
`SecurityProducts/DefenderQuarantined/` dan `LateralMovement/RdpCache/` setiap komputer, dan direktori
`defender-quarantined/` yang dicadangkan dari tata letak datar sebelumnya, sebelum penguraian, baik eksekusi
baru menggunakan `-x` atau `--extract-rdp-tiles` maupun tidak.

Gunakan direktori keluaran baru saat beralih dari tata letak datar yang lebih lama. Berkas CSV/JSON sebelumnya
tidak dipindahkan atau dihapus secara otomatis.

!!! danger "Perlakukan konten Defender hasil ekstraksi sebagai malware"
    `-x, --extract-defender-quarantined` menulis konten yang dikarantina ke disk di bawah direktori
    `SecurityProducts/DefenderQuarantined/` setiap komputer. Stream biner yang dipulihkan berakhiran `.quarantined`, dan Juntei
    menghapus izin eksekusinya. Setiap deskriptor keamanan biner juga mendapat laporan `.security_descriptor.txt`
    yang dapat dibaca, berisi kepemilikan, izin, dan SDDL. Jangan pernah mengeksekusi payload yang dipulihkan. Gunakan sistem
    analisis yang terisolasi dan perkirakan bahwa perangkat lunak antivirus atau EDR akan memberi peringatan atau menghapus konten yang dipulihkan.

Lihat [membaca deskriptor keamanan yang dipulihkan](../artifacts/defender-quarantine.md#reading-the-recovered-security-descriptor)
untuk field laporan dan keterbatasan forensiknya.

Auto-parse juga membaca koneksi jarak jauh milik pengguna (RDP, PuTTY, WinSCP, dan mapped drive).

## Membuat linimasa gabungan kronologis { #build-a-chronological-super-timeline }

Setelah parsing, gunakan [`super-timeline`](super-timeline.md) untuk mengubah timestamp yang tercatat menjadi peristiwa berlabel. Tambahkan `--sort` untuk mengurutkannya lintas komputer dan artefak:

```bash
juntei super-timeline -d output/ -o SuperTimeline.csv --sort
```

Ekspor `-j, --json-timeline` tetap berupa satu berkas JSONL gabungan berisi rekaman asli. Ekspor ini mempertahankan skema parser; ekspor ini tidak menguraikan field timestamp atau mengurutkan peristiwa. Simpan ekspor ini bersama hasil masing-masing parser untuk peninjauan tingkat bukti.

## Riwayat PowerShell { #powershell-history }

Berkas `<Host>_history.txt` yang berada langsung dalam folder `PSReadLine` ditemukan secara rekursif dan disalin saat staging VHDX/E01. Berkas dengan akhiran yang sama di luar folder tersebut dikecualikan; uraikan salinan dengan nama atau lokasi kustom secara eksplisit memakai `parse-file powershell-history -f <FILE>`.

Hasil disimpan sebagai `ShellHistory/PowerShellHistory.csv` (atau `.json`/`.jsonl` sesuai format pilihan), dengan entri manifes dan log parser seperti biasa. `FileLastWriteTime` adalah waktu modifikasi berkas sumber, termasuk metadata image asli, bukan waktu eksekusi perintah. `auto-parse -Z` mengubah offset tampilannya bersama waktu keluaran lain; parser mandiri tidak memiliki opsi `-Z`. Timeline gabungan `-j` menyertakan baris riwayat. Baris tersebut tidak memiliki waktu, sehingga `super-timeline` tidak membuat peristiwa darinya dan menghitungnya sebagai rekaman tanpa waktu. Lihat [Riwayat PowerShell](../artifacts/powershell-history.md).

## Transkrip PowerShell { #powershell-transcripts }

Berkas bernama `PowerShell_transcript.*.txt` ditemukan di folder mana pun dan disalin saat staging VHDX/E01. Hasil disimpan sebagai `ShellHistory/PowerShellTranscripts.csv` (atau `.json`/`.jsonl` sesuai format pilihan). Waktunya adalah waktu lokal komputer tanpa offset, sehingga `-Z` membiarkannya sebagaimana tertulis dan `super-timeline` memerlukan `--assume-offset` untuk menempatkannya. Perintah tanpa waktu mulai hanya ada dalam hasil penguraian. Lihat [Transkrip PowerShell](../artifacts/powershell-transcripts.md).

## Riwayat shell Unix dan REPL { #unix-shell-and-repl-histories }

Berkas `.bash_history`, `.sh_history`, `.zsh_history`, `.zhistory`, `.local\share\fish\fish_history`, `.python_history`, dan `.node_repl_history` ditemukan di profil pengguna, layanan, dan sistem serta di folder home distribusi WSL (`rootfs\home\<user>` dan `rootfs\root`, serta `lxss\home\<user>` dan `lxss\root` pada rilis WSL pertama), lalu disalin saat staging VHDX/E01. Nama yang sama di folder lain dikecualikan. Hasil disimpan sebagai `ShellHistory/ShellHistory.csv` (atau `.json`/`.jsonl` sesuai format pilihan). Waktunya dalam UTC, sehingga `-Z` menampilkannya pada offset yang dipilih, dan `super-timeline` membuat peristiwa dari setiap entri yang memiliki waktu. Sebagian besar entri tidak memiliki waktu dan hanya ada dalam hasil penguraian. Lihat [Riwayat shell Unix dan REPL](../artifacts/shell-history.md).

## Tab Notepad { #notepad-tabs }

Berkas yang dinamai dengan GUID (`<GUID>.bin`, `<GUID>.0.bin`, dan `<GUID>.1.bin`) di folder `TabState` dan `WindowState` ditemukan di profil mana pun, lalu disalin saat staging VHDX/E01. Nama yang sama di folder lain dikecualikan. Hasil disimpan sebagai `FileAndFolderOpening/NotepadTabs.csv` (atau `.json`/`.jsonl` sesuai format pilihan). Waktu berkas yang tersimpan dalam UTC, sehingga `-Z` menampilkannya pada offset yang dipilih, dan `super-timeline` membuat peristiwa dari waktu berkas tersimpan milik setiap tab. Lihat [Tab Notepad](../artifacts/notepad-tabs.md).

## Cache thumbnail { #thumbnail-caches }

Berkas `thumbcache_*.db`, termasuk `thumbcache_idx.db`, ditemukan di folder mana pun dan disalin saat staging VHDX/E01. Hasil disimpan sebagai `FileExistence/Thumbcache.csv` (atau `.json`/`.jsonl` sesuai format pilihan), satu baris per thumbnail yang di-cache. Gambarnya tidak disimpan; jalankan `parse-file thumbcache --extract <DIR>` pada folder `Explorer` yang dikumpulkan untuk mendapatkannya. Hanya indeks Windows Vista yang memiliki waktu, yaitu waktu modifikasi terakhir berkas sumber: `-Z` menampilkannya pada offset yang dipilih dan `super-timeline` membuat peristiwa dari setiap waktu tersebut. Lihat [Cache Thumbnail](../artifacts/thumbcache.md).
