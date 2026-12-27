# Data Diagnostik (EventTranscript.db) { #diagnostic-data-eventtranscriptdb }

## Apa yang dicatat database { #what-the-database-records }

Windows mengirim data diagnostik ke Microsoft melalui layanan Connected User Experiences and Telemetry
(`DiagTrack`). Dengan opsi **Turn on the Diagnostic Data Viewer** (aktifkan Diagnostic Data Viewer; di
Pengaturan > Privasi & keamanan > Diagnostik & umpan balik, di bawah "View diagnostic data"), layanan tersebut
juga menyimpan salinan setiap peristiwa dalam database SQLite, `EventTranscript.db`, untuk ditampilkan oleh
aplikasi Diagnostic Data Viewer. Pengaturan ini nonaktif secara default, sehingga sebagian besar komputer tidak
memiliki database ini.

Setiap peristiwa memiliki nama (misalnya `Win32kTraceLogging.AppInteractivitySummary` atau
`Microsoft.NotepadApp.ProcessLaunchStart`), waktu, SID pengguna yang terkait (kosong untuk sistem), biner yang
mencatatnya, producer (Windows, Microsoft Edge, dan lainnya), dan payload JSON: `data` memuat field milik
peristiwa itu sendiri, sedangkan `ext` memuat perangkat, sistem operasi, aplikasi, dan pengguna asalnya. Tag
privasi mengelompokkan peristiwa: Browsing History, Product and Service Usage, Product and Service Performance,
Software Setup and Inventory, Device Connectivity and Configuration, dan lainnya. Peristiwa yang dapat
dimanfaatkan dalam investigasi antara lain:

- `Win32kTraceLogging.AppInteractivitySummary`: aplikasi di latar depan, beserta `AggregationStartTime`-nya,
  berapa lama aplikasi itu mendapat fokus, dan berapa detik input keyboard, mouse, dan input lainnya, menurut ID
  dan versi aplikasi;
- peristiwa `…HistoryJournal…` milik Microsoft Edge (dengan tag Browsing History): halaman yang dibuka (navigasi),
  beserta `navigationUrl`, judul halaman, tab, dan referrer;
- peluncuran aplikasi (`Microsoft.NotepadApp.ProcessLaunchStart` dan lainnya), peristiwa instalasi dan
  pembaruan perangkat lunak, serta perangkat dan driver-nya.

<span class="evidence-strength">Kesimpulan terbaik:</span> klien telemetri mencatat peristiwa ini, dengan
payload ini, pada waktu peristiwa menurut jamnya sendiri. Apa yang ditunjukkan sebuah peristiwa bergantung pada
producer dan payload-nya: banyak peristiwa berupa ringkasan berkala atau laporan status, bukan tindakan.

## Lokasi dan pengumpulan { #location-and-collection }

```text
C:\ProgramData\Microsoft\Diagnosis\EventTranscript\EventTranscript.db
C:\ProgramData\Microsoft\Diagnosis\EventTranscript\EventTranscript.db-wal
C:\ProgramData\Microsoft\Diagnosis\EventTranscript\EventTranscript.db-shm
```

Database ini hanya ada selama viewer diaktifkan: menonaktifkannya akan menghapus database. Layanan
membiarkannya terbuka dalam mode write-ahead log (WAL) SQLite, sehingga peristiwa terbarunya hanya ada di
`EventTranscript.db-wal` sampai SQLite menyalinnya ke berkas database. Selalu kumpulkan berkas `-wal`; berkas
`-shm` hanyalah indeks untuk log dan tidak diperlukan. Salin berkas-berkas tersebut dari volume shadow copy
atau dengan kolektor yang dapat membaca berkas yang terkunci. Masukan direktori dan `auto-parse` membaca setiap
`EventTranscript.db` pada kedalaman berapa pun beserta berkas di sampingnya; gunakan `-f` untuk satu database.

Pengaturannya ada di registry: `HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Diagnostics\DiagTrack\EventTranscriptKey`
(`EnableEventTranscript` bernilai 1 selama viewer diaktifkan) dan tingkat data diagnostik di
`HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\DataCollection` (`AllowTelemetry` bernilai 3 untuk
data diagnostik opsional). Juntei tidak membacanya.

