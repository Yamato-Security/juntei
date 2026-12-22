# Log Asisten Kompatibilitas Program { #program-compatibility-assistant-logs }

## Apa yang dicatat log { #what-the-logs-record }

Layanan Program Compatibility Assistant (PCA) (`PcaSvc`) mengawasi program untuk menemukan masalah
kompatibilitas. Sejak Windows 11 22H2, layanan ini juga menyimpan tiga berkas teks. `parse-file pca` membaca:

- **`PcaAppLaunchDic.txt`**: satu baris per program, dengan path lengkap dan waktu terakhir program itu
  dijalankan (`LastLaunch`). Program yang dijalankan lagi memperbarui barisnya. Pengujian Sygnia menemukan
  peluncuran dari desktop dan dari jendela program lain (Explorer, halaman unduhan browser, 7-Zip), juga
  melalui RDP, tetapi tidak menemukan peluncuran dari baris perintah, oleh scheduled task, atau dengan PsExec.
- **`PcaGeneralDb0.txt` dan `PcaGeneralDb1.txt`**: satu baris per peristiwa kompatibilitas, dengan waktunya,
  jenis catatan, path program, deskripsi, vendor, dan versi berkas, ID programnya, serta sebuah pesan. Sygnia
  mengidentifikasi empat jenis catatan:
  - `0`, installer yang gagal atau dihentikan selama instalasi (`InstallerFailed`);
  - `1`, driver yang diblokir Windows (`DriverBlocked`), dengan alasan seperti `BlockReasonHvci`;
  - `2`, program yang keluar dengan kode keluar bukan nol (`AbnormalExit`), beserta kodenya;
  - `3`, panggilan ke resolver PCA (`PcaResolve`), beserta nama dan hasilnya.

<span class="evidence-strength">Kesimpulan terbaik:</span> program pada path yang tercatat dijalankan pada
waktu yang tercatat (`LastLaunch`), atau berjalan lalu keluar dengan kode yang tercatat (`AbnormalExit`).
Waktu peluncuran hanyalah peluncuran terakhir yang dicatat oleh kamus peluncuran. Tidak adanya entri tidak
menunjukkan bahwa sebuah program tidak pernah berjalan.

## Lokasi dan pengumpulan { #location-and-collection }

```text
C:\Windows\appcompat\pca\PcaAppLaunchDic.txt
C:\Windows\appcompat\pca\PcaGeneralDb0.txt
C:\Windows\appcompat\pca\PcaGeneralDb1.txt
```

Masukan direktori dan `auto-parse` menemukan berkas-berkas ini berdasarkan namanya, di folder mana pun.
Windows menulis ke satu database umum hingga ukurannya mencapai sekitar 2 MB, lalu mengosongkan database yang
lain dan melanjutkan penulisan di sana, sehingga peristiwa yang tersimpan berukuran antara 2 dan 4 MB.
Kumpulkan seluruh folder `pca`. Kumade mengumpulkannya secara default.

Data registry Program Compatibility Assistant (`Compatibility Assistant\Store`) adalah artefak terpisah:
lihat [Kompatibilitas aplikasi](appcompat.md).

## Peringatan bagi analis { #analyst-cautions }

- **Waktu dicatat dalam UTC.** Sygnia menemukan bahwa waktu dalam kamus peluncuran adalah UTC. Database umum
  menggunakan jam yang sama: pada VM uji publik, peluncuran terakhir MusicBee tercatat pada 16:07:48.304 dan
  catatan PCA resolve yang ditimbulkannya pada 16:07:48.536.
- **Hanya sebagian peluncuran yang tercatat.** Program yang dimulai dari baris perintah, skrip, layanan,
  scheduled task, atau dari jarak jauh tidak meninggalkan baris peluncuran. Pada VM uji publik, FreeFileSync
  memiliki abnormal exit setelah peluncuran terakhirnya yang tercatat: program itu berjalan lagi dengan cara
  yang tidak dicatat oleh kamus peluncuran.
- **Baris peluncuran dapat kehilangan waktunya.** Windows menulis kamus peluncuran dalam code page ANSI
  (CP-1252) dan memotong baris pada karakter pertama di luar code page tersebut, seperti huruf Sirilik atau
  Jepang. Path yang terpotong disimpan tanpa `Time`, dan `Problems` menyebutkan alasannya. Sygnia juga
  menemukan bahwa setelah itu Windows berhenti menambahkan program baru ke berkas tersebut.
