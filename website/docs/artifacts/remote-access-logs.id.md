# Log alat akses jarak jauh { #remote-access-tool-logs }

## Apa yang dicatat log { #what-the-logs-record }

Alat akses jarak jauh menulis log-nya sendiri di komputer tempat alat itu berjalan. Penyerang memasang alat ini
untuk akses interaktif dan transfer berkas karena alat tersebut bertanda tangan digital dan sering diizinkan.
Log-nya mencatat ID, nama, dan alamat pihak lain, bagaimana sebuah koneksi disetujui, kapan koneksi dimulai dan
berakhir, berkas apa yang dikirim, serta perintah apa yang dijalankan. `parse-file remote-access` membaca:

- **AnyDesk:**
  - `connection_trace.txt`: satu baris per permintaan koneksi, dengan arahnya, cara permintaan itu berakhir
    (`User` untuk permintaan yang diterima pengguna lokal, `Passwd` untuk kata sandi, `Token` untuk login yang
    disimpan, dan `REJECTED`) serta ID AnyDesk pihak lain;
  - `file_transfer_trace.txt`: awal dan akhir setiap transfer berkas, beserta nama berkasnya;
  - log trace (`ad.trace`, `ad_svc.trace`, dan log dari build kustom): permintaan sesi, ID, alamat, sistem
    operasi, dan versi pihak lain, hasil autentikasi, akhir setiap sesi, folder asal berkas yang dikirim, dan
    baris perintah yang digunakan untuk menjalankan AnyDesk.
- **TeamViewer:**
  - `Connections_incoming.txt`: setiap koneksi masuk yang telah berakhir, dengan ID dan nama pihak lain, waktu
    mulai dan selesai, pengguna lokal, dan jenis koneksi;
  - `Connections.txt`: setiap koneksi keluar, dengan field yang sama kecuali nama;
  - `TeamViewer<version>_Logfile.log`: permintaan sesi masuk dan keluar, peserta setiap sesi, alamat pihak
    lain, transfer berkas, dan akhir setiap sesi.
- **Splashtop Streamer:**
  - `SPLog.txt`: klien yang terhubung beserta nama dan alamatnya, sesi, transfer berkas, dan pemutusan koneksi;
  - `FTCLog.txt`: satu baris per transfer berkas, dengan berkas, ukurannya, arah, hasil, serta nama dan alamat
    pihak lain.
- **RustDesk:** log di folder `log`-nya: alamat asal setiap koneksi, cara koneksi itu diautentikasi, dan alasan
  koneksi ditutup.
- **Atera:** `log.txt` dari setiap paket agen. Terminal konsol (`AgentPackageRunCommandInteractive`) menulis
  setiap perintah yang dijalankan teknisi, folder tempat perintah itu dijalankan, dan keluarannya.
- **ScreenConnect:** `user.config` milik klien: host relay yang dihubungi klien, beserta alamat hasil resolusi
  masing-masing (`HostToAddressMap`), dan folder asal berkas terakhir dikirim (`SendFilesDirectory`). Berkas ini
  tidak menyimpan waktu.

<span class="evidence-strength">Kesimpulan terbaik:</span> alat tersebut mencatat koneksi dengan ID atau alamat
yang tercantum pada waktu yang tercatat, beserta transfer yang di-log-nya. Catatan koneksi tidak menunjukkan
siapa yang duduk di pihak lain atau apa yang dilakukannya selama sesi. Cocokkan dengan logon, pembuatan proses,
dan bukti sistem berkas.

## Lokasi dan pengumpulan { #location-and-collection }

