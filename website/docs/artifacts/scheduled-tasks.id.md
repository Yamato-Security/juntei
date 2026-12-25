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

<span class="evidence-strength">Kesimpulan terbaik:</span> tugas dengan definisi ini pernah didaftarkan di
komputer: tindakan-tindakan ini berjalan dengan akun ini ketika pemicu-pemicu ini aktif. Berkas tidak
menunjukkan apakah atau kapan tugas tersebut berjalan.

## Lokasi dan pengumpulan { #location-and-collection }

```text
C:\Windows\System32\Tasks\<folder>\<task name>
```

Kumpulkan seluruh pohon `Tasks` bersama hive `SOFTWARE` (key `TaskCache`-nya menyimpan sisi registry dari setiap
tugas beserta waktu eksekusi terakhirnya) dan log peristiwa `Microsoft-Windows-TaskScheduler/Operational`.
Masukan direktori dan `auto-parse` membaca setiap berkas di bawah setiap folder `Windows\System32\Tasks`. Bila
folder `-d` itu sendiri bernama `Tasks` (folder `Tasks` hasil salinan), setiap berkas di dalamnya dibaca dan
nama tugas dimulai dari folder tersebut. `-f` membaca satu berkas tugas atau berkas XML hasil ekspor dari lokasi
mana pun; di luar folder `Tasks`, tugas dinamai menurut URI-nya.

Berkas `.job` Task Scheduler 1.0 di `C:\Windows\Tasks` belum dibaca.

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

## Mengurai dengan Juntei { #parse-with-juntei }

```text
Usage: juntei parse-file scheduled-tasks <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find Windows\System32\Tasks folders (or read a copied Tasks folder)
  -f, --file <FILE>      Parse one task file or exported task XML

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json or jsonl
  -C, --clobber             Overwrite an existing output
```

```bash
juntei parse-file scheduled-tasks -d evidence/ -o scheduled-tasks.csv
juntei parse-file scheduled-tasks -d evidence/ -t jsonl | jq 'select(.Hidden == true)'
juntei parse-file scheduled-tasks -f exported-task.xml -t json
```

