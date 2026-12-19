# Linimasa Windows (ActivitiesCache.db) { #windows-timeline-activitiescachedb }

## Apa yang dicatat database { #what-the-database-records }

Windows 10 versi 1803 menambahkan Timeline (linimasa), riwayat aktivitas yang ditampilkan Task View di bawah
jendela-jendela yang terbuka. Layanan pengguna Connected Devices Platform (`CDPUserSvc`) mencatat "aktivitas"
dalam sebuah database SQLite, `ActivitiesCache.db`, satu untuk setiap akun yang masuk (sign in) ke komputer:

- aplikasi, berkas, atau halaman web yang dibuka (`ActivityType` 5, `Open`), beserta path dan URI konten
  dokumen jika aplikasi melaporkannya;
- aplikasi yang sedang digunakan di latar depan (`ActivityType` 6, `AppInUse`), beserta waktu mulai, waktu
  selesai, dan berapa detik pengguna aktif di dalamnya;
- penyalinan atau penempelan (`ActivityType` 16, `CopyPaste`), dan, dengan clipboard cloud, teks yang disalin
  itu sendiri (`ActivityType` 10, `Clipboard`);
- pengaturan Windows yang disimpan di sana (`ActivityType` 11, `Settings`), seperti lampu malam (night light),
  pena, dan Quick Settings, dalam payload biner.

Tabel `Activity` memuat aktivitas-aktivitas tersebut. `ActivityOperation` memuat perubahan yang diantrekan
untuk diunggah ke cloud akun: satu baris per penyisipan, pembaruan, atau penghapusan yang diantrekan.
`Activity_PackageId` mencantumkan nama-nama aplikasi yang dapat digunakan untuk menemukan setiap aktivitas.

Ketika opsi "Send my activity history to Microsoft" (kirim riwayat aktivitas saya ke Microsoft) diaktifkan,
aktivitas diunggah, dan aktivitas dari perangkat lain milik akun tersebut ikut turun ke database ini.
Microsoft berhenti mengunggah aktivitas baru untuk akun Microsoft pada Juli 2021; akun kerja dan sekolah tetap
tersinkronisasi. Windows 11 tidak memiliki tampilan Timeline, dan pembaruan Januari 2024-nya (KB5034204)
menghapus opsi untuk mengirim riwayat aktivitas dari Windows 11 22H2 dan 23H2. Windows 11 masih menulis
database ini, dengan catatan yang lebih sedikit dan berumur lebih pendek.

<span class="evidence-strength">Kesimpulan terbaik:</span> riwayat aktivitas akun tersebut mencatat aktivitas
itu, dengan aplikasi, dokumen, dan waktu yang tercatat. Aktivitas yang disinkronkan dari perangkat lain milik
akun yang sama juga ada di database: keberadaannya saja tidak menunjukkan bahwa sesuatu berjalan di komputer
asal database tersebut.

## Lokasi dan pengumpulan { #location-and-collection }

```text
C:\Users\<user>\AppData\Local\ConnectedDevicesPlatform\<account folder>\ActivitiesCache.db
C:\Users\<user>\AppData\Local\ConnectedDevicesPlatform\<account folder>\ActivitiesCache.db-wal
C:\Users\<user>\AppData\Local\ConnectedDevicesPlatform\<account folder>\ActivitiesCache.db-shm
```

Nama folder akun menunjukkan akunnya: `L.<name>` untuk akun lokal, `AAD.<identifier>` untuk akun kerja atau
sekolah (Microsoft Entra ID), dan sebuah pengenal untuk akun Microsoft. Satu profil dapat memuat beberapa
folder akun.

Database ini berada dalam mode write-ahead log (WAL) SQLite, dan layanan membiarkannya terbuka selama pengguna
masuk. Perubahan terbarunya hanya ada di `ActivitiesCache.db-wal` sampai SQLite menyalinnya ke berkas
database, dan di Windows 11 berkas database itu sendiri dapat berupa satu halaman kosong, dengan setiap tabel
berada di berkas `-wal`. Selalu kumpulkan berkas `-wal` yang ada di samping database; berkas `-shm` hanyalah
indeks untuk log dan tidak diperlukan untuk membacanya. Masukan direktori dan `auto-parse` membaca setiap
`ActivitiesCache.db` pada kedalaman berapa pun beserta berkas di sampingnya; gunakan `-f` untuk satu database.

## Peringatan bagi analis { #analyst-cautions }

