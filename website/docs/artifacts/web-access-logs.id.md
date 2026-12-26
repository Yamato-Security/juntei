# Log akses web { #web-access-logs }

## Apa yang dicatat log { #what-the-logs-record }

Apache httpd, Nginx, dan Apache Tomcat menulis satu baris per permintaan ke log aksesnya. Di Windows, server ini
dipasang bersama XAMPP atau WampServer, dari build Apache Lounge dan nginx.org, atau sebagai bagian dari aplikasi
Java yang menyertakan Tomcat. Sebagian besar instalasi tetap memakai format bawaan, yang semuanya merupakan
varian Common Log Format:

```text
203.0.113.10 - analyst [26/Dec/2026:23:06:35 +0900] "GET /private/ HTTP/1.1" 200 42
host ident user [time] "request line" status bytes
```

- **Common** (`common` di Apache dan Tomcat): alamat klien, ident (hampir selalu `-`), pengguna autentikasi HTTP,
  waktu beserta offset UTC server, baris permintaan, status, dan ukuran body respons.
- **Combined** (`combined` di ketiga server): sama seperti di atas, lalu header `Referer` dan `User-Agent` dalam
  tanda kutip.
- **Virtual host**: `vhost_common` milik Apache dan `vhost_combined` milik Debian menaruh nama situs, atau
  `name:port`, di depan.
- **Field tambahan**: apa pun yang ditambahkan format kustom setelah field-field ini. Contohnya waktu pemrosesan,
  jumlah byte dari mod_logio, dan alamat yang diteruskan (`"$http_x_forwarded_for"`) yang ditambahkan format `main`
  di `nginx.conf` Nginx untuk Windows.

<span class="evidence-strength">Kesimpulan terbaik:</span> klien di alamat yang tercatat mengirim baris permintaan
yang tercatat ke server pada waktu yang tercatat, dan server menjawab dengan status dan ukuran yang tercatat. Log
tidak menunjukkan body permintaan atau apa yang dilakukan aplikasi dengan permintaan tersebut.

## Lokasi dan pengumpulan { #location-and-collection }

```text
C:\xampp\apache\logs\access.log
C:\xampp\tomcat\logs\localhost_access_log.<date>.txt
C:\wamp64\logs\access.log
C:\Apache24\logs\access.log
C:\Program Files\Apache Software Foundation\Apache2.4\logs\access.log
C:\nginx-<version>\logs\access.log
C:\Program Files\Apache Software Foundation\Tomcat <version>\logs\localhost_access_log.<date>.txt
```

Administrator sering memindahkan log ke drive lain atau menamainya sesuai situs, sehingga Juntei mengenali log
akses dari isinya. Masukan direktori dan `auto-parse` membaca 16 KiB pertama dari setiap berkas yang namanya
tampak seperti log: berkas `.log` beserta salinan rotasinya (`access.log.1`, `access.log.2.gz`), atau berkas
dengan `access` di namanya yang tidak berekstensi, berekstensi `.txt`, atau memiliki nomor atau tanggal rotasi
(`access_log`, `ssl_access_log-20261226`, `localhost_access_log.2026-12-26.txt`). Berkas dibaca bila setidaknya
satu dari 16 baris pertamanya adalah baris log akses dan tidak kurang dari separuhnya demikian, sehingga log
kesalahan, log IIS, dan berkas `.log` lain dibiarkan. Salinan yang dikompresi gzip dibaca dengan cara yang sama.
Gunakan `-f` untuk log dengan nama lain.

Server ditentukan dari nama berkas (`nginx_access.log`, `tomcat_access.log`, `<prefix>_access_log.<date>.txt`
milik Tomcat) atau dari folder terdekat, di antara empat folder di atasnya, yang menyebut nama server
(`xampp\apache`, `Apache24`, `nginx-1.30.6`, `Tomcat 10.1`, `apache-tomcat-10.1.63`, `wamp64`, `/var/log/nginx`,
`/var/log/httpd`). Log dengan nama lain di folder lain tetap dibaca, dengan `Server` kosong.

Kumpulkan seluruh folder `logs`, termasuk salinan rotasi dan salinan terkompresi. Staging image disk menyalin
berkas dengan `access` di namanya dari folder server, serta berkas lain apa pun dengan salah satu nama di atas
yang bagian awalnya adalah log akses.

Juntei juga memeriksa log hasil rotasi bertanggal seperti `access.log-20261226.gz`. Jika permintaan pertama memenuhi seluruh sampel, Juntei memeriksa bagian awal dan memvalidasi seluruh rekaman saat penguraian.

## Peringatan bagi analis { #analyst-cautions }