- **Database umum mengubah path.** Path di dalamnya ditulis dalam huruf kecil, huruf drive dihapus, folder
  sering diganti dengan variabel seperti `%programfiles%` dan `%USERPROFILE%`, dan nama pengguna diganti
  (`%USERNAME%`, atau karakter `x` setelah `\users\`). Cocokkan path tersebut dengan kamus peluncuran dan
  artefak lain berdasarkan bagian akhirnya.
- **`ProgramID` adalah ID program Amcache.** Cari ID tersebut di `InventoryApplication` dan
  `InventoryApplicationFile` milik Amcache.

## Mengurai dengan Juntei { #parse-with-juntei }

```text
Usage: juntei parse-file pca <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find PcaAppLaunchDic.txt and PcaGeneralDb<n>.txt
  -f, --file <FILE>      Parse one file

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json, or jsonl
  -C, --clobber             Overwrite an existing output
```

```bash
juntei parse-file pca -d evidence/ -o pca.csv
juntei parse-file pca -d evidence/ -t jsonl | jq 'select(.EventType == "LastLaunch")'
juntei parse-file pca -f PcaGeneralDb0.txt -o pca-db0.csv
```

CSV adalah format berkas bawaan. Dengan `-t csv`, `-t json`, atau `-t jsonl` tanpa `-o`, catatan ditulis ke
stdout. Tanpa kedua opsi tersebut, hanya ringkasan yang ditampilkan: jumlah berkas dan catatan, peluncuran
terbaru, dan program dengan abnormal exit terbanyak. Tambahkan `-C` untuk menimpa keluaran yang sudah ada.
Keluaran tidak pernah ditulis menimpa salah satu berkas masukan, bahkan dengan `-C`.

Juntei menulis satu catatan per baris, sesuai urutan dalam berkas. Kerusakan tidak menghentikan proses. Berkas
kosong, atau berkas yang namanya sesuai tetapi tidak memiliki satu baris pun dalam formatnya, dilaporkan dan
dilewati. Baris yang terpotong atau yang tanggalnya tidak ada tetap mempertahankan catatannya, dan `Problems`
menyebutkan apa yang salah.

## Field keluaran { #output-fields }

| Field | Interpretasi |
|---|---|
| `Time` | Waktu yang tertulis, sebagai UTC (RFC 3339, diakhiri `Z`), hingga milidetik. Kosong bila baris tidak memiliki waktu yang valid. |
| `TimeZone` | `UTC` bila ada `Time`. |
| `Log` | `PcaAppLaunchDic`, `PcaGeneralDb0`, atau `PcaGeneralDb1`. |
| `EventType` | `LastLaunch`, `InstallerFailed`, `DriverBlocked`, `AbnormalExit`, `PcaResolve`, atau `Other` untuk jenis catatan lain. |
| `RecordType` | Jenis catatan database umum sebagaimana tertulis (`0` hingga `4`). Alat lain menyebutnya run status. |
| `Path` | Path program sebagaimana tertulis. |
| `PathUser` | Folder profil di bawah `Users` pada akar volume. Kosong untuk nama tersamarkan, lokasi bersama di jaringan, dan folder bernama sama di lokasi lain. Jalur saja tidak membuktikan siapa yang menjalankan program. |
| `Description` | Deskripsi berkas, dari database umum. |
| `Vendor` | Vendor (perusahaan) berkas, dari database umum. |
| `Version` | Versi berkas, dari database umum. |
| `ProgramID` | ID program Amcache, dari database umum. |
| `ExitCode` | Kode keluar dari abnormal exit, diambil dari pesan (`0xc0000005`). |
| `Message` | Pesan database umum sebagaimana tertulis. |
| `SourceFile` | Berkas yang dibaca, relatif terhadap direktori masukan, atau namanya dengan `-f`. |
| `Line` | Nomor baris dalam berkas. |
| `Problems` | Baris yang terpotong atau rusak, teks yang tidak valid, atau path non-Unicode. Jangan disembunyikan. |

JSON dan JSONL mempertahankan field yang sama: `Line` adalah angka, `Problems` adalah daftar, dan nilai kosong
menjadi `null`.

## Perilaku timeline { #timeline-behavior }

`auto-parse` menyimpan catatan sebagai `ProcessExecution/PCA.csv` (atau `.json`/`.jsonl`) dan menambahkannya
ke timeline gabungan `-j`. Dengan `-Z`, waktu ditampilkan dalam offset tersebut. `super-timeline` membuat satu
peristiwa dari `Time` setiap catatan: `PCA last launch`, `PCA abnormal process exit`, `PCA installer failed`,
`PCA driver blocked`, atau `PCA resolve called`.

## Strategi investigasi { #investigation-strategy }

1. Daftarkan catatan `LastLaunch` di folder yang dapat ditulisi pengguna (`Downloads`, `AppData`, `Temp`) serta
   di drive removable atau drive jaringan, beserta waktunya.
2. Cari program yang sudah tidak ada di disk: baris peluncuran tetap ada setelah berkasnya dihapus.
3. Baca catatan `AbnormalExit` untuk menemukan alat yang crash atau dihentikan, dan catatan `DriverBlocked`
   untuk menemukan driver rentan yang coba dimuat oleh penyerang.
4. Gabungkan `ProgramID` dengan Amcache untuk mendapatkan hash berkas, dan bandingkan waktunya dengan
   Prefetch, BAM, dan log peristiwa.

## Versi yang diuji { #tested-versions }

Pengujian menggunakan berkas publik yang hasilnya dibaca secara independen oleh alat lain:

- Berkas Windows 11 Pro 22H2 dari DFIRArtifactMuseum, dari VM yang digunakan dalam tulisan Andrew Rathbun,
  diperiksa terhadap PCAParser miliknya: seluruh 231 baris, setiap field sama.
- Berkas uji plaso, diperiksa terhadap parser PCA milik plaso.
- Berkas yang ditulis untuk pengujian berdasarkan riset Sygnia: path CP-1252, baris yang terpotong pada
  karakter di luar CP-1252, akhir baris CRLF, satu catatan database umum untuk setiap jenis, baris yang
  terpotong, tanggal yang tidak ada, dan berkas kosong.

## Detail lebih lanjut { #further-details }

- [Kompatibilitas aplikasi](appcompat.md): data registry Program Compatibility Assistant
- [Amcache](amcache.md): ID program, beserta hash
- [Sygnia: Diving into the new Windows 11 PCA artifact](https://www.sygnia.co/blog/new-windows-11-pca-artifact/)
- [AboutDFIR: New Windows 11 Pro (22H2) Evidence of Execution Artifact](https://aboutdfir.com/new-windows-11-pro-22h2-evidence-of-execution-artifact/)
- [PCAParser](https://github.com/AndrewRathbun/PCAParser)
- [Parser PCA plaso](https://github.com/log2timeline/plaso/blob/main/plaso/parsers/winpca.py)