## Peringatan bagi analis { #analyst-cautions }

- `Time` adalah kolom `timestamp` milik peristiwa, sebuah FILETIME dalam UTC. Waktu ini sama dengan `time`
  milik payload di setiap database yang diuji. Namun, waktu ini berasal dari jam klien telemetri, yang dapat
  berbeda dari jam sistem: di VM lab yang pernah dijeda lalu dilanjutkan, setiap waktu peristiwa tertinggal
  4 hari 10 jam dari jam sistem, karena Windows memajukan jam sistem setiap kali VM dilanjutkan, sedangkan jam
  klien telemetri tidak ikut menyesuaikan. Bandingkan beberapa peristiwa dengan sumber lain sebelum
  mengandalkan waktunya. Peristiwa `AppInteractivitySummary` dapat membantu: waktunya adalah akhir agregasinya,
  sehingga `AggregationStartTime` ditambah `AggregationDurationMS` seharusnya dekat dengan waktu peristiwa, dan
  di database VM lab, `AggregationStartTime`-nya berasal dari jam sistem.
- Secara default, database menyimpan peristiwa hingga 1 GB atau 30 hari, mana yang tercapai lebih dulu, dan
  peristiwa yang lebih lama dihapus (dokumentasi Diagnostic Data Viewer dari Microsoft; aplikasi viewer dapat
  mengubah batas tersebut). `TelClientSynthetic.EventTranscriptEnabled_0` mencatat kapan viewer diaktifkan:
  peristiwa ini adalah peristiwa pertama di VM lab.
- `UserSID` kosong untuk peristiwa sistem. SID well-known diberi nama di `User`; SID akun lokal atau domain
  tidak di-resolve menjadi nama, karena database tidak menyimpannya. `ext.user.localId` dan
  `ext.device.localId` milik payload adalah pengenal pengguna dan perangkat untuk telemetri, bukan nama.
- `LoggingBinary` adalah program atau DLL yang mencatat peristiwa (`svchost_?<dll>?` untuk layanan di dalam
  `svchost.exe`, nama lengkap paket untuk aplikasi paket, `?unknown?` jika Windows tidak mengetahuinya). Biner
  ini tidak selalu merupakan program yang dibahas peristiwa tersebut: baca payload-nya.
- Tag berasal dari tabel milik database itu sendiri (`event_tags` dan `tag_descriptions`), dalam bahasa Inggris
  jika database memiliki nama bahasa Inggrisnya.
- Payload disimpan sebagai objek JSON apa adanya. Payload yang bukan objek JSON, atau yang lebih panjang dari
  1 MiB, disimpan sebagai teks (dipotong pada 1 MiB) dan disebutkan di `Problems`.
- Berkas `-wal` menyimpan versi halaman yang lebih lama. Peristiwa terhapus yang masih tersisa di sana atau di
  ruang kosong dipulihkan dengan `Status` `Deleted`, tingkat keyakinan (confidence), dan tempat ditemukannya.
  Salinan peristiwa yang masih ada di tabel tidak ditulis; record hasil carving tanpa waktu (dibangun ulang dari
  bentuk tabel) tidak dimasukkan dan dihitung dalam masalah database tersebut.

## Mengurai dengan Juntei { #parse-with-juntei }

```text
Usage: juntei parse-sqlite event-transcript <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Directory to search recursively for EventTranscript.db
  -f, --file <FILE>      File path to EventTranscript.db (its -wal file next to it is read too)

Output:
  -o, --output <FILE>       Save every record to this file
  -t, --output-type <TYPE>  csv (default), json or jsonl
  -C, --clobber             Overwrite the output file when saving
```

```bash
juntei parse-sqlite event-transcript -d EventTranscript -o event-transcript.csv
juntei parse-sqlite event-transcript -f EventTranscript.db -t jsonl \
  | jq 'select(.EventName | test("HistoryJournal")) | {Time, url: .Payload.data.navigationUrl}'
```

CSV adalah format berkas bawaan. Dengan `-t csv`, `-t json`, atau `-t jsonl` tanpa `-o`, catatan ditulis ke
stdout. Tanpa kedua opsi tersebut, hanya ringkasan yang ditampilkan. Tambahkan `-C` untuk menimpa keluaran
yang sudah ada. Keluaran tidak pernah ditulis menimpa database atau berkas `-wal` maupun `-shm`-nya, bahkan
dengan `-C`.

