# Pemutaran Ulang Log ESE { #ese-log-replay }

SRUM (`SRUDB.dat`), WebCache milik Internet Explorer dan Edge lama (`WebCacheV01.dat`), indeks Windows
Search (`Windows.edb`), dan User Access Logging (`Current.mdb` dan berkas `.mdb` lainnya) adalah basis data
Extensible Storage Engine (ESE). ESE menulis setiap perubahan ke log transaksinya terlebih dahulu, lalu ke
berkas basis data belakangan. Karena itu, basis data yang disalin saat Windows sedang membukanya biasanya
*dirty*: header-nya menyatakan Dirty Shutdown, dan perubahan terbaru dari transaksi yang sudah di-commit
masih hanya ada di log.

Juntei membaca log tersebut dan memutarnya ulang di memori, seperti yang dilakukan pemulihan lunak (soft
recovery) milik Windows sendiri (`esentutl /r`), tanpa mengubah basis data maupun log-nya.

## Berkas dalam satu aliran log { #files-of-a-log-stream }

Log berada di sebelah basis data dan memakai nama dasar yang sama sepanjang tiga karakter:

| Berkas | Isi |
|---|---|
| `<base>.log` | Generasi log saat ini |
| `<base>XXXXX.log`, `<base>XXXXXXXX.log` | Generasi yang sudah selesai, bernomor heksadesimal |
| `<base>.chk` | Checkpoint: titik awal pemutaran ulang |
| `<base>res00001.jrs`, `<base>tmp.log` | Log cadangan, tidak diperlukan untuk pemutaran ulang |

