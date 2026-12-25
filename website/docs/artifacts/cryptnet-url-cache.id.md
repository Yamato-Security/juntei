# CryptnetUrlCache { #cryptneturlcache }

## Apa yang dicatat cache { #what-the-cache-records }

CryptoAPI menyimpan cache di disk untuk apa saja yang diunduhnya melalui URL: daftar pencabutan sertifikat
(CRL), respons OCSP, sertifikat penerbit, dan daftar kepercayaan sertifikat milik Windows Update. Setiap akun
memiliki cache-nya sendiri. `certutil -urlcache` menggunakan cache yang sama, sehingga berkas yang diunduh
penyerang dengan `certutil -urlcache -f <URL> <file>` tetap tersimpan di sana di bawah URL asalnya, selain di
path tempat berkas itu disimpan.

Setiap entri terdiri atas dua berkas dengan nama yang sama:

- **`MetaData\<name>`**: header 116 byte, diikuti URL dan ETag server dalam UTF-16LE. Header tersebut
  memuat waktu sinkronisasi terakhir, ukuran konten, dan tiga struktur yang didokumentasikan Microsoft di
  `wincrypt.h`: `CRYPTNET_URL_CACHE_PRE_FETCH_INFO` (jenis objek, status pre-fetch, serta waktu this-update
  dan next-update dari CRL atau respons OCSP),
  `CRYPTNET_URL_CACHE_FLUSH_INFO` (kapan entri boleh dihapus), dan
  `CRYPTNET_URL_CACHE_RESPONSE_INFO` (waktu HTTP Last-Modified, max-age, dan ETag).
- **`Content\<name>`**: byte yang diunduh, tanpa diubah.

Nama berkasnya adalah MD5 huruf besar dari URL dalam UTF-16LE. Nama untuk respons OCSP diawali hash kedua:
`<hash>_<MD5 of the URL>`.

<span class="evidence-strength">Kesimpulan terbaik:</span> sebuah proses yang berjalan sebagai akun pemilik
cache mengunduh URL tersebut, atau memeriksa bahwa salinan di cache masih mutakhir, pada waktu sinkronisasi
terakhir. Berkas Content adalah apa yang dikembalikan server. Cache tidak mencatat program mana yang membuat
permintaan.

## Lokasi dan pengumpulan { #location-and-collection }

```text
C:\Users\<user>\AppData\LocalLow\Microsoft\CryptnetUrlCache\{MetaData,Content}
C:\Users\<user>\AppData\Local\Packages\<package>\AC\Microsoft\CryptnetUrlCache\{MetaData,Content}
C:\Windows\System32\config\systemprofile\AppData\LocalLow\Microsoft\CryptnetUrlCache\{MetaData,Content}
C:\Windows\SysWOW64\config\systemprofile\AppData\LocalLow\Microsoft\CryptnetUrlCache\{MetaData,Content}
C:\Windows\ServiceProfiles\LocalService\AppData\LocalLow\Microsoft\CryptnetUrlCache\{MetaData,Content}
C:\Windows\ServiceProfiles\NetworkService\AppData\LocalLow\Microsoft\CryptnetUrlCache\{MetaData,Content}
```

Path `Packages` adalah cache milik app container, untuk aplikasi Microsoft Store atau aplikasi bawaan. Kumpulkan
kedua subfolder dari setiap cache. Berkas MetaData saja memberikan URL dan waktu, tetapi tidak konten yang
diunduh. Masukan direktori dan `auto-parse` menemukan setiap folder `CryptnetUrlCache`, dan folder yang disalin
dengan nama lain tetap dibaca bila memiliki subfolder `MetaData` atau `Content`. Secara default, Kumade
mengumpulkan cache `AppData\LocalLow` dari setiap profil, termasuk milik SYSTEM dan akun layanan.

## Peringatan bagi analis { #analyst-cautions }

- **Sebagian besar entri adalah pemeriksaan sertifikat milik Windows sendiri.** CRL, respons OCSP, sertifikat
  penerbit, dan CAB daftar kepercayaan dari `ctldl.windowsupdate.com` muncul di setiap komputer. Periksa lebih
  dulu unduhan yang kontennya bukan data sertifikat. Ringkasan mencantumkannya: semua kecuali konten ASN.1 (DER),
  PEM, dan kosong, serta CAB dengan jenis objek daftar kepercayaan.
- **Hanya sinkronisasi terakhir yang disimpan.** Mengunduh URL yang sama lagi akan menggantikan entrinya,
  sehingga waktu sinkronisasi terakhir adalah unduhan atau revalidasi terbaru, bukan yang pertama. Query string
  yang berbeda berarti URL yang berbeda dan entri yang berbeda.
- **Akun yang tercatat adalah akun pemilik cache, bukan tindakan pengguna.** `certutil` yang dijalankan oleh
  pengguna menulis ke cache pengguna tersebut. Bila dijalankan sebagai SYSTEM, misalnya dari layanan atau
  scheduled task, program itu menulis ke `systemprofile`. Layanan yang berjalan sebagai LocalService atau
  NetworkService menulis ke cache akun tersebut. Juntei mencantumkan akun di `Profile` dan paket app container
  di `Package`.