- Aktivitas yang disinkronkan dapat berasal dari perangkat lain milik akun. `PlatformDeviceID`
  mengidentifikasi perangkat yang mencatat sebuah aktivitas: di komputer yang tidak pernah melakukan
  sinkronisasi, setiap aktivitas membawa nilai yang sama. Waktu `CreatedInCloud` yang terisi berarti record
  tersebut telah melewati cloud akun. `IsLocalOnly` bernilai 1 menandai aktivitas yang disimpan di perangkat
  ini dan tidak pernah diunggah.
- `StartTime` sebuah aktivitas `Open` adalah saat aplikasi melaporkan aktivitas tersebut, biasanya saat berkas
  atau halaman dibuka. `EndTime` sebuah aktivitas `AppInUse` menutup periode di latar depan yang dapat
  mencakup jeda singkat (`MergedGap` milik payload, 600 detik dalam sampel). `ActiveDurationSeconds`
  menghitung detik ketika pengguna aktif di dalamnya dan dapat lebih pendek daripada `EndTime` dikurangi
  `StartTime`.
- `LastModifiedTime` dan `LastModifiedOnClient` adalah saat record terakhir diubah, masing-masing oleh layanan
  dan di perangkat yang mencatatnya. Aktivitas penggunaan aplikasi terus diperbarui selama berlangsung,
  sehingga waktu-waktu ini dekat dengan akhirnya, bukan awalnya.
- `ExpirationTime` adalah saat Windows menghapus record. Waktu ini biasanya terletak di masa depan relatif
  terhadap waktu-waktu lainnya: 30 hari setelah aktivitas untuk berkas yang dibuka dan aplikasi yang
  digunakan, 7 hari untuk penyalinan dan penempelan, dan bertahun-tahun untuk pengaturan dalam sampel. Record
  yang kedaluwarsa dihapus, sehingga berkas yang dibuka dan aplikasi yang digunakan hanya mencakup kira-kira
  30 hari terakhir.
- Shell mencatat setiap program yang dijalankan dan digunakan. Berkas dan halaman yang dibuka hanya muncul
  untuk aplikasi yang melaporkannya, seperti Notepad, Office, dan Edge lama.
- Aktivitas `Clipboard` memuat teks yang disalin, yang dapat berupa kata sandi atau data sensitif lainnya.
- `App` adalah pengenal aplikasi sebagaimana tercatat. Path yang diawali GUID known folder
  (`{1AC14E77-…}\notepad.exe`) di-resolve di `AppPath` menjadi lokasi bawaan folder tersebut
  (`%windir%\system32\notepad.exe`); folder yang sebenarnya bisa berbeda.
- `ActivityStatus` bernilai 3 dan `OperationType` 3 (`Deleted`) yang masih tertunda mencatat penghapusan yang
  belum selesai.
- Berkas `-wal` menyimpan versi halaman yang lebih lama. Baris `Activity` dan `ActivityOperation` terhapus
  yang masih tersisa di sana atau di ruang kosong dipulihkan dengan `Status` `Deleted`, tingkat keyakinan
  (confidence), dan tempat ditemukannya. Versi lama dari aktivitas yang masih ada di tabel (misalnya periode
  penggunaan sebelum memanjang) tidak ditulis. Confidence pemulihan biasanya `Low`, karena kolom GUID berisi
  byte, yang tidak diharapkan SQLite dalam kolom yang dideklarasikan sebagai `GUID`.

## Mengurai dengan Juntei { #parse-with-juntei }

```text
Usage: juntei parse-sqlite activities-cache <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Directory to search recursively for Windows Timeline databases
                         (ActivitiesCache.db)
  -f, --file <FILE>      File path to one ActivitiesCache.db (its -wal file next to it is read too)

Output:
  -o, --output <FILE>       Save every record to this file
  -t, --output-type <TYPE>  csv (default), json or jsonl
  -C, --clobber             Overwrite the output file when saving
```

```bash
juntei parse-sqlite activities-cache -d Users -o timeline-activities.csv
juntei parse-sqlite activities-cache -f ActivitiesCache.db -t jsonl \
  | jq 'select(.ActivityTypeName == "Open") | {StartTime, App, DisplayText, Description}'
```

CSV adalah format berkas bawaan. Dengan `-t csv`, `-t json`, atau `-t jsonl` tanpa `-o`, catatan ditulis ke
stdout. Tanpa kedua opsi tersebut, hanya ringkasan yang ditampilkan. Tambahkan `-C` untuk menimpa keluaran
yang sudah ada. Keluaran tidak pernah ditulis menimpa database atau berkas `-wal` maupun `-shm`-nya, bahkan
dengan `-C`.