- **Alamat klien adalah alamat koneksi.** Di belakang reverse proxy atau load balancer, alamat itu milik proxy,
  kecuali server diatur untuk mencatat alamat yang diteruskan (mod_remoteip, modul realip Nginx, atau
  `RemoteIpValve` Tomcat). Alamat yang diteruskan berasal dari header yang dapat dikirim klien mana pun.
- **Waktu adalah waktu permintaan, bukan waktu penulisan.** Apache dan Tomcat mencatat waktu permintaan tiba,
  sedangkan Nginx mencatat waktu permintaan selesai. Setiap baris ditulis saat permintaan selesai, sehingga
  permintaan yang lambat dapat muncul setelah permintaan-permintaan berikutnya dengan waktu yang lebih awal.
  Urutkan berdasarkan `Timestamp`, bukan berdasarkan baris, saat menyusun urutan kejadian.
- **Nama pengguna adalah yang dikirim klien.** `User` adalah pengguna autentikasi HTTP. Dengan status `401`, nama
  itu adalah nama yang dicoba klien, bukan akun yang terverifikasi.
- **Log tidak memuat body permintaan.** POST ke web shell hanya menampilkan path dan kuerinya. Cari berkas web
  shell itu sendiri dan pembuatan proses oleh akun server.
- **Status dan ukuran menggambarkan respons.** `404` atau `400` berarti serangan tidak mencapai halaman, bukan
  berarti tidak terjadi apa-apa. `BytesSent` adalah ukuran body pada `common` dan `combined` (`-` bila tidak ada),
  dan ukuran beserta header bila formatnya mencatat `%O`.
- **Escape didekode.** Server menulis tanda kutip, backslash, dan byte yang bukan ASCII tercetak sebagai escape:
  Apache `\"`, `\\`, dan `\xhh`, Nginx `\xHH` (`\x22` untuk tanda kutip), Tomcat `\"`, `\\`, dan `\uXXXX`. Juntei
  mendekodenya: byte ter-escape yang membentuk UTF-8 menjadi karakter, sedangkan karakter kontrol dan byte yang
  bukan UTF-8 ditulis sebagai `\xhh`. Karena itu, `\x41` dalam sebuah nilai bisa berupa teks yang dikirim klien
  atau byte yang telah didekode. `Raw` menyimpan baris sebagaimana tercatat.
- **Baris permintaan biner bukan HTTP.** Baris permintaan seperti `\x16\x03\x01...` adalah handshake TLS yang
  dikirim ke port HTTP biasa: pemindai atau klien yang salah konfigurasi.
- **Nama server berasal dari nama berkas dan folder.** Nama ini menentukan aturan Sigma khusus server mana yang
  berlaku. Periksa `Server` untuk log yang diganti namanya atau dipindahkan.

## Mengurai dengan Juntei { #parse-with-juntei }

```text
Usage: juntei parse-file web-access-logs <INPUT> -o <DIR> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find access logs
  -f, --file <FILE>      Parse one access log (plain text or gzip)
      --computer <NAME>  Computer name for the Comp column

Output:
  -o, --output <DIR>        Save the result tables
  -t, --output-type <TYPE>  csv, json or jsonl
  -C, --clobber             Replace existing result tables

Sigma:
      --sigma               Scan the requests with the bundled webserver rules
      --sigma-rules <PATH>  Also load webserver rules
      --rule-notices        Print the bundled rules' credits and licenses
```

```bash
juntei parse-file web-access-logs -d evidence/ -o web-logs --sigma
juntei parse-file web-access-logs -f access.log.2.gz -o web-logs -t jsonl
juntei parse-file web-access-logs -d C/nginx/logs -o web-logs --sigma-rules local-rules
```

Juntei menulis `WebAccessLogs-Requests` dan, dengan `--sigma` atau `--sigma-rules`, `WebAccessLogs-SigmaAlerts` ke
direktori keluaran, secara bawaan sebagai CSV, atau sebagai JSON atau JSONL dengan `-t`. Tambahkan `-C` untuk
mengganti tabel yang sudah ada. Keluaran tidak pernah ditulis menimpa salah satu berkas masukan, bahkan dengan
`-C`. Ringkasan menghitung log per server, permintaan, baris yang bukan baris log akses, dan, bila ada
pemindaian, aturan beserta kecocokannya.

