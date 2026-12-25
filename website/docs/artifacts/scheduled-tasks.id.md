# Berkas Tugas Terjadwal { #scheduled-task-files }

## Apa yang dicatat berkas { #what-the-files-record }

Task Scheduler 2.0 (Windows Vista dan yang lebih baru) menyimpan setiap tugas yang terdaftar sebagai berkas XML
di bawah `C:\Windows\System32\Tasks`. Nama berkas adalah nama tugas tanpa ekstensi, di dalam folder yang
mengikuti folder tugas itu sendiri: `\Microsoft\Windows\Defrag\ScheduledDefrag` menjadi
`Tasks\Microsoft\Windows\Defrag\ScheduledDefrag`. Berkas-berkas ini berformat UTF-16LE dengan byte order mark.
`schtasks /query /xml` dan konsol Task Scheduler mengekspor XML yang sama.

Setiap berkas mengikuti skema Task Scheduler milik Microsoft:

- **`RegistrationInfo`**: URI tugas (namanya), penulis, deskripsi, tanggal registrasi, sumber, versi,
  dokumentasi, dan security descriptor.
- **`Triggers`**: kapan tugas dimulai: pada waktu tertentu, dengan jadwal harian, mingguan, atau bulanan, saat
  startup, saat logon, saat idle, saat muncul peristiwa di log peristiwa, saat tugas didaftarkan, saat sesi
  berubah (connect, disconnect, lock, atau unlock), dan, pada tugas bawaan Windows 8 dan yang lebih baru, saat
  status WNF berubah. Setiap pemicu memiliki batas mulai dan batas akhir opsional (kapan pemicu mulai aktif dan kapan
  kedaluwarsa), pengulangan, penundaan, dan batas waktu.
- **`Principals`**: akun yang menjalankan tugas (pengguna atau grup), beserta jenis logon dan run level-nya.
- **`Settings`**: apakah tugas diaktifkan dan disembunyikan, batas waktunya, pengaturan idle, jaringan, daya,
  dan restart, serta pengaturan lainnya.
- **`Actions`**: apa yang dijalankannya: program dengan argumen dan direktori kerja, COM handler (class ID dan
  data), serta, pada sistem lama, e-mail dan kotak pesan.

Windows Vista dan yang lebih baru juga menulis berkas biner `.job` di `C:\Windows\Tasks`, selain XML tugas,
untuk setiap tugas yang didaftarkan melalui antarmuka Task Scheduler 1.0 yang lebih lama: oleh `at.exe` atau oleh
program yang memakai antarmuka lama, seperti installer lama atau sebagian updater. Berkas ini dinamai sesuai
tugasnya: `At1.job` adalah tugas `\At1`. Spesifikasi format ini mencantumkan versi produk Windows Vista, 7, 8,
8.1, dan 10 di antara yang menulisnya. Bagian 2.4 dari
[MS-TSCH](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-tsch/96446df7-7683-40e0-a713-b01933b93b18)
milik Microsoft menjelaskan format ini:

- **Bagian berpanjang tetap** (68 byte): versi Windows yang menulis berkas (versi produk), versi format berkas,
  UUID job, offset string dan pemicunya, pengaturan retry dan idle, prioritas, durasi eksekusi maksimum, serta kode
  keluar, status, dan waktu **eksekusi terakhir**.
- **Bagian berpanjang variabel**: jumlah instans yang sedang berjalan, program (nama aplikasi), parameter dan
  direktori kerjanya, penulis, komentar, data yang disimpan program pembuatnya, data cadangan (kesalahan terakhir
  saat memulai), pemicu, dan tanda tangan job opsional. Pemicu memulai tugas sekali, harian, mingguan, bulanan
  menurut tanggal atau menurut hari dalam minggu, saat idle, saat startup, atau saat logon, mulai dari tanggal mulai
  dan waktu mulai, dengan tanggal akhir, durasi, dan interval pengulangan opsional.

