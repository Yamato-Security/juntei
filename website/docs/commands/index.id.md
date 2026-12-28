# Daftar Perintah { #command-list }

Parser-parser individual dikelompokkan berdasarkan tipe sumbernya. Jalankan `juntei --help`,
`juntei <SOURCE> --help`, atau `juntei <SOURCE> <ARTIFACT> --help` untuk menjelajahinya:

```bash
juntei parse-ntfs --help
juntei parse-registry amcache --help
juntei parse-file prefetch -d evidence/ -o prefetch.csv
```

Untuk hasil pengumpulan bukti Windows dari banyak komputer, gunakan
[`juntei auto-parse -d <EVIDENCE> -o <OUTPUT>`](auto-parse.md). Perintah ini memanggil perintah-perintah berkelompok yang sama
dan mengatur hasil serta log berdasarkan komputer dan kategori investigasi.

Gunakan [`juntei super-timeline -d <PARSED> -o SuperTimeline.csv`](super-timeline.md) untuk linimasa lintas artefak hasil parsing dengan arti waktu berlabel. Keluaran tidak diurutkan secara default; tambahkan `--sort` untuk urutan kronologis dan konsolidasi duplikat. `auto-parse -j` tetap menyimpan rekaman asli.

## [Image disk](mount.md) { #disk-images }

| Perintah | Input | Panduan terperinci |
|---|---|---|
| `mount` | Image disk VHDX / E01 / Ex01 | [Memasang Image Disk](mount.md) |

## [Perintah ESE](user-activity.md) { #ese-commands }

| Perintah | Artefak input | Panduan terperinci |
|---|---|---|
| `parse-ese bits` | ESE `qmgr.db` (Windows 10 dan yang lebih baru) | [Job BITS](../artifacts/bits.md) |
| `parse-ese certlog` | ESE `<CA name>.edb` di `Windows\System32\CertLog` | [Database Otoritas Sertifikasi AD CS](../artifacts/certlog.md) |
| `parse-ese ntds` | ESE `ntds.dit` (database Active Directory milik domain controller) | [Akun Active Directory](../artifacts/ntds.md) |
| `parse-ese srum` | ESE `SRUDB.dat` | [SRUM](../artifacts/srum.md) |
| `parse-ese ual` | ESE `Current.mdb`, `{GUID}.mdb`, `SystemIdentity.mdb` | [Pencatatan Akses Pengguna (UAL)](../artifacts/ual.md) |
| `parse-ese webcache` | ESE `WebCacheV01.dat` | [Internet Explorer dan Edge lama](../artifacts/webcache.md) |
| `parse-ese windows-search` | ESE `Windows.edb` (Windows 7 hingga Windows 11 21H2) | [Indeks Windows Search](../artifacts/windows-search.md) |

Perintah `parse-ese` memutar ulang log transaksi di sebelah basis data yang dirty di memori.
`juntei ese-recover -f <FILE> -o <FILE>` menulis salinan terpulihkan dari basis data yang dirty untuk alat
lain. Lihat [Pemutaran Ulang Log ESE](ese-recover.md).

## [Perintah berkas](execution.md) { #file-commands }