- **Periksa hasil pengumpulan sebelum menyimpulkan bahwa berkas dihapus.** Berkas bisa hilang karena pengumpulan tidak lengkap, karantina, atau penghapusan. `certutil -urlcache <URL> delete` menghapus satu entri dan `certutil -urlcache * delete` menghapus semua entri. Periksa `Problems`. Jika beberapa nama hanya berbeda kapitalisasi, Juntei hanya memasangkan nama yang sama persis dan unik.
- **Waktu dari server menggambarkan berkas di server.** `LastModified`, ETag, `ThisUpdate`,
  `NextUpdate`, dan `PublishTime` berasal dari server atau dari objek yang diunduh. Waktu-waktu ini dapat
  mengaitkan payload yang sama yang di-hosting di tempat lain, tetapi bukan aktivitas di komputer.
- **Waktu dicatat dalam UTC.** Semua waktu adalah FILETIME dalam UTC.
- **Periksa nama cache.** `NameMatchesURL` bernilai `false` jika nama tidak cocok dan kosong jika URL tidak dapat diverifikasi. Perbedaan nama saja tidak menjelaskan asal berkas. Periksa `Problems`.

## Mengurai dengan Juntei { #parse-with-juntei }

```text
Usage: juntei parse-file cryptnet-url-cache <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find CryptnetUrlCache folders
  -f, --file <FILE>      Parse one MetaData file (and its Content file)

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json, or jsonl
  -C, --clobber             Overwrite an existing output
```

```bash
juntei parse-file cryptnet-url-cache -d evidence/ -o cryptnet-url-cache.csv
juntei parse-file cryptnet-url-cache -d evidence/ -t jsonl | jq 'select(.ContentKind == "PE")'
juntei parse-file cryptnet-url-cache -f CryptnetUrlCache/MetaData/42144B09D3FB4C625C8B9515846C4CD0
```

CSV adalah format berkas bawaan. Dengan `-t csv`, `-t json`, atau `-t jsonl` tanpa `-o`, catatan ditulis ke
stdout. Tanpa kedua opsi tersebut, hanya ringkasan yang ditampilkan: jumlah cache dan entri per akun, jenis
objek dan jenis konten, unduhan yang bukan data sertifikat, serta entri yang berkas Content-nya hilang. Tambahkan
`-C` untuk menimpa keluaran yang sudah ada. Keluaran tidak pernah ditulis menimpa salah satu berkas masukan,
bahkan dengan `-C`.

Juntei menulis satu catatan per entri, cache demi cache sesuai urutan path, lalu menurut nama berkas. Dengan
`-f`, berkas Content dibaca dari folder `Content` di samping folder MetaData. Kerusakan tidak menghentikan
proses: berkas MetaData yang terlalu pendek untuk header-nya, URL atau ETag yang melewati akhir berkas, atau
header dengan tata letak lain tetap mempertahankan apa pun yang dapat dibaca, dan `Problems` menyebutkan apa
yang salah.

## Field keluaran { #output-fields }

| Field | Interpretasi |
|---|---|
| `LastSyncTime` | Kapan Windows terakhir kali mengunduh URL atau memeriksa salinan di cache-nya (UTC, RFC 3339). Kosong untuk berkas Content tanpa berkas MetaData-nya. |
| `URL` | URL sebagaimana diminta, beserta query string-nya. |
| `Host` | Nama host atau alamat dari URL. |
| `Profile` | Akun pemilik cache: folder di bawah `Users` atau `ServiceProfiles`, `SYSTEM`, atau `SYSTEM (SysWOW64)`. Kosong bila path tidak menunjukkannya. |
| `Package` | Paket app container, untuk cache di bawah `Packages\<package>\AC`. |
| `ObjectType` | `None` (tidak ada informasi prapengambilan, sehingga nilai ini saja tidak membuktikan penggunaan `certutil -urlcache`), `Blob`, `CRL`, `OCSP`, `AutoRootCab`, `DisallowedCertCab`, atau `PinRulesCab` (daftar kepercayaan Windows Update), atau `Unknown (n)`. |
| `ContentKind` | Apa yang ditunjukkan byte pertama berkas Content: `PE`, `ELF`, `CAB`, `ZIP`, `7z`, `RAR`, `GZIP`, `OLE`, `PDF`, `PEM`, `ASN.1` (satu struktur DER seukuran berkas), `Text`, `Data`, atau `Empty`. Kosong bila tidak ada berkas Content. |
| `ContentSize` | Ukuran yang tercatat di MetaData. Jika tidak tersedia, Juntei memakai ukuran berkas Content yang dapat dibaca. |
| `MD5`, `SHA1`, `SHA256` | Hash berkas Content. |
| `ETag` | ETag server sebagaimana dikirim, beserta tanda kutipnya. |
| `LastModified` | Header `Last-Modified` dari server (UTC). |
| `MaxAge` | `Cache-Control: max-age` dari server, dalam detik. |
| `ResponseType` | `HTTP`, atau `None` bila tidak ada detail respons HTTP yang disimpan. |
| `ResponseFlags` | `Validated` bila salinan di cache telah diperiksa terhadap server, serta flag lain dalam heksadesimal. |
| `ThisUpdate`, `NextUpdate` | Waktu this-update dan next-update dari CRL, respons OCSP, atau daftar kepercayaan (UTC). |
| `PublishTime` | Perkiraan waktu terbit pembaruan berikutnya jika tersedia (UTC). |
| `PreFetchStatus` | Pembaruan latar belakang Windows untuk CRL, respons OCSP, atau daftar kepercayaan: `Pending`, `OCSP offline` (error 4304), `Unchanged` (error 4350), `Invalid content` (error 13), atau `Error n`. |
| `ExpireTime` | Waktu kedaluwarsa objek (UTC). Penghapusan bergantung pada kebijakan cache. |
| `FlushExemptSeconds` | `Default` (nilai registry `CryptnetDefaultFlushExemptSeconds`, 28 hari kecuali diubah), `Disabled` (tidak pernah dihapus), atau jumlah detik. |
| `ProxyID` | Bagian dari hash MD5 yang dihitung Windows dari header `Via`, ETag, dan `Last-Modified` pada respons, dalam heksadesimal. Kosong bila nol. |
| `NameMatchesURL` | Apakah nama berkas (setelah `<hash>_`, jika ada) adalah MD5 dari URL. |
| `SourceFile` | Berkas MetaData, relatif terhadap direktori masukan. |
| `ContentFile` | Berkas Content, relatif terhadap direktori masukan. |
| `Problems` | Berkas yang hilang atau rusak, ukuran atau nama yang tidak cocok, atau teks yang bukan UTF-16 yang valid. Jangan disembunyikan. |