<span class="evidence-strength">Kesimpulan terbaik:</span> tugas dengan definisi ini pernah didaftarkan di
komputer: tindakan-tindakan ini berjalan dengan akun ini ketika pemicu-pemicu ini aktif. XML tugas tidak
menunjukkan apakah atau kapan tugas tersebut berjalan. Berkas `.job` yang memiliki waktu eksekusi terakhir
menunjukkan bahwa layanan Task Scheduler terakhir kali memulai tugas pada waktu lokal tersebut, dengan status dan
kode keluar tersebut; eksekusi sebelumnya tidak disimpan.

## Lokasi dan pengumpulan { #location-and-collection }

```text
C:\Windows\System32\Tasks\<folder>\<task name>
C:\Windows\Tasks\<task name>.job
```

Kumpulkan seluruh pohon `System32\Tasks` dan berkas `.job` di `Windows\Tasks` bersama hive `SOFTWARE` (key
`TaskCache`-nya menyimpan sisi registry dari setiap tugas beserta waktu eksekusi terakhirnya) dan log peristiwa
`Microsoft-Windows-TaskScheduler/Operational`. Masukan direktori dan `auto-parse` membaca setiap berkas di bawah
setiap folder `Windows\System32\Tasks` dan berkas `.job` yang langsung berada di setiap folder `Windows\Tasks`.
`SA.DAT` (berkas status layanan) dan `desktop.ini` di `Windows\Tasks` bukan berkas tugas. Bila folder `-d` itu
sendiri bernama `Tasks` (folder `Tasks`
hasil salinan), setiap berkas di dalamnya dibaca dan nama tugas dimulai dari folder tersebut; berkas `.job` yang
langsung berada di dalamnya dibaca sebagai berkas `.job`. `-f` membaca satu berkas tugas, berkas `.job`, atau
berkas XML hasil ekspor dari lokasi mana pun; di luar folder `Tasks`, tugas dinamai menurut URI-nya, dan berkas
`.job` menurut nama berkasnya tanpa `.job` (`\At1`). Setiap berkas dibaca berdasarkan isinya: XML tugas yang disimpan dengan nama `.job`
dibaca sebagai XML, dan berkas `.job` dengan nama lain dibaca sebagai berkas `.job`.

## Peringatan bagi analis { #analyst-cautions }

- **Tanggal registrasi adalah apa pun yang ditulis program yang mendaftarkan tugas.** `RegistrationInfo/Date`
  berasal dari XML, bukan dari sistem berkas. Konsol dan `schtasks /create` biasanya menulis waktu registrasi,
  tetapi installer atau alat penyerang dapat menghilangkannya atau menulis nilai apa pun, dan tugas bawaan sering
  membawa tanggal lama (2005 hingga 2010) dari saat Microsoft menulisnya.
- **Sebagian besar waktu tidak memiliki offset.** Tanggal registrasi dan batas pemicu ditulis sebagai tanggal
  XML. Tanpa offset, nilainya adalah waktu lokal komputer; `Z` berarti UTC, dan sebagian memiliki offset seperti
  `-08:00`. Juntei mempertahankan setiap nilai sebagaimana tertulis dan menyebutkan dasar waktunya di
  `RegistrationTimeZone` serta di `StartBoundaryTimeZone` atau `EndBoundaryTimeZone` milik setiap batas
  (`Local`, `UTC`, atau offset-nya).
- **Pemicu adalah jadwal, bukan eksekusi.** Batas mulai adalah saat sebuah pemicu menjadi aktif, dan bisa jauh
  sebelum atau sesudah tugas didaftarkan. Batas mulai tidak menunjukkan bahwa tugas pernah berjalan. Waktu dan
  hasil eksekusi terakhir ada di [TaskCache](taskcache.md); log Task Scheduler mencatat setiap eksekusi
  (peristiwa 100, 102, 200, dan 201).
- **Berkas dan registry bisa tidak cocok.** Task Scheduler menyimpan salinan setiap tugas di `TaskCache`.
  Setelah perusakan, registrasi yang tidak lengkap, atau kerusakan, sebuah tugas bisa ada di salah satunya saja,
  atau memiliki tindakan yang berbeda di masing-masing. Bandingkan keduanya: baris tindakan dari perintah ini
  dan dari `parse-registry taskcache` sama-sama memiliki `TaskName` dan `ActionIndex` berbasis nol.
