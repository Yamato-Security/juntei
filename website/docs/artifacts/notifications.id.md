# Notifikasi Windows (wpndatabase.db) { #windows-notifications-wpndatabasedb }

## Apa yang dicatat database { #what-the-database-records }

Aplikasi menggunakan Windows Push Notification Platform untuk memunculkan notifikasi toast, memperbarui tile
dan badge-nya di Start, serta menerima notifikasi push mentah (raw). Windows Push Notifications User Service
(`WpnUserService_<id>`) milik setiap pengguna menyimpannya dalam sebuah database SQLite, `wpndatabase.db`, di
profil pengguna:

- `Notification`: satu baris per notifikasi yang disimpan Windows, beserta tipenya (`toast`, `tile`,
  `badge`, atau `raw`; `toastCondensed` menandai toast yang diringkas menjadi placeholder), payload XML yang
  diberikan aplikasi (judul dan teks yang ditampilkan toast, argumen peluncurannya, gambar, dan tombol), tag
  dan grup dari aplikasi, kapan notifikasi tiba, dan kapan notifikasi kedaluwarsa;
- `NotificationHandler`: satu baris per aplikasi yang terdaftar di platform (ID aplikasinya: sebuah
  AppUserModelID, nama package family beserta aplikasinya, atau path program desktop), beserta tipenya dan
  kapan baris tersebut dibuat dan terakhir diubah;
- `HandlerSettings` dan `HandlerAssets`: pengaturan dan aset notifikasi setiap aplikasi;
- `NotificationData`: nilai yang diikat (bind) aplikasi ke dalam toast, seperti nilai dan judul progress bar;
- `WNSPushChannel`: channel push cloud yang dibuka aplikasi dengan Windows Push Notification Services,
  beserta URI dan waktunya;
- `TimedNotification` (Windows 11) dan `TransientTable`: timer dan detail pengiriman, biasanya kosong;
- `Metadata`: berapa banyak notifikasi dari setiap tipe yang disimpan Windows per aplikasi.

Notifikasi tetap berada di tabel sampai kedaluwarsa atau sampai pengguna, aplikasi, atau batas jumlah milik
aplikasi menghapusnya. Di VM lab, toast kedaluwarsa tiga hari setelah tiba kecuali aplikasi menetapkan waktu
lain; menutup (dismiss) atau menghapus toast menghapus barisnya; dan setelah melewati 20 toast per aplikasi
(`toast:maxCount`), Windows mengganti toast terlama dengan baris `toastCondensed` yang menyimpan ID, tag,
grup, dan waktunya, tetapi tanpa payload. Mengganti toast dengan toast lain yang memiliki tag dan grup yang
sama menghapus baris lama dan menulis baris baru dengan ID baru. Toast terjadwal baru ditulis saat Windows
mengirimkannya. Tile dan badge milik aplikasi desktop yang tidak dikemas (packaged) tidak disimpan.

<span class="evidence-strength">Kesimpulan terbaik:</span> Windows menerima notifikasi tersebut dari aplikasi
pada waktu kedatangannya, dengan teks dan tindakan yang diberikan aplikasi. Keberadaannya tidak menunjukkan
bahwa pengguna melihat, membaca, atau menindaklanjutinya, dan teksnya adalah apa yang ditulis aplikasi.

## Lokasi dan pengumpulan { #location-and-collection }

```text
C:\Users\<user>\AppData\Local\Microsoft\Windows\Notifications\wpndatabase.db
C:\Users\<user>\AppData\Local\Microsoft\Windows\Notifications\wpndatabase.db-wal
C:\Users\<user>\AppData\Local\Microsoft\Windows\Notifications\wpndatabase.db-shm
```

