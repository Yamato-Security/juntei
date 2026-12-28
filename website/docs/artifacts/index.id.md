# Panduan artefak { #artifact-guide }

[**295 artefak dalam 72 kelompok**](../overview/supported-evidence.md#individual-artifacts)

Windows menyimpan jejak yang saling tumpang tindih di sistem berkas, registry, database kompatibilitas,
riwayat antarmuka pengguna, pencatatan penggunaan sumber daya, dan produk keamanan. Juntei mengurai sumber-sumber ini,
tetapi investigator tetap harus menginterpretasikan makna dari setiap sumber.

## Memilih artefak berdasarkan pertanyaan { #choose-an-artifact-by-question }

| Pertanyaan investigasi | Mulai di sini | Dukung dengan |
|---|---|---|
| Kebijakan mana yang mungkin mengirim skrip startup ke komputer ini? | [Status Kebijakan Grup di registri](group-policy.md#registry) | [Berkas Kebijakan Grup](group-policy.md#files), [Prefetch](prefetch.md) |
| Baris perintah PowerShell apa yang disimpan? | [Riwayat PowerShell](powershell-history.md) | Log peristiwa PowerShell, telemetri proses, Prefetch |
| Apa yang dijalankan sebuah sesi PowerShell, dan apa yang ditampilkannya? | [Transkrip PowerShell](powershell-transcripts.md) | [Riwayat PowerShell](powershell-history.md), log peristiwa PowerShell, telemetri proses |
| Apa yang diketik di Git Bash, distribusi WSL, atau prompt Python dan Node.js? | [Riwayat shell Unix dan REPL](shell-history.md) | [Riwayat PowerShell](powershell-history.md), peristiwa pembuatan proses, [Prefetch](prefetch.md), `$MFT` dan Jurnal USN |
| Apakah executable ini berjalan? | [Prefetch](prefetch.md) | [ShimCache](shimcache.md), [SRUM](srum.md), log peristiwa |
| Kapan pengguna terakhir kali menjalankan sebuah program di Windows 11, dan apakah program itu crash? | [Log Asisten Kompatibilitas Program](pca.md) | [Amcache](amcache.md), [Prefetch](prefetch.md), [BAM](bam.md) |
| Program .NET Framework apa yang berjalan sebagai setiap akun, dan pustaka apa yang dimuatnya? | [Log Penggunaan .NET CLR](clr-usage-logs.md) | [Prefetch](prefetch.md), [Amcache](amcache.md), peristiwa pembuatan proses, `$MFT` dan Jurnal USN |
| Apakah berkas ini pernah ada? | [Amcache](amcache.md), [$MFT](mft.md) | [Jurnal USN](usn-journal.md), [$I30](i30.md), [Indeks Windows Search](windows-search.md), ShimCache |
| Berkas, e-mail, dan halaman apa saja yang ada di komputer ini, dan apa isi sebuah dokumen? | [Indeks Windows Search](windows-search.md) | [$MFT](mft.md), [Jurnal USN](usn-journal.md), [Outlook](outlook.md), [Browser web](browser.md) |
| Seperti apa gambar, video, dan dokumen yang dijelajahi pengguna, bahkan setelah semuanya dihapus? | [Cache Thumbnail](thumbcache.md) | [Indeks Windows Search](windows-search.md), [Keranjang Sampah (Recycle Bin)](recycle-bin.md), [$MFT](mft.md), [Jurnal USN](usn-journal.md) |
| Kapan sebuah berkas dibuat, diubah namanya, atau dihapus? | [Jurnal USN](usn-journal.md) | [$MFT](mft.md), [$I30](i30.md), karantina Defender |
| Apa yang dihapus pengguna ke Recycle Bin, dan kapan? | [Keranjang Sampah (Recycle Bin)](recycle-bin.md) | [Jurnal USN](usn-journal.md), [$MFT](mft.md), [LNK](lnk.md), [Jump Lists](jump-lists.md) |
| Nama atau timestamp apa yang ada sebelum perubahan metadata? | [$LogFile](logfile.md) | [$MFT](mft.md), [Jurnal USN](usn-journal.md), [$I30](i30.md) |
| Siapa pemilik sebuah berkas, dan siapa yang boleh mengubahnya? | [$Secure:$SDS](secure-sds.md) dengan [$MFT](mft.md) | [SAM](sam.md), log peristiwa Security |
| Di volume mana target sebuah pintasan atau berkas Prefetch berada? | [$Boot](boot.md) | [LNK](lnk.md), [Prefetch](prefetch.md), [perangkat USB](usb.md) |
| Apa yang diketik di Notepad dan tidak pernah disimpan, dan berkas apa saja yang terbuka di dalamnya? | [Tab Notepad](notepad-tabs.md) | [Jump Lists](jump-lists.md), [LNK](lnk.md), [RecentDocs](recentdocs.md), `$MFT` dan Jurnal USN |
| Apa yang dibuka oleh pengguna? | [Jump Lists](jump-lists.md), [LNK](lnk.md), [RecentDocs](recentdocs.md) | [Linimasa Windows](activities-cache.md), SRUM, Prefetch |
| Program dan berkas apa yang dibuka pengguna, dan berapa lama program-program itu digunakan? | [Linimasa Windows](activities-cache.md) | [Prefetch](prefetch.md), [UserAssist](userassist.md), [Jump Lists](jump-lists.md), [LNK](lnk.md) |
| Program mana yang menggunakan kamera, mikrofon, atau lokasi, dan kapan? | [Capability Access Manager](capability-access.md) | [Prefetch](prefetch.md), [Amcache](amcache.md), [BAM](bam.md), peristiwa pembuatan proses |
| Apa yang dicatat data diagnostik Windows tentang aplikasi, perangkat, dan halaman yang digunakan? | [Data Diagnostik](event-transcript.md) | [Browser web](browser.md), [Linimasa Windows](activities-cache.md), [SRUM](srum.md), log peristiwa |
| Apakah sebuah program mentransfer data dalam jumlah besar? | [SRUM](srum.md) | Telemetri firewall, proxy, DNS, paket, atau EDR |
| Situs web mana yang dikunjungi pengguna, dan apa yang diunduhnya? | [Browser web](browser.md), [Internet Explorer dan Edge lama](webcache.md) | Log proxy dan DNS, `$MFT` dan Jurnal USN, Defender, SRUM |
| Koneksi mana yang diizinkan atau diblokir firewall, dari alamat mana dan ke port mana? | [Log Windows Firewall](firewall.md) | Peristiwa Security 5156 dan 5157, [SRUM](srum.md), [Jaringan](networks.md), log proxy, DNS, dan log komputer jarak jauh |
| Apa yang diunduh `certutil` atau Windows melalui URL, dan apakah berkasnya masih ada di cache? | [CryptnetUrlCache](cryptnet-url-cache.md) | [Prefetch](prefetch.md), peristiwa pembuatan proses, log proxy dan DNS, `$MFT` dan Jurnal USN |
| Apa yang diantrekan sebuah program untuk diunduh atau diunggah dengan BITS, dan apa yang dijalankan saat job-nya berakhir? | [Job BITS](bits.md) | Log peristiwa BITS-Client, peristiwa pembuatan proses, [Prefetch](prefetch.md), `$MFT` dan Jurnal USN, log proxy |
| Dengan siapa pengguna bertukar e-mail, dan apa yang dilampirkan? | [Outlook](outlook.md) | Log server dan gateway e-mail, `$MFT` dan Jurnal USN, Defender, LNK dan Jump Lists |
| Aplikasi mana yang menampilkan notifikasi, dan apa isi pesan, peringatan, dan pengingatnya? | [Notifikasi Windows](notifications.md) | Data milik aplikasi itu sendiri, [SRUM](srum.md), [Outlook](outlook.md), [Browser web](browser.md) |
| Permintaan web mana yang mencapai IIS atau ditolak oleh HTTP.sys? | [Log IIS W3C dan HTTPERR](../commands/execution.md#parse-file-iis) | Log aplikasi web dan peristiwa pembuatan proses |
| Permintaan mana yang mencapai server Apache, Nginx, atau Tomcat, dan apakah ada yang tampak seperti serangan? | [Log akses web](web-access-logs.md) | Log aplikasi web, berkas di web root (`$MFT` dan Jurnal USN), peristiwa pembuatan proses |
| Klien dan akun mana yang menggunakan server ini, dan pada hari apa saja? | [Pencatatan Akses Pengguna (UAL)](ual.md) | Log peristiwa Security, log SMB dan RDP, log firewall |
| Siapa yang terhubung dengan AnyDesk, TeamViewer, Splashtop, RustDesk, Atera, atau ScreenConnect, dari mana, dan apa yang ditransfer atau dijalankannya? | [Log alat akses jarak jauh](remote-access-logs.md) | Peristiwa pembuatan layanan dan logon, [Prefetch](prefetch.md), [Amcache](amcache.md), log firewall dan proxy |
| Apa yang dilihat pengguna di komputer yang dijangkaunya dengan Remote Desktop? | [Cache Bitmap RDP](rdp-cache.md) | [Akses jarak jauh (sisi pengguna)](remote-access.md), [Jump Lists](jump-lists.md), peristiwa logon di komputer jarak jauh, dan [UAL](ual.md) |
| Akun domain mana yang dibuat, dihapus, atau ditambahkan ke grup berhak istimewa, dan akun mana yang boleh melakukan delegasi? | [Akun Active Directory](ntds.md) | Log peristiwa Security di domain controller (4720, 4726, 4728, 4732, 4756), [Kebijakan Grup di Active Directory](group-policy-ad.md) |
| Apakah sebuah GPO mendorong tugas, skrip, atau administrator ke banyak komputer, dan ke komputer mana saja? | [Kebijakan Grup di Active Directory](group-policy-ad.md) | Log peristiwa Kebijakan Grup di komputer-komputer tersebut, [Cache Penjadwal Tugas](taskcache.md), [Layanan](services.md), [SAM](sam.md) |
| Apakah persistensi dikonfigurasi? | [Layanan](services.md), [TaskCache](taskcache.md), [Registry](registry.md) | Log peristiwa, Prefetch, `$MFT` |
| Tugas terjadwal apa saja yang terdaftar, apa yang dijalankannya, dengan akun apa, dan kapan dimulai? Kapan tugas `.job` terakhir berjalan? | [Berkas Tugas Terjadwal](scheduled-tasks.md) | [TaskCache](taskcache.md), log peristiwa Task Scheduler dan Security, [Prefetch](prefetch.md) |
| Peristiwa apa yang akan memicu perintah atau skrip tersimpan dan apa yang akan dijalankan? | [Repositori WMI](wmi-repository.md) | WMI-Activity, Sysmon 19–21, Security 4688 |
| Apa yang dideteksi Defender, dan apa tindakannya terhadap deteksi itu? | [Riwayat Deteksi Defender](defender-history.md) | [Karantina Defender](defender-quarantine.md), log peristiwa |
| Program mana yang dipindai Defender, dan baris perintah serta berkas apa yang dilaporkannya? | [Log Perlindungan Defender](defender-logs.md) | [Riwayat Deteksi Defender](defender-history.md), [Prefetch](prefetch.md), log peristiwa |
| Apa yang dihapus oleh Defender? | [Karantina Defender](defender-quarantine.md) | Log peristiwa, `$MFT`, Jurnal USN |
| Apakah akun lokal ditambahkan atau diubah? | [SAM](sam.md) | Log peristiwa Security dan riwayat transaksi registry |
| Kredensial apa yang disimpan pengguna, untuk server dan situs mana, dan jaringan Wi-Fi mana yang dikenal komputer? | [Kredensial dan Kunci DPAPI](dpapi.md) | Peristiwa logon (4624, dan 4648 dengan kredensial eksplisit), [Akses jarak jauh (sisi pengguna)](remote-access.md), [Jaringan](networks.md), [Rahasia LSA](lsa-secrets.md) |
| Siapa yang mendapat sertifikat dari CA, dan untuk identitas apa? Dapatkah sertifikat itu dipakai untuk logon sebagai orang lain? | [Database Otoritas Sertifikasi AD CS](certlog.md) | Log Security domain controller (peristiwa 4768 dengan field sertifikat), peristiwa audit CA, [UAL](ual.md) |

## Baca peringatan sebelum field { #read-warnings-before-fields }

Setiap halaman artefak mengikuti urutan yang sama:

1. **Apa itu artefak tersebut** dan pertanyaan apa yang dapat dijawabnya.
2. **Di mana menemukannya** dan bagaimana pengumpulan memengaruhinya.
3. **Apa yang dibuktikannya—dan apa yang tidak dibuktikannya.**
4. **Cara mengurainya** dengan Juntei.
5. **Cara membaca setiap field keluaran.**
6. **Cara mengorelasikannya** dengan bukti independen.
7. **Detail lebih lanjut** untuk riset tingkat rendah.

!!! danger "Jangan anggap catatan yang tidak biasa sebagai bukti aktivitas berbahaya"
    Juntei mem-parsing bukti untuk ditafsirkan analis. Pemeriksaan Persistence Hunter tetap tersedia, tetapi entri startup yang dikonfigurasi juga dapat berasal dari administrasi yang sah. Korelasikan pengamatan dengan konteks dan bukti independen sebelum menilainya sebagai aktivitas berbahaya.
