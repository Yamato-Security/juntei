# Tab Notepad { #notepad-tabs }

## Apa yang dicatat berkas { #what-the-files-record }

Notepad Windows 11, aplikasi Microsoft Store, terbuka dengan tab yang dimilikinya saat terakhir kali ditutup,
termasuk teks yang belum disimpan. Notepad menyimpan sesi tersebut di dua folder di dalam folder paketnya:

- **`TabState`**: satu berkas `<GUID>.bin` per tab. Tab yang dibuka dari sebuah berkas memuat path berkas itu, ukuran
  dan waktu tulis terakhirnya saat Notepad membaca atau menyimpannya, encoding-nya, dan akhir barisnya. Setiap tab
  memuat seleksi, pengaturan (word wrap, urutan baca kanan ke kiri, karakter kontrol Unicode, dan, pada versi yang
  mendukung Markdown, format) serta teksnya. Selama Notepad berjalan, setiap perubahan ditambahkan setelah teks
  sebagai potongan edit: posisi awalnya, jumlah karakter yang dihapus, dan karakter yang diketik atau ditempel. Saat
  Notepad ditutup, Notepad menulis teks yang sudah diubah menimpa teks lama dan membuang potongan-potongan itu. Di
  samping berkas tab, Notepad dapat menyimpan dua berkas status kecil (`<GUID>.0.bin` dan `<GUID>.1.bin`) yang berisi
  seleksi dan pengaturan yang lebih baru untuk tab tersebut.
- **`WindowState`**: dua salinan per jendela, `<GUID>.0.bin` dan `<GUID>.1.bin`. Masing-masing mencantumkan tab
  jendela itu secara berurutan menurut ID-nya, tab yang aktif, serta posisi dan ukuran jendela. Notepad menulis kedua
  salinan secara bergantian, sehingga salinan yang lebih lama tertinggal satu perubahan dan masih dapat mencantumkan
  tab yang baru saja ditutup.

Notepad tidak menyimpan teks yang belum disimpan di tempat lain: catatan yang diketik di tab tanpa judul, atau
perubahan pada berkas yang tidak pernah disimpan, hanya ada di berkas-berkas ini. Setiap bagian berkas diakhiri
dengan checksum CRC32.

<span class="evidence-strength">Kesimpulan terbaik:</span> saat Notepad terakhir kali menulis sesinya, Notepad milik
pengguna ini membuka tab-tab ini dengan teks ini, dan berkas-berkas ini terbuka di dalamnya. Berkas-berkas tersebut
tidak menunjukkan kapan sebuah tab dibuka atau kapan teksnya diketik.

## Lokasi dan pengumpulan { #location-and-collection }

```text
C:\Users\<user>\AppData\Local\Packages\Microsoft.WindowsNotepad_8wekyb3d8bbwe\LocalState\TabState\
C:\Users\<user>\AppData\Local\Packages\Microsoft.WindowsNotepad_8wekyb3d8bbwe\LocalState\WindowState\
```

Kumpulkan kedua folder untuk setiap profil. Masukan direktori dan `auto-parse` membaca setiap berkas yang dinamai
dengan GUID (`<GUID>.bin`, `<GUID>.0.bin`, dan `<GUID>.1.bin`) di folder bernama `TabState` atau `WindowState`, dan
membaca kedua folder di bawah folder `LocalState` yang sama secara bersamaan. Penggunanya adalah folder profil tempat
folder paket berada.

Saat sebuah tab ditutup, Notepad menghapus berkas-berkasnya, setelah menanyakan apakah teks yang belum disimpan perlu
disimpan. Berkas tab yang sudah ditutup dapat tetap ada sebagai berkas terhapus di `$MFT`, Jurnal USN, atau ruang yang
tidak teralokasi, dan salinan WindowState yang lebih lama masih dapat menyebut tab tersebut. Pengaturan Notepad ada di
`Settings\settings.dat` milik paket, yang tidak dibaca oleh perintah ini. Notepad klasik di Windows 10 dan versi
sebelumnya tidak menyimpan sesi, dan editor lain seperti Notepad++ menyimpan sesinya di tempat lain.

## Peringatan bagi analis { #analyst-cautions }

- **Hanya sesi terakhir.** Teks yang sudah disimpan, dibuang, atau ditutup sudah hilang dari berkas-berkas ini,
  begitu juga edit yang ditulis Notepad ke dalam teks saat terakhir kali ditutup. Dalam pengujian, potongan edit hanya
  ada di berkas selama Notepad berjalan, sehingga berkas yang dikumpulkan dari komputer yang sedang menyala dapat
  memuatnya. Juntei menerapkan ulang potongan-potongan itu, sehingga `Text` adalah apa yang ditampilkan tab.