Setiap baris menjadi satu catatan, berkas demi berkas sesuai urutan path dan baris demi baris. Bila satu
baris saja tidak cukup untuk menentukan apakah baris-baris sebuah berkas diawali virtual host, misalnya ketika
situs dan klien sama-sama berupa nama host, 64 baris pertama berkas itulah yang menentukannya. Baris yang bukan
baris log akses tetap mendapat catatannya sendiri dengan waktu kosong, `Raw`, dan alasannya di `Problems`.
Baris yang terbaca dengan masalah, seperti permintaan berisi tanda kutip yang tidak di-escape server atau user
agent tanpa tanda kutip penutup, menyimpan apa yang terbaca dan menyebutkan apa yang salah. Baris yang lebih
panjang dari 1 MiB dilaporkan, tidak dibaca. Berkas gzip yang rusak menyimpan baris-baris sebelum kerusakan, dan
proses berakhir dengan kesalahan.

## Aturan Sigma { #sigma-rules }

`--sigma` memindai setiap permintaan dengan [aturan webserver](https://github.com/Yamato-Security/iis-sigma-rules)
bawaan yang tidak khusus IIS: aturan tanpa `service`, atau yang service-nya `apache`, `nginx`, atau `tomcat` untuk
log dari server tersebut. 21 aturan bawaan berlaku (20 deteksi dan satu korelasi): aturan webserver generik dari
SigmaHQ (injeksi SQL, cross-site scripting, injeksi templat, penelusuran path, muatan Java dan JNDI, string web
shell dan ReGeorg, path Windows, enumerasi kode sumber dan nama pendek, user agent alat pengintaian, dan endpoint
F5 iControl) serta aturan path NemesIIS dan IIS2Bleed dari komunitas. Aturan untuk service IIS, seperti aturan
penelusuran path, forced browsing, dan penebakan kata sandi IIS milik Yamato Security, tidak disertakan. Tiga
aturan membaca `sc-win32-status`, yang tidak ada di log akses, sehingga tidak pernah cocok di sini, dan korelasi
IIS2Bleed yang dibangun di atas salah satunya tidak pernah terpicu.

Setiap permintaan dicocokkan dengan nama field IIS W3C yang dipakai aturan: `c-ip`, `cs-username`, `cs-method`,
`cs-uri-stem`, `cs-uri-query`, `cs-version`, `sc-status`, dan `sc-bytes`. Baris dengan virtual host menambahkan
`s-sitename` dan `s-port`; baris combined menambahkan `cs(Referer)` dan `cs(User-Agent)`. `-` yang tercatat adalah
nilai null; field yang tidak dimiliki format dianggap tidak ada. Tampilan URI terdekode dari `parse-file iis`
ikut ditambahkan, sehingga aturan melihat nilai yang sama untuk permintaan yang sama di kedua jenis log.
`--sigma-rules` menambahkan aturan dan korelasi Anda sendiri; aturan untuk server lain tidak diterapkan, dan
aturan yang hanya untuk IIS menjadi kesalahan. Korelasi mengelompokkan permintaan berdasarkan komputer, server,
virtual host, dan port, atau berdasarkan folder log bila tidak ada virtual host.

`--rule-notices` mencetak kredit dan teks lisensi aturan bawaan, seperti pada `parse-file iis`.

Dalam `auto-parse`, kedua pengurai memakai jalur aturan khusus yang sama. Jika aturan khusus hanya berlaku untuk jenis server lain, pengurai ini tetap menjalankan aturan bawaan.

## Field keluaran { #output-fields }

`WebAccessLogs-Requests`:

| Field | Interpretasi |
|---|---|
| `Comp` | Nama komputer yang diberikan dengan `--computer` (diatur oleh `auto-parse`). |
| `Timestamp` | Waktu tercatat yang dikonversi ke UTC (RFC 3339). Kosong untuk baris yang bukan baris log akses. |
| `TimeZoneOffset` | Offset UTC server sebagaimana tercatat, seperti `+09:00`. |
| `SourceFile`, `SourceLine` | Log, relatif terhadap direktori masukan, dan nomor baris di dalamnya (setelah dekompresi). |
| `Server` | `Apache`, `Nginx`, atau `Tomcat`, dari nama berkas atau folder. Kosong bila nama-nama itu tidak menunjukkannya. |
| `Site` | Virtual host, tanpa port-nya. |
| `ClientIP` | Alamat atau nama host klien sebagaimana tercatat. |
| `Method`, `URIStem`, `URIQuery` | Metode baris permintaan, path-nya, dan kuerinya (setelah `?` pertama), dengan pengodean URL sebagaimana tercatat. Kosong bila baris permintaan tidak dapat dipecah. |
| `Status` | Status HTTP. |
| `ServerPort` | Port dari `name:port` di depan baris. |
| `BytesSent` | Ukuran yang tercatat. Kosong untuk `-`. |
| `User`, `Ident` | Pengguna autentikasi HTTP dan field ident. |
| `UserAgent`, `Referer` | Header dari baris combined. |
| `HTTPVersion` | Protokol, seperti `HTTP/1.1`. Kosong untuk permintaan HTTP/0.9. |
| `RequestLine` | Seluruh baris permintaan, setelah didekode. |
| `LogFormat` | `common`, `combined`, `vhost_common`, atau `vhost_combined`. |
| `ExtraFields` | Field setelah field common atau combined, setelah didekode dan tanpa tanda kutipnya. |
| `Problems` | Mengapa sebuah baris bukan baris log akses, atau apa yang salah pada baris yang terbaca. Jangan disembunyikan. |
| `Raw` | Baris sebagaimana tercatat. |

`WebAccessLogs-SigmaAlerts` memiliki satu catatan per kecocokan aturan: `Comp`, `Timestamp`, `TimeZoneOffset`,
`SourceFile`, `SourceLine`, `Server`, `Site`, `ClientIP`, `Method`, `URIStem`, `URIQuery`, dan `Status` dari
permintaan, lalu `RuleTitle`, `RuleID`, `Level`, `RuleAuthor`, dan `RuleSource`.

JSON dan JSONL mempertahankan field yang sama: `SourceLine` adalah angka, `ExtraFields` dan `Problems` adalah
daftar, dan nilai kosong menjadi `null`. Dalam CSV, `Problems` digabung dengan `; ` dan `ExtraFields` ditulis
sebagai daftar JSON, karena field-field itu dapat berisi teks apa pun.

## Perilaku timeline { #timeline-behavior }

`auto-parse` menyimpan tabel sebagai `NetworkActivity/WebAccessLogs-Requests.csv` dan
`NetworkActivity/WebAccessLogs-SigmaAlerts.csv` (atau `.json`/`.jsonl`), lalu menambahkannya ke timeline gabungan
`-j`. Opsi `--sigma` dan `--sigma-rules` miliknya memindai log ini selain log IIS. `super-timeline` menambahkan
setiap kecocokan Sigma pada waktu permintaannya, dengan judul aturan sebagai jenis timestamp. Server yang sibuk
mencatat jutaan permintaan, sehingga permintaan itu sendiri hanya ditambahkan dengan `--include-web-requests`,
sebagai `Apache HTTP request`, `Nginx HTTP request`, atau `Tomcat HTTP request`.

## Strategi investigasi { #investigation-strategy }

1. Jalankan dengan `--sigma` dan mulailah dari peringatan: kelompokkan berdasarkan `ClientIP` dan aturan, lalu
   baca setiap permintaan dari alamat-alamat itu di sekitar peringatan pertama.
2. Cari permintaan yang berhasil (`200`) ke berkas skrip di folder unggahan dan ke halaman yang asing, serta satu
   path yang diminta berulang kali dengan kueri yang berbeda setiap kali: tanda-tanda web shell yang sedang dipakai.
3. Filter `Problems` dan baris permintaan yang bukan HTTP: pemindai dan eksploit sering mengirim baris yang tidak
   dapat dibaca server.
4. Bandingkan waktunya dengan pembuatan berkas di web root (`$MFT` dan Jurnal USN) dan dengan proses yang
   dijalankan oleh akun server.

## Versi yang diuji { #tested-versions }

Pengujian menggunakan log Apache httpd 2.4.71, Nginx 1.30.6, dan Apache Tomcat 10.1.63 yang ditulis untuk
pengujian ini dalam setiap format bawaan, `vhost_common` milik Apache, `vhost_combined` milik Debian, serta log
dengan field tambahan; log uji Apache publik milik plaso; log Nginx publik dari DFIR Artifact Museum; dan log sintetis berisi
varian langka, baris rusak, salinan rotasi dan terkompresi, serta berkas yang bukan log akses. Pembacaan
independen dengan Python dan nilai yang diharapkan plaso sesuai dengan Juntei, dan permintaan yang sama yang
ditulis sebagai log IIS W3C menghasilkan peringatan yang sama di `parse-file iis --sigma`. Lihat
[Validasi parser](../resources/validation.md).

## Detail lebih lanjut { #further-details }

- [Log IIS W3C dan HTTPERR](../commands/execution.md#parse-file-iis): kolom permintaan dan aturan yang sama untuk IIS
- [Linimasa gabungan](../commands/super-timeline.md): menambahkan permintaan dengan `--include-web-requests`
- [Apache httpd: Log Files](https://httpd.apache.org/docs/2.4/logs.html) dan
  [mod_log_config](https://httpd.apache.org/docs/2.4/mod/mod_log_config.html)
- [Nginx: ngx_http_log_module](https://nginx.org/en/docs/http/ngx_http_log_module.html)
- [Apache Tomcat: Access Log Valve](https://tomcat.apache.org/tomcat-10.1-doc/config/valve.html#Access_Log_Valve)
