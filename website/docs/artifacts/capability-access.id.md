# Capability Access Manager (CapabilityAccessManager.db) { #capability-access-manager-capabilityaccessmanagerdb }

## Apa yang dicatat database { #what-the-databases-record }

Pengaturan privasi Windows menentukan aplikasi mana yang boleh menggunakan kamera, mikrofon, lokasi, dan
kapabilitas sensitif lainnya. Layanan Capability Access Manager (`camsvc`) menerapkan pengaturan tersebut dan,
di versi Windows 11 terbaru, mencatat setiap penggunaan dalam database SQLite:

- **`CapabilityAccessManager.db`** menyimpan satu baris per penggunaan kapabilitas: oleh aplikasi paket
  (packaged app; `PackagedUsageHistory`, beserta nama keluarga paketnya) atau oleh program desktop
  (`NonPackagedUsageHistory`, beserta path-nya, deskripsi berkasnya, dan SHA-1 berkasnya), dengan SID pengguna
  serta waktu mulai dan berhenti. Database ini juga menyimpan program yang meminta sebuah kapabilitas saat
  kapabilitas itu dimatikan untuk semua pengguna (`NonPackagedGlobalPromptHistory`,
  `PackagedGlobalPromptHistory`), serta ID berkas dan ID program yang terlihat untuk setiap path program
  (`NonPackagedIdentityRelationship`). Setiap nilai lainnya berada di tabel lookup (`Capabilities`,
  `BinaryFullPaths`, `Users`, `AppNames`, dan lainnya), dan baris-barisnya hanya memuat ID.
- **`CapabilityConsentStorage.db`** menyimpan pengaturan privasi: sakelar untuk seluruh komputer
  (`SystemGlobal`), sakelar setiap pengguna (`UserGlobal`), sakelar setiap pengguna untuk aplikasi desktop
  (`ClassicGlobal`), dan pengaturan setiap pengguna untuk setiap aplikasi paket (`App`).

Di VM lab (Windows 11 build 26300), Windows hanya menulis baris penggunaan saat penggunaan berhenti, satu baris
per penggunaan: program yang menggunakan lokasi dua kali mendapat dua baris. Penggunaan yang masih berlangsung
saat database disalin tidak ada di dalamnya.

<span class="evidence-strength">Kesimpulan terbaik:</span> program pada path ini, atau aplikasi paket itu,
menggunakan kapabilitas tersebut antara waktu mulai dan waktu berhenti, di bawah SID pengguna itu. Baris
tersebut tidak menyebutkan apa yang dilakukan program dengan kamera, mikrofon, atau lokasi, maupun siapa yang
berada di depan keyboard.

### Key ConsentStore di registry { #the-registrys-consentstore-keys }