- **Tab berkas tersimpan yang tidak diubah tidak memuat teks.** Versi Notepad terbaru tidak menyimpan teks, ukuran,
  atau waktu untuk tab seperti itu: teksnya ada di berkas. Versi tahun 2024
  menyimpan teksnya dan juga SHA-256 berkas tersebut. Untuk tab dengan perubahan yang belum disimpan, `Text` memuat
  perubahan tersebut, dan berkas di disk bisa berbeda.
- **`FileModified` adalah waktu berkas, bukan waktu pengguna.** Nilai ini adalah waktu tulis terakhir berkas saat
  Notepad membacanya atau terakhir menyimpannya, hingga ketelitian 100 nanodetik, yang disimpan Notepad untuk
  mengetahui kapan berkas berubah di disk. Versi terbaru hanya menyimpannya selama tab memiliki perubahan yang belum
  disimpan. Jika waktu tulis terakhir berkas di `$MFT` berbeda, berkas itu berubah setelah Notepad membacanya.
- **Teks yang dihapus adalah hasil rekonstruksi.** `DeletedText` mencantumkan karakter yang dihapus oleh potongan edit
  secara berurutan: serangkaian penekanan Backspace atau Delete menjadi satu entri, dan teks yang dipilih lalu ditimpa
  dengan ketikan menjadi entri lain. Daftar ini memuat setiap salah ketik dan hanya mencakup edit sejak Notepad
  terakhir kali ditutup. Tab Markdown tidak memiliki potongan edit: Notepad menulis ulang seluruh teksnya.
- **Pemisah baris dan posisi.** Notepad menyimpan pemisah baris sebagai CR di dalam tab; Juntei menampilkannya sebagai
  LF. Akhir baris milik berkas itu sendiri ada di `LineEndings`. Seleksi dihitung dalam unit kode UTF-16, dengan satu
  pemisah baris dihitung sebagai satu unit. Dalam pengujian, `LineEndings` bernilai CRLF untuk berkas yang pemisah
  barisnya hanya CR.
- **Jendela bisa tertinggal satu perubahan.** Salinan WindowState yang berlaku adalah salinan lebih baru yang utuh dan
  lolos pemeriksaan CRC32. Tab yang tidak dicantumkan oleh jendela mana pun tidak memiliki posisi; periksa apakah semua
  berkas WindowState sudah dikumpulkan.
- **Kerusakan tetap mempertahankan apa yang dapat dibaca.** Berkas tab yang terpotong atau gagal dalam pemeriksaan
  CRC32 tetap mempertahankan nilai yang dibaca sebelum kerusakan, dan `Problems` menyebutkan apa yang salah. Potongan
  edit yang rusak diterapkan sebagaimana terbaca. Periksa teks seperti itu terhadap sumber lain.
- **Pengguna ditentukan dari folder.** Salinan di luar folder paket sebuah profil tidak memiliki pengguna.

## Mengurai dengan Juntei { #parse-with-juntei }

```text
Usage: juntei parse-file notepad-tabs <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find Notepad's TabState and WindowState folders
  -f, --file <FILE>      Parse one tab or WindowState file and the files of the same tab or window

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json or jsonl
  -C, --clobber             Overwrite an existing output
```

```bash
juntei parse-file notepad-tabs -d evidence/ -o notepad-tabs.csv
juntei parse-file notepad-tabs -d evidence/ -t jsonl | jq 'select(.TabStatus == "Unsaved" or .TabStatus == "Modified")'
juntei parse-file notepad-tabs -f LocalState/TabState/a5fe7595-b7c3-4a7a-9c86-a14c41a5812d.bin -t json
```

CSV adalah format berkas bawaan. Dengan `-t csv`, `-t json`, atau `-t jsonl` tanpa `-o`, catatan ditulis ke stdout.
Tanpa kedua opsi tersebut, hanya ringkasan yang ditampilkan: folder Notepad per pengguna, tab menurut jenis dan
status, berkas WindowState, serta setiap tab yang memiliki teks belum disimpan, beserta awal teksnya dan jumlah edit
yang belum disimpan. Tambahkan `-C` untuk menimpa keluaran yang sudah ada. Keluaran tidak pernah ditulis menimpa salah
satu berkas masukan, bahkan dengan `-C`.

