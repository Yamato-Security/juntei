# Job BITS { #bits-jobs }

## Apa yang dicatat antrean { #what-the-queue-records }

Background Intelligent Transfer Service (BITS) mengunduh dan mengunggah berkas untuk program di latar
belakang: Windows Update, Microsoft Edge, Defender, dan banyak program lain menggunakannya, begitu pula
`bitsadmin` dan `Start-BitsTransfer` milik PowerShell. Setiap transfer adalah sebuah **job** dengan satu atau
lebih **berkas**. BITS menyimpan antreannya di database ESE, `qmgr.db`: satu baris per job di tabel `Jobs`
dan satu baris per berkas di tabel `Files`, masing-masing berisi sebuah GUID dan sebuah record biner.

Sebuah job memuat nama, deskripsi, jenis (download, upload, atau upload-reply), status, prioritas, SID
pemiliknya, program yang membuatnya, baris perintah notifikasi opsional yang dijalankan BITS sebagai
pemilik saat job selesai atau gagal, pengaturan proxy, error, pengaturan retry, dan tiga waktu: kapan job
dibuat, terakhir diubah, dan selesai ditransfer. Sebuah berkas memuat URL, path lokal, nama berkas
sementara, ukuran, rentang byte, dan waktu berkas di sumbernya.