```text
C:\ProgramData\AnyDesk\connection_trace.txt
C:\ProgramData\AnyDesk\file_transfer_trace.txt
C:\ProgramData\AnyDesk\ad_svc.trace
C:\Users\<user>\AppData\Roaming\AnyDesk\ad.trace
C:\Users\<user>\AppData\Roaming\AnyDesk\connection_trace.txt
C:\Program Files\TeamViewer\Connections_incoming.txt
C:\Program Files\TeamViewer\TeamViewer15_Logfile.log
C:\Users\<user>\AppData\Roaming\TeamViewer\Connections.txt
C:\Program Files (x86)\Splashtop\Splashtop Remote\Server\log\SPLog.txt
C:\Program Files (x86)\Splashtop\Splashtop Remote\Server\log\FTCLog.txt
C:\Windows\ServiceProfiles\LocalService\AppData\Roaming\RustDesk\log\server\
C:\Users\<user>\AppData\Roaming\RustDesk\log\
C:\Program Files\ATERA Networks\AteraAgent\Packages\AgentPackageRunCommandInteractive\log.txt
C:\ProgramData\ScreenConnect Client (<id>)\user.config
C:\Windows\SysWOW64\config\systemprofile\AppData\Local\ScreenConnect Client (<id>)\user.config
```

AnyDesk yang terpasang menulis berkas layanannya di `ProgramData`; salinan portabel menulis di `AppData` milik
pengguna. Build AnyDesk kustom menggunakan subfolder `ad_<name>`. TeamViewer menulis
`TeamViewer<version>_Logfile.log` di samping programnya, dan juga di `AppData` milik pengguna ketika dijalankan
tanpa dipasang. Masukan direktori dan `auto-parse` menemukan log ini berdasarkan namanya: `Connections.txt` hanya
di folder `TeamViewer` dan log RustDesk hanya di folder `RustDesk`, karena program lain memakai nama yang sama.
`log.txt` milik Atera hanya dibaca di folder `AgentPackage<name>` dan `user.config` hanya di folder
`ScreenConnect Client`. Gunakan `-f` untuk satu berkas; nama dan folder-foldernya tetap menentukan cara berkas
itu dibaca.

Alat-alat ini merotasi log-nya (`ad.trace.old`, `TeamViewer15_Logfile_OLD.log`) dan hanya menyimpan yang
terbaru. Kumpulkan seluruh folder, beserta salinan hasil rotasi. Kumade mengumpulkan log AnyDesk, TeamViewer,
Splashtop, dan RustDesk secara bawaan. Grup opsional `--remote-logs` menambahkan log paket Atera, dan
`--remote-profiles` menambahkan `user.config` milik ScreenConnect, juga dari profil pengguna dan profil sistem.

Klien ScreenConnect menulis koneksi, perintah, dan transfer berkasnya ke log peristiwa Application, bukan ke
berkas; bacalah dengan Hayabusa. Server ScreenConnect yang di-host sendiri menyimpan sesinya di
`App_Data\Session.db`, yang belum dibaca oleh perintah ini.

## Peringatan bagi analis { #analyst-cautions }

- **Jam berbeda antara alat dan antara log.** `TimeZone` menyatakan bagaimana setiap `Time` dibentuk:
  - `UTC`: alat menulis UTC. Log trace AnyDesk melakukannya, dan di Windows kedua daftar AnyDesk juga.
    Kedua daftar koneksi TeamViewer juga menulis UTC.
  - Offset seperti `+09:00`: log menuliskannya. RustDesk menuliskannya di setiap baris. TeamViewer menulis
    offset komputer di baris `Start:` dalam log-nya: setiap baris memakai offset dari baris `Start:` sebelumnya,
    atau dari baris pertama untuk baris yang berada di atas semuanya. Perubahan jam selama satu kali jalan
    (daylight saving time) menggeser waktu sebesar satu jam hingga baris `Start:` berikutnya.
  - `Local`: waktu lokal komputer, tanpa offset yang tertulis (`FTCLog.txt` milik Splashtop, log Atera, daftar
    AnyDesk di Linux dan macOS, log TeamViewer tanpa baris `Start:`). Dalam hal ini `Time` juga tidak memiliki
    offset: `super-timeline` hanya menggunakannya dengan `--assume-offset`.
  - `Local (no year)`: `SPLog.txt` milik Splashtop menulis bulan dan tanggal tanpa tahun, sehingga `Time`
    kosong. `TimeWritten` menyimpan waktu sebagaimana tertulis.

  Juntei tidak pernah mengambil waktu dari waktu milik berkas itu sendiri.