Juntei membaca database tanpa SQLite dan tanpa mengubahnya, dengan menerapkan frame yang sudah di-commit dari
berkas `-wal`-nya seperti yang dilakukan SQLite. Juntei menulis satu catatan per baris `Activity` dan per
baris `ActivityOperation`, beserta baris-baris `Activity_PackageId` milik aktivitas yang sama, lalu baris
terhapus yang dipulihkan. Tabel dan kolomnya dicari berdasarkan nama, sehingga skema Windows 10 yang lebih
lama, dengan kolom yang lebih sedikit, maupun skema yang lebih baru, dengan kolom yang lebih banyak, tetap
terbaca; kolom yang tidak diinterpretasikan tetap menyimpan nilainya di `OtherColumns`.

Ringkasan menghitung database (dan berapa banyak yang berkas `-wal`-nya diterapkan), akun, aktivitas, operasi
tertunda dan baris terhapus yang dipulihkan, aktivitas per tipe, aktivitas khusus lokal, aktivitas yang dibuat
di cloud, pengenal perangkat, rentang waktu mulai, catatan tanpa waktu sama sekali, dan masalah. Database yang
berkas `-wal`-nya hilang, tidak dapat dibaca, atau rusak dilaporkan dan dibaca sejauh mungkin. Berkas bernama
`ActivitiesCache.db` yang bukan database Timeline dilaporkan dan dilewati; database lainnya tetap dibaca.

## Field keluaran { #output-fields }

| Field | Interpretasi |
|---|---|
| `SourceFile` | Database yang dibaca, relatif terhadap direktori masukan, atau namanya bila memakai `-f`. |
| `User`, `UserSource` | Pengguna: folder profil dalam path database (`ProfilePath`), atau jika tidak ada, nama dalam folder akun `L.<name>` (`AccountFolder`). |
| `AccountFolder` | Folder di dalam `ConnectedDevicesPlatform` yang memuat database: `L.<name>`, `AAD.<identifier>`, atau pengenal akun Microsoft. |
| `RecordType` | `Activity` atau `ActivityOperation` (perubahan yang diantrekan untuk diunggah). |
| `Status` | `Live` menandai baris saat ini dan `Deleted` baris terhapus yang dipulihkan. `Uncommitted` berasal dari transaksi yang belum di-commit dan `InvalidWAL` dari frame log yang tidak valid. Keduanya tetap diekspor tetapi tidak termasuk dalam jumlah penghapusan maupun `super-timeline`. |
| `StartTime`, `EndTime` | Kapan aktivitas dimulai dan berakhir (UTC). `EndTime` kosong jika tidak diisi. |
| `ActiveDurationSeconds` | `activeDurationSeconds` milik payload: berapa detik pengguna aktif dalam aplikasi yang sedang digunakan. |
| `ActivityType`, `ActivityTypeName` | Nomor tipe, dan namanya jika diketahui: 5 `Open`, 6 `AppInUse`, 10 `Clipboard`, 11 `Settings`, 16 `CopyPaste`. Nomor lain tidak memiliki nama. |
| `App`, `AppPlatform` | Aplikasi dari `AppId`: entri pertama yang tidak kosong menurut platform (`packageId`, `x_exe_path`, `windows_win32`, `windows_universal`, `alternateId`, lalu yang lainnya), beserta platform tersebut. |
| `AppPath` | `App` dengan GUID known folder di awalnya di-resolve menjadi path bawaan folder tersebut; path lengkap dibiarkan apa adanya; kosong untuk nama aplikasi seperti `Microsoft.Windows.Explorer`. |
| `AppDisplayName`, `DisplayText`, `Description`, `ContentURI` | `appDisplayName`, `displayText`, `description` (sering kali path dokumen), dan `contentUri` milik payload (berkas atau halaman, dengan pengenal volume dan objek untuk berkas). |
| `PayloadType`, `UserTimezone` | `type` milik payload (`UserEngaged` untuk aplikasi yang sedang digunakan) dan `userTimezone`, yaitu pengaturan zona waktu saat dicatat. |
| `ClipboardText` | Teks dari `ClipboardPayload`, didekode dari base64. |
| `Group`, `Tag` | `Group` (`Copy` atau `Paste` untuk penyalinan atau penempelan) dan `Tag`, sebagaimana tersimpan. |
| `ActivityStatus`, `ActivityStatusName` | 1 `Active`, 2 `Updated`, 3 `Deleted`, 4 `Ignored`. |
| `OperationType`, `OperationTypeName` | Untuk operasi tertunda, dengan nama yang sama: apa yang dilakukan oleh unggahan. |
| `OperationOrder` | Posisi operasi tertunda dalam antrean unggahan. SQLite menggunakan kembali nomor-nomor tersebut setelah antrean kosong. |
| `IsLocalOnly` | 1 untuk aktivitas yang hanya disimpan di perangkat ini. |
| `CreatedInCloud` | Kapan layanan cloud membuat record tersebut (UTC); kosong untuk record yang tidak pernah melewatinya. |
| `PlatformDeviceID` | Pengenal perangkat yang mencatat aktivitas tersebut. |
| `LastModifiedTime` | Kapan layanan terakhir mengubah record tersebut (UTC). |
| `LastModifiedOnClient`, `OriginalLastModifiedOnClient` | Kapan record terakhir diubah di perangkat yang mencatatnya, dan waktu serupa sebelumnya yang disimpan bersamanya (UTC). |
| `ExpirationTime`, `LocalExpirationTime` | Kapan Windows menghapus record tersebut, di semua tempat dan hanya di perangkat ini (UTC). |
| `CreatedTime`, `OperationExpirationTime` | Kapan operasi tertunda dimasukkan ke antrean, dan kapan operasi itu kedaluwarsa (UTC). |
| `ID` | Pengenal aktivitas, sebuah GUID yang dibaca sebagaimana Windows menyimpannya (tiga kelompok pertama little-endian). Alat yang mencetak byte sesuai urutannya di berkas menampilkan kelompok-kelompok tersebut terbalik. |
| `ParentActivityID` | Aktivitas yang menaungi aktivitas ini, seperti periode penggunaan dari sebuah penyalinan; kosong jika tidak ada. |
| `AppActivityID`, `GroupAppActivityID`, `MatchID`, `EnterpriseID` | Pengenal yang diberikan aplikasi atau layanan kepada aktivitas, sebagaimana tersimpan. |
| `PackageID-Hash` | `PackageIdHash`, hash dari identitas aplikasi. |
| `Priority`, `ETag`, `UserActionState`, `IsRead` | Sebagaimana tersimpan. `ETag` bertambah pada setiap perubahan dalam database: celah menunjukkan baris yang diubah atau dihapus sejak saat itu. |
| `AppID` | JSON `AppId` sebagaimana tersimpan. |
| `PackageIDs` | Baris-baris `Activity_PackageId` milik aktivitas, berupa `platform: name` yang digabungkan dengan ` \| ` dalam CSV. |
| `Payload`, `ClipboardPayload`, `OriginalPayload` | Payload sebagaimana tersimpan (JSON, atau teks base64 dari aktivitas pengaturan). |
| `OtherColumns` | Kolom baris yang tidak diinterpretasikan, beserta nilainya (misalnya `DdsDeviceId`, `CorrelationVector`, `ThrottleReleaseTime`). |
| `Confidence`, `RecoveredFrom`, `LostColumns` | Untuk baris yang dipulihkan: seberapa yakin kecocokannya dengan tabelnya, di mana record-nya ditemukan (halaman, offset, ruang kosong, atau frame `-wal` yang lebih lama), dan kolom yang nilainya hilang. |
| `Problems` | Nilai yang tidak dapat didekode, waktu yang bukan waktu, dan kerusakan. Jangan disembunyikan. |