Dengan `-f`, Juntei juga membaca berkas-berkas milik tab yang sama (atau salinan lain dari jendela yang sama) di folder
yang sama, sehingga berkas tab ikut membawa berkas statusnya dan berkas status ikut membawa berkas tabnya. Berkas
dengan nama lain, seperti salinan hasil ekspor, dikenali dari isinya. Berkas yang lebih besar dari 128 MiB tidak
dibaca. Kerusakan tidak menghentikan proses: berkas yang bukan milik Notepad, atau yang kosong, dicantumkan sebagai
tidak terbaca, dan semua yang lain tetap mempertahankan apa yang dapat dibaca.

## Field keluaran { #output-fields }

Setiap berkas tab (atau berkas status tanpa berkas tab) menjadi satu baris `Tab`, dan setiap salinan WindowState
menjadi satu baris `Window`. Baris Tab mengikuti urutan tab di jendelanya; baris Window menyusul setelahnya, dengan
salinan yang berlaku lebih dulu.

| Field | Interpretasi |
|---|---|
| `RecordType` | `Tab` atau `Window`. |
| `User`, `UserSource` | Profil tempat folder-folder itu berada, dan `ProfilePath`. Kosong untuk salinan di luar profil. |
| `TabID` | GUID tab, diambil dari nama berkasnya. |
| `TabType` | `File` (dibuka dari atau disimpan ke sebuah berkas) atau `Untitled`. Kosong untuk berkas status tanpa berkas tab. |
| `TabStatus` | `Saved` (tab berkas tanpa perubahan yang belum disimpan), `Modified` (tab berkas dengan perubahan yang belum disimpan), `Unsaved` (tab tanpa judul yang berisi teks), atau `Empty` (tab tanpa judul tanpa teks). Kosong bila berkas terpotong sebelum penanda perubahan belum disimpan milik Notepad. |
| `FilePath` | Berkas dari tab `File`, sebagaimana ditulis Notepad. |
| `FileModified` | Waktu tulis terakhir berkas dalam UTC saat Notepad membaca atau menyimpannya. Lihat peringatan di atas. |
| `SavedFileSize` | Ukuran berkas dalam byte saat Notepad membaca atau menyimpannya. Kosong bila Notepad tidak menyimpan ukuran dan waktu. |
| `FileSHA256` | SHA-256 berkas, pada versi tahun 2024; versi terbaru tidak menyimpannya. |
| `Encoding` | `ANSI`, `UTF-16LE`, `UTF-16BE`, `UTF-8 with BOM`, atau `UTF-8`. |
| `LineEndings` | `CRLF`, `CR`, atau `LF`, sebagaimana dicatat Notepad untuk berkas tersebut. |
| `Text` | Teks tab dengan edit yang belum disimpan diterapkan ulang dan pemisah baris sebagai LF. Kosong untuk tab berkas tersimpan yang tidak memuat teks. |
| `UnsavedChunks` | Jumlah potongan edit setelah teks: edit sejak Notepad terakhir kali ditutup. |
| `DeletedText` | Teks yang dihapus oleh potongan edit, satu entri per rangkaian penghapusan, hingga 65.536 karakter. |
| `SelectionStart`, `SelectionEnd` | Seleksi atau posisi kursor, dalam unit kode UTF-16. |
| `WordWrap`, `RightToLeft`, `ShowUnicode` | Pengaturan tab untuk word wrap, urutan baca kanan ke kiri, dan karakter kontrol Unicode. |
| `Formatting` | `Unformatted`, `Markdown`, atau `Markdown syntax`, pada versi yang mendukung Markdown. |
| `Options` | Byte opsi setelah pengaturan, dalam heksadesimal, sebagaimana tersimpan. |
| `WindowID` | GUID jendela: pada baris Tab, jendela yang salinan berlakunya mencantumkan tab tersebut. |
| `TabPosition`, `IsActiveTab` | Posisi tab di jendela itu, mulai dari 1, dan apakah tab itu tab yang aktif. |
| `TabCount`, `TabOrder` | Pada baris Window: berapa tab yang dicantumkannya, dan ID tab-tab itu secara berurutan. |
| `ActiveTabID`, `ActiveTabPosition` | Tab yang aktif, dan posisinya mulai dari 1. |
| `MissingTabFiles` | Tab yang dicantumkan jendela tetapi tidak memiliki berkas tab di folder `TabState` yang dibaca bersamanya, misalnya tab yang ditutup setelah salinan yang lebih lama ditulis. |
| `WindowLeft`, `WindowTop`, `WindowRight`, `WindowBottom`, `WindowWidth`, `WindowHeight` | Posisi dan ukuran jendela dalam piksel, sebagaimana tersimpan. Jendela yang dimaksimalkan bisa dimulai pada nilai negatif seperti -8. |
| `Sequence` | Nomor urut berkas status atau salinan WindowState: yang tertinggi adalah yang terbaru. |
| `IsCurrent` | Apakah salinan WindowState ini yang dipakai untuk menempatkan tab. |
| `SlackBytes` | Byte setelah checksum salinan WindowState. Notepad tidak memperkecil berkasnya, sehingga berkas dapat memuat bagian daftar tab yang lebih lama; Juntei menghitungnya dan tidak mendekodenya. |
| `SourceFile` | Berkas tab, berkas status, atau salinan WindowState, relatif terhadap direktori masukan. |
| `StateFile` | Berkas status yang seleksi dan pengaturannya ditampilkan. Kosong bila keduanya berasal dari berkas tab. |
| `Problems` | Pemeriksaan CRC32 yang gagal, berkas dan potongan edit yang terpotong, nilai di luar rentang, berkas status milik versi lain dari berkas tab, dan tab yang dicantumkan jendela tetapi tidak memiliki berkas. Jangan disembunyikan. |