CSV adalah format berkas bawaan. Dengan `-t csv`, `-t json`, atau `-t jsonl` tanpa `-o`, catatan ditulis ke
stdout. Tanpa kedua opsi tersebut, hanya ringkasan yang ditampilkan: tugas-tugas (beserta berapa yang
dinonaktifkan dan disembunyikan), tindakan dan pemicu menurut jenisnya, akun yang menjalankan tugas, tugas yang
URI-nya bukan path-nya, dan apa yang dijalankan setiap tugas di luar `\Microsoft\`. Tambahkan `-C` untuk menimpa
keluaran yang sudah ada. Keluaran tidak pernah ditulis menimpa salah satu berkas masukan, bahkan dengan `-C`.

Juntei menulis **satu catatan per tindakan**, tugas demi tugas sesuai urutan path. Tugas dengan tiga tindakan
menghasilkan tiga catatan, dan tugas tanpa tindakan tetap menghasilkan satu catatan. Setiap catatan memuat
seluruh tugas, sehingga filter pada perintah, akun, atau pengaturan menemukan tugasnya tanpa join, dan barisnya
sejajar dengan baris TaskCache. Pemicu ada di `Triggers` dalam bentuk kalimat, seperti
`Every 2 weeks on Monday and Friday from 2024-03-04T22:30:00-05:00` atau
`At logon of any user, delay 30 seconds`, dan selengkapnya di `TriggerDetails`.

Pembacaan dibatasi: berkas yang lebih besar dari 8 MiB tidak dibaca, dan sebuah berkas dibaca hingga 65,536
elemen, kedalaman 128 tingkat, masing-masing 256 pemicu, tindakan, dan principal, serta 256 elemen tak dikenal
yang masing-masing panjangnya hingga 16,384 karakter. Deklarasi tipe dokumen tidak digunakan dan entitas tidak
pernah diekspansi.

## Field keluaran { #output-fields }

| Field | Interpretasi |
|---|---|
| `RegistrationDate` | `RegistrationInfo/Date` sebagaimana tertulis. Kosong bila tugas tidak memilikinya. Bukan waktu sistem berkas dan bukan bukti kapan tugas dibuat. |
| `RegistrationTimeZone` | Dasar waktu tanggal tersebut: `Local` (tanpa offset; waktu lokal komputer), `UTC`, atau offset-nya (`+09:00`). Kosong bila nilainya bukan tanggal. |
| `TaskName` | Path tugas di bawah folder `Tasks` (`\Microsoft\Windows\Defrag\ScheduledDefrag`). Di luar folder `Tasks`, URI-nya (nama berkas bila tidak ada URI). |
| `Enabled`, `Hidden` | `Settings/Enabled` dan `Settings/Hidden` milik tugas, dengan nilai bawaan skema (diaktifkan, tidak disembunyikan) bila berkas tidak menyebutkannya. Kosong bila nilainya bukan true atau false. |
| `ActionIndex` | Posisi tindakan dalam tugas, mulai dari 0. Kosong untuk tugas tanpa tindakan. |
| `ActionCount` | Jumlah tindakan yang dimiliki tugas. |
| `ActionType` | `Exec`, `ComHandler`, `SendEmail`, atau `ShowMessage` (nama lain hanya muncul di berkas yang rusak atau dibuat-buat, dan `Problems` melaporkannya). |
| `Command`, `Args`, `WorkingDirectory` | Perintah, argumen, dan direktori kerja dari tindakan program, sebagaimana tertulis: variabel lingkungan tidak diekspansi. |
| `COM-ClassID` | Class ID milik COM handler. |
| `ActionData` | Data COM handler (XML-nya sebagaimana tertulis bila berisi elemen), `From -> To: Subject` dari e-mail, atau `Title: Body` dari pesan. |
| `User` | Akun yang menjalankan tindakan, dengan SID terkenal diberi nama. |
| `UserSource` | `Principal UserId` atau `Principal GroupId`. |
| `LogonType`, `RunLevel` | Jenis logon principal (`InteractiveToken`, `Password`, `S4U`, …) dan run level-nya (`LeastPrivilege` atau `HighestAvailable`). |
| `Triggers` | Setiap pemicu dalam bentuk kata-kata, sesuai urutan dalam berkas. Batas tanpa offset ditandai `(local time)`. |
| `Author`, `Description`, `URI` | Detail registrasi sebagaimana tertulis. |
| `PathMatchesURI` | Apakah URI sama dengan path tugas (mengabaikan backslash di depan dan huruf besar/kecil). Kosong dengan `-f` di luar folder `Tasks` atau bila tidak ada URI. |
| `TaskSource`, `TaskVersion`, `Documentation` | `RegistrationInfo/Source`, `Version`, dan `Documentation`. |
| `SecurityDescriptor` | `RegistrationInfo/SecurityDescriptor`, string SDDL sebagaimana tertulis. |
| `Context` | ID principal yang disebutkan oleh `Context` milik tindakan. |
| `UserID`, `GroupID` | `UserId` dan `GroupId` milik principal tersebut sebagaimana tertulis. |
| `Settings` | Setiap pengaturan sebagaimana tertulis (`"true"`, `"PT72H"`), dengan pengaturan bersarang (`IdleSettings`, `NetworkSettings`, `RestartOnFailure`, `MaintenanceSettings`) sebagai objek. |
| `TriggerDetails` | Satu objek per pemicu: `Type`, `ID`, dan setiap nilai sebagaimana tertulis, `StartBoundaryTimeZone` dan `EndBoundaryTimeZone`, jadwal, pengulangan, serta `Subscription` dan `ValueQueries` milik pemicu peristiwa. `UserID` disertai nama `User`-nya. |
| `PrincipalDetails` | Satu objek per principal, dengan setiap nilai dan nama `User` atau `Group`. |
| `ActionDetails` | Setiap nilai dari tindakan pada catatan tersebut (termasuk `HeaderFields` dan `Attachments` milik e-mail). |
| `TaskData` | Elemen `Data` milik tugas itu sendiri. |
| `UnknownXML` | Elemen dan atribut yang tidak ada dalam skema, atau berada di namespace lain, sebagaimana tertulis, beserta letaknya (`Task/Settings: <Shiny>true</Shiny>`). |
| `Format`, `FormatVersion` | `XML` dan atribut `version` dari `<Task>`: versi skema yang dituju saat tugas disimpan. |
| `SourceFile` | Berkas tugas, relatif terhadap direktori masukan (namanya dengan `-f`). |
| `Problems` | Kesalahan XML dan di mana pembacaan berhenti, nilai yang bukan tanggal atau Boolean, perintah atau class ID yang hilang, `Context` yang tidak menyebut principal mana pun, lebih dari satu principal, dan teks yang bukan UTF-16 atau UTF-8 yang valid. Jangan disembunyikan. |

Dalam CSV, daftar teks digabungkan dengan `; ` dan detailnya berupa JSON ringkas. JSON dan JSONL mempertahankan
field yang sama: `Enabled`, `Hidden`, dan `PathMatchesURI` adalah Boolean, `ActionIndex` dan `ActionCount` adalah
angka, `Triggers`, `UnknownXML`, dan `Problems` adalah daftar, detailnya berupa objek dan daftar, dan nilai
kosong menjadi `null`.

## Perilaku timeline { #timeline-behavior }

`auto-parse` menyimpan catatan sebagai `Persistence/ScheduledTasks.csv` (atau `.json`/`.jsonl`) dan
menambahkannya ke timeline gabungan `-j`. `super-timeline` membuat satu peristiwa per tindakan pada
`RegistrationDate` tugasnya, `Scheduled task registration date (as written in the task)`, dengan nama tugas
sebagai path, akun sebagai pengguna, dan perintah atau class ID di detail. Tanggal tanpa offset adalah waktu
lokal dan memerlukan `--assume-offset`. Tugas tanpa tanggal registrasi hanya ada di keluaran hasil penguraian.
Batas pemicu tidak pernah menjadi peristiwa: batas itu adalah jadwal, bukan sesuatu yang telah terjadi.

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

## Versi yang diuji { #tested-versions }

Berkas tugas Windows 10 dan Windows Server 2022 dari DFIR Artifact Museum (semua 204 berkas, 15 di antaranya
ada dalam pengujian Juntei) serta berkas sintetis yang mencakup setiap jenis pemicu dan tindakan, setiap
pengaturan, UTF-16 dalam kedua urutan byte, UTF-8, padding, elemen tak dikenal, dan berkas rusak. Pembacaan
independen dengan ElementTree milik Python menemukan nilai yang sama di semua 204 berkas publik.

## Detail lebih lanjut { #further-details }

- [Cache Penjadwal Tugas](taskcache.md): sisi registry dari setiap tugas, dengan waktu eksekusi terakhir
- [Persistence Hunter](../commands/persistence-hunter.md): memberi skor pada tindakan tugas bersama
  persistensi lainnya
- [Microsoft: Task Scheduler schema](https://learn.microsoft.com/en-us/windows/win32/taskschd/task-scheduler-schema)
- [Microsoft: schtasks](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/schtasks)
- [MITRE ATT&CK T1053.005 Scheduled Task](https://attack.mitre.org/techniques/T1053/005/)
- [DFIR Artifact Museum](https://github.com/AndrewRathbun/DFIRArtifactMuseum)
