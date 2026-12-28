# Linimasa gabungan { #super-timeline }

`super-timeline` mengubah artefak yang sudah diparsing menjadi peristiwa berskema bersama. Keluaran **tidak diurutkan secara default**: urutannya mengikuti urutan berkas masukan yang ditemukan dan urutan proyeksi setiap parser, tanpa bergantung pada urutan selesainya pekerja. Tambahkan `--sort` untuk pengurutan kronologis dan konsolidasi duplikat. Setiap waktu eksekusi dalam Prefetch atau delapan waktu berkas atau lebih dalam MFT menjadi peristiwa tersendiri. Makna waktunya tetap jelas ketika membandingkan sumber.

Mulailah dari hasil [`auto-parse`](auto-parse.md), bukan direktori bukti asli:

```bash
juntei auto-parse -d evidence/ -o parsed/
juntei super-timeline -d parsed/ -o SuperTimeline.csv
```

Simpan hasil parsing, manifes, dan bukti asli. Linimasa hanyalah proyeksi untuk analisis; linimasa tidak menggantikan rekaman-rekaman tersebut dan tidak membuat berkas penyimpanan Plaso asli.

## Penggunaan { #usage }

```bash
# Native CSV (default)
juntei super-timeline -d parsed/ -o SuperTimeline.csv

# Chronological CSV with duplicate consolidation
juntei super-timeline -d parsed/ -o SortedTimeline.csv --sort

# Native JSON Lines
juntei super-timeline -d parsed/ -o SuperTimeline.jsonl -t jsonl

# Combine native records and an existing Hayabusa JSONL timeline
juntei super-timeline -f NativeRecords.jsonl --hayabusa Hayabusa.jsonl \
  -o SuperTimeline.jsonl -t jsonl

# Timesketch import profile; also available with CSV
juntei super-timeline -d parsed/ -o Timesketch.jsonl -t jsonl --profile timesketch

# Default: compact rows, gzip output (SuperTimeline.csv.gz)
juntei super-timeline -d parsed/ -o SuperTimeline.csv.gz

# Full detail, plain CSV
juntei super-timeline -d parsed/ -o FullTimeline.csv --full --no-compression

# One row for a record's events at the same time, listing every meaning
juntei super-timeline -d parsed/ -o SuperTimeline.csv --merge-times

# One standalone CSV needs an artifact identifier and, if unavailable, a computer name
juntei super-timeline -f MFT.csv --input-artifact mft --computer HOST01 \
  -o Host01Timeline.csv

# Reduce the time range, memory used by sorting, or number of workers
juntei super-timeline -d parsed/ -o IncidentTimeline.jsonl -t jsonl \
  --timeline-start "2026-10-20T06:00:00Z" --timeline-end "2026-10-20T14:00:00Z" \
  --sort --memory-limit 64 -T 4 --temp-dir scratch/
```

`--hayabusa FILE` dapat dipakai sendiri atau berulang untuk mengimpor waktu dan konteks aturan tanpa menjalankan Hayabusa. Peristiwa informasional dengan `Details` berupa string didukung. `--artifact mft,prefetch` membatasi artefak. Batas waktu inklusif dan memerlukan offset UTC eksplisit atau `Z`.

### Memilih masukan { #choosing-an-input }

| Masukan | Cara identifikasi |
|---|---|
| `-d DIR` | `manifest.json` menyediakan tugas utama berhasil, ID artefak, komputer dan berkas tepat. Tugas sekunder `auto-parse -j` dikecualikan agar tidak diimpor ganda. Baris dari tugas utama WMI berstatus `partial` juga dihitung sebagai rekaman tanpa waktu. |
| `-f FILE` | JSON/JSONL asli memakai `Artifact` dan `Comp` tertanam. Ekspor tanpa label memerlukan `--input-artifact`; CSV mandiri selalu memerlukannya. |
| `--computer NAME` | Nama cadangan jika komputer tidak tercatat; komputer tak diketahui ditandai `Unknown`. |
| `--hayabusa FILE` | JSONL dengan waktu Hayabusa, metadata aturan, komputer dan `EvtxFile` jika tersedia. |

Manifes kini mendukung pemindahan direktori: jalur absolut dipetakan ke lokasi baru. Masukan dan target symlink harus tetap di dalamnya. Direktori lama Amcache, SRUM, Jump Lists didukung; direktori kategori memerlukan `OutputFiles` eksplisit.

Jalur relatif terhadap keluaran dan ekspor banyak tabel yang diratakan didukung. Semua artefak yang dijadwalkan parsing otomatis dikenali, termasuk browser, WebCache, Outlook dan UAL.

Untuk citra VHDX/E01, referensi berisi citra dan jalur internal; nama citra tetap dalam konteks. Direktori staging sementara tidak diperlukan saat membaca hasil.