- **`Hidden` di sini adalah pengaturan tugas.** `Settings/Hidden` menyembunyikan tugas di konsol kecuali
  "Show Hidden Tasks" dipilih. Banyak tugas bawaan menggunakannya. `Hidden` milik TaskCache adalah hal yang
  berbeda: tugas yang entri registry-nya diubah untuk menyembunyikannya.
- **Nama, penulis, dan deskripsi adalah teks bebas.** Tugas bawaan menggunakan string resource seperti
  `$(@%SystemRoot%\system32\defragsvc.dll,-801)`. Siapa pun yang mendaftarkan tugas dapat menulis nama penulis
  apa pun, sehingga sebuah tugas dapat mengaku sebagai milik Microsoft dan berada di folder `\Microsoft\`.
- **URI yang bukan path berkas** berarti berkas tersebut diganti namanya atau disalin ke sana dengan nama lain.
  `PathMatchesURI` bernilai `false` dan ringkasan mencantumkan tugas-tugas seperti itu. Beberapa tugas bawaan
  memiliki URI tanpa backslash di depan, dan hal itu tidak dihitung sebagai perbedaan.
- **Akunnya adalah akun principal.** Tindakan berjalan sebagai principal yang disebutkan oleh `Context`-nya,
  atau sebagai satu-satunya principal bila tidak ada `Context`. `User` adalah pengguna principal tersebut, atau
  grupnya bila principal itu tidak memiliki pengguna (`UserSource` menyebutkan yang mana). Juntei menamai SID
  terkenal seperti `S-1-5-18` (`NT AUTHORITY\SYSTEM`) dan `S-1-5-4` (`INTERACTIVE`); SID lain tetap sebagaimana
  tertulis. `LogonType` `Password` berarti kata sandi disimpan saat tugas didaftarkan, dan `RunLevel`
  `HighestAvailable` menjalankan tugas dengan hak tertinggi yang dimiliki akun (elevated, untuk administrator).
- **Tindakan COM handler menjalankan DLL.** Cari class ID-nya di hive `SOFTWARE`
  (`Classes\CLSID\{…}\InprocServer32`) untuk mengetahui DLL mana yang dijalankan.
- **Tindakan e-mail dan pesan sudah usang.** Windows 8 dan yang lebih baru tidak lagi mendukungnya; tindakan
  seperti itu pada tugas yang baru-baru ini didaftarkan merupakan hal yang tidak biasa.
- **Kerusakan tidak menghilangkan apa yang sudah terbaca.** Berkas yang terpotong atau XML-nya rusak
  menghasilkan catatan dengan nilai-nilai yang terbaca sebelum kerusakan, dan `Problems` menyebutkan di mana
  pembacaan berhenti. Elemen dan atribut yang tidak ada dalam skema disimpan sebagaimana tertulis di
  `UnknownXML`. Berkas yang bukan XML tugas (berkas kosong, jenis XML lain) disebutkan dalam keluaran sebagai
  tidak dibaca dan dihitung dalam ringkasan.

Untuk berkas `.job`:

- **Berkas `.job` hanya menyimpan eksekusi terakhir.** Setiap eksekusi menimpa `LastRunTime`, `ExitCode`, dan
  `Status`. Eksekusi sebelumnya ada di log peristiwa Task Scheduler. Tugas yang belum pernah berjalan tidak
  memiliki waktu eksekusi terakhir dan berstatus `SCHED_S_TASK_HAS_NOT_RUN`.
- **Waktu eksekusi terakhir adalah waktu lokal.** Nilainya berupa SYSTEMTIME tanpa zona waktu: waktu lokal
  komputer saat layanan menulisnya. `LastRunTimeZone` bernilai `Local`. Periksa zona waktu komputer (hive `SYSTEM`)
  untuk tanggal tersebut sebelum mengonversinya, dan berikan `--assume-offset` ke `super-timeline`. Juntei
  mencocokkan hari yang tersimpan dengan tanggalnya dan melaporkan bila keduanya tidak cocok.
- **Kode keluar adalah milik eksekusi terakhir.** `ExitCode` adalah kode keluar program bila eksekusi terakhir
  sudah selesai (`SCHED_S_TASK_READY`); selama tugas berjalan, atau bila tugas belum pernah berjalan, nilainya
  tidak bermakna. Kesalahan yang mencegah program dimulai diteruskan melalui kode keluar. `Status` adalah keadaan
  tugas: siap, sedang berjalan, dinonaktifkan, belum pernah berjalan,
  diakhiri (eksekusinya dihentikan), atau nilai `SCHED_S_*` atau `SCHED_E_*` lain. `JobDetails.StartError` memuat
  kesalahan terakhir saat memulai. Nilai yang memiliki nama ditampilkan beserta namanya, seperti
  `SCHED_S_TASK_RUNNING (0x00041301)`.
- **Berkas `.job` tidak memiliki akun run-as.** Akun disimpan oleh layanan, bukan di dalam berkas, sehingga
  `User` kosong. `Author` adalah teks bebas yang ditulis program pembuat tugas (sering kali pengguna yang
  membuatnya). XML tugas dengan nama yang sama memuat akunnya.
- **Tugas yang sama bisa muncul dua kali.** Tugas yang didaftarkan melalui antarmuka 1.0 memiliki berkas
  `.job` sekaligus XML tugas. Kedua catatan memiliki `TaskName` yang sama
  (`\At1`); `Format` membedakan keduanya. XML memuat akun dan detail registrasi, sedangkan berkas `.job` memuat
  eksekusi terakhir. Berkas `.job` tanpa XML tugas, atau sebaliknya, bisa berarti salah satunya
  telah dihapus atau disalin ke sana.
- **Tanda tangan tidak diperiksa.** Windows dapat menandatangani berkas `.job` dengan hash dari SID pemiliknya,
  UUID, dan program. Tanda tangan disimpan di `JobDetails.Signature`, tetapi tidak dapat diperiksa tanpa kunci
  komputer tersebut.
- **Bit flag yang tidak terdefinisi adalah hal biasa.** Berkas yang ditulis Windows dapat menyetel bit flag tugas
  yang tidak dinamai dalam spesifikasi; berkas uji Windows 7 milik plaso menyetel `0x20800000`. Bit tersebut
  disimpan di `Settings.UndefinedFlags` dan bukan tanda perusakan dengan sendirinya.
- **Offset dan panjang diperiksa.** Setiap offset, panjang string, dan jumlah pemicu diperiksa terhadap berkas.
  Berkas yang rusak tetap menyimpan apa yang bisa dibaca: string yang melewati akhir berkas mempertahankan bagian
  yang terbaca, pemicu dicari melalui offset-nya bila data sebelumnya tidak dapat dibaca, dan paling banyak 256
  pemicu didekode. Versi produk atau versi berkas, jenis pemicu, dan prioritas yang tidak dikenal dilaporkan di
  `Problems`, dan berkas tetap dibaca.

## Mengurai dengan Juntei { #parse-with-juntei }

```text
Usage: juntei parse-file scheduled-tasks <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find Windows\System32\Tasks folders and Windows\Tasks\*.job files (or read a copied Tasks folder)
  -f, --file <FILE>      Parse one task file, .job file or exported task XML

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json or jsonl
  -C, --clobber             Overwrite an existing output