- **Atera menulis tanggal dalam format regional komputer**, seperti `2022/12/27` di komputer berbahasa Jepang
  dan `01/09/2022` di komputer berbahasa Prancis. Juntei menentukan urutan hari dan bulan dari seluruh berkas:
  hari di atas tanggal 12 menunjukkannya. Bila tidak ada tanggal yang menunjukkannya, `Time` kosong dan
  `Problems` menyebutkan alasannya; bacalah `TimeWritten` sesuai pengaturan regional komputer tersebut.
- **Daftar AnyDesk hanya akurat sampai menit dan tidak memuat upaya yang gagal.** Di Windows, upaya kata sandi
  yang tidak diterima tidak memiliki baris sendiri. Baca log trace untuk melihat upaya tersebut
  (`AuthenticationFailed`) dan detik saat setiap sesi dimulai dan berakhir.
- **Alamat siapa ini?** Baris `Logged in from` milik AnyDesk (`RemoteAddress` dengan `relay` di `Detail`)
  memberikan alamat asal pihak lain terhubung melalui relay AnyDesk. Bila kedua komputer berbagi alamat publik
  yang sama, alamat ini sama di kedua sisi. `External address` (`LocalAddress`) adalah alamat publik komputer
  ini sendiri. `[address] Incoming connection` adalah alamat pihak lain pada koneksi langsung, sering kali
  alamat privat.
- **Arah dilihat dari sisi yang menulis log.** Di `file_transfer_trace.txt`, berkas yang dikirim ke komputer
  ini adalah `download`, dan berkas yang dikirim darinya adalah `upload`. `Send file` milik TeamViewer mengirim
  dari komputer ini; `Write file` menulis berkas yang diterima di sini.
- **ID pihak lain bukanlah orang.** ID itu mengidentifikasi sebuah instalasi. Penyerang dapat memasang alat ini
  di komputer mana pun, dan beberapa versi mengizinkan pengguna menetapkan alias.
- **Peserta TeamViewer mencakup komputer ini.** `Participant` yang ID-nya sama dengan ID yang dipakai
  TeamViewer untuk login memiliki ID itu di `LocalID`, bukan di `RemoteID`.
- **Koneksi Splashtop dari `127.0.0.1`** adalah proses milik Splashtop sendiri dan tidak dimasukkan ke dalam
  peristiwa. Setiap baris tetap tersedia dengan `--all-lines`.
- **Tidak setiap pesan adalah peristiwa.** Juntei melaporkan pesan yang tercantum di `EventType`. Alat-alat ini
  mengubah pesannya antarversi: tambahkan `--all-lines` untuk menyimpan setiap baris, lalu cari di `Message`.

## Mengurai dengan Juntei { #parse-with-juntei }

```text
Usage: juntei parse-file remote-access <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find AnyDesk, TeamViewer, Splashtop and RustDesk logs
  -f, --file <FILE>      Parse one log
  -a, --all-lines        Keep every log line, not only the events

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json, or jsonl
  -C, --clobber             Overwrite an existing output
```

```bash
juntei parse-file remote-access -d evidence/ -o remote-access-logs.csv
juntei parse-file remote-access -d evidence/ -t jsonl \
  | jq 'select(.EventType == "Connection" or .EventType == "FileTransfer")'
juntei parse-file remote-access -f TeamViewer15_Logfile.log --all-lines -o teamviewer.csv
```