Sumber mentah diambil dari catatan atau perintah manifes yang tidak ambigu. Dengan `-d`, referensi sumber mentah relatif terhadap direktori bukti, dan `Details.ParsedFile` relatif terhadap direktori yang diurai. Tabel SRUM CSV ditetapkan ke database hanya ketika host memiliki satu SRUDB.dat yang dapat diidentifikasi secara unik. Jika tidak, `SourceFile` menunjuk ke file yang diurai dan `Details.RawSourceAvailable` adalah `false`.

Input mandiri direferensikan berdasarkan nama filenya. Input dengan nama file yang sama menggunakan referensi `./Inputs/<ID>/<filename>` yang berbeda. Jalur sumber mentah absolut di luar akar bukti yang diketahui menggunakan pengidentifikasi `./Sources/<ID>/<filename>`. Referensi tersamar ini mempertahankan perbedaan sumber tanpa mengekspor nama direktori absolut analis; lihat catatan asli menggunakan `ParsedFile` dan `InputRecord` untuk sumber aslinya. Jalur yang dicatat dalam bukti, seperti path berkas executable Windows, tetap tidak berubah.

Input Juntei saat ini menggunakan label yang disingkat seperti `Comp`, `Filename`, `Args`, dan `Attr`. CSV MFT juga menerima header terkini `File`, `SN`, `ParentEntryNum`, `ParentSN`, `Type`, `USN`, `LogfileSN`, dan `HasADS`, sehingga generasi nomor urut dan perbedaan DOS/ADS tetap utuh. Label lama yang diekspor tetap diterima, dan `SourceField` mempertahankan ejaan pada masukan sebenarnya. Input Hayabusa mempertahankan bidang `Computer`-nya sendiri. Metadata sektor boot dan deskriptor keamanan tanpa stempel waktu peristiwa tetap berada dalam hasil penguraian asli; metadata itu tidak menghasilkan peristiwa linimasa.

## Bidang peristiwa bersama { #common-event-fields }

| Bidang | Arti |
|---|---|
| `Timestamp` | UTC RFC 3339 dengan sembilan digit pecahan untuk pengurutan konsisten; padding tidak menambah presisi. |
| `Comp` | Komputer yang terkait dengan rekaman masukan. |
| `Artifact` | ID artefak stabil seperti `mft`, `prefetch`, `srum` atau `hayabusa`. |
| `TimestampType` | Arti waktu, misalnya `MFT SI Data modified`. |
| `User` | Akun atau SID yang tercatat jika tersedia; dapat kosong. |
| `Path` | Berkas, kunci registry atau objek khusus artefak. |
| `Message` | Deskripsi singkat untuk penampil linimasa. Profil asli mengosongkannya jika isinya hanya akan mengulang `TimestampType: Path`; profil Timesketch selalu mengisinya. |
| `SourceFile` | Referensi sumber mentah relatif bukti, atau pengidentifikasi sumber relatif ketika akarnya tidak diketahui; selain itu, berkas hasil parsing sebagai cadangan, seperti dijelaskan di atas. |
| `SourceField` | Nama bidang atau lokasi bertingkat persis yang menyediakan waktu. |
| `RecordID` | Identitas rekaman khusus artefak; tidak selalu sama dengan Record ID EVTX. |
| `Details` | Konteks terstruktur: waktu asli, presisi, dasar/peran waktu, berkas, rekaman/lokasi dan metadata pemulihan/aturan. Nilai yang sama dengan default-nya dihilangkan, seperti tercantum di bawah. |