| Perintah | Artefak input | Panduan terperinci |
|---|---|---|
| `parse-file clr-usage-logs` | `CLR_v4.0*\UsageLogs\<program>.log` | [Log Penggunaan .NET CLR](../artifacts/clr-usage-logs.md) |
| `parse-file cryptnet-url-cache` | `CryptnetUrlCache\MetaData` dan `Content` | [CryptnetUrlCache](../artifacts/cryptnet-url-cache.md) |
| `parse-file defender-history` | `DetectionHistory\<nn>\<GUID>` | [Riwayat Deteksi Defender](../artifacts/defender-history.md) |
| `parse-file defender-logs` | `MPLog-*.log`, `MPDetection-*.log` | [Log Perlindungan Defender](../artifacts/defender-logs.md) |
| `parse-file defender-quarantine` | Pohon atau entri karantina Defender | [Karantina Defender](../artifacts/defender-quarantine.md) |
| `parse-file firewall` | `pfirewall.log`, `pfirewall.log.old`, dan log di path lain | [Log Windows Firewall](../artifacts/firewall.md) |
| `parse-file group-policy` | `Registry.pol`, `GPT.ini`, `GptTmpl.inf`, `scripts.ini`, `psscripts.ini`, XML | [Berkas Kebijakan Grup](../artifacts/group-policy.md#files) |
| `parse-file iis` | IIS W3C / HTTPERR | [Log IIS W3C dan HTTPERR](execution.md#parse-file-iis) |
| `parse-file jump-lists` | `*.automaticDestinations-ms`, `*.customDestinations-ms` | [Jump Lists](../artifacts/jump-lists.md) |
| `parse-file lnk` | `*.lnk` | [Pintasan LNK](../artifacts/lnk.md) |
| `parse-file notepad-tabs` | Berkas `TabState` dan `WindowState` milik Notepad | [Tab Notepad](../artifacts/notepad-tabs.md) |
| `parse-file outlook` | `*.pst`, `*.ost`, `*.msg`, `*.oft` | [Outlook](../artifacts/outlook.md) |
| `parse-file powershell-history` | `PSReadLine\*_history.txt` | [Riwayat PowerShell](../artifacts/powershell-history.md) |
| `parse-file powershell-transcript` | `PowerShell_transcript.*.txt` | [Transkrip PowerShell](../artifacts/powershell-transcripts.md) |
| `parse-file pca` | `PcaAppLaunchDic.txt`, `PcaGeneralDb*.txt` | [Log Asisten Kompatibilitas Program](../artifacts/pca.md) |
| `parse-file prefetch` | `*.pf` | [Prefetch](../artifacts/prefetch.md) |
| `parse-file rdp-cache` | `Cache????.bin`, `bcache*.bmc` | [Cache Bitmap RDP](../artifacts/rdp-cache.md) |
| `parse-file recycle-bin` | `$Recycle.Bin\<SID>\$I*` | [Keranjang Sampah (Recycle Bin)](../artifacts/recycle-bin.md) |
| `parse-file remote-access` | `connection_trace.txt`, `file_transfer_trace.txt`, `*.trace`, `Connections_incoming.txt`, `Connections.txt`, `TeamViewer*_Logfile.log`, `SPLog.txt`, `FTCLog.txt`, log RustDesk, `log.txt` milik Atera, `user.config` milik ScreenConnect | [Log alat akses jarak jauh](../artifacts/remote-access-logs.md) |
| `parse-file scheduled-tasks` | `Windows\System32\Tasks\...`, `Windows\Tasks\*.job`, XML tugas hasil ekspor | [Berkas Tugas Terjadwal](../artifacts/scheduled-tasks.md) |
| `parse-file shell-history` | `.bash_history`, `.sh_history`, `.zsh_history`, `.zhistory`, `fish_history`, `.python_history`, `.node_repl_history` | [Riwayat shell Unix dan REPL](../artifacts/shell-history.md) |
| `parse-file thumbcache` | `thumbcache_*.db`, `thumbcache_idx.db` | [Cache Thumbnail](../artifacts/thumbcache.md) |
| `parse-file web-access-logs` | `access.log`, `access_log`, `localhost_access_log.*.txt`, beserta salinan rotasi atau gzip-nya | [Log akses web](../artifacts/web-access-logs.md) |
| `parse-file wmi-repository` | `OBJECTS.DATA`, `INDEX.BTR`, `MAPPING*.MAP` | [Repositori WMI](../artifacts/wmi-repository.md) |

## [Perintah NTFS](filesystem.md) { #ntfs-commands }

| Perintah | Artefak input | Panduan terperinci |
|---|---|---|
| `parse-ntfs boot` | `$Boot`, atau image volume NTFS | [Sektor boot ($Boot)](../artifacts/boot.md) |
| `parse-ntfs i30` | `$I30` (`$INDEX_ALLOCATION`), atau image disk | [Indeks direktori ($I30)](../artifacts/i30.md) |
| `parse-ntfs logfile` | `$LogFile` NTFS | [Log transaksi NTFS](../artifacts/logfile.md) |
| `parse-ntfs mft` | `$MFT` NTFS | [Master File Table](../artifacts/mft.md) |
| `parse-ntfs secure-sds` | `$Secure:$SDS` (`$Secure_$SDS`) | [Deskriptor keamanan ($Secure:$SDS)](../artifacts/secure-sds.md) |
| `parse-ntfs usn-journal` | `$UsnJrnl:$J` | [Jurnal USN](../artifacts/usn-journal.md) |

## [Perintah registry](security-registry.md) { #registry-commands }

| Perintah | Artefak input | Panduan terperinci |
|---|---|---|
| `parse-registry amcache` | `Amcache.hve` | [Amcache](../artifacts/amcache.md) |
| `parse-registry networks` | `SOFTWARE`, `SYSTEM` | [Jaringan](../artifacts/networks.md) |
| `parse-registry lsa-secrets` | `SECURITY` | [Rahasia LSA](../artifacts/lsa-secrets.md) |
| `parse-registry bcd` | `BCD` (dan `BCD-Template`) | [Boot Configuration Data (BCD)](../artifacts/bcd.md) |
| `parse-registry app-compat` | `SOFTWARE`, `NTUSER.DAT` | [Kompatibilitas aplikasi](../artifacts/appcompat.md) |
| `parse-registry auditpol` | `SECURITY` | [Kebijakan audit](../artifacts/auditpol.md) |
| `parse-registry office` | `NTUSER.DAT` | [Microsoft Office](../artifacts/office.md) |
| `parse-registry feature-usage` | `NTUSER.DAT` | [FeatureUsage, RecentApps, dan item yang disematkan di taskbar](../artifacts/featureusage.md) |
| `parse-registry group-policy` | `SOFTWARE`, `NTUSER.DAT` | [Status Kebijakan Grup di registri](../artifacts/group-policy.md#registry) |
| `parse-registry app-history` | `NTUSER.DAT` | [Riwayat aplikasi](../artifacts/app-history.md) |
| `parse-registry mru` | `NTUSER.DAT` | [Daftar MRU (Most-Recently-Used)](../artifacts/mru.md) |
| `parse-registry bam` | `SYSTEM` (dengan `SAM`, `SOFTWARE` untuk nama pengguna) | [BAM / DAM](../artifacts/bam.md) |
| `parse-registry muicache` | `UsrClass.dat` | [MuiCache](../artifacts/muicache.md) |
| `parse-registry installed-programs` | `SOFTWARE`, `NTUSER.DAT` | [Program terinstal](../artifacts/installed-programs.md) |
| `parse-registry open-save-mru` | `NTUSER.DAT` | [Dialog Buka dan Simpan Sebagai](../artifacts/opensavemru.md) |
| `parse-registry persistence` | `SOFTWARE`, `SYSTEM`, `NTUSER.DAT`, `UsrClass.dat` | [Autostart Registry](../artifacts/persistence.md) |
| `parse-registry read` | Hive registry utama apa pun | [Hive Registry](../artifacts/registry.md) |
| `parse-registry recent-docs` | `NTUSER.DAT` | [RecentDocs](../artifacts/recentdocs.md) |
| `parse-registry remote-access` | `NTUSER.DAT` (dengan `SOFTWARE` untuk SID pengguna) | [Akses jarak jauh (sisi pengguna)](../artifacts/remote-access.md) |
| `parse-registry sam` | `SAM` | [Akun lokal SAM](../artifacts/sam.md) |
| `parse-registry security-settings` | `SOFTWARE`, `SYSTEM`, `NTUSER.DAT` | [Pengaturan keamanan](../artifacts/security-settings.md) |
| `parse-registry services` | `SYSTEM` | [Layanan Windows](../artifacts/services.md) |
| `parse-registry shimcache` | `SYSTEM` atau nilai AppCompatCache yang diekspor | [ShimCache](../artifacts/shimcache.md) |
| `parse-registry system-info` | `SYSTEM`, `SOFTWARE`, `SAM`, `SECURITY` dari satu sistem | [Informasi sistem](../artifacts/system-info.md) |
| `parse-registry taskcache` | `SOFTWARE` | [Cache Penjadwal Tugas](../artifacts/taskcache.md) |
| `parse-registry usb` | `SYSTEM`, dengan `SOFTWARE` dan `NTUSER.DAT` | [Perangkat USB](../artifacts/usb.md) |
| `parse-registry user-assist` | `NTUSER.DAT` | [UserAssist](../artifacts/userassist.md) |
| `parse-registry shell-bags` | `UsrClass.dat`, `NTUSER.DAT` | [ShellBags](../artifacts/shellbags.md) |

## [Perintah SQLite](sqlite.md) { #sqlite-commands }

| Perintah | Artefak input | Panduan terperinci |
|---|---|---|
| `parse-sqlite activities-cache` | `ActivitiesCache.db` (beserta berkas `-wal`-nya) | [Linimasa Windows](../artifacts/activities-cache.md) |
| `parse-sqlite notifications` | `wpndatabase.db` (beserta berkas `-wal`-nya) | [Notifikasi Windows](../artifacts/notifications.md) |
| `parse-sqlite browser` | `History`, `Cookies`, `Web Data`, `places.sqlite`, `cookies.sqlite`, `formhistory.sqlite` | [Browser web](../artifacts/browser.md) |
| `parse-sqlite capability-access` | `CapabilityAccessManager.db`, `CapabilityConsentStorage.db` (beserta berkas `-wal`-nya) | [Capability Access Manager](../artifacts/capability-access.md) |
| `parse-sqlite event-transcript` | `EventTranscript.db` (beserta berkas `-wal`-nya) | [Data Diagnostik](../artifacts/event-transcript.md) |
| `parse-sqlite windows-search` | `Windows.db`, `Windows-gather.db` (Windows 11 22H2 dan yang lebih baru) | [Indeks Windows Search](../artifacts/windows-search.md) |

## Tipe sumber dan perubahan format { #source-types-and-format-changes }

Kelompok-kelompok tersebut mendeskripsikan format yang saat ini didukung Juntei. `parse-registry amcache` membaca
`Amcache.hve`; hal ini tidak menyiratkan dukungan untuk database inventaris Amcache berbasis SQLite. Crate parser
artefak tetap terpisah sehingga dukungan untuk format penyimpanan lain dapat ditambahkan secara independen.

Nama-nama parser datar yang lama telah digantikan oleh path sumber-dan-artefak di atas. Tetap letakkan
opsi parser yang ada setelah nama artefak. `auto-parse` dan subperintah registry yang ada
tetap mempertahankan namanya.

## [Persistence Hunter](persistence-hunter.md) { #persistence-hunter }

`juntei persistence-hunter` melakukan hunting di beberapa format sumber, sehingga merupakan perintah analisis
tingkat atas. Perintah ini melengkapi inventaris konfigurasi lengkap dari `parse-registry persistence` dengan
131 pemeriksaan, klasifikasi allow/block, metadata payload, cakupan, dan korelasi timestamp.

## [Analisis Kebijakan Grup](gpo-analysis.md) { #group-policy-analysis }

`juntei gpo-analysis -f <NTDS.DIT> -o <DIR>` merekonstruksi Kebijakan Grup secara offline dari database domain controller, bersama SYSVOL dan komputer yang dikumpulkan bila tersedia: GPO beserta perubahannya, link, izin, dan filter WMI, siapa saja yang dikenai setiap GPO, pengaturan di folder SYSVOL-nya, serta apa yang menurut setiap komputer telah diterapkannya.

## [DPAPI](../artifacts/dpapi.md) { #dpapi }

`juntei parse-dpapi -d <DIR>` membaca master key DPAPI, CREDHIST, berkas Credential Manager, vault, profil Wi-Fi, dan kunci di berkas `Local State` browser Chromium secara bersamaan dalam satu perintah, karena setiap item yang dilindungi memerlukan master key-nya. Tanpa materi kunci, perintah ini melaporkan apa yang tersimpan tanpa enkripsi dan apa yang dibuka oleh `DPAPI_SYSTEM` yang dikumpulkan; `--password`, `--ntlm-hash`, `--pvk`, `--master-key`, dan `--dpapi-system` membuka sisanya. Rahasia hanya ditulis dengan `--reveal`.

## [Carving Log Peristiwa](carve-evtx.md) { #event-log-carving }

`juntei carve-evtx -f <FILE> -o <RESULTS>` memulihkan chunk log peristiwa yang tersisa setelah sebuah log dikosongkan atau dihapus, dari image disk, ruang kosong, pagefile, atau image memori, lalu menulis satu log `.evtx` per channel untuk Hayabusa. Pada image disk NTFS, perintah ini tidak menyertakan chunk dari log aktif dan membangun ulang log yang terhapus dari `$MFT`.

## [Pemindaian YARA](yara-scan.md) { #yara-scan }

`juntei yara-scan -d <EVIDENCE> -o <RESULTS>` memindai berkas yang dikumpulkan, termasuk payload karantina yang dipulihkan dan data residen `$MFT`, dengan aturan YARA. Secara default perintah ini mengunduh paket YARA Forge Core; `--ruleset extended` atau `--ruleset full` memilih paket yang lebih luas, dan `--rules <FILE_OR_DIRECTORY>` memindai secara offline dengan aturan lokal. Pemindaian ini bersifat opsional dan terpisah dari `auto-parse`.

## Penggunaan tingkat atas { #top-level-usage }

```text
Usage: juntei <COMMAND>

Commands:
  auto-parse          Discover and parse Windows evidence
  carve-evtx          Carve event-log chunks from disk images and memory
  ese-recover         Write a recovered copy of a dirty ESE database (its transaction logs replayed)
  gpo-analysis        Reconstruct Group Policy from ntds.dit, SYSVOL and collected computers
  help                Print this message or the help of the given subcommand(s)
  mount               Mount a VHDX or E01 disk image read-only (FUSE)
  parse-dpapi         Parse and decrypt DPAPI master keys, credentials, vaults, Wi-Fi profiles and browser keys
  parse-ese           Parse ESE databases
  parse-file          Parse file artifacts
  parse-ntfs          Parse NTFS artifacts
  parse-registry      Parse registry hives
  parse-sqlite        Parse SQLite databases
  persistence-hunter  Hunt offline Windows persistence
  super-timeline      Build a forensic timeline (optionally sorted)
  yara-scan           Scan collected files with local or YARA Forge rules

Options:
  -h, --help     Print help
  -V, --version  Print version
```

Halaman-halaman sumber mereproduksi penggunaan perintah dan memberikan contoh singkat. Panduan artefak menjelaskan
bukti, field keluaran, keterbatasan, dan strategi investigasi.