CSV adalah format berkas bawaan. Dengan `-t csv`, `-t json`, atau `-t jsonl` tanpa `-o`, catatan ditulis ke
stdout. Tanpa kedua opsi tersebut, hanya ringkasan yang ditampilkan: jumlah log dan peristiwa, serta ID jarak
jauh, alamat jarak jauh, dan berkas yang paling sering muncul. Tambahkan `-C` untuk menimpa keluaran yang sudah
ada. Keluaran tidak pernah ditulis menimpa salah satu berkas masukan, bahkan dengan `-C`.

Juntei menulis satu catatan per peristiwa, sesuai urutan berkas dan baris. Dengan `--all-lines`, setiap baris
lainnya juga menjadi catatan, dengan `Line` sebagai `EventType`-nya. Baris yang tidak memiliki waktu sendiri,
seperti blok yang ditulis TeamViewer setelah setiap baris `Start:` atau sisa pesan yang membentang beberapa
baris, ditambahkan ke `Message` baris sebelumnya.

Kerusakan tidak menghentikan proses. Berkas yang tidak memiliki satu baris pun dalam format log-nya, seperti
log kosong, dilaporkan dan dilewati. Baris yang tanggalnya tidak ada tetap mempertahankan catatannya tanpa
`Time`, dan `Problems` menyebutkan alasannya. Berkas yang bukan UTF-8 atau UTF-16 yang valid dibaca dengan
byte yang tidak valid diganti, dan `Problems` menyebutkannya.

## Field keluaran { #output-fields }

| Field | Interpretasi |
|---|---|
| `Time` | Waktu peristiwa: UTC (RFC 3339, diakhiri `Z`) bila alat menulis UTC atau offset, waktu lokal tanpa offset bila alat tidak menulis keduanya, atau kosong bila tidak ada tanggal lengkap (`SPLog.txt` milik Splashtop), tidak ada waktu sama sekali (`user.config` milik ScreenConnect), atau tidak ada cara membedakan hari dari bulan (Atera). Presisinya sesuai yang tertulis. |
| `EndTime` | Akhir koneksi, untuk daftar koneksi TeamViewer (UTC). |
| `TimeWritten` | Tanggal dan waktu persis seperti yang ditulis log. |
| `TimeZone` | Bagaimana `Time` dibentuk: `UTC`, offset tertulis seperti `+09:00`, `Local`, atau `Local (no year)`. Jika selisih waktu tidak valid, `Time` dibiarkan kosong. Lihat `Problems`. |
| `Tool` | `AnyDesk`, `TeamViewer`, `Splashtop`, `RustDesk`, `Atera`, atau `ScreenConnect`. |
| `EventType` | `Connection`, `ConnectionRequest`, `ConnectionAccepted`, `SessionRequest`, `SessionStart`, `SessionEnd`, `Participant`, `ParticipantRemoved`, `RemoteID`, `RemoteAddress`, `RemoteInfo`, `LocalID`, `LocalAddress`, `Authentication`, `AuthenticationFailed`, `FileTransfer`, `CommandLine`, `Command`, `CommandOutput`, `WorkingDirectory`, `Setting`, atau `Line` dengan `--all-lines`. |
| `Direction` | `Incoming` atau `Outgoing`, dilihat dari sisi yang menulis log, bila log menyebutkannya. |
| `RemoteID` | ID AnyDesk atau TeamViewer pihak lain. Untuk `RemoteAddress` AnyDesk, Juntei hanya memakai sekali ID tepat sebelumnya dalam proses dan utas yang sama. Jika fiber tercatat, fiber juga harus sama. |
| `RemoteName` | Nama pihak lain, sebagaimana diberikannya: nama komputer, nama akun TeamViewer, atau nama tampilan Splashtop. Untuk ScreenConnect, host relay. |
| `RemoteAddress` | Alamat dan port pihak lain, sebagaimana tertulis. |
| `LocalID` | ID AnyDesk atau TeamViewer komputer ini, dari baris-baris sebelumnya dalam log yang sama. |
| `LocalAddress` | Alamat publik komputer ini, sebagaimana dilihat AnyDesk (`External address`). |
| `LocalUser` | Pengguna Windows yang dicatat TeamViewer untuk sebuah koneksi. |
| `ProfileUser` | Profil tempat log berada: folder di atas `AppData`, seperti `LocalService` untuk layanan RustDesk. Kosong untuk log di luar profil. |
| `Authentication` | Bagaimana koneksi disetujui, sebagaimana tertulis: `User`, `Passwd`, `Token`, atau `REJECTED` milik AnyDesk, `Authenticated by local user`, `Passphrase not accepted`, `ok` milik Splashtop. |
| `ConnectionType` | Jenis koneksi TeamViewer, seperti `RemoteControl` atau `FileTransfer`. |
| `ConnectionID` | GUID koneksi TeamViewer, ID sesi Splashtop, atau nomor koneksi RustDesk (`#7`). |
| `File` | Berkas atau folder dari sebuah transfer, folder kerja Atera, atau `SendFilesDirectory` milik ScreenConnect, sebagaimana tertulis. |
| `FileAction` | Apa yang terjadi padanya, seperti `download start`, `upload finish`, `prepare`, `send`, `write`, atau `upload completed`. |
| `Detail` | Sisa peristiwa: relay, fingerprint, sistem operasi atau versi, alasan sesi ditutup, metode dan ukuran transfer, baris perintah, perintah Atera atau keluarannya, pengaturan ScreenConnect. |
| `Message` | Entri asli beserta baris lanjutannya. Jika ada beberapa relai ScreenConnect, `Setting` menyimpan entri XML lengkap dan setiap `RemoteAddress` menyimpan pasangan host dan alamatnya sendiri. |
| `Log` | Log mana dari alat tersebut: `connection_trace`, `file_transfer_trace`, `trace`, `Connections_incoming`, `Connections`, `Logfile`, `SPLog`, `FTCLog`, `log`, `package log`, atau `user.config`. |
| `SourceFile` | Berkas yang dibaca, relatif terhadap direktori masukan, atau namanya dengan `-f`. |
| `Line` | Nomor baris dalam berkas; untuk `user.config`, baris tempat pengaturan itu dimulai. |
| `Problems` | Tanggal yang tidak ada, teks yang tidak valid, atau path non-Unicode. Jangan disembunyikan. |