Penyerang menggunakan BITS untuk mengunduh alat dan untuk menjalankan program lagi di kemudian hari: baris
perintah notifikasi berjalan setiap kali job selesai atau gagal, dan sebuah job dapat menunggu berhari-hari
(MITRE ATT&CK [T1197](https://attack.mitre.org/techniques/T1197/)).

<span class="evidence-strength">Kesimpulan terbaik:</span> sebuah program yang berjalan sebagai pemilik
mengantrekan transfer berkas tersebut pada waktu pembuatan, dan saat penyimpanan terakhir BITS memiliki
status, ukuran, dan error yang ditampilkan. Baris perintah notifikasi pada job yang masih ada akan berjalan
saat job berakhir. Antrean tidak mencatat apakah program notifikasi sudah berjalan.

## Lokasi dan pengumpulan { #location-and-collection }

```text
C:\ProgramData\Microsoft\Network\Downloader\qmgr.db
C:\ProgramData\Microsoft\Network\Downloader\edb.log, edb00001.log, ..., edb.chk, edbres*.jrs
```

Kumpulkan seluruh folder `Downloader`. BITS terus membuka database ini, sehingga salinan dari komputer yang
sedang berjalan biasanya dirty: perubahan terbarunya hanya ada di log transaksi (`edb*.log`) dan checkpoint
(`edb.chk`) di sebelahnya. `parse-ese bits` memutar ulang keduanya di memori, seperti yang dilakukan setiap
perintah `parse-ese`; lihat [Pemutaran Ulang Log ESE](../commands/ese-recover.md). Masukan direktori dan
`auto-parse` menemukan setiap `qmgr.db`, dan staging image disk ikut menyalin log-nya.

Windows Vista hingga 8.1 (dan Server 2008 hingga 2012 R2) menyimpan antrean di `qmgr0.dat` dan `qmgr1.dat`,
dengan format lain. `parse-ese bits` belum membacanya: pencarian direktori mencantumkannya sebagai tidak dibaca lalu
melanjutkan.

## Peringatan bagi analis { #analyst-cautions }

- **Job yang sudah selesai keluar dari antrean.** Job dihapus ketika program yang membuatnya menyelesaikan
  atau membatalkannya, sehingga job yang masih ada adalah job yang masih menunggu, gagal, ditangguhkan, atau
  sudah ditransfer tetapi belum dikonfirmasi. Versi lama job dan record job yang sudah dihapus dapat tetap
  berada di berkas database: Juntei melakukan carving terhadapnya dan menuliskannya sebagai catatan `Carved`.
- **Status adalah keadaan saat penyimpanan terakhir.** BITS menulis job ketika statusnya berubah, bukan pada
  setiap perubahan properti: deskripsi baru bisa belum ada sampai penyimpanan berikutnya. Dalam pengujian, job
  yang mengalami error sementara disimpan sebagai `Queued`, sehingga status error sementara mungkin tidak
  pernah muncul.
- **Sebagian besar job sah.** Windows Update, Edge, dan updater lain menggunakan BITS setiap hari. Cari baris
  perintah notifikasi, job yang dibuat oleh `bitsadmin.exe` atau `powershell.exe`, URL ke alamat IP atau host
  yang tidak dikenal, dan path lokal di folder pengguna, `Temp`, atau `ProgramData`.
- **Pemilik berupa SID.** Juntei menamai akun well-known (SYSTEM, LOCAL SERVICE, NETWORK SERVICE) di
  `User`. Cari SID lain di SAM, key `ProfileList`, atau Active Directory. Baris perintah notifikasi berjalan
  sebagai pemilik.
- **Pembuat adalah program pertama.** `CreatorProgram` adalah program yang membuat job; program yang
  mengubahnya kemudian tidak tercatat.
- **Record hasil carving adalah sebuah versi, bukan job itu sendiri.** Job hasil carving menunjukkan field dan
  waktu dari versi tersebut, serta mencantumkan GUID berkas-berkasnya pada saat itu. Juntei tidak pernah
  menggabungkannya dengan berkas berdasarkan GUID: cocokkan nilai `FileID` secara manual, dan bandingkan dengan
  job yang masih ada dengan `JobID` yang sama.
- **Ruang kosong menyimpan record milik program lain.** Record berkas hasil carving tanpa job, seperti
  pembaruan Edge lama, sering ditemukan. Record itu menyatakan bahwa sebuah berkas pernah ditransfer, bukan
  kapan.
- **Header kustom dienkripsi.** BITS melindungi header HTTP kustom sebuah job dengan DPAPI; `CustomHeaders`
  hanya menyatakan apakah job memilikinya.
- **Waktu sumber adalah waktu dari server.** `SourceFileTime` adalah waktu yang diberikan server untuk berkas
  yang diunduh, atau waktu penulisan terakhir berkas lokal untuk unggahan. Waktu ini bukan aktivitas di
  komputer ini.
- **Waktu dicatat dalam UTC.** Semua waktu adalah FILETIME dalam UTC.
- **Diuji di Windows 11.** Tata letak record tidak didokumentasikan. Tata letak ini dipelajari dan diperiksa
  di Windows 11 (build 26300). Field dengan tata letak berbeda di versi lain menghentikan pembacaan record
  tersebut; apa yang sudah terbaca tetap disimpan, dan `Problems` menyebutkan di mana pembacaan berhenti.

## Mengurai dengan Juntei { #parse-with-juntei }

```text
Usage: juntei parse-ese bits <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find qmgr.db files
  -f, --file <FILE>      Parse one qmgr.db
      --no-log-replay    Read a dirty qmgr.db as it is

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json, or jsonl
  -C, --clobber             Overwrite an existing output
```

```bash
juntei parse-ese bits -d evidence/ -o bits.csv
juntei parse-ese bits -f qmgr.db -t jsonl | jq 'select(.NotifyCommandLine != null)'
juntei parse-ese bits -f qmgr.db -t jsonl | jq 'select(.Record == "Current") | {JobName, State, RemoteName, LocalName}'
```

Gunakan `-o` untuk menyimpan berkas dalam format bawaan CSV. Tanpa berkas keluaran, `-t json` atau
`-t jsonl` mengirim rekaman ke stdout. Jika tidak, terminal merangkum pekerjaan dan berkas saat ini
serta hasil pemulihan, pekerjaan saat ini menurut status dan pemilik, serta 20 perintah notifikasi
unik pertama. Gunakan `-C` untuk menimpa laporan. Juntei melindungi basis data masukan, log
transaksi, dan antrean lama yang ditemukan saat menelusuri direktori. Jika tidak ada rekaman yang
terbaca, laporan lama tetap utuh.

Juntei menulis satu catatan per berkas dari setiap job, dengan field job diulang, dan satu catatan untuk job
tanpa berkas. Job yang masih ada ditulis lebih dulu, sesuai urutan tabel, dengan berkas-berkasnya sesuai
urutan yang dicantumkan job; lalu job hasil carving sesuai urutan kemunculannya di berkas database, berkas
yang masih ada tetapi tidak dicantumkan job mana pun, dan berkas hasil carving sesuai urutan kemunculannya di
berkas database.
Setiap record hasil carving yang berbeda ditulis sekali, dan salinan dari record yang masih ada dilewati.
Kerusakan tidak menghentikan proses: record yang tidak dapat dibaca sampai akhir tetap mempertahankan apa
yang sudah terbaca, dan `Problems` menyebutkan di mana pembacaan berhenti.

## Field keluaran { #output-fields }

| Field | Interpretasi |
|---|---|
| `CreationTime` | Kapan job dibuat (UTC, RFC 3339). |
| `ModificationTime` | Kapan job terakhir diubah (UTC). |
| `TransferCompletionTime` | Kapan semua berkas job selesai ditransfer (UTC). Kosong sampai saat itu. |
| `JobName` | Nama tampilan job, sebagaimana ditetapkan program. |
| `Description` | Deskripsi job. |
| `JobID` | GUID job, sebagaimana ditampilkan `bitsadmin`. |
| `JobType` | `Download`, `Upload`, atau `UploadReply`. |
| `State` | `Queued`, `Connecting`, `Transferring`, `Suspended`, `Error`, `TransientError`, `Transferred`, `Acknowledged`, atau `Cancelled`. |
| `Priority` | `Foreground`, `High`, `Normal`, atau `Low`. |
| `OwnerSID` | SID pemilik job. |
| `User` | Nama pemilik, untuk SID well-known. |
| `OwnerIntegrity` | Integrity level yang dicatat BITS untuk token pemilik: `Low`, `Medium`, `High`, `System`, dan lainnya, atau RID dalam heksadesimal. |
| `OwnerElevated` | Apakah token pemilik dalam keadaan elevated. |
| `CreatorProgram` | Program yang membuat job. |
| `NotifyCommandLine` | Perintah yang dijalankan BITS saat job selesai atau gagal. BITS sering menyimpan program sekali lagi di awal parameter: dalam hal itu nilai ini hanya berisi parameter, jika tidak, berisi program diikuti parameter. |
| `NotifyProgram`, `NotifyParameters` | Program notifikasi dan parameternya, sebagaimana disimpan. |
| `NotifyFlags` | Kapan job memberi notifikasi: `JobTransferred`, `JobError`, `Disable`, `JobModification`, `FileTransferred`, `FileRangesTransferred`, atau `None`. |
| `FileCount` | Jumlah berkas yang dicantumkan job. |
| `FileIndex` | Posisi berkas dalam daftar job, mulai dari 1. |
| `FileID` | GUID berkas. Untuk berkas hasil carving, hanya jika baris database di sekitarnya masih ada. |
| `RemoteName` | URL atau path UNC berkas jarak jauh (tujuan unggahan). |
| `LocalName` | Berkas lokal. |
| `TempName` | Berkas sementara (`BIT*.tmp`) tempat BITS mengunduh sebelum mengganti namanya. |
| `BytesTotal` | Ukuran berkas. Kosong selama BITS belum mengetahuinya. |
| `BytesTransferred` | Jumlah byte yang telah ditransfer. |
| `Ranges` | Rentang byte yang akan diunduh, sebagai `offset:length` (`eof` sampai akhir). Kosong untuk seluruh berkas. |
| `SourceFileTime` | Waktu penulisan terakhir berkas jarak jauh untuk unduhan, atau berkas lokal untuk unggahan (UTC). |
| `VolumePath` | Volume berkas lokal, sebagai path GUID volume. |
| `ReplyFile` | Berkas balasan dari job upload-reply. |
| `HttpMethod` | `GET`, atau `BITS_POST` untuk unggahan. |
| `ProxyUsage` | `Preconfig` (pengaturan sistem), `NoProxy`, `Override`, atau `AutoDetect`. |
| `ProxyList`, `ProxyBypassList` | Proxy dan host yang melewatinya, untuk `Override`. |
| `CustomHeaders` | Apakah job memiliki header HTTP kustom (disimpan terenkripsi, tidak ditampilkan). |
| `ACL-Flags` | Bagian security descriptor berkas yang disalin BITS: `Owner`, `Group`, `Dacl`, `Sacl`, atau `None`. |
| `ErrorCode` | Error terakhir job, sebuah HRESULT seperti `0x80072EE2` (timed out). |
| `ErrorContext` | Tempat error terjadi: `LocalFile`, `RemoteFile`, `GeneralTransport`, `RemoteApplication`, dan lainnya. |
| `TransientErrorCount` | Berapa kali job mengalami error sementara. |
| `RetryDelay` | Detik yang ditunggu BITS sebelum mencoba lagi setelah error sementara. |
| `NoProgressTimeout` | Detik tanpa kemajuan sebelum error sementara menjadi error. |
| `MaxDownloadTime` | Detik yang boleh dihabiskan job untuk transfer. |
| `TransferPolicy` | Biaya jaringan yang boleh dipakai job untuk transfer, sebagai flag `BITS_COST_STATE` dalam heksadesimal (`0x800000FF`: selalu). |
| `Record` | `Current` untuk baris di tabel `Jobs` atau `Files`, `Carved` untuk record yang ditemukan di byte berkas. |
| `Page` | Halaman database tempat baris atau record hasil carving berada. |
| `Offset` | Posisi awal record hasil carving di dalam berkas. |
| `SourceFile` | Database, relatif terhadap direktori masukan. |
| `Problems` | Record yang tidak dapat dibaca sampai akhir, baris yang GUID-nya berbeda dari GUID record-nya, berkas yang tidak dicantumkan job mana pun, atau berkas job tanpa baris. Jangan disembunyikan. |

JSON dan JSONL mempertahankan field yang sama: ukuran, jumlah, detik, `Page`, dan `Offset` adalah angka,
`OwnerElevated` dan `CustomHeaders` adalah Boolean, `Ranges` adalah daftar, dan nilai kosong menjadi `null`.

## Perilaku timeline { #timeline-behavior }

`auto-parse` menyimpan catatan sebagai `NetworkActivity/BitsJobs.csv` (atau `.json`/`.jsonl`) dan
menambahkannya ke timeline gabungan `-j`. `super-timeline` membuat hingga tiga peristiwa per catatan, pada
`CreationTime` (`BITS job created`), `ModificationTime` (`BITS job last modified`), dan
`TransferCompletionTime` (`BITS job transfer completed`) milik job, dengan URL sebagai path dan pemilik
sebagai pengguna. `SourceFileTime` tetap berada di detail. Record hasil carving menyimpan offset-nya di ID
peristiwa, sehingga peristiwanya tidak pernah tergabung dengan peristiwa job yang masih ada.

## Strategi investigasi { #investigation-strategy }

1. Baca baris perintah notifikasi dalam ringkasan, baik yang masih ada maupun hasil carving, lalu temukan
   program yang dijalankannya.
2. Saring job yang dibuat oleh `bitsadmin.exe`, `powershell.exe`, atau program lain yang bukan updater, serta
   URL ke alamat IP atau host yang tidak biasa.
3. Periksa ke mana berkas-berkasnya pergi (`LocalName`, `TempName`) di `$MFT`, Jurnal USN, dan riwayat
   Defender, lalu hitung hash berkas yang masih ada.
4. Bandingkan record hasil carving dengan job yang masih ada: job yang sudah dihapus, atau URL atau baris
   perintah sebelumnya, bisa ditemukan di sana.
5. Korelasikan waktu-waktunya dengan log peristiwa `Microsoft-Windows-Bits-Client/Operational` (peristiwa 3,
   59, dan 60: job dibuat, transfer dimulai dan berhenti) dan dengan peristiwa pembuatan proses untuk
   `bitsadmin.exe`.

## Versi yang diuji { #tested-versions }

Pengujian menggunakan antrean nyata dari Windows 11 (build 26300) dengan 16 job yang sengaja dibuat: job
SYSTEM dan NETWORK SERVICE, upload dan upload-reply, sebuah baris perintah notifikasi, beberapa berkas melalui
proxy, job yang sudah ditransfer, gagal, dan ditangguhkan, serta nama non-ASCII, dengan versi lama job dan
unduhan Edge lama di ruang kosong. 568 nilai cocok dengan apa yang dilaporkan `Get-BitsTransfer` dan
`bitsadmin` untuk job yang sama, dan pembacaan independen menghasilkan catatan yang sama. Antrean dirty
sintetis yang dibuat dengan ESE milik Windows sendiri dibaca sama seperti hasil pemulihan Windows. BitsParser
milik Mandiant membaca nilai yang sama sejauh tata letaknya menjangkau. Antrean Windows 10 belum diuji. Lihat
[Validasi parser](../resources/validation.md#bits-jobs).

## Detail lebih lanjut { #further-details }

- [CryptnetUrlCache](cryptnet-url-cache.md): apa yang diunduh CryptoAPI dan `certutil`
- [Persistence Hunter](../commands/persistence-hunter.md): melakukan carving baris perintah notifikasi BITS
- [Microsoft: Background Intelligent Transfer Service](https://learn.microsoft.com/en-us/windows/win32/bits/background-intelligent-transfer-service-portal)
- [Microsoft: BG_JOB_STATE](https://learn.microsoft.com/en-us/windows/win32/api/bits/ne-bits-bg_job_state)
- [Microsoft: IBackgroundCopyJob2::SetNotifyCmdLine](https://learn.microsoft.com/en-us/windows/win32/api/bits1_5/nf-bits1_5-ibackgroundcopyjob2-setnotifycmdline)
- [Microsoft: bitsadmin](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/bitsadmin)
- [MITRE ATT&CK: BITS Jobs (T1197)](https://attack.mitre.org/techniques/T1197/)
- [BitsParser](https://github.com/fireeye/BitsParser)