Database ini berada dalam mode write-ahead log (WAL) SQLite, dan layanan membiarkannya terbuka selama pengguna
masuk. Perubahan terbarunya hanya ada di `wpndatabase.db-wal` sampai SQLite menyalinnya ke berkas database,
yang secara bawaan terjadi setelah log berisi sekitar 1.000 halaman: di VM lab, semua toast dari satu sesi
pengujian masih hanya berada di berkas `-wal`. Selalu kumpulkan berkas `-wal` yang ada di samping database;
berkas `-shm` hanyalah indeks untuk log. Waktu sistem berkas dari berkas yang sedang terbuka dapat tertinggal
dari isinya, jadi jangan menentukan waktu notifikasi berdasarkan waktu tersebut. Masukan direktori dan
`auto-parse` membaca setiap `wpndatabase.db` pada kedalaman berapa pun beserta berkas di sampingnya; gunakan
`-f` untuk satu database.

Build awal Windows 10 menyimpan notifikasi dalam berkas lain, `appdb.dat`, di folder yang sama. Juntei tidak
membacanya.

## Peringatan bagi analis { #analyst-cautions }

- `ArrivalTime` adalah saat Windows menyimpan notifikasi: di VM lab, waktu ini jatuh di antara waktu yang
  dicatat tepat sebelum dan sesudah pemanggilan oleh aplikasi. Untuk toast terjadwal, waktu ini adalah waktu
  pengirimannya.
- `ExpiryTime` adalah tenggat yang dijadwalkan: `ExpirationTime` dari aplikasi, atau jika tidak ada, (di VM
  lab) tiga hari setelah kedatangan. Waktu yang sudah lewat saat pengumpulan berarti Windows belum menghapus
  barisnya.
- `BootTime` adalah boot tempat notifikasi tiba (`BootId`, sebuah FILETIME yang cocok dengan waktu boot yang
  dilaporkan WMI di VM lab). `ExpiresOnReboot` diisi ketika aplikasi meminta agar notifikasi keluar dari pusat
  notifikasi pada restart berikutnya.
- `HandlerCreatedTime` sebuah handler adalah saat aplikasi pertama kali mendaftar ke platform (di VM lab,
  toast pertama dari sebuah ID aplikasi baru) dan `HandlerModifiedTime` adalah saat barisnya terakhir berubah.
  Keduanya ditulis sebagai teks dalam UTC. Handler bertahan lebih lama daripada notifikasinya, sehingga dapat
  menunjukkan bahwa sebuah aplikasi pernah mengirim notifikasi lama setelah notifikasi tersebut hilang.
- Judul, isi, dan gambar adalah apa yang dimasukkan aplikasi ke dalam payload. ID aplikasi dipilih oleh
  program yang memunculkan notifikasi: program apa pun dapat memunculkan toast dengan ID milik PowerShell atau
  ID karangan, seperti yang dilakukan fixture lab.
- `DisplayTimestamp` adalah waktu yang dipilih aplikasi untuk ditampilkan, bukan saat notifikasi tiba. Nilai
  tanpa zona waktu dipertahankan sebagaimana tertulis.
- Baris `toastCondensed` tidak memiliki teks. Toast lengkap yang digantikannya dapat bertahan sebagai baris
  terhapus.
- Notifikasi yang dihapus oleh pengguna atau aplikasi tidak ada di tabel. Baris terhapus yang masih tersisa di
  ruang kosong atau di halaman lama berkas `-wal` dipulihkan dengan `Status` `Deleted`, tingkat keyakinan
  (confidence), dan tempat ditemukannya. Confidence-nya biasanya `Low`; bentuk yang cocok dengan sebuah baris
  tetapi tidak memuat waktu yang valid disebutkan di `Problems`. Versi lama dari baris yang masih ada (dengan
  ID dan tipe yang sama) tidak ditulis.
- Kunci `HandlerSettings` tidak didokumentasikan oleh Microsoft dan dipertahankan sebagaimana tersimpan.
  Sebuah aplikasi desktop baru di VM lab memiliki `s:toast` dan `s:banner` bernilai 1.
- URI channel push membawa token akses untuk layanan cloud milik aplikasi. Perlakukan sebagai data sensitif.
- `DataVersion` dipertahankan sebagaimana tersimpan. Di VM lab, Windows menulis ulang nilainya di setiap baris
  setelah sebuah toast dengan data terikat.

## Mengurai dengan Juntei { #parse-with-juntei }