JSON dan JSONL mempertahankan field yang sama: `ContentSize` dan `MaxAge` adalah angka, `NameMatchesURL`
adalah Boolean, `Problems` adalah daftar, dan nilai kosong menjadi `null`.

## Perilaku timeline { #timeline-behavior }

`auto-parse` menyimpan catatan sebagai `NetworkActivity/CryptnetUrlCache.csv` (atau `.json`/`.jsonl`)
dan menambahkannya ke timeline gabungan `-j`. `super-timeline` membuat satu peristiwa per entri pada
`LastSyncTime`-nya, `CryptnetUrlCache download or revalidation`, dengan URL sebagai path dan akun pemilik
cache sebagai pengguna. Waktu dari server tetap berada di detail.

## Strategi investigasi { #investigation-strategy }

1. Baca daftar unduhan yang bukan data sertifikat dalam ringkasan: executable, skrip, arsip, dan dokumen yang
   diambil melalui URL.
2. Periksa entri dari alamat IP atau host yang tidak dikenal, termasuk entri milik SYSTEM dan akun layanan. Jika `ObjectType` bernilai `None`, cocokkan isi berkas dengan log proses untuk mengenali programnya.
3. Cari hash-nya di threat intelligence dan di disk: salinan yang disimpan mungkin telah diubah namanya atau
   dihapus, sementara cache masih menyimpannya.
4. Bandingkan waktu sinkronisasi terakhir dengan peristiwa pembuatan proses (Security 4688 atau Sysmon 1)
   untuk `certutil.exe` dan dengan Prefetch, lalu periksa entri yang berkas Content-nya hilang.

## Versi yang diuji { #tested-versions }

Tidak ada koleksi publik yang memuat berkas CryptnetUrlCache, sehingga pengujian menggunakan cache sintetis
yang ditulis dengan tata letak yang digunakan Windows: cache pengguna, app container, SYSTEM, dan NetworkService,
unduhan bergaya `certutil`, CRL, respons OCSP, CAB daftar kepercayaan, entri tanpa berkas Content-nya, berkas
Content tanpa berkas MetaData-nya, dan berkas MetaData yang rusak. CryptnetURLCacheParser karya AbdulRhman
Alfaifi membaca URL, waktu, ukuran, ETag, dan MD5 yang sama dari berkas-berkas tersebut. Tata letaknya juga
telah diperiksa terhadap cache nyata yang tidak bersifat publik.

## Detail lebih lanjut { #further-details }

- [Jaringan](networks.md): profil dan antarmuka jaringan
- [Prefetch](prefetch.md): kapan `certutil.exe` dijalankan
- [Microsoft: CRYPTNET_URL_CACHE_PRE_FETCH_INFO](https://learn.microsoft.com/en-us/windows/win32/api/wincrypt/ns-wincrypt-cryptnet_url_cache_pre_fetch_info)
- [Microsoft: CRYPTNET_URL_CACHE_FLUSH_INFO](https://learn.microsoft.com/en-us/windows/win32/api/wincrypt/ns-wincrypt-cryptnet_url_cache_flush_info)
- [Microsoft: CRYPTNET_URL_CACHE_RESPONSE_INFO](https://learn.microsoft.com/en-us/windows/win32/api/wincrypt/ns-wincrypt-cryptnet_url_cache_response_info)
- [Microsoft: certutil](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/certutil)
- [CryptnetURLCacheParser](https://github.com/AbdulRhmanAlfaifi/CryptnetURLCacheParser)