| Basis data | Folder | Nama dasar |
|---|---|---|
| `SRUDB.dat` | `C:\Windows\System32\sru\` | `SRU` |
| `WebCacheV01.dat` | `%LOCALAPPDATA%\Microsoft\Windows\WebCache\` | `V01` |
| `Windows.edb` | `C:\ProgramData\Microsoft\Search\Data\Applications\Windows\` | `MSS`, `edb` (`*.jtx`, `*.jcp`) |
| `ntds.dit` | `C:\Windows\NTDS\`, `C:\Windows\Logs\` | `edb` |
| `Current.mdb`, `{GUID}.mdb`, `SystemIdentity.mdb` | `C:\Windows\System32\LogFiles\Sum\` | `Svc` |

`auto-parse --no-log-replay` menggunakan halaman asli untuk tabel dan lini masa JSONL. Dengan `-l`, `ese-recover` hanya mencari di direktori yang ditentukan. Bahkan dengan `-C`, hasil tidak dapat menimpa basis data sumber atau lognya.

Domain controller dapat menyimpan log dan checkpoint-nya terpisah dari `ntds.dit`. Hive `SYSTEM`-nya menyebut foldernya di `Services\NTDS\Parameters` (`Database log files path` dan `DSA Working Directory`). Jika koleksi berisi hive tersebut dan `ntds.dit` berada di jalur yang disebutnya, Juntei mencari di folder tersebut, di volume mana pun dalam koleksi yang sama, dan hanya memakai folder yang berisi aliran log database. Juntei menganggap folder sebagai volume jika namanya huruf drive (`C`, `C:`, `C%3A`, atau `%5C%5C.%5CC%3A` dari Velociraptor) atau bernomor (`Volume2` atau `Volume-2`). Tanpa hive itu, Juntei mencari di `Windows\Logs`.

Kumpulkan seluruh folder. Juntei memakai aliran log yang berkas-berkasnya membawa tanda tangan log (log
signature) basis data tersebut, apa pun nama dasarnya, dan mengabaikan berkas dari aliran lain.

## Di dalam parser { #in-the-parsers }

`parse-ese srum`, `parse-ese ual`, `parse-ese webcache`, dan `parse-ese windows-search` secara default
memutar ulang log ketika basis data dirty dan log serta checkpoint-nya ada di sebelahnya. Konsol
menyebutkan apa yang diputar ulang:

```text
SRUDB.dat: recovered the dirty database in memory with its transaction logs (SRU.chk and 12 log files): generations 0x7 to 0xC (2026-12-17 06:55:05.642 UTC to 2026-12-17 06:55:05.811 UTC), 3356 log records, 237 page changes redone (1415 already in the file), 61 transactions committed, 0 left open and rolled back.
```

Ringkasan hasil menghitung basis data yang dipulihkan dengan cara ini
(`Recovered with transaction logs (in memory)`) dan basis data yang masih dirty. Dalam
[`auto-parse`](auto-parse.md), catatan setiap tugas di `manifest.json` mencantumkan basis data yang dirty
di `EseLogReplay`: berkas yang dipakai, generasi, jumlah catatan dan transaksi, atau alasan pemutaran ulang
ditolak. Dengan `--vhdx` atau `--e01`, berkas aliran log di sebelah basis data yang disalin ikut disalin
bersamanya.

`--no-log-replay` membaca basis data yang dirty apa adanya, seperti yang dilakukan versi Juntei
sebelumnya. Gunakan opsi ini untuk melihat isi berkas itu sendiri, misalnya untuk membandingkannya dengan
hasil pemutaran ulang.

## Saat pemutaran ulang ditolak { #when-replay-is-refused }

Juntei lebih memilih menolak daripada menebak. Dalam hal itu, Juntei membaca basis data apa adanya,
menampilkan alasannya, melaporkannya sebagai masalah, dan menghitung basis data tersebut sebagai dibiarkan
dirty. Juntei menolak jika:

- sebuah generasi log hilang, rusak, atau berasal dari aliran log lain (setiap generasi harus menyambung
  generasi sebelumnya, dengan waktu pembuatan dan checksum yang cocok);
- basis data memerlukan generasi log yang lebih baru daripada log terbaru yang ditemukan;
- sebuah catatan log berjenis yang tidak diputar ulang oleh Juntei: penyusutan basis data, pemindahan
  halaman, scrubbing, atau format log Windows 7;
- sebuah halaman tidak sesuai dengan yang diharapkan log;
- pemutaran ulang akan menampung lebih dari 1 GiB halaman yang berubah, membaca lebih dari 50 juta catatan
  log, atau membaca lebih dari 4 GiB log.

Basis data dirty yang tidak memiliki aliran log sendiri di sebelahnya dibaca apa adanya dan dihitung
sebagai dibiarkan dirty, seperti sebelumnya.

## `ese-recover` { #ese-recover }

`juntei ese-recover` menulis salinan terpulihkan dari basis data yang dirty: log-nya diputar ulang dan
header-nya ditandai Clean Shutdown, untuk alat yang hanya membaca basis data yang konsisten. Basis data dan
log hanya dibaca, dan salinannya tidak pernah menjadi salah satu dari berkas tersebut, bahkan dengan `-C`.

```text
Version: 1.3.1 (IIS Armageddon Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei ese-recover -f <FILE> -o <FILE> [OPTIONS]

Input:
  -f, --file <FILE>  The dirty ESE database (SRUDB.dat, WebCacheV01.dat, Windows.edb, Current.mdb, ntds.dit, ...)
  -l, --logs <DIR>   Override log discovery with this folder (.log/.chk or .jtx/.jcp)

Output:
  -o, --output <FILE>  The recovered copy to write (never one of the inputs, which are only read)
  -C, --clobber        Overwrite the output file

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei ese-recover -f SRUDB.dat -o SRUDB-recovered.dat
juntei ese-recover -f evidence/WebCacheV01.dat -l evidence/WebCache -o WebCacheV01-recovered.dat
```

Konsol mencantumkan berkas yang diputar ulang, generasi beserta waktunya, jumlah-jumlahnya, serta SHA-256
dari basis data dan salinannya. Basis data yang sudah ditutup dengan bersih disalin tanpa perubahan. Jika
tidak ada log basis data yang ditemukan atau pemutaran ulang ditolak, `ese-recover` keluar dengan status 1
dan tidak menulis apa pun.

## Perbandingan dengan `esentutl /r` { #comparison-with-esentutl-r }

| | Juntei | `esentutl /r` |
|---|---|---|
| Berkas bukti | Hanya dibaca: pemutaran ulang terjadi di memori, atau ditulis ke berkas baru oleh `ese-recover` | Mengubah basis data dan log di tempat, jadi jalankan pada salinan |
| Platform | Linux, macOS, dan Windows | Hanya Windows |
| Versi basis data | Log dari Windows 8 dan Windows Server 2012 ke atas | Versi yang didukung oleh versi ESE miliknya sendiri: Windows yang lebih lama dapat menolak basis data yang lebih baru |
| Log hilang atau rusak | Ditolak dengan alasannya; basis data dibaca apa adanya | Berhenti dengan error |
| Transaksi yang dibiarkan terbuka | Dibatalkan (rollback) | Dibatalkan (rollback) |
| Log Windows 7 | Ditolak | Diputar ulang oleh versi Windows yang mendukungnya |

## Validasi { #validation }

Pemutaran ulang ini adalah port dari kode pemulihan Extensible Storage Engine milik Microsoft (lisensi MIT),
di [ys-srum-parser](https://github.com/Yamato-Security/ys-srum-parser). Setiap tabel, indeks, dan nilai
panjang (long value) yang dihasilkannya sama dengan hasil pemulihan Windows sendiri pada 19 skenario yang
dibuat dengan ESE Windows 11 (insert, pemisahan halaman, update, delete dan merge, nilai panjang, indeks
sekunder, update escrow, transaksi yang dibiarkan terbuka, halaman 4, 8, dan 32 KB, serta format basis data
yang lebih lama) dan pada sebuah `SRUDB.dat` Windows 11 yang dirty dari sistem nyata. Log Windows 7 ditolak
karena tidak ada sampel yang tersedia untuk mengujinya.
