# Ucapan terima kasih { #acknowledgements }

Juntei ada karena komunitas DFIR dan open source telah memublikasikan parser, riset format,
keluaran referensi, spesifikasi, dan bukti uji. Proyek-proyek di bawah ini menjadi acuan bagi implementasi,
validasi, penamaan field, atau keluaran yang diharapkan analis. Tercantum di sini tidak berarti kode mereka
disematkan di dalam Juntei; periksa lisensi masing-masing proyek.

## Fondasi parser yang dikelola oleh Yamato Security { #parser-foundations-maintained-by-yamato-security }

| Area Juntei | Parser yang dikelola | Upstream/fondasi |
|---|---|---|
| Amcache | [ys-amcache-parser](https://github.com/Yamato-Security/ys-amcache-parser) | [Security Ronin amcache-forensic](https://github.com/SecurityRonin/amcache-forensic) |
| `$MFT` | [ys-ntfs-parser](https://github.com/Yamato-Security/ys-ntfs-parser) (crate `mft`) | [Omer Ben-Amram mft](https://github.com/omerbenamram/mft) |
| Prefetch | [ys-prefetch-parser](https://github.com/Yamato-Security/ys-prefetch-parser) | [ForensicRS frnsc-prefetch](https://github.com/ForensicRS/frnsc-prefetch) |
| Jurnal USN | [ys-ntfs-parser](https://github.com/Yamato-Security/ys-ntfs-parser) (crate `usn`) | [Sootmark usn](https://github.com/Sootmark/usn) |
| NTFS `$LogFile` | [ys-ntfs-parser](https://github.com/Yamato-Security/ys-ntfs-parser) (crate `logfile`) | [Sootmark ntfslog](https://github.com/Sootmark/ntfslog) |
| Indeks direktori (`$I30`) | [ys-ntfs-parser](https://github.com/Yamato-Security/ys-ntfs-parser) (crate `mft`, modul `i30`) | Riset index slack yang disebutkan di bawah |
| NTFS `$Boot`, `$Secure:$SDS` | [ys-ntfs-parser](https://github.com/Yamato-Security/ys-ntfs-parser) (crate `boot` dan `secure`) | MS-DTYP dari Microsoft dan riset NTFS yang disebutkan di bawah |
| SRUM, UAL / ESE | [ys-srum-parser](https://github.com/Yamato-Security/ys-srum-parser) | [Sootmark srum](https://github.com/Sootmark/srum) dan [ese](https://github.com/Sootmark/ese) |
| Browser web / SQLite | [ys-browser-parser](https://github.com/Yamato-Security/ys-browser-parser) | [Sootmark browser](https://github.com/Sootmark/browser), [sqlite](https://github.com/Sootmark/sqlite), dan [plist](https://github.com/Sootmark/plist) |
| LNK | [ys-lnk-parser](https://github.com/Yamato-Security/ys-lnk-parser) | [Sootmark shell](https://github.com/Sootmark/shell) |
| Jump Lists | [ys-jump-lists-parser](https://github.com/Yamato-Security/ys-jump-lists-parser) | Karya compound file dan Jump List dari Sootmark shell |
| ShimCache | [ys-shimcache-parser](https://github.com/Yamato-Security/ys-shimcache-parser) | [Security Ronin shimcache-forensic](https://github.com/SecurityRonin/shimcache-forensic) |
| Defender | [ys-defender-history-parser](https://github.com/Yamato-Security/ys-defender-history-parser) | [Sootmark defender](https://github.com/Sootmark/defender) |
| Outlook | [ys-outlook-parser](https://github.com/Yamato-Security/ys-outlook-parser) | [Microsoft outlook-pst-rs](https://github.com/microsoft/outlook-pst-rs) |
| Image disk VHDX (`mount`, `auto-parse --vhdx`) | [ys-vhdx-parser](https://github.com/Yamato-Security/ys-vhdx-parser) (Security Ronin `vhdx-core`) dan [ntfs-core](https://github.com/SecurityRonin/ntfs-forensic), disajikan melalui [fuser](https://github.com/cberner/fuser) | MS-VHDX dari Microsoft |
| E01 / Ex01 (`mount`, `auto-parse --e01`) | [ys-e01-parser](https://github.com/Yamato-Security/ys-e01-parser) | [ewf-image](https://github.com/ebrig/ewf-image) (Apache-2.0); [libewf](https://github.com/libyal/libewf) (EWF1/EWF2) |
| Registry | [ys-registry-parser](https://github.com/Yamato-Security/ys-registry-parser) | Riset format dan pemulihan registry yang disebutkan di bawah |

## Alat referensi dan validasi independen { #reference-tools-and-independent-validation }

- [Repositori WMI](artifacts/wmi-repository.md) — Deskripsi format dan hasil pembanding independen digunakan dalam pengembangan dan pengujian pengurai luring. [Joachim Metz, dtformats](https://github.com/libyal/dtformats/blob/main/documentation/WMI%20repository%20file%20format.asciidoc) · [Mandiant FLARE, python-cim](https://github.com/mandiant/flare-wmi/tree/master/python-cim) · [Sootmark WMI](https://github.com/Sootmark/wmi/tree/68c85870619a2a081d96857ab4da584858ddf360/tests/oracle)
- [**PyrsistenceSniper**](https://github.com/hexastrike/PyrsistenceSniper), karya Hexastrike,
  menyediakan katalog pemeriksaan persistensi, allowlist bawaan, snapshot LOLBAS, dan perilaku
  referensi untuk perintah Rust native `persistence-hunter`. Lisensi MIT dan pemberitahuan hak ciptanya
  dipertahankan di `THIRD_PARTY_NOTICES/PyrsistenceSniper-LICENSE.txt`. Proyek asli
  [PersistenceSniper](https://github.com/last-byte/PersistenceSniper) menginspirasi proyek Python tersebut;
  lihat [ucapan terima kasih persistensi](persistence-hunter/acknowledgements.md) untuk silsilah lengkapnya.

- [**Boreal**](https://github.com/vthib/boreal), karya Vincent Thiberville, adalah mesin Rust yang kompatibel dengan YARA dan dikompilasi ke dalam perintah `yara-scan` (MIT atau Apache-2.0; pemberitahuannya ada di `THIRD_PARTY_NOTICES/crates.txt`).
- [**YARA Forge**](https://github.com/YARAHQ/yara-forge), yang dikelola Florian Roth di bawah YARAHQ, mengurasi paket aturan Core, Extended, dan Full yang diunduh `yara-scan` sesuai permintaan. Aturan tetap menjadi karya penulisnya masing-masing dengan lisensi mereka sendiri; Juntei menyimpan sumber yang diunduh bersama setiap kumpulan hasil.
- [**Sigma**](https://github.com/SigmaHQ/sigma), yang dibuat oleh Florian Roth dan Thomas Patzke serta dikelola komunitas SigmaHQ, adalah format aturan untuk `parse-file iis --sigma` dan `auto-parse --sigma`. [Aturan IIS](https://github.com/Yamato-Security/iis-sigma-rules) bawaan, yang juga dipakai Kumade, mencakup aturan server web SigmaHQ dan karya yang diadaptasi dari BLuef0x27, OffSeq, Lars Ostmann, dan Axon Consulting Services. [Sumber aturan IIS](https://github.com/Yamato-Security/juntei/blob/main/THIRD_PARTY_NOTICES/iis/README.md) mencantumkan kredit untuk masing-masing. [Fork](https://github.com/Yamato-Security/sigma-rust) dari [**sigma-rust**](https://github.com/jopohl/sigma-rust) milik Johannes Pohl yang dikelola Yamato Security mengevaluasi aturan tersebut, termasuk aturan korelasi.
- [**evtx**](https://github.com/omerbenamram/evtx) karya Omer Ben-Amram membaca log peristiwa yang menjadi dasar waktu perubahan `persistence-hunter` serta catatan dalam chunk yang dipulihkan `carve-evtx`.

- **Spesifikasi regf** dan **yarp** karya Maxim Suhanov menjadi acuan bagi struktur registry, pemutaran ulang
  log transaksi, dan pemulihan record yang terhapus; **dfir_ntfs** karyanya menjadi referensi untuk record INDX dan
  carving index slack.
- **INDXRipper** karya Harel Segev menjadi referensi tambahan untuk carving nama berkas dari index slack.
- **dfir_ntfs**, **LogFileParser** karya Joakim Schicht, dan **ntfs-linker** dari Stroz Friedberg menjadi acuan bagi
  validasi dan interpretasi `$LogFile`; **go-ntfs** dari Velocidex menyediakan bukti uji NTFS publik.
- Proyek Joachim Metz / libyal **libregf**, **libfsntfs**, **libscca**, **libfwsi**, **libesedb**, dan
  **libpff** menyediakan riset format yang terperinci dan referensi parsing independen.
- **dissect.esedb**, **dissect.ntfs**, dan **dissect.target** dari Fox-IT menyediakan interpretasi independen atas SRUM, UAL,
  `$Secure:$SDS`, SAM, dan Defender yang digunakan selama validasi.
- **SIDR** dari Stroz Friedberg dan `esedbexport` dari libyal menjadi pembacaan independen atas indeks
  Windows Search, bersama catatan **esedb-kb** dari libyal tentang tabel-tabelnya dan kode sumber
  **Extensible Storage Engine** yang dipublikasikan Microsoft untuk format record-nya. Modul **sqlite3**
  dari Python dan plugin `search` pada **dissect.target** dari Fox-IT menjadi pembacaan independen atas
  bentuk SQLite-nya.
- `fsstat` dari **The Sleuth Kit** menjadi referensi untuk sektor boot NTFS pada volume yang dibuat dengan
  `mkntfs`.
- Beberapa alat karya Eric Zimmerman menetapkan nama field dan ekspektasi pemeriksa yang digunakan untuk perbandingan.
- **regipy**, **python-registry**, **Notatin**, dan **artemis** menyediakan implementasi registry,
  pengujian, atau contoh interpretasi.
- **LnkParse3**, **lnk_parser** dan **jumplist_parser** karya AbdulRhmanAlfaifi, serta JLECmd menyediakan
  perilaku LNK/Jump List independen dan kasus uji publik.
- **prefetch-forensic** dari Security Ronin dan proyek **forensicnomicon** menjadi acuan bagi observasi
  Prefetch/Amcache/ShimCache bernilai tinggi di Juntei.
- **defender-dump** dan dissect.target menyediakan implementasi terpisah untuk memahami struktur karantina
  Defender dan perilaku ekstraksi yang aman.
- **wddh-parser** dari Orange Cyberdefense menguraikan format riwayat deteksi Defender, dan sampelnya
  disertai nilai yang dilaporkan WMI untuk sampel tersebut. Parser `windefender_history` milik Plaso dan
  artefak `Windows.Applications.DefenderHistory` milik Velociraptor menjadi referensi independen.
- **mplog_parser** dari Intrinsec menjadi referensi untuk log perlindungan Defender, bersama deskripsi
  entri-entrinya dari **CrowdStrike** dan **artefacts.help**; DFIR Artifact Museum menyediakan log publik.
- **Plaso**, **Chainsaw**, dan **Velociraptor** menyediakan perbandingan parser, bukti uji, atau
  perilaku referensi yang berorientasi pengumpulan untuk berbagai artefak.
- **Hindsight** dari Obsidian Forensics dan definisi **SQLiteHunter** dari Velocidex menjadi referensi untuk
  riwayat, unduhan, cookie, dan riwayat formulir browser.
- Parser `windows_timeline` milik **Plaso**, definisi ActivitiesCache **SQLiteHunter** dari Velocidex, dan
  plugin activitiescache milik **dissect.target** menjadi referensi untuk database Linimasa Windows, dengan
  Plaso dan dissect.database sebagai pembacaan independen; DFIR Artifact Museum menyediakan database uji
  publiknya.
- Plugin `cam` milik **dissect.target** beserta database ujinya menjadi referensi untuk database Capability
  Access Manager.
- Parser EventTranscript milik **Plaso** beserta database ujinya menjadi referensi untuk data diagnostik
  (`EventTranscript.db`); database uji Plaso disertakan dalam pengujian Juntei.
- Parser `windows_push_notification` milik **Plaso** dan definisi layanan notifikasi **SQLiteHunter** dari
  Velocidex, bersama artefak `Windows.Forensics.NotificationsDatabase` karya Zane Gittins untuk
  **Velociraptor**, menjadi referensi untuk database notifikasi Windows, dengan dokumentasi Microsoft tentang
  skema toast, tile, dan badge; database uji milik Plaso ada di pengujian Juntei.
- **dissect.database** dari Fox-IT menjadi pembacaan independen atas akun Active Directory di
  `ntds.dit`, dengan pembaca ESE **impacket** milik Fortra sebagai pembacaan kedua atas `link_table`.
  Pengujian dissect.database menyediakan database domain controller lab GOAD dan AD LDS.
- **impacket** dari Fortra (modul `dpapi`-nya dan `secretsdump`) menjadi pembacaan independen atas master key DPAPI,
  CREDHIST, kredensial, vault, kunci Wi-Fi, dan `DPAPI_SYSTEM`, dengan dokumentasi Microsoft tentang DPAPI dan
  struktur Credential Manager sebagai acuan format. Riset yang telah dipublikasikan tentang enkripsi terikat aplikasi
  milik Chromium menjadi acuan untuk flag kuncinya.
- Alat `certlog` **dissect.database** dari Fox-IT dan database CA publik karya William Billaud dalam pengujiannya,
  [MS-CSRA](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-csra/) dari Microsoft, serta pembaca database CA
  milik **Velociraptor** dan **artemis** menjadi referensi untuk database otoritas sertifikasi AD CS;
  dissect.database bersama paket **cryptography** Python menjadi pembacaan independen. Riset *Certified Pre-Owned*
  dari SpecterOps menjelaskan penyalahgunaan templat sertifikat yang dicari oleh keterangan identitas.
- Riset **bohops** tentang manipulasi log penggunaan .NET CLR menjadi referensi tentang kapan runtime menulis log
  penggunaan dan tentang pengaturan `NGenAssemblyUsageLog`.
- **CryptnetURLCacheParser** milik AbdulRhman Alfaifi dan dokumentasi Microsoft tentang struktur cache URL
  `wincrypt.h` menjadi referensi untuk CryptnetUrlCache.
- Tulisan Andrew Rathbun di AboutDFIR dan **PCAParser** miliknya, riset **Sygnia**, serta parser PCA milik
  **Plaso** menjadi referensi untuk log Program Compatibility Assistant; DFIR Artifact Museum menyediakan
  berkas publik.
- Parser transkrip PowerShell milik **Plaso** beserta transkrip uji berbahasa Inggris dan Jermannya menjadi referensi untuk transkrip PowerShell, bersama kode sumber PowerShell yang menulisnya.
- Parser riwayat bash, zsh, dan fish milik **Plaso** beserta berkas ujinya menjadi referensi untuk riwayat
  shell, bersama kode sumber bash, zsh, fish, ksh93, CPython, libedit, dan Node.js yang menulis dan
  membacanya.
- Parser Windows Firewall milik **Plaso** beserta log ujinya menjadi referensi untuk log Windows Firewall,
  bersama dokumentasi Microsoft tentang field log tersebut; log uji milik plaso ada dalam pengujian Juntei.
- **Notepad-State-Library** (MIT) dan tulisan blog dari ogmini menjadi referensi untuk berkas tab dan jendela
  Notepad Windows 11, bersama tulisan AbdulRhman Alfaifi *Exploring Windows Artifacts: Notepad Files*,
  **notepad_parser** miliknya (MIT atau Apache-2.0), dan artefak `Windows.Forensics.NotepadParser` dari
  **Velociraptor**. Berkas uji publik dari Notepad-State-Library dan
  notepad_parser ada dalam pengujian Juntei, dan notepad_parser menjadi pembacaan independen.
- Skema Task Scheduler milik Microsoft menjadi referensi untuk berkas tugas terjadwal; DFIR Artifact Museum
  menyediakan berkas tugas publik dari Windows 10 dan Windows Server 2022. Format berkas .JOB dalam
  [MS-TSCH](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-tsch/96446df7-7683-40e0-a713-b01933b93b18)
  milik Microsoft menjadi referensi untuk berkas `.job` Task Scheduler 1.0, dengan parser `winjob` milik
  **Plaso** sebagai referensi kedua; berkas uji `wintask.job` milik Plaso ada dalam pengujian Juntei.
- Dokumentasi dan kode sumber **Apache httpd**, **Nginx**, dan **Apache Tomcat** menjadi referensi untuk log akses
  server web, dengan parser log akses Apache milik **Plaso** sebagai pembacaan independen; berkas uji
  `apache_access.log` milik Plaso dan log Nginx dari DFIR Artifact Museum ada dalam pengujian Juntei.
- **rifiuti2** dari Abel Cheung menjadi referensi untuk berkas `$I` Recycle Bin, bersama
  dokumentasi format tersebut dalam **dtformats** milik libyal.
- **DLEAPP** milik Alexis Brignoni menyediakan log lab AnyDesk beserta hasil yang diharapkan serta encoding dan
  jam yang telah diukur. Parser TeamViewer dan berkas uji milik **Plaso**, artikel Synacktiv *Legitimate RATs*
  beserta cuplikan log lab-nya di DFIR Artifact Museum, dan plugin akses jarak jauh **dissect.target** milik
  Fox-IT menjadi referensi untuk log AnyDesk, TeamViewer, Splashtop, dan RustDesk. Analisis JPCERT/CC dan
  Trend Micro di JSAC 2023 tentang alat sah yang disalahgunakan dalam serangan ransomware menunjukkan log
  perintah Atera di komputer berbahasa Jepang.
- **BitsParser** (Apache-2.0) milik Mandiant dan **bits_parser** (MIT) milik ANSSI menjadi referensi untuk
  record job dan berkas dalam antrean BITS. BitsParser juga menjadi pembacaan independen atas `qmgr.db`, dan
  **dissect.esedb** dari Fox-IT membaca baris-barisnya untuk dekode kedua yang ditulis khusus untuk
  perbandingan tersebut.
- **bmc-tools** milik ANSSI beserta buletin CERT-FR-nya tentang format tersebut, **RdpCacheStitcher**
  milik BSI, artefak RDPCache milik **Velociraptor**, dan plugin RDP cache milik **dissect.target**
  menjadi referensi untuk cache bitmap RDP, bersama persistent bitmap cache dan dekoder interleaved
  RLE milik **FreeRDP**.
- Dokumentasi **libwtcdb** karya Joachim Metz tentang format cache thumbnail Windows Explorer,
  **Thumbcache Viewer** karya Eric Kutcher, dan **dissect.thumbcache** dari Fox-IT menjadi referensi
  untuk cache thumbnail, dan dissect.thumbcache menjadi pembacaan independen. Riset Yogesh Khatri, yang
  diterbitkan dalam artefak ThumbCache miliknya untuk **Velociraptor**, menjelaskan pengenal berkas yang
  berada di luar disk komputer itu sendiri. DFIR Artifact Museum menyediakan cache publik Windows 10 dan
  11, dan spesimen Greendale milik dfirlabs menyediakan cache Windows 7 beserta indeks Windows Search-nya.

## Spesifikasi dan riset { #specifications-and-research }

Kami berterima kasih kepada Microsoft karena telah memublikasikan Open Specifications untuk Shell Links, Compound Binary Files,
protokol NTFS/SAM, struktur registry/layanan/tugas, Remote Desktop Protocol, dan dokumentasi API. Kami juga berterima kasih kepada para
penulis riset forensik AppCompatCache, Amcache, SRUM, Prefetch, registry, dan NTFS yang membuat
artefak-artefak ini dapat dipahami oleh para praktisi.

Analisis Kebijakan Grup mengikuti spesifikasi Microsoft
[MS-ADTS](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-adts/),
[MS-DRSR](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-drsr/),
[MS-GPOL](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-gpol/),
[MS-GPPREF](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-gppref/), dan
[MS-GPREG](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-gpreg/).

## Bukti uji { #test-evidence }

Bukti publik dari
[DFIR Artifact Museum](https://github.com/AndrewRathbun/DFIRArtifactMuseum) karya Andrew Rathbun, NIST CFReDS, Plaso,
rifiuti2, Regipy, Artemis, wddh-parser dari Orange Cyberdefense, repositori uji parser, dan koleksi lain dengan lisensi yang sesuai memungkinkan pengujian regresi
terhadap data Windows nyata. Juntei menyimpan catatan atribusi/lisensi di samping berkas uji
yang disertakan. Database domain controller berasal dari
[The Case of the Stolen Szechuan Sauce](https://dfirmadness.com/the-stolen-szechuan-sauce/) karya James Smith, yang
didistribusikan ulang oleh DFIR Artifact Museum dengan izinnya.

## Kontributor { #contributors }

Terima kasih kepada setiap kontributor parser Juntei dan Yamato Security, peninjau, pelapor issue, dan
pengguna yang menyumbangkan kasus tepi. Kontributor saat ini tercantum oleh GitHub di
[halaman kontributor Juntei](https://github.com/Yamato-Security/juntei/graphs/contributors).

## Lisensi { #license }

Juntei dirilis di bawah
[Reciprocal Public License 1.5](https://github.com/Yamato-Security/juntei/blob/main/LICENSE)
(RPL-1.5) dan hak ciptanya dimiliki oleh Shirofune Security Co., Ltd. Kode sumbernya dipublikasikan di bawah
AGPLv3 sebelum versi 1.0.0. Lisensi crate serta kode dan data pihak ketiga lainnya yang digunakan untuk membangunnya
tercantum di
[`THIRD_PARTY_NOTICES`](https://github.com/Yamato-Security/juntei/tree/main/THIRD_PARTY_NOTICES).