Dalam CSV, `Details` adalah sel JSON berpetik; dalam JSONL berupa objek. Profil Timesketch mengganti `Timestamp`, `TimestampType`, `Message` menjadi `datetime`, `timestamp_desc`, `message` sambil mempertahankan asal lainnya. Ini [tiga bidang wajib Timesketch](https://timesketch.org/guides/user/import-from-json-csv/).

`Details` menyimpan konteks terpilih, bukan seluruh data biner atau bidang asli. Struktur panjang dibatasi dan ditandai `ProjectionOmitted`. Cari `Details.ParsedFile`, `InputRecord` dan, jika ada, `Location` untuk rekaman lengkap. Nomor CSV menghitung rekaman CSV setelah header, bukan baris fisik di sel. Untuk JSONL berupa nomor baris; JSON berupa nomor dokumen dan lokasi bertingkat.

Keluaran gabungan `-j` dan `super-timeline -d` mengelompokkan rekaman identik dari jalur dan volume
yang sama dalam satu akuisisi. Rekaman terkini diutamakan, lalu salinan terdahulu terbaru.
`AlsoInShadowCopies` mencantumkan ID sumber lain dan `DuplicateOf` pada tabel individual menunjuk
sumber yang dipertahankan. Gunakan `-f` pada satu tabel untuk melihat semua baris.
`--include-collection-times` mempertahankan waktu setiap berkas pintasan dan Jump List yang isinya
sama.

### Nilai yang dihilangkan dari `Details` { #values-left-out-of-details }

Agar linimasa tetap kecil, `Details` menghilangkan nilai yang sama dengan default-nya atau mengulang kolom lain. Kunci yang tidak ada berarti:

| Kunci | Jika tidak ada |
|---|---|
| `Location` | Kosong. |
| `RawSourceAvailable` | `true`. |
| `TimeBasis` | `Explicit UTC offset`: nilai asli memiliki offset UTC atau `Z`. |
| `Image` | Citra yang disebut di awal `SourceFile`, sebelum `!/`. |
| `OriginalTimestamp` | `Timestamp` dengan digit pecahan sebanyak yang ditunjukkan `TimePrecision`, diakhiri `Z`. |
| MFT `EntryNum`, `SN` | Nomor entri dan nomor urut dalam `RecordID` (`MFT:<entry>:<sequence>`). |
| MFT `HasADS`, `uSecZeros`, `SI<FN`, `Copied` | `False`. |
| MFT `InUse` | `True`. |
| MFT `SI-Flags` | `None`. |

Nilai default MFT ini berlaku untuk CSV MFT Juntei, yang selalu memiliki kolom-kolom tersebut. Rekaman JSON MFT asli tidak memiliki bidang tersebut, sehingga peristiwanya tidak pernah mencantumkannya.

`TimePrecision` menunjukkan satuan digit terakhir yang tercatat: `1s`, `100ms`, `10ms`, `1ms`, `100us`, `10us`, `1us`, `100ns`, `10ns` atau `1ns`, atau `day` untuk tanggal. Nilai ini menggambarkan nilai yang tercatat, bukan resolusi jam yang menulisnya.

## Memahami waktu { #what-the-times-mean }

Waktu menggambarkan objek tercatat, bukan bukti eksekusi atau serangan dengan sendirinya. Perbedaannya:

| Artefak | Interpretasi linimasa |
|---|---|
| MFT | Waktu modifikasi, akses, perubahan metadata dan pembuatan SI/FN terpisah. Atribut FN bernama tetap berbeda; dengan `--sort`, SI berulang digabung. Waktu dasar bersama dari baris ADS dikecualikan di kedua mode. Nama slack rekaman FILE yang dipulihkan memiliki peristiwa FN pemulihan tersendiri. Nama pendek 8.3 yang semua waktu FN-nya sama dengan waktu nama panjangnya di direktori yang sama ditulis sebagai `Details.ShortName` pada peristiwa nama panjang, bukan sebagai peristiwa tersendiri. Nama pendek dengan waktu yang berbeda tetap memiliki peristiwa sendiri, begitu pula setiap nama pendek jika direktori berisi beberapa hard link entri tersebut yang memiliki nama pendek. |
| I30 | Metadata FN/indeks dengan konteks slack/pemulihan, bukan waktu penulisan indeks direktori. |
| Jurnal USN | Waktu jurnal dan alasan pembaruan; satu rekaman dapat berisi beberapa perubahan tanpa awal yang tepat. |
| LogFile | Snapshot waktu redo/undo dan metadata nama berkas yang tersimpan; redo dan undo tetap terpisah. LSN dan offset berkas adalah ID, tidak pernah diubah menjadi tanggal. |
| Prefetch | Eksekusi tercatat, yang dengan `--sort` digabung dengan ekspor linimasa Prefetch yang cocok; waktu pembuatan volume diberi label terpisah. |
| Database SQLite browser | Kunjungan, kunjungan terakhir yang dipulihkan, awal/akhir unduhan, waktu cookie dan penggunaan/penghapusan formulir. Akhir unduhan tidak membuktikan sukses/eksekusi; kedaluwarsa cookie adalah konfigurasi. Status pemulihan, keyakinan dan asal disimpan. |
| Internet Explorer / Edge lama WebCache | Akses, pembuatan/modifikasi, kedaluwarsa, sinkronisasi, unduhan, cookie dan pemeliharaan kontainer. Administrasi cache tidak otomatis membuktikan kunjungan pengguna. |
| Outlook PST, OST, MSG dan OFT | Pengiriman/penerimaan, pembuatan/modifikasi folder/item/lampiran, jadwal kalender/tugas/pengingat dan properti waktu bertipe eksplisit. Jadwal tidak membuktikan rapat, pengingat atau eksekusi; penerimaan tidak membuktikan pembacaan. |
| Pencatatan Akses Pengguna (UAL) | Metadata akses pertama/terakhir, penyisipan/pembuatan basis data, waktu pertama/terakhir terlihat, dan waktu boot sistem operasi yang tersimpan. Peran, akun, alamat sumber, dan penghitung harian tetap menjadi konteks. Tanggal/hitungan harian tidak diubah menjadi logon tengah malam rekaan; baris identitas dan DNS tanpa waktu tetap berada dalam hasil parsing asli. |
| Analisis Kebijakan Grup | Pembuatan dan perubahan GPO dan filter WMI serta perubahan terakhir setiap atribut GPO, link, dan filter WMI dari metadata replikasi (beserta versinya dan domain controller-nya). Penyuntingan preferensi dan pemrosesan Kebijakan Grup merupakan peristiwa dari berkas Kebijakan Grup dan status Kebijakan Grup di registri. Waktu perubahan tidak menunjukkan siapa yang melakukan perubahan; waktu berkas SYSVOL diserahkan kepada `$MFT`. |
| [Kebijakan Grup](../artifacts/group-policy.md#timeline) (`group-policy`, `registry-group-policy`) | Linimasa membedakan waktu penyuntingan preferensi dalam UTC, penulisan terakhir ke kunci, serta awal dan akhir pemrosesan. Waktu penyegaran tanpa offset yang pasti dan pendaftaran skrip tanpa waktu tidak masuk linimasa. |
| [Active Directory (NTDS)](../artifacts/ntds.md#timeline-behavior) | Pembuatan dan penghapusan objek, perubahan kata sandi, masa berlaku akun berakhir, perubahan keanggotaan grup, serta waktu masuk terakhir, baik di pengontrol domain ini maupun yang direplikasi. Waktu masuk terakhir yang direplikasi bisa tertinggal hingga 14 hari. |
| [AD CS (CertLog)](../artifacts/certlog.md#timeline-behavior) | Pengajuan dan penyelesaian permintaan, pencabutan sertifikat, serta upaya publikasi CRL pertama dan upaya terakhir jika waktunya berbeda. Masa berlaku sertifikat tidak membuktikan kapan sertifikat digunakan. |
| [BITS](../artifacts/bits.md#timeline-behavior) | Pembuatan job, perubahan terakhir, dan selesainya transfer. Waktu berkas sumber tetap ada dalam detail. |
| Amcache | Waktu tulis kunci inventaris, volume induk, pemasangan dan metadata tautan PE. Kehadiran inventaris atau LinkDate tidak membuktikan eksekusi. |
| ShimCache | Modifikasi berkas, pembaruan cache dan penulisan kunci bukan otomatis waktu eksekusi. |
| SRUM | Waktu/bucket penyedia, awal koneksi, interval eksplisit dan ID aplikasi. Byte, durasi dan penghitung bukan tanggal. |
| LNK | Waktu target MAC, pembuatan ID pelacakan dan shell item adalah metadata target, bukan pasti pembukaan shortcut. |
| Jump Lists | Penggunaan terakhir, ID pelacakan dan waktu target LNK tertanam. Waktu kontainer pada sistem koleksi diabaikan secara default. |
| Tab Notepad | Waktu berkas tersimpan milik setiap tab, diberi label `Notepad tab stored file modification`, dengan path berkasnya: waktu tulis terakhir berkas saat Notepad membaca atau menyimpannya, yang disimpan Notepad selama tab memiliki perubahan yang belum disimpan. Ini bukan waktu teks diketik, dan waktu milik berkas-berkas tab itu sendiri berasal dari `$MFT`. |
| Cache bitmap RDP | Tidak ada peristiwa: tile yang di-cache tidak memiliki waktu. Record-nya tetap ada di input yang diurai. |
| Notifikasi Windows | Kapan setiap notifikasi tiba dan kapan notifikasi itu dijadwalkan kedaluwarsa; kapan handler sebuah aplikasi dibuat (aplikasi mendaftar untuk notifikasi) dan terakhir diubah; kapan channel push dibuka dan kapan channel itu kedaluwarsa. Kedatangan menunjukkan bahwa Windows menerima notifikasi tersebut, bukan bahwa pengguna melihatnya; waktu kedaluwarsa adalah tenggat yang dijadwalkan. |
| Linimasa Windows | Waktu mulai dan selesai sebuah aktivitas, kapan layanan dan perangkat pencatatnya terakhir mengubahnya, kapan cloud membuatnya, waktu kedaluwarsa terjadwalnya, serta waktu pembuatan dan kedaluwarsa sebuah unggahan tertunda, masing-masing diberi label sesuai maknanya. Aktivitas yang disinkronkan dapat berasal dari perangkat lain milik akun, sehingga aktivitas itu sendiri tidak menunjukkan bahwa sesuatu berjalan di komputer ini; waktu kedaluwarsa adalah tenggat yang dijadwalkan. |
| [Capability Access Manager](../artifacts/capability-access.md#timeline-behavior) | Waktu mulai dan berhenti setiap penggunaan (`Capability use started (webcam)`, `Capability use stopped (webcam)`), dengan path program atau nama keluarga paket sebagai path. Baris permintaan izin (prompt), identitas, dan pengaturan tetap ada di input yang diurai. Sebuah penggunaan tidak menunjukkan apa yang direkam program. |
| [Data diagnostik](../artifacts/event-transcript.md#timeline-behavior) | Waktu setiap peristiwa, diberi label `Diagnostic data event (<event name>)`, dengan biner pencatat sebagai path; payload tetap ada di input yang diurai. Waktunya berasal dari jam klien telemetri, yang dapat berbeda dari jam sistem. |
| Log penggunaan .NET CLR | Tidak ada peristiwa: log tidak berisi waktu. Gunakan record `$MFT` dan Jurnal USN dari setiap berkas log. Record-nya tetap ada di input yang diurai. |
| Riwayat PowerShell | Tidak ada peristiwa: baris riwayat tidak memiliki waktu, dan `FileLastWriteTime` adalah waktu berkas, bukan waktu perintah. Record-nya tetap ada di input yang diurai. |
| Recycle Bin | Waktu setiap item dipindahkan ke Recycle Bin, beserta pengguna Recycle Bin, path asli, dan apakah konten yang dihapus ikut dikumpulkan. Bukan waktu Recycle Bin dikosongkan, dan bukan waktu berkas milik item itu sendiri. |
| Log alat akses jarak jauh | Waktu setiap peristiwa, diberi label dengan alat dan peristiwanya (`AnyDesk session request`, `TeamViewer connection`), serta akhir sebuah koneksi. Waktu lokal tanpa offset memerlukan `--assume-offset`; `SPLog.txt` milik Splashtop tidak menulis tahun dan `user.config` milik ScreenConnect tidak menulis waktu, sehingga record-nya tetap tanpa waktu. |
| Indeks Windows Search | Waktu pembuatan, modifikasi, dan akses yang disalin pengindeks dari setiap item, waktu pengindeks mengindeks item tersebut, waktu kunjungan item riwayat Internet Explorer, serta waktu mulai dan selesai sebuah aktivitas; waktu modifikasi milik gatherer hanya untuk item yang tidak memiliki waktu modifikasi di property store. Sama untuk indeks ESE maupun indeks SQLite. Waktu pengindeksan adalah saat pengindeks membaca item, bukan saat pengguna membukanya. |
| [Cache thumbnail](../artifacts/thumbcache.md#timeline-behavior) | Hanya indeks Windows Vista yang memiliki waktu: modifikasi terakhir berkas sumber, satu kali untuk setiap cache yang memuat thumbnail tersebut. Ini bukan waktu thumbnail dibuat atau ditampilkan. Cache Windows 7 dan yang lebih baru tidak menghasilkan peristiwa. |
| Riwayat deteksi Defender | Waktu deteksi awal, perubahan status terakhir, dan remediasi, pada record setiap sumber daya. Waktu mulai pelacakan adalah bilangan bulat yang dibaca sebagai FILETIME, dan hanya digunakan dengan `--include-interpreted-times`. |
| Karantina Defender | Waktu entri dan pembuatan/akses/penulisan sumber daya. Waktu ekstraksi bukan aktivitas endpoint. |
| BAM, UserAssist, FeatureUsage | Aktivitas tercatat dipisahkan dari penulisan kunci. Penghitung tanpa waktu tidak menghasilkan peristiwa. |
| RecentDocs, MRU, Buka/Simpan MRU, ShellBags, Office | Waktu penggunaan/kepercayaan/shell dan konteks kunci. Waktu kunci daftar bukan penggunaan terakhir setiap item. |
| SAM dan rahasia LSA | Metadata login/kata sandi/kedaluwarsa/rahasia dan kunci tidak menggantikan log autentikasi. |
| [DPAPI](../artifacts/dpapi.md#timeline-behavior) | Waktu penulisan terakhir kredensial Credential Manager (hanya setelah dibuka, karena waktunya terenkripsi), waktu penulisan terakhir kredensial vault, dan waktu kedaluwarsa master key pilihan, dengan target atau berkas sebagai path. Tidak ada peristiwa yang berisi rahasia, bahkan dari keluaran yang dibuat dengan `--reveal`. Master key dan entri CREDHIST tidak menyimpan waktunya sendiri. |
| [Repositori WMI](../artifacts/wmi-repository.md#timeline-behavior) | Tidak ditempatkan di lini masa. Waktu header repositori menunjukkan kapan layanan WMI membuka repositori, bukan kapan objek dibuat atau diubah. Baris dihitung sebagai rekaman tanpa waktu. |
| Layanan, TaskCache, persistensi registry, BCD | Metadata kunci/konfigurasi dan waktu tugas eksplisit. Penulisan kunci layanan tidak membuktikan eksekusinya. |
| Jaringan dan USB | Profil/sewa jaringan, pemasangan/kedatangan/pelepasan perangkat dan kunci. Waktu pengguna USB MountPoints2 asli tetap merujuk hive pengguna terkait. |
| Informasi sistem, program terpasang, AppCompat, riwayat aplikasi | Metadata pemasangan, shutdown, inventaris/aktivitas dan kunci. Array profil/versi asli mempertahankan waktu bertingkat. |
| Kebijakan audit, pengaturan keamanan, MuiCache, registry umum | Penulisan terakhir kunci jika ada; nilai/penghitung tanpa waktu tetap dalam masukan asli. |
| Persistence Hunter | Penulisan kunci dan perubahan terkait. Temuan bukan otomatis instalasi bertanggal atau putusan bahwa sistem telah disusupi. |
| Log Windows Firewall | Waktu setiap baris, diberi label sesuai tindakan firewall (`Windows Firewall allowed inbound connection`, `Windows Firewall dropped inbound packet`) atau, untuk baris `INFO-EVENTS-LOST`, `Windows Firewall could not log every event`, dengan protokol, alamat, dan port sebagai path. Waktunya lokal tanpa offset, sehingga memerlukan `--assume-offset`. Koneksi yang diizinkan tidak menunjukkan bahwa sesinya berhasil. |
| IIS | Waktu tercatat setiap permintaan yang cocok dengan aturan Sigma, dengan judul aturan sebagai jenis timestamp. Gunakan `--include-iis-requests` untuk menambahkan semua baris dari `IIS-Requests` bersama peringatan. Kecocokan bisa berupa penjajakan atau percobaan yang gagal, jadi periksa status HTTP. |
| Log akses Apache, Nginx, dan Tomcat | Sama untuk `WebAccessLogs-SigmaAlerts`: setiap kecocokan pada waktu permintaannya, dikonversi ke UTC dari offset yang tercatat. Gunakan `--include-web-requests` untuk menambahkan semua baris dari `WebAccessLogs-Requests`; baris yang bukan baris log akses tidak memiliki waktu dan tidak disertakan. |
| Hayabusa | Waktu peristiwa/alert dengan aturan, tingkat, kanal, ID dan konteks. Aturan serta korelasi berbeda tidak digabung. |

Ekspor default mempertahankan semua proyeksi waktu, termasuk metadata berulang; hanya waktu FN nama pendek 8.3 yang mengulang waktu nama panjangnya yang ditulis sekali, seperti dijelaskan di atas. Ekspor ini tidak melakukan pengurutan global atau konsolidasi duplikat. Dengan `--sort`, proyeksi duplikat digabung sehingga jumlah barisnya bisa lebih sedikit daripada ekspor tak terurut dari masukan yang sama. Waktu sama dengan makna/sumber berbeda tetap dipertahankan di kedua mode. Identitas duplikat mencakup komputer, sumber, artefak, rekaman, makna waktu dan pemulihan. Hasil gabungan menyimpan `DuplicateCount` dan referensi alternatif terbatas. Sumber berbeda tidak digabung hanya karena jalur/waktu mirip. Tanpa sumber mentah, identitas masukan mencegah penggabungan koleksi berbeda.

`--merge-times` menulis satu baris untuk peristiwa satu rekaman pada waktu yang sama jika yang berbeda hanya makna dan bidang sumbernya. `TimestampType` dan `SourceField` lalu mencantumkan setiap nilai yang digabung sesuai urutan proyeksi, dipisahkan oleh ` | `, misalnya `MFT SI Data modified | MFT SI Metadata changed | MFT SI Created`. Filter untuk satu makna harus mencarinya di dalam daftar tersebut. Peristiwa dengan jalur, sumber, atau `Details` berbeda tetap berada di barisnya sendiri.

### Presisi, waktu lokal dan asumsi { #precision-local-times-and-assumptions }

Bidang UTC diketahui dan offset eksplisit dinormalisasi ke UTC. Nilai dan presisi asli, termasuk FILETIME 100 ns, disimpan; pembulatan terdahulu tidak bisa dipulihkan.

Sebagian bidang shell/FAT bermakna waktu lokal meski memakai `Z`. Nilai dan asal disimpan, tetapi zona endpoint yang hilang atau konversi sebelumnya tidak dapat direkonstruksi. Periksa artefak asli dan konfigurasi sebelum korelasi waktu presisi.

Stempel waktu tanpa offset, yang zona waktunya juga tidak ditentukan oleh artefak, dihitung sebagai belum terselesaikan, bukan diam-diam dianggap UTC. Jika bukti mendukungnya, berikan offset tetap beserta tandanya (+ atau −):

```bash
juntei super-timeline -f Amcache.jsonl --input-artifact amcache \
  --assume-offset "+09:00" -o Timeline.csv
```

Tanggal saja juga memerlukan opsi itu; tengah malam adalah asumsi **presisi harian**, bukan peristiwa teramati. Nama zona dan DST tidak diterima. Nilai hilang/nol/rusak/di luar rentang tidak membuat peristiwa epoch palsu; tanggal 1970 yang sah dipertahankan.

Empat kategori dikecualikan secara default:

- `--include-collection-times`: metadata berkas LNK/Jump List di sistem koleksi/analisis, ditandai `collection_filesystem` dan dibedakan dari aktivitas endpoint.
- `--include-interpreted-times`: nilai registry umum QWORD ditafsir sebagai FILETIME dan berlabel `interpreted_value` karena banyak sebenarnya penghitung.
- `--include-iis-requests`: semua permintaan IIS, termasuk yang memicu peringatan, berlabel `IIS HTTP request`. Server web yang sibuk dapat mencatat jutaan permintaan.
- `--include-web-requests`: semua permintaan Apache, Nginx, dan Tomcat, termasuk yang memicu peringatan, berlabel `Apache HTTP request`, `Nginx HTTP request`, atau `Tomcat HTTP request` (`Web server HTTP request` bila server tidak diketahui).

## Keluaran dan catatan yang dilewati { #output-and-skipped-records }

Perintah ini menulis **hanya linimasa** yang dipilih dengan `-o`, dalam format yang dipilih dengan `-t` (`csv` secara default, atau `jsonl`). Perintah ini tidak membuat berkas pendamping untuk rekaman tanpa waktu, diagnostik, atau ringkasan, maupun berkas spool diagnostik per rekaman. Berkas pendamping yang sudah ada dari eksekusi sebelumnya dibiarkan apa adanya.

Secara bawaan, keluaran menggunakan format ringkas dan kompresi gzip. `-o SuperTimeline.csv` menghasilkan `SuperTimeline.csv.gz`. Untuk berkas tanpa kompresi, gunakan `--no-compression` dengan nama tanpa akhiran `.gz`. `--full` mempertahankan pesan asli, detail, dan baris terpisah untuk nama pendek MFT. Kedua opsi dapat digunakan secara terpisah.

Nama pendek MFT hanya digabungkan jika pasangannya unik di kedua arah dan waktu FN cocok sebelum penyaringan tanggal. Nama yang ambigu tetap berada di baris terpisah.

Nama pendek yang digabungkan memakai berkas hasil parsing, rekaman masukan, lokasi, dan bidang sumber milik baris nama panjang. Jika salah satu rujukan berbeda, periksa `ShortNameInputRecord`, `ShortNameLocation`, atau `ShortNameSourceField` di `Details` untuk menemukan nama pendeknya. Profil Timesketch tetap mempertahankan pesan wajibnya di kedua mode.

Ringkasan terminal melaporkan jumlah peristiwa linimasa dan rekaman tanpa waktu. Jumlah stempel waktu tidak valid dan zona waktu yang belum terselesaikan ditampilkan terpisah bila tidak nol. Dengan `--sort`, ringkasan juga melaporkan jumlah duplikat yang dikonsolidasikan. Selain itu, ringkasan melaporkan berapa banyak waktu nama pendek yang disimpan pada nama panjang dan, dengan `--merge-times`, berapa banyak peristiwa yang digabung ke baris peristiwa lain. Simpan hasil penguraian asli untuk rekaman yang tidak menghasilkan peristiwa garis waktu dan untuk konteks artefak lengkap.

Tanggal valid yang masih menunggu asumsi zona waktu yang beralasan dihitung sebagai zona waktu yang belum terselesaikan, bukan stempel waktu yang tidak valid. Tidak ada stempel waktu yang dikarang, dan rekaman tanpa waktu terpetakan yang dapat dipakai tidak dimasukkan ke linimasa sebagai peristiwa epoch sintetis.

Catatan dengan waktu valid di luar rentang yang diminta dihitung sebagai difilter, bukan tanpa waktu. Ekspor yang berhasil berarti input parsing yang dipilih berhasil diproses; ini tidak berarti setiap artefak dikumpulkan, setiap bidang memiliki stempel waktu, atau setiap serangan dapat dideteksi.

CSV bisa meratakan profil sistem, mount point pengguna USB dan shell item; JSON/JSONL asli lebih kaya. Gunakan masukan asli bila bidang-bidang tersebut penting. Data yang dihilangkan oleh ekspor CSV tidak bisa direkonstruksi oleh linimasa. Artefak tak didukung atau masukan rusak menghasilkan kesalahan, bukan sukses parsial.

## Performa dan keamanan keluaran { #performance-and-output-safety }

Masukan dialirkan dan diproses paralel. Secara default, setiap pekerja menulis fragmen peristiwa berformat; fragmen disambung sesuai urutan berkas masukan tanpa pengurutan dan tanpa membaca ulang struktur peristiwanya. CSV tetap memiliki satu header meskipun banyak berkas diproses. Urutan keluaran deterministik lintas jumlah pekerja, tetapi tidak menandakan urutan kronologis.

`Input files` menunjukkan ukuran gabungan dari input parsing yang dipilih dan garis waktu Hayabusa. `Results saved` menunjukkan ukuran file timeline yang disimpan. Keduanya menggunakan unit `KiB`/`MiB`/`GiB` yang dapat dibaca manusia seperti `auto-parse`.

Dengan `--sort`, buffer pengurutan meluap ke direktori sementara privat, lalu pass penggabungan terbatas menghasilkan keluaran kronologis. Pengurutan memakai detik dan nanodetik bilangan bulat utuh, termasuk tanggal sebelum 1970. Urutan peristiwa berwaktu sama deterministik lintas jumlah pekerja dan anggaran pengurutan. Bilah progres bertambah untuk setiap peristiwa yang diproses selama penggabungan perantara dan akhir, termasuk pass berulang. Bilah ini tampil di terminal dan disembunyikan jika keluaran dialihkan.

`--memory-limit` hanya berlaku dengan `--sort`: nilainya adalah **anggaran total buffer pengurutan**, bukan batas RSS proses. Rekaman, objek JSON, buffer CSV dan penggabungan memerlukan memori tambahan; anggaran kecil mengurangi pekerja. `--max-record-size` membatasi rekaman, default 16 MiB. Array JSON berformat dianggap satu dokumen; naikkan batas atau gunakan JSONL. Read-ahead CSV juga dihitung.

Disk sementara harus menampung fragmen peristiwa berformat (default) atau rekaman pengurutan yang diperluas beserta pass penggabungan (`--sort`), di samping hasil akhir. Kedua mode tetap memakai staging keluaran sementara dan perlindungan agar hasil dari masukan yang gagal tidak dipublikasikan. Satu rekaman dapat menghasilkan banyak peristiwa, sehingga linimasa bisa jauh lebih besar daripada masukannya. Bila sesuai, saring rentang waktu/artefak dan pilih volume sementara dengan ruang kosong yang cukup.

Ctrl+C membatalkan secara kooperatif, menghapus direktori privat untuk pengurutan/staging, dan keluar dengan kode `130`. Pada Linux dan macOS, hal ini juga berlaku untuk SIGTERM dan SIGHUP. Pembatalan diperiksa saat membaca, menormalkan, menggabungkan dan menulis timeline, sebelum publikasi dimulai. Penghentian yang tidak dapat ditangkap program atau listrik padam tetap dapat meninggalkan berkas sementara.

Output yang ada memerlukan `-C`. Garis waktu tidak boleh menimpa masukan, manifes, referensi bukti lokal, atau direktori bukti yang dilindungi. Kesalahan input atau kegagalan pengurutan membuat timeline yang ada tidak tersentuh. Linimasa yang sudah selesai disiapkan di samping tujuannya, lalu menggantikannya secara atomik. Bila ekspor lengkap sebelumnya perlu dipertahankan, gunakan nama berkas keluaran baru untuk setiap eksekusi.

## Parser banyak tabel terbaru { #newer-multi-table-parsers }

JSON/JSONL asli membawa nama tabel. Dalam CSV mandiri, browser, WebCache dan Outlook memakai skema kolom, sehingga nama CSV atau akhiran sumber tidak mengubah interpretasi. UAL memakai bidang waktu dikenal; penghitung dan teks mirip tanggal tidak ditebak.

Properti Outlook hanya diproyeksikan jika jenisnya waktu atau banyak waktu. Tanggal dalam string tetap string. Pesan tertanam mempertahankan ID/induk; ekstraksi tidak mengganti waktu lampiran tersimpan. Baris berkas, penerima, kontak, atau properti tanpa waktu tetap ada dalam hasil asli, dan ringkasan terminal menghitungnya sebagai rekaman tanpa waktu.

Skema CSV/JSONL tetap sama; artefak baru tidak menambah ratusan kolom CSV. Konteks khusus ada di `Details`.

## Rincian lanjutan { #further-details }

- [Impor Timesketch CSV/JSONL](https://timesketch.org/guides/user/import-from-json-csv/)
- [Perluasan waktu Plaso dan CSV lama](https://plaso.readthedocs.io/en/latest/sources/user/Output-format-l2tcsv.html)
- [Keluaran dan format Plaso](https://plaso.readthedocs.io/en/latest/sources/user/Output-and-formatting.html)
- [Bukti dan interpretasi](../overview/evidence-model.md)
- [Format keluaran](../getting-started/output-formats.md)