JSON dan JSONL mempertahankan field yang sama: jumlah, posisi, dan nilai jendela adalah angka, pengaturan bernilai
`true` atau `false`, `DeletedText`, `TabOrder`, `MissingTabFiles`, dan `Problems` adalah daftar, dan nilai kosong
menjadi `null`.

## Perilaku timeline { #timeline-behavior }

`auto-parse` menyimpan catatan sebagai `FileAndFolderOpening/NotepadTabs.csv` (atau `.json`/`.jsonl`) dan
menambahkannya ke timeline gabungan `-j`. `super-timeline` membuat satu peristiwa dari `FileModified` setiap tab,
diberi label `Notepad tab stored file modification`, dengan `FilePath` sebagai path dan pengguna. Waktu ketika
berkas-berkas tab itu sendiri ditulis berasal dari `$MFT` ([`parse-ntfs mft`](mft.md)), bukan dari perintah ini.

## Strategi investigasi { #investigation-strategy }

1. Baca ringkasan: tab yang memiliki teks belum disimpan, beserta awal teks masing-masing, dicantumkan per pengguna.
2. Baca `Text` dari tab `Unsaved` dan `Modified`, lalu `DeletedText` untuk melihat apa yang dihapus sejak Notepad
   terakhir kali ditutup.
3. Gunakan `FilePath` sebagai daftar berkas yang dibuka pengguna di Notepad, lalu bandingkan dengan
   [Jump Lists](jump-lists.md), [Pintasan LNK](lnk.md), [RecentDocs](recentdocs.md), dan `$MFT`. Bandingkan
   `FileModified` dengan waktu milik berkas itu sendiri.
4. Periksa salinan WindowState yang lebih lama dan `MissingTabFiles` untuk menemukan tab yang baru-baru ini ditutup,
   serta `$MFT` dan Jurnal USN untuk berkas `TabState` yang terhapus dan waktu ketika Notepad menulis berkas-berkas
   tersebut.

## Versi yang diuji { #tested-versions }

Pengujian menggunakan berkas yang ditulis Notepad 11.2609 di Windows 11 (build 26300) pada VM lab: tab berkas dalam
setiap encoding dengan akhir baris CRLF dan LF, yang disimpan dan diubah tanpa disimpan, tab tanpa judul dengan edit
Backspace dan Delete serta satu baris bahasa Jepang, tab yang ditutup tanpa disimpan, tab Markdown, dan jendela kedua,
yang disalin saat Notepad berjalan dan setelah Notepad ditutup. Berkas uji publik mencakup Notepad 11.2504
(Notepad-State-Library karya ogmini), versi tahun 2024 dengan teks Arab dari kanan ke kiri, dan build 26200 dengan
Markdown (notepad_parser karya AbdulRhman Alfaifi). Berkas sintetis dan rusak mencakup sisanya. Sebuah pembaca Python
independen dan notepad_parser memberikan nilai yang sama. Lihat [Validasi](../resources/validation.md#notepad-tabs).

## Detail lebih lanjut { #further-details }

- [Notepad-State-Library karya ogmini](https://github.com/ogmini/Notepad-State-Library) dan
  [tulisan blognya tentang Windows Notepad](https://ogmini.github.io/tags.html#Windows-Notepad)
- [AbdulRhman Alfaifi: Exploring Windows Artifacts: Notepad Files](https://u0041.co/posts/articals/exploring-windows-artifacts-notepad-files/)
  dan [notepad_parser](https://github.com/AbdulRhmanAlfaifi/notepad_parser)
- [Jump Lists](jump-lists.md) dan [Pintasan LNK](lnk.md): jejak lain dari berkas yang dibuka pengguna
- [$MFT](mft.md): waktu milik berkas-berkas tab itu sendiri dan berkas tab yang terhapus