```text
Usage: juntei parse-sqlite notifications <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Directory to search recursively for Windows notification databases
                         (wpndatabase.db)
  -f, --file <FILE>      File path to one wpndatabase.db (its -wal file next to it is read too)

Output:
  -o, --output <FILE>       Save every record to this file
  -t, --output-type <TYPE>  csv (default), json or jsonl
  -C, --clobber             Overwrite the output file when saving
```

```bash
juntei parse-sqlite notifications -d Users -o notifications.csv
juntei parse-sqlite notifications -f wpndatabase.db -t jsonl \
  | jq 'select(.RecordType == "Notification") | {ArrivalTime, AppID, Title, Body, Launch}'
```

CSV adalah format berkas bawaan. Dengan `-t csv`, `-t json`, atau `-t jsonl` tanpa `-o`, catatan ditulis ke
stdout. Tanpa kedua opsi tersebut, hanya ringkasan yang ditampilkan. Tambahkan `-C` untuk menimpa keluaran
yang sudah ada. Keluaran tidak pernah ditulis menimpa database atau berkas `-wal` maupun `-shm`-nya, bahkan
dengan `-C`.

Juntei membaca database tanpa SQLite dan tanpa mengubahnya, dengan menerapkan frame yang sudah di-commit dari
berkas `-wal`-nya seperti yang dilakukan SQLite. Juntei menulis satu berkas dengan kolom `RecordType`:

- `Notification`: satu catatan per baris `Notification`, beserta ID aplikasi, tipe, dan waktu milik
  handler-nya, serta nilai `NotificationData`-nya;
- `Handler`: satu catatan per baris `NotificationHandler`, termasuk untuk aplikasi tanpa notifikasi, beserta
  jumlah notifikasi live yang dimilikinya serta pengaturan dan asetnya;
- `PushChannel` dan `TimedNotification`: satu catatan per baris dari tabel-tabel tersebut, beserta ID
  aplikasi milik handler-nya;

lalu baris terhapus yang dipulihkan. Handler dan channel jumlahnya sedikit, dan menyimpannya dalam berkas yang
sama dengan notifikasi membuat konteks setiap aplikasi berada dalam satu tabel; filter berdasarkan
`RecordType` untuk memisahkannya. Tabel dan kolomnya dicari berdasarkan nama, sehingga skema Windows 10 dan
Windows 11 sama-sama terbaca; kolom yang tidak diinterpretasikan tetap menyimpan nilainya di `OtherColumns`.

Payload XML dibaca tanpa deklarasi tipe dokumennya (document type declaration), dengan batas ukuran,
kedalaman, dan jumlah elemen. Judul adalah teks pertama dari binding pertama yang memiliki teks, dan isi
adalah sisa teks binding tersebut; teks yang ditempatkan sebagai atribusi disimpan terpisah. Tile mengulang
teksnya dalam satu binding per ukuran, sehingga hanya binding pertama yang dibaca; template dari semua binding
dicantumkan. Payload yang tidak well-formed tetap menyimpan apa yang sudah terbaca sebelum bagian yang rusak,
dengan catatan di `Problems`. Notifikasi raw membawa data milik aplikasi itu sendiri, yang dipertahankan
sebagaimana tersimpan dan tidak dibaca sebagai XML.

Ringkasan menghitung database (dan berapa banyak yang berkas `-wal`-nya diterapkan), pengguna, versi skema,
notifikasi per tipe, aplikasi yang memiliki notifikasi, handler, channel push, baris terhapus yang dipulihkan,
rentang waktu kedatangan, catatan tanpa waktu sama sekali, dan masalah. Database yang berkas `-wal`-nya
hilang, tidak dapat dibaca, atau rusak dilaporkan dan dibaca sejauh mungkin. Berkas bernama `wpndatabase.db`
yang bukan database notifikasi dilaporkan dan dilewati; database lainnya tetap dibaca.

## Field keluaran { #output-fields }

