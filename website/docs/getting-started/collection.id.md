# Pengumpulan bukti { #collecting-evidence }

Juntei mengurai berkas yang sudah dikumpulkan dari Windows. Gunakan alat akuisisi tepercaya dan pertahankan metadata asli jika memungkinkan.

[auto-parse --vhdx](../commands/auto-parse.md#vhdx-disk-images): Linux / macOS / Windows.

[auto-parse --e01](../commands/auto-parse.md#e01-and-ex01-disk-images): Linux / macOS / Windows.

## Lokasi umum { #common-locations }

| Artefak | Lokasi umum |
|---|---|
| Amcache | `C:\Windows\AppCompat\Programs\Amcache.hve` |
| `$MFT` | Berkas metadata volume NTFS `C:\$MFT` |
| `$LogFile` | Berkas metadata volume NTFS `C:\$LogFile` |
| Prefetch | `C:\Windows\Prefetch\*.pf` |
| Jurnal USN | Stream metadata NTFS `C:\$Extend\$UsnJrnl:$J` |
| SRUM | `C:\Windows\System32\sru\SRUDB.dat` |
| Pencatatan Akses Pengguna (Windows Server) | `C:\Windows\System32\LogFiles\Sum\` |
| Internet Explorer dan Edge lama (WebCache) | `%LOCALAPPDATA%\Microsoft\Windows\WebCache\` |
| Indeks Windows Search | `C:\ProgramData\Microsoft\Search\Data\Applications\Windows\Windows.edb` (Windows 7 hingga 11 21H2; `Windows.db` dan `Windows-gather.db` sejak 22H2) |
| Linimasa Windows | `%LOCALAPPDATA%\ConnectedDevicesPlatform\<account folder>\ActivitiesCache.db` beserta berkas `-wal` dan `-shm`-nya |
| Notifikasi Windows | `%LOCALAPPDATA%\Microsoft\Windows\Notifications\wpndatabase.db` beserta berkas `-wal` dan `-shm`-nya |
| Outlook | `%LOCALAPPDATA%\Microsoft\Outlook\*.ost`, `%USERPROFILE%\Documents\Outlook Files\*.pst` (`%LOCALAPPDATA%\Microsoft\Outlook\*.pst` sebelum Outlook 2010), `%APPDATA%\Microsoft\Templates\*.oft`, dan berkas `.msg` di mana pun berkas itu disimpan |
| Browser web | `%LOCALAPPDATA%\Google\Chrome\User Data\`, `%LOCALAPPDATA%\Microsoft\Edge\User Data\`, `%APPDATA%\Mozilla\Firefox\Profiles\`, dan folder profil browser lainnya |
| LNK / Recent | `%APPDATA%\Microsoft\Windows\Recent\*.lnk` dan lokasi pengguna/sistem lainnya |
| Jump Lists | `%APPDATA%\Microsoft\Windows\Recent\AutomaticDestinations` dan `CustomDestinations` |
| Cache bitmap RDP | `%LOCALAPPDATA%\Microsoft\Terminal Server Client\Cache\` |
| Recycle Bin | `$Recycle.Bin\<SID>\$I*` dan `$R*` di setiap volume |
| ShimCache | Hive `SYSTEM`: `...\Session Manager\AppCompatCache\AppCompatCache` |
| Karantina Defender | `C:\ProgramData\Microsoft\Windows Defender\Quarantine` |
| Database Active Directory (domain controller) | `C:\Windows\NTDS\ntds.dit` beserta `edb*.log` dan `edb.chk` |
| SYSVOL (domain controller) | `C:\Windows\SYSVOL\domain\Policies\` (`SYSVOL_DFSR` pada domain yang telah dimigrasikan) |
| Cache Kebijakan Grup dan kebijakan lokal | `C:\Windows\System32\GroupPolicy\` |
| Registry mesin | `C:\Windows\System32\config\SYSTEM`, `SOFTWARE`, `SAM`, `SECURITY` |
| Registry pengguna | `%USERPROFILE%\NTUSER.DAT`, `%LOCALAPPDATA%\Microsoft\Windows\UsrClass.dat` |

## Berkas yang harus dikumpulkan bersama { #files-that-must-travel-together }

Secara default, Juntei mencoba memutar ulang log transaksi basis data ESE di bawah ini dalam memori. Kumpulkan rangkaian lengkap log yang sesuai dan berkas titik pemeriksaan bersama setiap basis data. Jika pemutaran ulang ditolak, Juntei memberi tahu alasannya dan membaca basis data asli. Periksa status pemutaran ulang sebelum menyimpulkan bahwa perubahan terbaru sudah tercakup.

- Kumpulkan hive registry beserta berkas `.LOG`, `.LOG1`, dan `.LOG2` yang berdampingan. Juntei dapat memutar ulang log
  untuk perintah registry dan ShimCache ketika hive dalam kondisi dirty.
- Kumpulkan `SRUDB.dat` milik SRUM beserta log transaksi `SRU*.log` dan `SRU.chk` di sampingnya. Jika
  database dalam kondisi dirty, Juntei memutar ulang log tersebut di memori; tanpa log itu, record yang hanya ada
  di log tidak tersedia.
- Kumpulkan `$MFT` bersama `$Extend/$J` jika memungkinkan. Record USN menyimpan referensi berkas induk,
  bukan path lengkap; MFT meningkatkan resolusi path.
- Kumpulkan `$LogFile` bersama `$MFT` dari volume yang sama dengan waktu yang sedekat mungkin. `$LogFile` berputar
  dengan cepat; pengumpulan yang lebih lambat dapat kehilangan record redo/undo sebelumnya sepenuhnya.
- Kumpulkan SRUM bersama hive `SOFTWARE` yang bersesuaian untuk me-resolve nama akun dan nama profil Wi-Fi.
- Kumpulkan seluruh direktori `Sum` milik Pencatatan Akses Pengguna: `SystemIdentity.mdb` memberikan nama role-role
  dan mencantumkan database `{GUID}.mdb` tahunan. Seperti pada SRUM, Juntei memutar ulang log transaksi
  `Svc*.log` dan `Svc.chk` di samping database yang dirty.
- Kumpulkan database browser beserta berkas `-wal` di sampingnya (`places.sqlite-wal`,
  `cookies.sqlite-wal`): perubahan terbaru, serta versi halaman lama yang menjadi sumber pemulihan entri
  terhapus, hanya ada di sana sampai browser melakukan checkpoint.
- Kumpulkan `ActivitiesCache.db` beserta berkas `ActivitiesCache.db-wal` di sampingnya. Layanan menyimpan
  aktivitas terbaru di berkas `-wal`, dan di Windows 11 setiap tabel dapat berada di sana sementara berkas
  database-nya hanya berupa satu halaman kosong.
- Kumpulkan `wpndatabase.db` beserta berkas `wpndatabase.db-wal` di sampingnya: notifikasi terbaru, serta versi
  halaman lama yang menjadi sumber pemulihan notifikasi terhapus, tetap berada di berkas `-wal` sampai SQLite
  menyalin log ke dalam database, yang secara bawaan terjadi setelah log berisi sekitar 1.000 halaman.
- Kumpulkan seluruh folder `WebCache`: Windows terus membuka `WebCacheV01.dat` selama pengguna masuk (log on),
  dan perubahan terbarunya hanya ada di log transaksi `V01*.log`, yang diputar ulang Juntei di memori.
- Kumpulkan seluruh folder `Applications\Windows` milik Windows Search dari image, volume shadow copy,
  atau setelah menghentikan layanan `WSearch`: `Windows.edb` terbuka selama layanan berjalan, dan
  perubahan terbarunya hanya ada di log transaksi `MSS*.log`, yang diputar ulang Juntei di memori. Pada
  Windows 11 22H2 dan yang lebih baru, perubahan terbaru `Windows.db` dan `Windows-gather.db` ada di berkas
  `-wal`-nya, yang dibaca oleh Juntei: kumpulkan juga berkas tersebut.
- Kumpulkan berkas OST dan PST Outlook saat Outlook ditutup, atau dari image disk atau volume shadow
  copy: Outlook terus membukanya selama berjalan. Cari juga PST di luar folder default: pengguna
  memindahkan arsip ke folder, drive, dan share berkas lain.
- Kumpulkan seluruh pohon `Quarantine` Defender agar Entries, ResourceData, dan Resources dapat dicocokkan.
- Kumpulkan seluruh folder NTDS milik domain controller (`ntds.dit`, setiap `edb*.log`, dan `edb.chk`) pada
  satu titik waktu yang sama, bersama SYSVOL dari domain controller yang sama. Perubahan terbaru database
  bisa jadi hanya ada di log, yang diputar ulang Juntei di memori: lihat
  [Database yang dirty](../commands/gpo-analysis.md#a-dirty-database).

## Peringatan untuk sistem live { #live-system-cautions }

Berkas yang sedang terbuka dapat berubah selama penyalinan. Hive registry dan database ESE dapat berada dalam kondisi dirty secara internal.
ShimCache mungkin tidak menuliskan entri terbarunya yang ada di memori hingga shutdown. Alat pengumpulan forensik
yang menggunakan snapshot volume atau akses raw lebih disarankan daripada penyalinan berkas biasa.

## Keamanan { #safety }

Bukti dapat berisi malware, sampel exploit, berkas LNK berbahaya, dan teks formula spreadsheet.
Lakukan analisis di sistem yang terisolasi, jangan mengeksekusi stream yang dipulihkan, dan gunakan `--extract` hanya jika Anda
memang bermaksud menangani konten berbahaya. Simpan sumber yang belum tersentuh secara terpisah.