Waktu ditulis sebagaimana tersimpan: detik Unix, dalam UTC. Nol berarti tidak diisi dan menghasilkan field
kosong. Nilai yang bukan waktu (negatif, atau terlalu besar untuk berupa detik) tidak dimasukkan ke field-nya
dan disebutkan di `Problems`.

JSON dan JSONL memiliki field yang sama dalam urutan yang sama dengan nilai bertipe: angka tetap angka dan
nilai yang hilang menjadi `null`. `PackageIDs` adalah daftar objek dengan `Platform`, `PackageName`, dan
`ExpirationTime`, `OtherColumns` adalah sebuah objek, dan `LostColumns` sebuah daftar.

## Perilaku timeline { #timeline-behavior }

`auto-parse` menyimpan catatan sebagai `ProcessExecution/ActivitiesCache.csv` (atau `.json`/`.jsonl`) dan
menambahkannya ke timeline gabungan `-j`. `super-timeline` membuat satu peristiwa untuk setiap waktu yang
terisi:

| Field | Peristiwa |
|---|---|
| `StartTime` | `Windows Timeline activity start (<type>)` |
| `EndTime` | `Windows Timeline activity end (<type>)` |
| `LastModifiedTime` | `Windows Timeline activity last modified` |
| `LastModifiedOnClient` | `Windows Timeline activity last modified on the client device` |
| `OriginalLastModifiedOnClient` | `Windows Timeline activity originally last modified on the client device` |
| `CreatedInCloud` | `Windows Timeline activity created in the cloud` |
| `ExpirationTime`, `LocalExpirationTime` | `Windows Timeline activity expiration (scheduled removal)`, `… local expiration (scheduled removal)` |
| `CreatedTime` | `Windows Timeline pending operation created` |
| `OperationExpirationTime` | `Windows Timeline pending operation expiration (scheduled removal)` |