| Field | Interpretasi |
|---|---|
| `SourceFile` | Database yang dibaca, relatif terhadap direktori masukan, atau namanya bila memakai `-f`. |
| `User`, `UserSource` | Pengguna: folder profil dalam path database (`ProfilePath`). Kosong untuk database di luar folder profil. |
| `RecordType` | `Notification`, `Handler`, `PushChannel`, atau `TimedNotification`. |
| `Status` | `Live` menandai baris saat ini dan `Deleted` baris terhapus yang dipulihkan. `Uncommitted` menandai baris dari transaksi yang belum di-commit. `InvalidWAL` menandai baris dari frame log yang tidak valid. Keduanya tetap diekspor tetapi tidak termasuk dalam jumlah penghapusan maupun `super-timeline`. |
| `ArrivalTime`, `ExpiryTime` | Kapan notifikasi tiba dan kapan notifikasi kedaluwarsa (UTC). |
| `NotificationType` | `toast`, `tile`, `badge`, `raw`, atau `toastCondensed`, sebagaimana tersimpan. |
| `AppID`, `HandlerType` | ID aplikasi dan tipe handler: `app:desktop` (program desktop atau ID aplikasi yang didaftarkannya), `app:immersive` (aplikasi yang dikemas) atau `app:system` (komponen Windows). |
| `Title`, `Body`, `Attribution` | Teks payload: baris pertama; baris-baris lainnya, digabungkan dengan jeda baris; teks yang ditempatkan sebagai atribusi. |
| `Launch`, `ActivationType`, `Scenario` | Argumen `launch` milik elemen root (apa yang dibuka atau diteruskan ke aplikasi saat toast diklik), `activationType`, dan `scenario` (seperti `reminder`, `alarm`, atau `incomingCall`). |
| `Template` | Template setiap binding, digabungkan dengan `, `: `ToastGeneric` untuk sebagian besar toast, dan ukuran-ukuran sebuah tile, seperti `TileSmall, TileMedium, TileWide`. |
| `ImageSources` | `src` setiap gambar, digabungkan dengan ` \| ` dalam CSV. |
| `Actions` | `Content`, `Args` (`arguments`-nya), dan `ActivationType` dari setiap tombol atau item menu; `content (arguments)` digabungkan dengan ` \| ` dalam CSV. |
| `BadgeValue` | `value` milik badge: angka atau nama glyph. |
| `DisplayTimestamp` | `displayTimestamp` milik payload dalam UTC, atau sebagaimana tertulis bila tidak memiliki zona waktu. |
| `Tag`, `Group` | Tag dan grup dari aplikasi untuk notifikasi tersebut, sebagaimana tersimpan. Notifikasi baru dengan tag dan grup yang sama menggantikan yang lama. |
| `NotificationData` | Nilai yang diikat ke `{placeholders}` milik payload, menurut kunci. |
| `ExpiresOnReboot` | Apakah notifikasi dihapus pada boot berikutnya. |
| `BootTime` | `BootId`: awal boot tempat notifikasi tiba (UTC). |
| `HandlerCreatedTime`, `HandlerModifiedTime` | Kapan baris handler dibuat dan terakhir diubah (UTC). Pada catatan notifikasi dan channel, keduanya menggambarkan handler milik catatan tersebut. |
| `NotificationCount` | Pada catatan handler: jumlah notifikasi live milik handler tersebut. |
| `HandlerSettings`, `HandlerAssets` | Pada catatan handler: baris `HandlerSettings` dan `HandlerAssets` milik handler, menurut kunci. |
| `WNSID`, `ParentID` | `WNSId` milik handler (dalam sampel, `NonImmersivePackage` untuk program desktop; `System` atau nama paket untuk komponen Windows; kosong untuk aplikasi yang dikemas) dan `ParentId`. |
| `ChannelID`, `ChannelURI` | ID dan URI channel push. |
| `ChannelCreatedTime`, `ChannelExpiryTime` | Kapan channel push dibuka dan kapan channel tersebut kedaluwarsa (UTC). |
| `URL` | `Url` milik notifikasi berjadwal (timed notification). |
| `NotificationID`, `Order` | `Id` notifikasi (tetap dipertahankan saat Windows meringkasnya) dan `Order`, kunci baris (nomor baru untuk setiap baris baru). |
| `HandlerID` | `RecordId` milik handler. |
| `ActivityID` | GUID `ActivityId` milik notifikasi; kosong bila seluruhnya nol. |
| `PayloadType`, `DataVersion` | Sebagaimana tersimpan. |
| `TransientTable` | Baris-baris `TransientTable` milik notifikasi, sebagai objek. |
| `Payload` | Payload sebagaimana tersimpan: teks XML, teks UTF-16 dengan byte order mark yang didekode, atau digit heksadesimal untuk byte lainnya. |
| `OtherColumns` | Kolom baris yang tidak diinterpretasikan, beserta nilainya (misalnya `WNFEventName` dan `ContainerSid` milik handler, `DeviceVersion` milik channel push, serta `TimerEventId` dan `WnfStateName` milik notifikasi berjadwal). |
| `Confidence`, `RecoveredFrom`, `LostColumns` | Untuk baris yang dipulihkan: seberapa yakin kecocokannya dengan tabelnya, di mana record-nya ditemukan (halaman, offset, ruang kosong, atau frame `-wal` yang lebih lama), dan kolom yang nilainya hilang. |
| `Problems` | Nilai yang tidak dapat didekode, waktu yang bukan waktu, kerusakan payload, handler yang hilang, dan kerusakan lainnya. Jangan disembunyikan. |