```

```bash
juntei parse-file scheduled-tasks -d evidence/ -o scheduled-tasks.csv
juntei parse-file scheduled-tasks -d evidence/ -t jsonl | jq 'select(.Hidden == true)'
juntei parse-file scheduled-tasks -f exported-task.xml -t json
juntei parse-file scheduled-tasks -f At1.job -t json
```

CSV adalah format berkas bawaan. Dengan `-t csv`, `-t json`, atau `-t jsonl` tanpa `-o`, catatan ditulis ke
stdout. Tanpa kedua opsi tersebut, hanya ringkasan yang ditampilkan: tugas-tugas (beserta berapa yang
dinonaktifkan dan disembunyikan), format (bila ada berkas `.job`, beserta berapa yang memiliki waktu eksekusi
terakhir), tindakan dan pemicu menurut jenisnya, akun yang menjalankan tugas, tugas yang URI-nya bukan path-nya,
dan apa yang dijalankan setiap tugas di luar `\Microsoft\` (beserta eksekusi terakhir berkas `.job`). Tambahkan
`-C` untuk menimpa keluaran yang sudah ada. Keluaran tidak pernah ditulis menimpa salah satu berkas masukan,
bahkan dengan `-C`.

Juntei menulis **satu catatan per tindakan**, tugas demi tugas sesuai urutan path. Tugas dengan tiga tindakan
menghasilkan tiga catatan, dan tugas tanpa tindakan tetap menghasilkan satu catatan. Setiap catatan memuat
seluruh tugas, sehingga filter pada perintah, akun, atau pengaturan menemukan tugasnya tanpa join, dan barisnya
sejajar dengan baris TaskCache. Pemicu ada di `Triggers` dalam bentuk kalimat, seperti
`Every 2 weeks on Monday and Friday from 2024-03-04T22:30:00-05:00` atau
`At logon of any user, delay 30 seconds`, dan selengkapnya di `TriggerDetails`. Berkas `.job` memuat satu
program, sehingga menghasilkan satu catatan: nama aplikasinya menjadi `Command`, parameternya `Args`, dan
komentarnya `Description`, sedangkan pemicunya ditulis dengan kata-kata yang sama seperti pemicu XML tugas
(`Every 3 days from 2024-03-05T09:00:00 (local time)`).

Pembacaan dibatasi: berkas yang lebih besar dari 8 MiB tidak dibaca, dan sebuah berkas dibaca hingga 65,536
elemen, kedalaman 128 tingkat, masing-masing 256 pemicu, tindakan, dan principal, serta 256 elemen tak dikenal
yang masing-masing panjangnya hingga 16,384 karakter. Deklarasi tipe dokumen tidak digunakan dan entitas tidak
pernah diekspansi. Berkas `.job` dibaca hingga 256 pemicu dan 4,096 byte data setelahnya.

## Field keluaran { #output-fields }

| Field | Interpretasi |
|---|---|
| `RegistrationDate` | `RegistrationInfo/Date` sebagaimana tertulis. Kosong bila tugas tidak memilikinya. Bukan waktu sistem berkas dan bukan bukti kapan tugas dibuat. |
| `RegistrationTimeZone` | Dasar waktu tanggal tersebut: `Local` (tanpa offset; waktu lokal komputer), `UTC`, atau offset-nya (`+09:00`). Kosong bila nilainya bukan tanggal. |
| `LastRunTime` | Eksekusi terakhir berkas `.job` sebagaimana tertulis (`2024-03-05T09:14:22.123`), dalam waktu lokal komputer. Kosong bila tugas belum pernah berjalan, untuk XML tugas, dan bila nilainya bukan tanggal dan waktu (nilai mentahnya ada di `JobDetails.LastRunSystemTime`). |
| `LastRunTimeZone` | `Local` bila ada waktu eksekusi terakhir. |
| `TaskName` | Path tugas di bawah folder `Tasks` (`\Microsoft\Windows\Defrag\ScheduledDefrag`), atau nama berkas `.job` tanpa `.job` (`\At1`). Di luar folder `Tasks`, URI XML tugas (nama berkas bila tidak ada URI). |
| `Enabled`, `Hidden` | `Settings/Enabled` dan `Settings/Hidden` milik tugas, dengan nilai bawaan skema (diaktifkan, tidak disembunyikan) bila berkas tidak menyebutkannya; untuk berkas `.job`, flag `TASK_FLAG_DISABLED` dan `TASK_FLAG_HIDDEN`-nya. Kosong bila nilainya bukan true atau false. |
| `ActionIndex` | Posisi tindakan dalam tugas, mulai dari 0. Kosong untuk tugas tanpa tindakan. |
| `ActionCount` | Jumlah tindakan yang dimiliki tugas. |
| `ActionType` | `Exec`, `ComHandler`, `SendEmail`, atau `ShowMessage` (nama lain hanya muncul di berkas yang rusak atau dibuat-buat, dan `Problems` melaporkannya). |
| `Command`, `Args`, `WorkingDirectory` | Perintah, argumen, dan direktori kerja dari tindakan program (nama aplikasi, parameter, dan direktori kerja berkas `.job`), sebagaimana tertulis: variabel lingkungan tidak diekspansi. |
| `COM-ClassID` | Class ID milik COM handler. |
| `ActionData` | Data COM handler (XML-nya sebagaimana tertulis bila berisi elemen), `From -> To: Subject` dari e-mail, atau `Title: Body` dari pesan. |
| `User` | Akun yang menjalankan tindakan, dengan SID terkenal diberi nama. Kosong untuk berkas `.job`, yang tidak mencatatnya. |
| `UserSource` | `Principal UserId` atau `Principal GroupId`. |
| `LogonType`, `RunLevel` | Jenis logon principal (`InteractiveToken`, `Password`, `S4U`, …) dan run level-nya (`LeastPrivilege` atau `HighestAvailable`). |
| `Triggers` | Setiap pemicu dalam bentuk kata-kata, sesuai urutan dalam berkas. Batas tanpa offset ditandai `(local time)`, begitu pula semua tanggal dalam berkas `.job`. |
| `ExitCode` | Kode keluar eksekusi terakhir berkas `.job`, dalam heksadesimal, beserta namanya bila berupa nilai `SCHED_*`. |
| `Status` | Status berkas `.job`: `SCHED_S_TASK_READY (0x00041300)`, `SCHED_S_TASK_RUNNING`, `SCHED_S_TASK_HAS_NOT_RUN`, `SCHED_S_TASK_DISABLED`, `SCHED_S_TASK_TERMINATED`, atau nilai lain. |
| `Author`, `Description`, `URI` | Detail registrasi sebagaimana tertulis (penulis dan komentar berkas `.job`; berkas ini tidak memiliki URI). |
| `PathMatchesURI` | Apakah URI sama dengan path tugas (mengabaikan backslash di depan dan huruf besar/kecil). Kosong dengan `-f` di luar folder `Tasks` atau bila tidak ada URI. |
| `TaskSource`, `TaskVersion`, `Documentation` | `RegistrationInfo/Source`, `Version`, dan `Documentation`. |
| `SecurityDescriptor` | `RegistrationInfo/SecurityDescriptor`, string SDDL sebagaimana tertulis. |
| `Context` | ID principal yang disebutkan oleh `Context` milik tindakan. |
| `UserID`, `GroupID` | `UserId` dan `GroupId` milik principal tersebut sebagaimana tertulis. |
| `Settings` | Setiap pengaturan sebagaimana tertulis (`"true"`, `"PT72H"`), dengan pengaturan bersarang (`IdleSettings`, `NetworkSettings`, `RestartOnFailure`, `MaintenanceSettings`) sebagai objek. Untuk berkas `.job`: `ErrorRetryCount`, `ErrorRetryIntervalMinutes`, `IdleDeadlineMinutes`, `IdleWaitMinutes`, `Priority` (kelas prioritas), `MaximumRunTimeMilliseconds`, serta `Flags` beserta `FlagNames` dan `UndefinedFlags`. |
| `TriggerDetails` | Satu objek per pemicu: `Type`, `ID`, dan setiap nilai sebagaimana tertulis, `StartBoundaryTimeZone` dan `EndBoundaryTimeZone`, jadwal, pengulangan, serta `Subscription` dan `ValueQueries` milik pemicu peristiwa. `UserID` disertai nama `User`-nya. Untuk berkas `.job`: `Type` (`ONCE`, `DAILY`, `WEEKLY`, `MONTHLYDATE`, `MONTHLYDOW`, `EVENT_ON_IDLE`, `EVENT_AT_SYSTEMSTART`, `EVENT_AT_LOGON`), `BeginDate`, `StartTime`, `EndDate`, `DurationMinutes`, `IntervalMinutes`, `Flags` beserta `FlagNames`, `DaysInterval`, `WeeksInterval`, `DaysOfWeek`, `DaysOfMonth`, `WhichWeek`, dan `Months` sesuai jenisnya, nilai mentah `TriggerSpecific`, dan `TriggerSize`. |
| `PrincipalDetails` | Satu objek per principal, dengan setiap nilai dan nama `User` atau `Group`. |
| `ActionDetails` | Setiap nilai dari tindakan pada catatan tersebut (termasuk `HeaderFields` dan `Attachments` milik e-mail). |
| `TaskData` | Elemen `Data` milik tugas itu sendiri, atau data pengguna berkas `.job` dalam heksadesimal. |
| `JobDetails` | Sisa isi berkas `.job`: `ProductVersion` dan `ProductName` (versi Windows yang menulisnya), `FileVersion`, `UUID`, `ApplicationNameOffset`, `TriggerOffset`, `LastRunSystemTime` (field mentahnya), `RunningInstanceCount`, `UserDataSize`, `ReservedDataSize` beserta `StartError` dan `TaskFlags`, `TriggerCount`, `Signature`, dan data setelah pemicu. Kosong untuk XML tugas. |
| `UnknownXML` | Elemen dan atribut yang tidak ada dalam skema, atau berada di namespace lain, sebagaimana tertulis, beserta letaknya (`Task/Settings: <Shiny>true</Shiny>`). |
| `Format`, `FormatVersion` | `XML` dan atribut `version` dari `<Task>` (versi skema yang dituju saat tugas disimpan), atau `JOB` dan versi format berkas `.job` (`1`). |
| `SourceFile` | Berkas tugas, relatif terhadap direktori masukan (namanya dengan `-f`). |
| `Problems` | Kesalahan XML dan di mana pembacaan berhenti, nilai yang bukan tanggal atau Boolean, perintah atau class ID yang hilang, `Context` yang tidak menyebut principal mana pun, lebih dari satu principal, dan teks yang bukan UTF-16 atau UTF-8 yang valid. Untuk berkas `.job`: offset, panjang, dan jumlah yang tidak sesuai dengan berkas, versi, prioritas, dan jenis pemicu yang tidak dikenal, tanggal dan waktu yang tidak valid, serta data setelah pemicu yang bukan tanda tangan. Jangan disembunyikan. |

Dalam CSV, daftar teks digabungkan dengan `; ` dan detailnya berupa JSON ringkas. JSON dan JSONL mempertahankan
field yang sama: `Enabled`, `Hidden`, dan `PathMatchesURI` adalah Boolean, `ActionIndex` dan `ActionCount` adalah
angka, `Triggers`, `UnknownXML`, dan `Problems` adalah daftar, detailnya (termasuk `JobDetails`) berupa objek dan
daftar, dan nilai kosong menjadi `null`.

## Perilaku timeline { #timeline-behavior }

`auto-parse` menyimpan catatan sebagai `Persistence/ScheduledTasks.csv` (atau `.json`/`.jsonl`) dan
menambahkannya ke timeline gabungan `-j`. `super-timeline` membuat satu peristiwa per tindakan pada
`RegistrationDate` tugasnya, `Scheduled task registration date (as written in the task)`, dengan nama tugas
sebagai path, akun sebagai pengguna, dan perintah atau class ID di detail. Tanggal tanpa offset adalah waktu
lokal dan memerlukan `--assume-offset`. Tugas dari berkas `.job` menjadi peristiwa pada `LastRunTime`-nya,
`Scheduled task last recorded run (.job file)`, dengan perintah, kode keluar, dan status di detail: eksekusi yang
dicatat layanan Task Scheduler, dan hanya yang terakhir. Waktunya selalu waktu lokal, sehingga memerlukan
`--assume-offset`. Tugas yang tidak memiliki kedua waktu tersebut hanya ada di keluaran hasil penguraian. Batas
dan tanggal pemicu tidak pernah menjadi peristiwa: semuanya adalah jadwal, bukan sesuatu yang telah terjadi.

## Strategi investigasi { #investigation-strategy }

1. Baca daftar perintah dalam ringkasan yang dijalankan tugas-tugas di luar `\Microsoft\`, lalu cari tugas di
   dalam `\Microsoft\` yang perintahnya bukan program Windows.
2. Filter tugas tersembunyi, `LogonType` `Password` atau `S4U`, `RunLevel` `HighestAvailable`, serta perintah
   di folder yang dapat ditulisi pengguna (`AppData`, `ProgramData`, `Users\Public`, `Temp`) atau yang
   menjalankan script host (`powershell -enc`, `cmd /c`, `mshta`, `rundll32`, `regsvr32`, `wscript`).
3. Periksa interval pengulangan yang pendek serta pemicu logon, startup, dan peristiwa, yang membuat sebuah
   program terus berjalan.
4. Bandingkan dengan `parse-registry taskcache` berdasarkan `TaskName` dan `ActionIndex`, lalu periksa waktu dan
   hasil eksekusi terakhirnya.
5. Korelasikan nama tugas dengan peristiwa Security 4698 hingga 4702 dan peristiwa Task Scheduler 106
   (didaftarkan), 140 (diperbarui), 141 (dihapus), serta 200 dan 201 (tindakan dimulai dan selesai), juga
   dengan Prefetch dan peristiwa pembuatan proses untuk perintah tersebut.
6. Berkas `.job` menunjukkan tugas yang didaftarkan melalui antarmuka lama (job `at` atau installer lama);
   bandingkan dengan XML tugas yang memiliki `TaskName` yang sama.

## Versi yang diuji { #tested-versions }

Berkas tugas Windows 10 dan Windows Server 2022 dari DFIR Artifact Museum (semua 204 berkas, 15 di antaranya
ada dalam pengujian Juntei) serta berkas sintetis yang mencakup setiap jenis pemicu dan tindakan, setiap
pengaturan, UTF-16 dalam kedua urutan byte, UTF-8, padding, elemen tak dikenal, dan berkas rusak. Pembacaan
independen dengan ElementTree milik Python menemukan nilai yang sama di semua 204 berkas publik.

Berkas `.job`: berkas Windows 7 dalam data uji plaso (`wintask.job`) serta berkas sintetis yang ditulis dari
spesifikasi dengan versi produk Windows Vista, 7, 8, 8.1, dan 10, yang mencakup setiap field, setiap
jenis pemicu, kode status, tanda tangan job, dan berkas rusak. Pembacaan independen dengan modul `struct` milik
Python menemukan nilai yang sama di semuanya, dan `wintask.job` menghasilkan nilai yang diharapkan pengujian
plaso. Tidak ditemukan berkas `.job` publik lain dengan lisensi yang kompatibel, sehingga berkas yang ditulis oleh
Windows Vista, 8, 8.1, dan 10 belum diuji.

## Detail lebih lanjut { #further-details }

- [Cache Penjadwal Tugas](taskcache.md): sisi registry dari setiap tugas, dengan waktu eksekusi terakhir
- [Persistence Hunter](../commands/persistence-hunter.md): memberi skor pada tindakan tugas bersama
  persistensi lainnya
- [Microsoft: Task Scheduler schema](https://learn.microsoft.com/en-us/windows/win32/taskschd/task-scheduler-schema)
- [Microsoft: MS-TSCH section 2.4, .JOB File Format](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-tsch/96446df7-7683-40e0-a713-b01933b93b18)
- [Microsoft: Task Scheduler error and success constants](https://learn.microsoft.com/en-us/windows/win32/taskschd/task-scheduler-error-and-success-constants)
- [plaso: Windows Task Scheduler job file parser](https://github.com/log2timeline/plaso/blob/main/plaso/parsers/winjob.py)
- [Microsoft: schtasks](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/schtasks)
- [MITRE ATT&CK T1053.005 Scheduled Task](https://attack.mitre.org/techniques/T1053/005/)
- [DFIR Artifact Museum](https://github.com/AndrewRathbun/DFIRArtifactMuseum)
