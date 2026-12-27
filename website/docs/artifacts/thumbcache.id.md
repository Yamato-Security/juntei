# Cache Thumbnail { #thumbnail-cache }

## Apa yang dicatat cache thumbnail { #what-the-thumbnail-cache-records }

Explorer menyimpan thumbnail yang ditampilkannya untuk gambar, video, dokumen, folder, dan berkas lain di
sebuah cache di profil setiap pengguna, agar tidak perlu membuatnya lagi. Dialog Open dan Save As serta
program lain yang meminta thumbnail dari shell menggunakan cache yang sama. Setiap thumbnail disimpan sebagai
gambar yang dibuat Windows (BMP, JPEG, atau PNG) di bawah sebuah ID cache 64-bit. Windows Search menyimpan
ID yang sama untuk setiap berkas yang diindeksnya (`System.ThumbnailCacheId`), sehingga sebuah thumbnail dapat
dikaitkan dengan path berkasnya.

Sebuah thumbnail tetap berada di cache setelah berkasnya dihapus atau dipindahkan, atau setelah drive yang
memuatnya dilepas, sampai cache dikosongkan (misalnya dengan opsi *Thumbnails* di Disk Cleanup) atau Windows
membangunnya ulang. Thumbnail itu menunjukkan rupa berkas pada saat thumbnail dibuat.

| Windows | Versi format | Berkas cache |
|---|---|---|
| Windows Vista | 20 | `thumbcache_32.db`, `_96`, `_256`, `_1024`, `_sr` |
| Windows 7 | 21 | Sama dengan Windows Vista |
| Windows 8 | 30 | `thumbcache_16.db`, `_32`, `_48`, `_96`, `_256`, `_1024`, `_sr`, `_wide`, `_exif` |
| Windows 8.1 | 31 | Berkas Windows 8, ditambah `_1600` dan `_wide_alternate` |
| Windows 10 dan 11 | 32 | `thumbcache_16.db`, `_32`, `_48`, `_96`, `_256`, `_768`, `_1280`, `_1920`, `_2560`, `_sr`, `_wide`, `_exif`, `_wide_alternate`, `_custom_stream` |

Angka pada nama berkas adalah ukuran terbesar thumbnail di dalam berkas itu: sisi terpanjang thumbnail paling
besar sebanyak jumlah piksel tersebut. Microsoft tidak mendokumentasikan isi `sr`, `wide`, `exif`,
`wide_alternate`, dan `custom_stream`. Setiap versi juga memiliki `thumbcache_idx.db`, sebuah indeks yang
mencatat, untuk setiap ID cache, offset entrinya di setiap berkas cache. Indeks Windows Vista juga menyimpan
waktu modifikasi terakhir berkas yang menjadi sumber setiap thumbnail. Berkas `iconcache_*.db` di folder yang
sama berisi ikon, bukan thumbnail, dan Juntei tidak membacanya.

<span class="evidence-strength">Kesimpulan terbaik:</span> sebuah program yang berjalan sebagai pengguna
tersebut, biasanya Explorer, meminta thumbnail dari sebuah berkas atau folder yang memiliki konten ini pada
saat itu. Cache tidak mencatat kapan hal itu terjadi, dan untuk sebagian besar entri juga tidak mencatat di
mana berkas itu berada: indeks Windows Search dapat memberikan path-nya.

## Lokasi dan pengumpulan { #locations-and-collection }

```text
%LOCALAPPDATA%\Microsoft\Windows\Explorer\thumbcache_*.db       the cache files
%LOCALAPPDATA%\Microsoft\Windows\Explorer\thumbcache_idx.db     the index
```

Kumpulkan seluruh folder `Explorer` dari setiap profil, juga dari volume shadow copy: salinan yang lebih lama
dapat menyimpan thumbnail yang sudah tidak ada di berkas saat ini. Kumpulkan juga indeks Windows Search
(`Windows.edb`, atau `Windows.db` di Windows 11 22H2 dan yang lebih baru) untuk mengaitkan thumbnail dengan
path. Explorer menulis ke berkas-berkas ini selama pengguna sedang sign-in.

## Peringatan bagi analis { #analyst-cautions }