`<type>` adalah nama tipe atau `type <number>`. Waktu aktivitas milik operasi tertunda diberi label
`Windows Timeline pending operation: activity start (<type>)` dan seterusnya. Waktu mulai dan selesai adalah
`recorded_activity`; waktu modifikasi dan waktu cloud adalah `activity_metadata`; waktu kedaluwarsa adalah
`configuration_metadata`, yaitu waktu terjadwal yang tidak menggambarkan sesuatu yang telah terjadi. Path
peristiwa adalah URI konten, atau jika tidak ada, aplikasinya. Catatan tanpa waktu sama sekali tetap berada di
keluaran hasil penguraian dan dihitung sebagai catatan tanpa waktu.

## Strategi investigasi { #investigation-strategy }

1. Periksa `AccountFolder` dan `PlatformDeviceID` terlebih dahulu: hitung pengenal perangkat, lalu sisihkan
   aktivitas dari perangkat lain serta aktivitas yang memiliki `CreatedInCloud` sebelum membaca sisanya
   sebagai aktivitas di komputer ini.
2. Filter `ActivityTypeName` ke `Open` dan baca `Description` serta `ContentURI` untuk mengetahui berkas yang
   dibuka, dengan aplikasinya di `App` atau `AppPath`.
3. Gunakan periode `AppInUse`, `ActiveDurationSeconds`, dan `EndTime`-nya untuk melihat berapa lama sebuah
   program digunakan, lalu cocokkan `ParentActivityID` dari aktivitas `CopyPaste` dengan periode yang
   menaunginya.
4. Periksa baris dengan `Status` `Deleted` dan dengan `ActivityStatusName` `Deleted`: aktivitas yang dihapus
   dari Timeline atau oleh layanan.
5. Konfirmasi dengan [Prefetch](prefetch.md), [UserAssist](userassist.md), [Jump Lists](jump-lists.md),
   [LNK](lnk.md), dan `$MFT`. Pengenal volume dan objek dalam URI konten dapat dibandingkan dengan pengenal
   objek yang dicatat oleh berkas LNK.

## Versi yang diuji { #tested-versions }

Pengujian menggunakan database publik dari DFIR Artifact Museum, dengan hasil yang dibaca secara independen
oleh modul `sqlite3` milik Python, dissect.database, dan Plaso:

- Windows 10 (skema versi 29) dengan semua isinya berada di berkas database, dan Windows 10 (skema versi 28)
  dengan sebagian besar aktivitas berada di berkas `-wal`.
- Windows 11 (skema versi 29), yang berkas database-nya berupa satu halaman kosong dan seluruh tabelnya berada
  di berkas `-wal`.
- Database sintetis: skema Windows 10 1803, operasi tertunda, teks clipboard, aktivitas dan operasi yang
  dihapus, kolom dan tipe yang tidak dikenal, serta berkas yang rusak, hilang, dan berjenis lain.

## Detail lebih lanjut { #further-details }

- [Microsoft — Riwayat aktivitas Windows dan privasi Anda](https://support.microsoft.com/en-us/windows/windows-activity-history-and-your-privacy-2b279964-44ec-8c2f-e0c2-6779b07d2cbd)
- [Microsoft — KNOWNFOLDERID](https://learn.microsoft.com/en-us/windows/win32/shell/knownfolderid)
- [SQLite — Write-Ahead Logging](https://www.sqlite.org/wal.html)
- [Plaso — Parser Windows Timeline](https://github.com/log2timeline/plaso/blob/main/plaso/parsers/sqlite_plugins/windows_timeline.py)
- [Velociraptor — Definisi ActivitiesCache di SQLiteHunter](https://github.com/Velocidex/SQLiteHunter/blob/master/definitions/Windows_ActivitiesCache.yaml)
- [artifacts-kb — Database ActivitiesCache](https://artifacts-kb.readthedocs.io/en/latest/sources/windows/ActivitiesCacheDatabase.html)
- [Salt4n6 — Artefak forensik Timeline Windows 10](https://salt4n6.com/2018/05/03/windows-10-timeline-forensic-artefacts/)
- [kacos2000 — WindowsTimeline](https://github.com/kacos2000/WindowsTimeline)