Pengaturan yang sama ada di registry, di bawah
`Software\Microsoft\Windows\CurrentVersion\CapabilityAccessManager\ConsentStore\<capability>`: di `HKLM` untuk
seluruh komputer, dan di `NTUSER.DAT` setiap pengguna untuk sakelar pengguna tersebut, dengan subkey `NonPackaged`
untuk aplikasi desktop dan satu subkey per keluarga paket. `Value`-nya adalah `Allow`, `Deny`, atau `Prompt`,
yaitu 1, 2, dan 3 di database. Sebelum ada database ini, Windows hanya menyimpan penggunaan terakhir setiap
aplikasi di sana, sebagai FILETIME dalam nilai `LastUsedTimeStart` dan `LastUsedTimeStop` pada subkey per
keluarga paket atau per path program desktop (dengan `#` sebagai pengganti `\`).

`parse-sqlite capability-access` tidak membaca key `ConsentStore`. Baca key tersebut dengan
[`parse-registry read`](registry.md):

```bash
juntei parse-registry read -f NTUSER.DAT --key-regex 'CapabilityAccessManager\\ConsentStore' \
  --qword-as-filetime -o consentstore.csv
```

## Lokasi dan pengumpulan { #location-and-collection }

```text
C:\ProgramData\Microsoft\Windows\CapabilityAccessManager\CapabilityAccessManager.db
C:\ProgramData\Microsoft\Windows\CapabilityAccessManager\CapabilityAccessManager.db-wal
C:\ProgramData\Microsoft\Windows\CapabilityAccessManager\CapabilityAccessManager.db-shm
C:\ProgramData\Microsoft\Windows\CapabilityAccessManager\CapabilityConsentStorage.db
C:\ProgramData\Microsoft\Windows\CapabilityAccessManager\CapabilityConsentStorage.db-wal
C:\ProgramData\Microsoft\Windows\CapabilityAccessManager\CapabilityConsentStorage.db-shm
```

Satu pasang database menampung semua pengguna komputer. Keduanya berada dalam mode write-ahead log (WAL)
SQLite, dan layanan membiarkannya terbuka. Di VM lab, setiap baris pengujian hanya ada di
`CapabilityAccessManager.db-wal`: tanpa berkas itu, tabel-tabel di berkas database kosong. Selalu kumpulkan
berkas `-wal`; berkas `-shm` hanyalah indeks untuk log dan tidak diperlukan. Layanan membiarkan berkas-berkas
ini terbuka, jadi salinlah dari volume shadow copy atau dengan kolektor yang dapat membaca berkas yang terkunci.
Masukan direktori dan `auto-parse` membaca kedua database pada kedalaman berapa pun beserta berkas di
sampingnya; gunakan `-f` untuk satu database.

## Peringatan bagi analis { #analyst-cautions }

- Waktunya berupa FILETIME dalam UTC. `StartTime` adalah saat penggunaan dimulai dan `StopTime` saat penggunaan
  berhenti; `DurationSeconds` adalah selisihnya. Waktu berhenti yang lebih awal daripada waktu mulai tetap
  disimpan dan disebutkan di `Problems`.
- Baris ditulis saat penggunaan berhenti. Program yang masih merekam saat komputer dikumpulkan tidak memiliki
  baris untuk penggunaan itu, dan program yang berhenti mendadak mungkin juga tidak memilikinya.
- `AccessBlocked` bernilai 1 menandai penggunaan yang diblokir oleh pengaturan: dalam pengujian, baris seperti
  itu hanya memiliki waktu berhenti dan tidak memiliki durasi.
- Penggunaan sebagai SYSTEM, misalnya oleh layanan, memiliki `UserSid` 0 di database VM lab, sehingga record-nya
  tidak memiliki SID pengguna; nama layanan ada di `ServiceName` jika Windows menuliskannya. SID well-known
  diberi nama di `User`; SID akun lokal atau domain tidak di-resolve menjadi nama, karena database tidak
  menyimpannya.
- `AppName` adalah deskripsi berkas program, sebagaimana dibaca Windows dari berkasnya; nilai ini dapat diubah
  pada berkas yang diganti namanya atau dipalsukan. `SHA1` (dari `FileID`) mengidentifikasi berkas yang
  dijalankan.
- Baris global prompt berarti program meminta akses saat kapabilitas dimatikan untuk semua pengguna. Di VM lab,
  permintaan saat lokasi dimatikan untuk seluruh komputer menulis baris tanpa `ShownTime`: tidak ada permintaan
  izin yang ditampilkan.
- Menolak akses aplikasi desktop tidak menghentikan program untuk meminta akses: di VM lab, permintaan tersebut
  hanya menulis string program ke tabel lookup, tanpa baris penggunaan maupun baris prompt.
- `Label`, `Context`, `AccessGUID`, dan `ProgramID` disimpan apa adanya. Maknanya tidak didokumentasikan;
  nilainya 0 untuk penggunaan di VM lab. `ProgramID` memiliki bentuk yang sama dengan ID program Amcache.
- Tabel yang namanya berakhiran `WithConsentID` dan `ShowGlobalPrompts` kosong di VM lab: nilainya disimpan
  sebagai angka, tanpa cakupan maupun nama pengaturan.
- Berkas `-wal` menyimpan versi halaman yang lebih lama. Baris terhapus yang masih tersisa di sana atau di ruang
  kosong dipulihkan dengan `Status` `Deleted`, tingkat keyakinan (confidence), dan tempat ditemukannya. Versi
  lama dari baris yang masih ada di tabel, misalnya pengaturan sebelum diubah, tidak ditulis. Record hasil
  carving yang nilainya tidak dapat ditampung tabel (dibangun ulang dari bentuk tabel) tidak dimasukkan dan
  dihitung dalam masalah database tersebut.

## Mengurai dengan Juntei { #parse-with-juntei }

```text
Usage: juntei parse-sqlite capability-access <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Directory to search recursively for CapabilityAccessManager.db and
                         CapabilityConsentStorage.db
  -f, --file <FILE>      File path to one of the databases (its -wal file next to it is read too)

Output:
  -o, --output <FILE>       Save every record to this file
  -t, --output-type <TYPE>  csv (default), json or jsonl
  -C, --clobber             Overwrite the output file when saving
```

```bash
juntei parse-sqlite capability-access -d CapabilityAccessManager -o capability-access.csv
juntei parse-sqlite capability-access -f CapabilityAccessManager.db -t jsonl \
  | jq 'select(.RecordType == "Usage") | {StartTime, StopTime, Capability, BinaryPath, PackageFamilyName, UserSID}'
```

CSV adalah format berkas bawaan. Dengan `-t csv`, `-t json`, atau `-t jsonl` tanpa `-o`, catatan ditulis ke
stdout. Tanpa kedua opsi tersebut, hanya ringkasan yang ditampilkan. Tambahkan `-C` untuk menimpa keluaran
yang sudah ada. Keluaran tidak pernah ditulis menimpa database atau berkas `-wal` maupun `-shm`-nya, bahkan
dengan `-C`.

Juntei membaca database tanpa SQLite dan tanpa mengubahnya, dengan menerapkan frame yang sudah di-commit dari
setiap berkas `-wal` seperti yang dilakukan SQLite. Juntei menulis satu catatan per baris penggunaan, prompt,
dan identitas serta per pengaturan, dengan setiap ID diganti nilai dari tabel lookup-nya, lalu baris terhapus
yang dipulihkan. Tabel dan kolom dicari berdasarkan nama, sehingga skema lama (tanpa kolom `Context` dan
`BinaryName` serta tanpa tabel `PackagedGlobalPromptHistory` dan `BinaryNames`) juga terbaca; kolom yang tidak
diinterpretasikan tetap menyimpan nilainya di `OtherColumns`.

Ringkasan menghitung database (dan berapa banyak yang berkas `-wal`-nya diterapkan), penggunaan, penggunaan per
kapabilitas, aplikasi dan program, SID pengguna, penggunaan yang diblokir, rentang waktu penggunaan, baris
prompt dan identitas, pengaturan, baris terhapus yang dipulihkan, baris dari frame log yang belum di-commit atau
tidak valid, dan masalah. Database yang berkas `-wal`-nya hilang, tidak dapat dibaca, atau rusak dilaporkan dan
dibaca sejauh mungkin. Berkas dengan salah satu nama tersebut yang bukan database ini dilaporkan dan dilewati;
database lainnya tetap dibaca.

## Field keluaran { #output-fields }

| Field | Interpretasi |
|---|---|
| `SourceFile` | Database yang dibaca, relatif terhadap direktori masukan, atau namanya bila memakai `-f`. |
| `RecordType` | `Usage` (penggunaan kapabilitas), `GlobalPrompt` (permintaan saat kapabilitas dimatikan untuk semua pengguna), `Identity` (ID berkas dan ID program milik sebuah path program), atau `Consent` (pengaturan privasi). |
| `Table` | Tabel tempat baris tersebut berada. |
| `Status` | `Live` menandai baris saat ini dan `Deleted` baris terhapus yang dipulihkan. `Uncommitted` menandai baris dari transaksi yang belum di-commit. `InvalidWAL` menandai baris dari frame log yang tidak valid. Keduanya tetap diekspor tetapi tidak termasuk dalam jumlah penghapusan maupun `super-timeline`. |
| `StartTime`, `StopTime` | Kapan penggunaan dimulai dan berhenti (UTC), dari `LastUsedTimeStart` dan `LastUsedTimeStop`. Kosong jika bernilai 0. |
| `DurationSeconds` | `StopTime` dikurangi `StartTime`, dalam detik, jika keduanya terisi dan waktu berhenti tidak lebih awal daripada waktu mulai. |
| `ShownTime` | `ShownTime` milik baris prompt (UTC): kapan permintaan izin ditampilkan. Kosong jika bernilai 0 (tidak ada permintaan izin yang ditampilkan). |
| `LastObservedTime` | `LastObservedTime` milik baris identitas (UTC). |
| `Capability` | Kapabilitas, sesuai penamaan Windows: `webcam`, `microphone`, `location`, `humanPresence`, `systemAIModels`, dan lainnya. |
| `AppType` | `Packaged` (aplikasi paket) atau `NonPackaged` (program desktop). |
| `PackageFamilyName` | Nama keluarga paket milik aplikasi paket. |
| `BinaryPath`, `BinaryName` | Path lengkap program desktop; nama berkas program pada baris prompt. |
| `AppName` | Nama aplikasi: deskripsi berkas program desktop, atau nama tampilan aplikasi paket. |
| `ServiceName` | Layanan yang menggunakan kapabilitas tersebut, jika Windows menuliskannya. |
| `UserSID`, `User`, `UserSource` | SID pengguna sebagaimana tersimpan. `User` hanya memberi nama SID well-known (`UserSource` `WellKnownSID`); kosong untuk SID lainnya. |
| `AccessBlocked` | 1 jika pengaturan memblokir penggunaan, 0 jika tidak. |
| `Scope`, `Setting`, `SettingValue` | Cakupan pengaturan (`System`, `User`, `DesktopApps` untuk semua aplikasi desktop milik pengguna, `App` untuk satu aplikasi paket), namanya (`Allow`, `Deny`, `Prompt`), dan angkanya. Angka lain tidak memiliki nama. |
| `ConsentID` | ID consent milik baris dari tabel `WithConsentID`. |
| `FileID`, `SHA1` | ID berkas program (`0000` diikuti SHA-1 berkas) dan SHA-1 tersebut. |
| `ProgramID`, `AccessGUID`, `Label`, `Context` | Sebagaimana tersimpan; kosong jika bernilai 0 untuk kolom ID. |
| `RowID` | ID baris di tabelnya. Tabel pengaturan tidak memiliki ID baris. |
| `OtherColumns` | Kolom baris yang tidak diinterpretasikan, beserta nilainya. |
| `Confidence`, `RecoveredFrom`, `LostColumns` | Untuk baris yang dipulihkan: seberapa yakin kecocokannya dengan tabelnya, di mana record-nya ditemukan (halaman, offset, ruang kosong, atau frame `-wal` yang lebih lama), dan kolom yang nilainya hilang. |
| `Problems` | ID yang tidak ada di tabel lookup-nya, waktu yang bukan waktu, waktu berhenti yang lebih awal daripada waktu mulai, dan kerusakan. Jangan disembunyikan. |

Waktu yang bukan FILETIME setelah tahun 1980 tidak dimasukkan ke field-nya dan disebutkan di `Problems`. JSON
dan JSONL memiliki field yang sama dalam urutan yang sama dengan nilai bertipe: angka tetap angka dan nilai yang
hilang menjadi `null`. `OtherColumns` adalah sebuah objek dan `LostColumns` sebuah daftar.

## Perilaku timeline { #timeline-behavior }

`auto-parse` menyimpan catatan sebagai `ProcessExecution/CapabilityAccess.csv` (atau `.json`/`.jsonl`) dan
menambahkannya ke timeline gabungan `-j`. `super-timeline` membuat satu peristiwa untuk setiap waktu sebuah
penggunaan:

| Field | Peristiwa |
|---|---|
| `StartTime` | `Capability use started (<capability>)` |
| `StopTime` | `Capability use stopped (<capability>)` |

Keduanya adalah `recorded_activity`. Path peristiwa adalah path program, atau jika tidak ada, nama keluarga
paket; penggunanya adalah nama well-known, atau jika tidak ada, SID-nya. Catatan prompt, identitas, dan
pengaturan hanya ada di keluaran hasil penguraian.

## Strategi investigasi { #investigation-strategy }

1. Filter `RecordType` ke `Usage` dan urutkan berdasarkan `StartTime`: program mana yang menggunakan kamera,
   mikrofon, atau lokasi selama insiden, berapa lama, dan di bawah SID mana.
2. Cari program desktop di folder yang tidak biasa (`Users\<name>\AppData`, `ProgramData`, `Temp`) dan alat
   akses jarak jauh yang menggunakan mikrofon atau kamera. Cocokkan `SHA1` dengan Amcache dan berkas yang
   dikenal.
3. Baca catatan `Consent` untuk mengetahui pengaturan pada saat pengumpulan, dan catatan `GlobalPrompt` untuk
   program yang meminta akses saat akses dimatikan.
4. Periksa baris dengan `Status` `Deleted`: penggunaan lama yang telah dihapus Windows dari tabel.
5. Konfirmasi dengan [Prefetch](prefetch.md), [BAM](bam.md), [Amcache](amcache.md), [SRUM](srum.md), dan
   peristiwa pembuatan proses.

## Versi yang diuji { #tested-versions }

- Database VM lab dari Windows 11 build 26300 (skema versi 1538 dan 257): penggunaan lokasi oleh PowerShell dan
  program uji sebagai pengguna dan sebagai SYSTEM, permintaan saat lokasi dimatikan, dan 14 pengaturan yang
  diperiksa terhadap key `ConsentStore` registry. Baris-barisnya dibangun ulang dalam definisi tabel milik VM,
  semuanya di berkas `-wal` seperti di VM.
- Database sintetis: setiap tabel, aplikasi paket, referensi yang tidak menunjuk ke mana pun, penggunaan yang
  diblokir, penggunaan oleh layanan, baris yang dihapus dan yang belum di-commit, skema lama (1537), serta
  berkas yang rusak, hilang, dan berjenis lain.
- Database uji milik dissect.target (penggunaan oleh Edge dan Sound Recorder), digunakan secara lokal: nilainya
  cocok dengan pengujiannya.

Hasilnya dibandingkan dengan pembacaan independen oleh modul `sqlite3` milik Python. Lihat
[Validasi](../resources/validation.md#capability-access-manager).

## Detail lebih lanjut { #further-details }

- [Microsoft — Policy CSP: Privacy (pengaturan akses aplikasi per kapabilitas)](https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-privacy)
- [SQLite — Write-Ahead Logging](https://www.sqlite.org/wal.html)
- [dissect.target — Plugin Capability Access Manager](https://github.com/fox-it/dissect.target/blob/main/dissect/target/plugins/os/windows/cam.py)