- Cache tidak memiliki waktu. Hanya indeks Windows Vista yang memilikinya, yaitu waktu modifikasi terakhir
  berkas sumber (`FileModified`), yang bukan waktu thumbnail dibuat maupun waktu thumbnail ditampilkan. Record
  `$MFT` dan Jurnal USN milik berkas cache menunjukkan kapan berkas itu berubah.
- ID cache mengidentifikasi sebuah berkas, bukan sebuah gambar: Windows memberikan ID yang sama untuk semua
  thumbnail sebuah berkas, satu di setiap ukuran. ID ini bukan hash gambar. Windows Search menyimpannya untuk
  berkas yang diindeks, sehingga thumbnail dari berkas yang tidak pernah diindeks tidak dapat dikaitkan dengan
  path dengan cara ini.
- `Identifier` biasanya berisi ID cache dalam heksadesimal huruf kecil tanpa nol di depan. Untuk sebagian item,
  Windows menulis hal lain: sebuah drive (`C:\`), pengenal kelas sebuah folder shell
  (`::{645FF040-5081-101B-9F08-00AA002F954E}` adalah Recycle Bin), atau label volume, nomor serinya, dan nomor
  referensi berkas NTFS milik berkas tersebut dalam heksadesimal, dipisahkan dengan `?`
  (`?180b1e67?1000000006353` adalah entri MFT 0x6353 dengan sequence number 1 pada volume tanpa label yang
  nomor serinya 180B-1E67). Yogesh Khatri menemukan bahwa Windows 8 dan yang lebih baru juga dapat menulis
  nama berkas atau path UNC untuk berkas di drive removable dan share jaringan, serta untuk sebagian berkas
  yang dihapus. Pengenal-pengenal ini tetap menjadi petunjuk bahkan ketika Windows Search tidak memiliki apa-apa.
- `HeaderChecksum` dan `DataChecksum` adalah checksum CRC-64 yang ditulis Windows. `invalid` berarti entri
  rusak atau diubah setelah Windows menulisnya. Untuk data yang lebih panjang dari 1.024 byte, checksum Windows
  hanya mencakup 1.024 byte pertama dan 4 byte dari setiap 400 byte sesudahnya, sehingga `valid` tidak
  membuktikan bahwa setiap byte tidak berubah. `SHA256` mencakup seluruh gambar.
- `Width` dan `Height` berasal dari gambar itu sendiri; mulai Windows 8, `StoredWidth` dan `StoredHeight`
  adalah ukuran yang dinyatakan header entri. Nilai-nilai ini sama di setiap cache tulisan Windows yang diuji.
- `InIndex` bernilai `false` bila indeks tidak menunjuk ke entri tersebut: misalnya salinan thumbnail yang
  lebih lama yang tertinggal di berkas, atau indeks yang disalin pada waktu yang berbeda dari berkas cache.
  Baris tanpa `Cache` adalah entri indeks yang entri cache-nya tidak dibaca: berkas cache tidak dikumpulkan,
  atau sudah tidak memuat thumbnail tersebut.
- Entri hasil carving (`Carved` bernilai `true`) ditemukan di ruang kosong berkas cache atau setelah kerusakan:
  thumbnail yang sudah tidak dipakai Windows. Tidak satu pun cache tulisan Windows yang diuji memiliki entri
  seperti itu.
- Windows 8.1 dan yang lebih baru menulis nilai `IndexFlags` yang sering kali memuat ukuran gambar sumber
  (`0x0000000000384258` untuk gambar 900 × 600), tetapi tidak dapat diandalkan. Juntei menampilkannya
  sebagaimana tertulis.

## Mengurai dengan Juntei { #parse-with-juntei }

```text
Usage: juntei parse-file thumbcache <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find thumbcache_*.db files
  -f, --file <FILE>      Parse one cache file (with the thumbcache_idx.db beside it) or an index

Output:
  -o, --output <FILE>       Save one record per entry
  -t, --output-type <TYPE>  csv, json, or jsonl
  -x, --extract <DIR>       Save each cached image, a folder per cache file
  -C, --clobber             Overwrite existing output and images
```

```bash
juntei parse-file thumbcache -d evidence/ -o thumbcache.csv --extract thumbnails/
juntei parse-file thumbcache -f Explorer/thumbcache_256.db -t jsonl
juntei parse-file thumbcache -d evidence/ -t jsonl | jq 'select((.Identifier // "") | test("[?:]"))'
```

CSV adalah format berkas bawaan. Dengan `-t csv`, `-t json`, atau `-t jsonl` tanpa `-o`, catatan ditulis ke
stdout. Tanpa kedua opsi tersebut, hanya ringkasan yang ditampilkan: berkas cache dan indeks yang dibaca,
entri yang memiliki data gambar dan entri hasil carving, entri indeks tanpa entri cache, entri dengan checksum
yang tidak cocok, dan entri per pengguna. Keluaran tidak pernah ditulis menimpa salah satu berkas masukan,
bahkan dengan `-C`.

Dengan `-d`, Juntei membaca berkas bernama `thumbcache_*.db`, folder demi folder, dan mencocokkan berkas cache
di setiap folder dengan `thumbcache_idx.db` milik folder itu. Berkas yang bernama seperti cache thumbnail
tetapi bukan cache thumbnail dihitung dalam ringkasan dan dilewati. Dengan `-f`, Juntei membaca berkas tersebut
apa pun namanya, dan berkas cache dibaca bersama `thumbcache_idx.db` di sampingnya, jika ada.

Kerusakan tidak menghentikan proses. Juntei mengikuti entri mulai dari entri pertama; di tempat sebuah entri
tidak dapat diikuti, Juntei mencari entri yang checksum header-nya cocok di sisa berkas, dan mencari di ruang
kosong dengan cara yang sama. Entri yang terpotong, mengklaim lebih banyak byte daripada yang dimiliki berkas,
atau memiliki pengenal atau gambar yang melewati akhir entri tetap menyimpan apa yang dapat dibaca, dan
`Problems` menyebutkan apa yang salah. Berkas cache yang lebih besar dari 4 GiB, indeks yang lebih besar dari
64 MiB, dan cache pra-rilis Windows 8 (versi 26 dan 28) tidak dibaca.

### Gambar { #images }

`--extract` membuat satu folder untuk setiap berkas cache yang memiliki data gambar, `<DIR>/<user>/<cache file>/`,
atau `<DIR>/<cache file>/` bila path tidak menyebutkan pengguna. Jika dua berkas cache akan memakai folder yang
sama, misalnya sebuah berkas cache dan salinannya dari volume shadow copy, folder kedua diberi nomor
(`thumbcache_256.db_2`). Setiap gambar disimpan sebagaimana Windows menyimpannya, dinamai menurut berkas cache
dan `EntryIndex`-nya: `thumbcache_256.db_0007.jpg`, dengan `.bmp`, `.jpg`, atau `.png` sesuai tipenya, atau
`.bin` bila datanya bukan gambar yang dikenali Juntei. Entri tanpa data tidak menyimpan apa pun. Gambar yang
sudah ada tidak diganti tanpa `-C`, dan `Problems` milik entrinya mencatat hal itu. Berkas cache itu sendiri
tidak pernah diganti, bahkan dengan `-C`.

## Field keluaran { #output-fields }

| Field | Arti |
|---|---|
| `SourceFile` | Berkas cache, atau `thumbcache_idx.db` untuk entri indeks tanpa entri cache, relatif terhadap direktori masukan (namanya bila memakai `-f`). |
| `User` | Pengguna yang folder profilnya berisi berkas tersebut, berdasarkan path-nya. |
| `Cache` | Cache tempat entri berada, dari header berkasnya: `16` hingga `2560`, `sr`, `wide`, `exif`, `wide_alternate`, atau `custom_stream` (`type 14` untuk tipe yang tidak dinamai oleh versi tersebut). Kosong untuk entri indeks. |
| `EntryIndex` | Nomor entri di dalam berkas, dihitung dari 0 sesuai urutan berkas, seperti pada nama gambarnya. |
| `CacheID` | ID cache, 16 digit heksadesimal. Lihat [Mengaitkan thumbnail dengan berkasnya](#link-a-thumbnail-to-its-file). |
| `Identifier` | String pengenal entri. Lihat peringatan di atas. |
| `ImageType` | `BMP`, `JPEG`, atau `PNG`, berdasarkan signature data, atau `unknown`. Kosong bila entri tidak memiliki data. |
| `Width`, `Height` | Ukuran gambar dalam piksel, dari header-nya. |
| `DataSize` | Ukuran data gambar dalam byte, menurut header entri. 0 untuk entri tanpa thumbnail. |
| `SHA256` | SHA-256 dari data gambar. |
| `ImageFile` | Dengan `--extract`: gambar yang disimpan. |
| `FileModified` | Windows Vista: waktu modifikasi terakhir berkas sumber thumbnail, dari indeks (UTC). |
| `InIndex` | `true` bila indeks menunjuk ke entri ini, `false` bila tidak, dan kosong bila tidak ada indeks dengan versi yang sama yang dibaca di samping berkas cache. |
| `IndexCaches` | Cache yang disebutkan indeks untuk ID cache tersebut, digabungkan dengan `; `. |
| `IndexFlags` | Flag entri indeks milik ID cache tersebut, dalam heksadesimal sebagaimana tertulis. |
| `HeaderChecksum`, `DataChecksum` | `valid` atau `invalid`: apakah checksum CRC-64 milik entri cocok. `DataChecksum` kosong bila data tidak dapat dibaca. |
| `Extension` | Windows Vista: ekstensi berkas yang disimpan entri. |
| `StoredWidth`, `StoredHeight` | Windows 8 dan yang lebih baru: ukuran thumbnail di header entri. |
| `FormatVersion`, `WrittenBy` | Versi format dan versi Windows yang menulisnya: `Windows Vista`, `Windows 7`, `Windows 8`, `Windows 8.1`, atau `Windows 10 or 11`. |
| `Offset` | Posisi awal entri di dalam berkas cache, atau posisi entri indeks di dalam indeks. |
| `Carved` | `true` untuk entri yang ditemukan di ruang kosong atau setelah kerusakan. |
| `Problems` | Kerusakan: entri yang terpotong, pengenal atau gambar yang melewati batas entrinya, ukuran yang tidak mungkin dimiliki entri, gambar yang tidak dapat disimpan, entri indeks yang menunjuk ke offset tempat berkas cache tidak memiliki entri dengan ID cache-nya. Jangan disembunyikan. |

JSON dan JSONL memiliki field yang sama, dengan angka dan boolean yang bertipe, `null` untuk nilai yang tidak
dimiliki entri, serta `IndexCaches` dan `Problems` sebagai daftar. Kerusakan di luar entri mana pun, seperti
data setelah entri terakhir atau indeks yang header-nya menghitung lebih banyak entri daripada yang dimuatnya,
dilaporkan dalam pesan eksekusi.

## Mengaitkan thumbnail dengan berkasnya { #link-a-thumbnail-to-its-file }

Indeks Windows Search menyimpan `System_ThumbnailCacheId` di antara properti setiap item: di `OtherProperties`
pada keluaran CSV, dan di `Properties` pada JSON dan JSONL. Baik `parse-ese windows-search` (`Windows.edb`)
maupun `parse-sqlite windows-search` (`Windows.db` milik Windows 11 22H2 dan yang lebih baru) menampilkannya
sebagai angka desimal; bila ditulis dalam heksadesimal dengan 16 digit, angka itu adalah `CacheID`. Skrip
berikut mencetak path setiap item terindeks yang memiliki thumbnail, beserta cache yang memuatnya:

```bash
juntei parse-file thumbcache -d evidence/ -t jsonl > thumbcache.jsonl
juntei parse-ese windows-search -d evidence/ -t jsonl > search.jsonl
python3 link-thumbnails.py thumbcache.jsonl search.jsonl
```

```python
import json, sys

thumbs = {}
for line in open(sys.argv[1], encoding="utf-8"):
    row = json.loads(line)
    thumbs.setdefault(row["CacheID"], []).append(row)

for line in open(sys.argv[2], encoding="utf-8"):
    item = json.loads(line)
    for prop in item.get("Properties") or []:
        if prop["Name"] == "System_ThumbnailCacheId" and isinstance(prop["Value"], int):
            cache_id = f"{prop['Value']:016X}"
            for row in thumbs.get(cache_id, []):
                print(item["ItemPath"], cache_id, row["Cache"], row["SourceFile"], sep="\t")
```

Thumbnail yang ID cache-nya tidak ada di indeks masih dapat dicocokkan dengan salinan indeks yang lebih lama
dari volume shadow copy, melalui `Identifier`-nya, atau dengan memeriksa gambarnya secara visual.

## Perilaku timeline { #timeline-behavior }

`auto-parse` menyimpan entri sebagai `FileExistence/Thumbcache.csv` (atau `.json`/`.jsonl`) dan menambahkannya
ke timeline gabungan `-j`. Gambarnya tidak disimpan: jalankan `parse-file thumbcache --extract` pada folder
yang dikumpulkan untuk mendapatkannya. Dari image disk, berkas cache dan indeks disalin. Dengan `-Z`, waktu
`FileModified` Windows Vista ditampilkan pada offset yang dipilih.

`super-timeline` membuat satu peristiwa dari setiap waktu `FileModified` Windows Vista, `Thumbnail source file
last modified (Windows Vista thumbnail index)`, beserta ID cache, cache, dan detail gambarnya. Setiap cache yang
memuat thumbnail tersebut menghasilkan satu baris, sehingga juga satu peristiwa dengan waktu yang sama. Cache
Windows 7 dan yang lebih baru tidak memiliki waktu, sehingga `super-timeline` tidak membuat peristiwa darinya.

## Strategi investigasi { #investigation-strategy }

1. Simpan gambar dengan `--extract` dan periksa satu per satu: gambar, dokumen, pratinjau folder, dan frame
   video dapat menampilkan konten yang sejak itu telah dihapus.
2. Kaitkan ID cache dengan path melalui indeks Windows Search, seperti di atas. Periksa `Identifier` milik
   entri yang tidak terkait: drive, volume, media removable, dan path jaringan menunjuk ke berkas di luar
   disk komputer itu sendiri.
3. Bandingkan nilai `SHA256` antar-pengguna, antar-komputer, dan dengan gambar yang ditemukan di tempat lain:
   thumbnail yang identik di dua profil menunjukkan bahwa kedua pengguna melihat gambar yang sama.
4. Gunakan waktu `$MFT` dan record Jurnal USN milik berkas cache, serta salinannya di volume shadow copy,
   untuk mempersempit kapan thumbnail ditulis.

## Versi yang diuji { #tested-versions }

Pengujian menggunakan cache Windows 11 publik milik DFIR Artifact Museum beserta database Windows Search dari
komputer yang sama (7 kaitan berdasarkan ID cache), cache yang ditulis Windows 11 versi 26H2 (build 26300) di
sebuah VM lab untuk gambar yang dibuat khusus untuk pengujian, yang ID cache-nya dilaporkan Windows melalui
API thumbnail-nya dan properti Windows Search, serta cache sintetis dari setiap versi format beserta berkas
yang rusak. Cache uji Windows Vista, 7, 8.1, 10, dan 11 milik dissect.thumbcache dari fox-it, cache Windows 7
dari spesimen Greendale, dan cache Windows 10 milik museum juga dibaca dan dibandingkan, tetapi tidak termasuk
dalam pengujian. Tidak tersedia cache yang ditulis Windows 8 (versi 30): versi tersebut mengikuti tata letak
yang dipublikasikan. Lihat [Validasi parser](../resources/validation.md#thumbnail-caches).

## Detail lebih lanjut { #further-details }

- [Indeks Windows Search](windows-search.md): path berkas pemilik thumbnail
- [Keranjang Sampah (Recycle Bin)](recycle-bin.md), [$MFT](mft.md), dan [Jurnal USN](usn-journal.md): apakah
  berkas-berkas tersebut masih ada
- [libwtcdb: format database cache thumbnail Windows Explorer](https://github.com/libyal/libwtcdb/blob/main/documentation/Windows%20Explorer%20Thumbnail%20Cache%20database%20format.asciidoc)
- [Thumbcache Viewer](https://github.com/thumbcacheviewer/thumbcacheviewer)
- [dissect.thumbcache](https://github.com/fox-it/dissect.thumbcache)
- [Velociraptor artifact exchange: Windows.Forensics.ThumbCache](https://github.com/Velocidex/velociraptor-docs/blob/master/content/exchange/artifacts/ThumbCache.yaml)