`ArrivalTime`, `ExpiryTime`, `BootTime`, dan waktu channel push disimpan sebagai FILETIME dan ditulis dalam
UTC dengan presisi 100 nanodetiknya. Waktu handler disimpan sebagai teks yang ditulis SQLite dalam UTC
(`YYYY-MM-DD HH:MM:SS`). Nol berarti tidak diisi dan menghasilkan field kosong. Nilai yang bukan waktu tidak
dimasukkan ke field-nya dan disebutkan di `Problems`.

JSON dan JSONL memiliki field yang sama dalam urutan yang sama dengan nilai bertipe: angka tetap angka,
`ExpiresOnReboot` bernilai `true` atau `false`, dan nilai yang hilang menjadi `null`. `ImageSources`,
`Actions`, `TransientTable`, dan `LostColumns` adalah daftar, sedangkan `NotificationData`,
`HandlerSettings`, `HandlerAssets`, dan `OtherColumns` adalah objek yang kuncinya dipertahankan sebagaimana
tersimpan.

## Perilaku timeline { #timeline-behavior }

`auto-parse` menyimpan catatan sebagai `Communication/Notifications.csv` (atau `.json`/`.jsonl`) dan
menambahkannya ke timeline gabungan `-j`. `super-timeline` membuat satu peristiwa untuk setiap waktu yang
terisi:

| Catatan | Field | Peristiwa |
|---|---|---|
| `Notification` | `ArrivalTime` | `Windows notification arrived (<type>)` |
| `Notification` | `ExpiryTime` | `Windows notification expiration (<type>, scheduled removal)` |
| `Handler` | `HandlerCreatedTime` | `Windows notification handler created (app registered for notifications)` |
| `Handler` | `HandlerModifiedTime` | `Windows notification handler last modified` (hanya bila berbeda dari waktu pembuatan) |
| `PushChannel` | `ChannelCreatedTime` | `Windows push notification channel created` |
| `PushChannel` | `ChannelExpiryTime` | `Windows push notification channel expiration (scheduled)` |

`<type>` adalah tipe notifikasi. Kedatangan adalah `recorded_activity`; pembuatan dan perubahan terakhir handler
serta pembuatan channel adalah `activity_metadata`; waktu kedaluwarsa adalah `configuration_metadata`, yaitu waktu terjadwal
yang tidak menggambarkan sesuatu yang telah terjadi. Path peristiwa adalah ID aplikasi. Waktu handler muncul
sekali, pada catatannya sendiri, bukan pada setiap notifikasi. `BootTime` dan `DisplayTimestamp` tidak
menghasilkan peristiwa. Catatan tanpa waktu sama sekali tetap berada di keluaran hasil penguraian dan dihitung
sebagai catatan tanpa waktu.