JSON dan JSONL mempertahankan field yang sama: `Line` adalah angka, `Problems` adalah daftar, dan nilai kosong
menjadi `null`.

## Perilaku timeline { #timeline-behavior }

`auto-parse` menyimpan catatan sebagai `LateralMovement/RemoteAccessLogs.csv` (atau `.json`/`.jsonl`) dan
menambahkannya ke timeline gabungan `-j`. Dengan `-Z`, waktu UTC ditampilkan dalam offset tersebut;
`TimeWritten` dan waktu lokal dibiarkan apa adanya. `super-timeline` membuat satu peristiwa dari `Time` setiap
catatan, diberi label dengan alat dan peristiwanya, seperti `AnyDesk session request`, dan peristiwa kedua dari
`EndTime` sebuah koneksi. Waktu lokal tanpa offset hanya menjadi peristiwa dengan `--assume-offset`, dan
catatan tanpa tanggal lengkap dihitung sebagai catatan tanpa waktu.

## Strategi investigasi { #investigation-strategy }

1. Daftarkan catatan `Connection`: ID pihak lain, cara setiap permintaan disetujui (`Authentication`), dan
   kapan. Koneksi `Passwd` atau `Token` tidak memerlukan siapa pun di depan keyboard.
2. Cari ID tersebut di log trace dan log TeamViewer untuk menemukan alamat asal koneksinya (`RemoteAddress`)
   serta waktu mulai dan selesai sesi yang tepat.