Juntei membaca database tanpa SQLite dan tanpa mengubahnya, dengan menerapkan frame yang sudah di-commit dari
berkas `-wal`-nya seperti yang dilakukan SQLite. Juntei menulis satu catatan per baris `events_persisted`,
beserta producer, provider group, tag, dan kategorinya dari tabel masing-masing, lalu peristiwa terhapus yang
dipulihkan. Kolom dicari berdasarkan nama, sehingga nama producer pada `user_version` 11 (`producer_id_text`)
dan 12 (`producer_id_name`) sama-sama terbaca, dan database tanpa tabel lookup tetap menyimpan ID-nya. Hingga
5.000.000 peristiwa dibaca dari satu database.

Ringkasan menghitung database (dan berapa banyak yang berkas `-wal`-nya diterapkan), peristiwa, nama peristiwa,
peristiwa per producer, SID pengguna, rentang waktu peristiwa, peristiwa tanpa waktu, peristiwa terhapus yang
dipulihkan, baris dari frame log yang belum di-commit atau tidak valid, dan masalah. Database yang berkas
`-wal`-nya hilang, tidak dapat dibaca, atau rusak dilaporkan dan dibaca sejauh mungkin. Berkas bernama
`EventTranscript.db` yang bukan database ini dilaporkan dan dilewati; database lainnya tetap dibaca.

## Field keluaran { #output-fields }

| Field | Interpretasi |
|---|---|
| `SourceFile` | Database yang dibaca, relatif terhadap direktori masukan, atau namanya bila memakai `-f`. |
| `Status` | `Live` menandai baris saat ini dan `Deleted` baris terhapus yang dipulihkan. `Uncommitted` menandai baris dari transaksi yang belum di-commit. `InvalidWAL` menandai baris dari frame log yang tidak valid. Keduanya tetap diekspor tetapi tidak termasuk dalam jumlah penghapusan maupun `super-timeline`. |
| `Time` | Waktu peristiwa (UTC), dari `timestamp`, menurut jam klien telemetri. |
| `EventName`, `EventNameHash` | `full_event_name` (nama provider dan nama peristiwa) beserta hash-nya, yang digunakan oleh tabel tag. |
| `Producer`, `ProducerID` | Nama producer dari `producers` (Windows, Microsoft Edge, dan lainnya) beserta ID-nya. |
| `ProviderGroupGUID`, `ProviderGroupID` | GUID provider group dari `provider_groups`, beserta ID-nya. |
| `LoggingBinary`, `FriendlyLoggingBinary` | Biner yang mencatat peristiwa dan nama ramahnya, tanpa karakter NUL yang ada di akhir sebagian baris. |
| `UserSID`, `User`, `UserSource` | SID yang terkait dengan peristiwa, sebagaimana tersimpan. `User` hanya memberi nama SID well-known (`UserSource` `WellKnownSID`); kosong untuk SID lainnya. |
| `Tags` | Tag privasi peristiwa, dari `event_tags` dan `tag_descriptions` (dipisahkan `, ` dalam CSV). Tag tanpa deskripsi tetap berupa angkanya. |
| `Categories` | Kategori peristiwa, dari `event_categories` dan `categories`, jika database memilikinya. |
| `EventKeywords`, `IsCore`, `CompressedPayloadSize` | Sebagaimana tersimpan: bit keyword peristiwa, apakah peristiwa tersebut merupakan peristiwa inti (core), dan ukuran payload terkompresi saat dikirim. |
| `Payload` | Payload JSON: teks JSON ringkas dalam CSV, objek itu sendiri dalam JSON dan JSONL. Berupa teks jika bukan objek JSON atau terlalu panjang (lihat `Problems`). |
| `RowID` | ID baris peristiwa. |
| `OtherColumns` | Kolom baris yang tidak diinterpretasikan dan memiliki nilai (`extra1` hingga `extra3`). |
| `Confidence`, `RecoveredFrom`, `LostColumns` | Untuk baris yang dipulihkan: seberapa yakin kecocokannya dengan tabelnya, di mana record-nya ditemukan (halaman, offset, ruang kosong, atau frame `-wal` yang lebih lama), dan kolom yang nilainya hilang. |
| `Problems` | Waktu yang bukan waktu, ID yang tidak ada di tabelnya, payload yang bukan objek JSON atau dipotong, dan kerusakan. Jangan disembunyikan. |