## Strategi investigasi { #investigation-strategy }

1. Tampilkan daftar catatan `Handler`: aplikasi mana saja yang terdaftar untuk notifikasi, dan sejak kapan.
   Program desktop yang tidak terduga atau ID aplikasi yang tampak dibuat-buat layak diperiksa lebih dekat.
2. Baca catatan `Notification` menurut urutan `ArrivalTime`: pratinjau obrolan dan e-mail, peringatan dari
   produk keamanan, notifikasi browser, pengingat, dan argumen peluncuran yang akan dibuka oleh toast.
3. Periksa baris dengan `Status` `Deleted` untuk notifikasi yang telah dihapus sejak itu, dan baris
   `toastCondensed` untuk aplikasi yang mengirim banyak toast.
4. Bandingkan `ExpiryTime` dengan waktu pengumpulan: tabel hanya menyimpan notifikasi yang belum kedaluwarsa
   atau belum dihapus, dan hanya yang terbaru per aplikasi.
5. Konfirmasi dengan data milik aplikasi itu sendiri, tabel notifikasi push di [SRUM](srum.md), log
   peristiwa, dan [Prefetch](prefetch.md) untuk program yang disebut di `AppID`.

## Versi yang diuji { #tested-versions }

Pengujian menggunakan database publik Windows 10 milik Plaso (skema versi 7) dan database yang dibuat khusus
untuk pengujian. Dua di antaranya memutar ulang baris yang disimpan Windows 11 build 26300 (skema versi 8) di
VM lab untuk toast karangan yang dimunculkan dari PowerShell dengan tiga ID aplikasi: satu dengan perubahan
yang masih berada di berkas `-wal`, satu lagi setelah peringkasan, penghapusan, dan checkpoint. Database
sintetis memuat setiap tipe notifikasi, nilai yang tidak lazim dan payload yang rusak, transaksi yang
di-rollback, tabel minimal, dan database milik program lain; pengujian juga merusak halaman, memotong berkas,
dan merusak log. Hasilnya diperiksa terhadap pembacaan independen dengan modul `sqlite3` milik Python dan
ElementTree, terhadap setiap keadaan yang sudah di-commit dari setiap berkas `-wal` dan nilai uji Plaso, serta
di VM lab terhadap waktu toast dimunculkan dan waktu boot.

## Detail lebih lanjut { #further-details }

- [Microsoft — Skema tile, toast, dan badge](https://learn.microsoft.com/en-us/uwp/schemas/tiles/tiles-xml-schema-portal)
- [Microsoft — Skema toast](https://learn.microsoft.com/en-us/uwp/schemas/tiles/toastschema/schema-root)
- [Microsoft — Skema konten notifikasi aplikasi](https://learn.microsoft.com/en-us/windows/apps/develop/notifications/app-notifications/app-notifications-schema)
- [Microsoft — Progress bar dan data binding pada toast](https://learn.microsoft.com/en-us/windows/apps/design/shell/tiles-and-notifications/toast-progress-bar)
- [Microsoft — ToastNotification.ExpirationTime](https://learn.microsoft.com/en-us/uwp/api/windows.ui.notifications.toastnotification.expirationtime)
- [Microsoft — Ikhtisar Windows Push Notification Services (WNS)](https://learn.microsoft.com/en-us/windows/apps/design/shell/tiles-and-notifications/windows-push-notification-services--wns--overview)
- [SQLite — Write-Ahead Logging](https://www.sqlite.org/wal.html)
- [Plaso — Parser notifikasi push Windows](https://github.com/log2timeline/plaso/blob/main/plaso/parsers/sqlite_plugins/windows_push_notification.py)
- [Velociraptor — Definisi layanan notifikasi di SQLiteHunter](https://github.com/Velocidex/SQLiteHunter/blob/master/definitions/Windows_Notification_Service.yaml)
- [Velociraptor — Windows.Forensics.NotificationsDatabase](https://github.com/Velocidex/velociraptor-docs/blob/master/content/exchange/artifacts/Windows.Forensics.NotificationsDatabase.yaml)