3. Daftarkan catatan `FileTransfer` untuk melihat alat yang dibawa masuk atau data yang dibawa keluar, lalu
   lakukan pivot nama berkas ke `$MFT`, Jurnal USN, dan Defender.
4. Periksa catatan `CommandLine` untuk `--install`, `--set-password`, atau `--start-with-win`: tanda instalasi
   tanpa pengawasan. Baca catatan `Command` dan `CommandOutput` milik Atera untuk melihat apa yang dijalankan dan
   apa hasilnya.
5. Gunakan host relay dan alamat ScreenConnect sebagai indikator: instance yang sama di komputer lain menunjuk
   ke operator yang sama.
6. Cocokkan dengan peristiwa pembuatan layanan dan logon, Prefetch, dan Amcache untuk eksekusi pertama alat
   tersebut, serta dengan log firewall atau proxy untuk alamat-alamatnya.

## Versi yang diuji { #tested-versions }

Pengujian menggunakan berkas publik yang hasilnya dibaca secara independen oleh alat lain:

- AnyDesk 9.8.3 di Windows 11 dan AnyDesk 8.1.0 di Ubuntu, dari data lab DLEAPP, diperiksa terhadap hasil yang
  diharapkan DLEAPP.
- TeamViewer 15.50.5 di Windows 10, dari berkas uji plaso, diperiksa terhadap parser TeamViewer milik plaso.
  Sesi dalam log, dalam UTC, tepat sama dengan waktu mulai dan selesai koneksi masuk.
- Cuplikan log AnyDesk 7.0 dan Splashtop 3.52 dari DFIRArtifactMuseum, berasal dari lab Synacktiv.
- Log RustDesk yang ditulis untuk pengujian dalam format RustDesk.
- Log perintah Atera yang ditulis untuk pengujian dari baris-baris yang dipublikasikan Synacktiv (komputer
  berbahasa Prancis) serta JPCERT/CC dan Trend Micro (komputer berbahasa Jepang), dibaca dengan hari lebih dulu
  dan tahun lebih dulu.
- `user.config` ScreenConnect yang ditulis untuk pengujian; tidak ditemukan berkas publik untuk pembanding.
- Berkas kosong, berkas dengan isi lain, teks yang bukan UTF-8 atau UTF-16 yang valid, dan tanggal yang tidak
  ada.

Tata letak log Splashtop yang lebih baru dan TeamViewer 10 diperiksa dengan baris-baris dari tulisan publik.
Database server ScreenConnect (`Session.db`) belum dibaca: tidak ada sampel publik yang menunjukkan bagaimana
database itu menyimpan waktunya.

## Detail lebih lanjut { #further-details }

- [Akses jarak jauh (sisi pengguna)](remote-access.md): koneksi yang dibuat pengguna dari komputer ini
- [Synacktiv: Legitimate RATs: a comprehensive forensic analysis of the usual suspects](https://www.synacktiv.com/en/publications/legitimate-rats-a-comprehensive-forensic-analysis-of-the-usual-suspects)
- [AnyDesk: What are trace files?](https://support.anydesk.com/docs/what-are-trace-files)
- [TeamViewer: Find your log files](https://www.teamviewer.com/en/global/support/knowledge-base/teamviewer-classic/contact-support/find-your-log-files/)
- [Artefak AnyDesk DLEAPP](https://github.com/abrignoni/DLEAPP/blob/main/scripts/artifacts/anyDesk.py)
- [Parser TeamViewer plaso](https://github.com/log2timeline/plaso/blob/main/plaso/parsers/text_plugins/teamviewer.py)
- [RustDesk](https://github.com/rustdesk/rustdesk)
- [JPCERT/CC dan Trend Micro: Analysis on legit tools abused in human operated ransomware (JSAC 2023)](https://jsac.jpcert.or.jp/archive/2023/pdf/JSAC2023_1_1_yamashige-nakatani-tanaka_en.pdf)