Waktu bernilai 0 menghasilkan field kosong; waktu yang bukan FILETIME setelah tahun 1980 tidak dimasukkan ke
field-nya dan disebutkan di `Problems`. JSON dan JSONL memiliki field yang sama dalam urutan yang sama dengan
nilai bertipe: angka tetap angka dan nilai yang hilang menjadi `null`. `Tags`, `Categories`, dan `LostColumns`
adalah daftar, sedangkan `Payload` dan `OtherColumns` adalah objek. `auto-parse -Z` mengonversi `Time` dan
membiarkan payload sebagaimana tersimpan.

## Perilaku timeline { #timeline-behavior }

`auto-parse` menyimpan catatan sebagai `SystemInformation/EventTranscript.csv` (atau `.json`/`.jsonl`) dan
menambahkannya ke timeline gabungan `-j`. `super-timeline` membuat satu peristiwa timeline untuk setiap
peristiwa yang memiliki waktu:

| Field | Peristiwa |
|---|---|
| `Time` | `Diagnostic data event (<event name>)` |

Peristiwa ini adalah `recorded_activity`. Path peristiwa adalah biner pencatat, dan penggunanya adalah nama
well-known, atau jika tidak ada, SID-nya. Payload hanya ada di keluaran hasil penguraian. Peristiwa tanpa waktu
tetap berada di keluaran hasil penguraian dan dihitung sebagai catatan tanpa waktu.

## Strategi investigasi { #investigation-strategy }

1. Periksa jamnya terlebih dahulu: bandingkan waktu peristiwa pertama dan terakhir dengan waktu pengumpulan,
   serta `AggregationStartTime` sebuah peristiwa `AppInteractivitySummary` dengan waktu peristiwanya.
2. Filter `Tags` ke Browsing History dan baca `Payload.data.navigationUrl` untuk mengetahui halaman yang dibuka
   di Edge.
3. Baca peristiwa `AppInteractivitySummary` untuk mengetahui aplikasi di latar depan, berapa lama, dan seberapa
   banyak input-nya, serta peristiwa peluncuran aplikasi untuk mengetahui program yang dijalankan.
4. Periksa `Tags` Software Setup and Inventory untuk mengetahui perangkat lunak yang diinstal, diperbarui, atau
   dihapus.
5. Konfirmasi dengan [Browser web](browser.md), [Linimasa Windows](activities-cache.md), [SRUM](srum.md),
   [Prefetch](prefetch.md), dan log peristiwa.

## Versi yang diuji { #tested-versions }

- Database publik milik Plaso: Windows 10 build 19041, `user_version` 11, 2.526 peristiwa dari Windows dan
  Microsoft Edge; nilainya cocok dengan pengujian Plaso.
- Database VM lab: Windows 11 build 26300, `user_version` 12, beserta berkas `-wal`-nya. Enam peristiwanya
  disimpan dalam pengujian, dengan pengenal yang diganti.
- Database sintetis: tag dalam dua bahasa, kategori, producer dan provider group yang tidak menunjuk ke mana
  pun, payload yang bukan JSON atau terlalu panjang, waktu yang hilang, peristiwa yang dihapus dan yang belum
  di-commit, tabel peristiwa tanpa tabel lookup-nya, serta berkas yang rusak, hilang, dan berjenis lain.

Hasilnya dibandingkan dengan pembacaan independen oleh modul `sqlite3` milik Python. Lihat
[Validasi](../resources/validation.md#diagnostic-data).

## Detail lebih lanjut { #further-details }

- [Microsoft — Ikhtisar Diagnostic Data Viewer](https://learn.microsoft.com/en-us/windows/privacy/diagnostic-data-viewer-overview)
- [SQLite — Write-Ahead Logging](https://www.sqlite.org/wal.html)
- [Plaso — Parser EventTranscript](https://github.com/log2timeline/plaso/blob/main/plaso/parsers/sqlite_plugins/windows_eventtranscript.py)
