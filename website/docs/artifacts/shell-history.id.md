# Riwayat shell Unix dan REPL { #unix-shell-and-repl-history }

## Apa yang dicatat riwayat { #what-the-histories-record }

Shell Unix serta prompt Python dan Node.js (REPL) menyimpan perintah yang diketik di dalamnya ke sebuah berkas
di folder home pengguna. Di Windows, berkas-berkas ini berasal dari Git Bash, dari Python dan Node.js yang
dijalankan di Windows, dan dari sistem berkas Linux milik distribusi WSL:

| Berkas | Ditulis oleh | Waktu |
|---|---|---|
| `.bash_history` | bash (Git Bash, WSL, Cygwin, dan MSYS2) | Hanya bila `HISTTIMEFORMAT` diatur: baris `#<seconds>` sebelum setiap perintah |
| `.sh_history` | ksh93 (berkas biner), atau bash dalam mode POSIX (teks) | Tidak ada |
| `.zsh_history`, `.zhistory` | zsh | Hanya dengan `EXTENDED_HISTORY`: waktu mulai setiap perintah dan berapa lama perintah itu berjalan |
| `.local\share\fish\fish_history` | fish | Eksekusi terakhir setiap perintah (`when`), dan pada fish 4.8 dan yang lebih baru, eksekusi pertamanya (`added_when`) bila perintah itu dijalankan lebih dari sekali |
| `.python_history` | Prompt Python: GNU readline, libedit (seperti di macOS), atau REPL baru Python 3.13 dan yang lebih baru (juga di Windows) | Tidak ada |
| `.node_repl_history` | Prompt Node.js (`node` tanpa skrip) | Tidak ada |

<span class="evidence-strength">Kesimpulan terbaik:</span> seseorang mengetik perintah tersebut di prompt
program itu dalam akun pengguna (atau akun pengguna WSL), dan, bila ada waktunya, pada saat shell mencatatnya.
Entri riwayat tidak menunjukkan bahwa perintah berhasil atau apa yang dilakukannya.

## Lokasi dan pengumpulan { #locations-and-collection }

```text
C:\Users\<user>\.bash_history                      Git Bash; also .python_history, .node_repl_history and the others
C:\Users\<user>\.local\share\fish\fish_history
C:\Users\<user>\AppData\Local\Packages\<distribution package>\LocalState\rootfs\home\<user>\.bash_history
C:\Users\<user>\AppData\Local\Packages\<distribution package>\LocalState\rootfs\root\.bash_history
C:\Users\<user>\AppData\Local\lxss\home\<user>\.bash_history       the first WSL release
C:\Users\<user>\AppData\Local\lxss\root\.bash_history
C:\Users\<user>\AppData\Local\wsl\<distribution>\rootfs\home\<user>\.bash_history
C:\WSL\<distribution>\rootfs\home\<user>\.bash_history              a distribution imported to a folder
```

Nama-nama yang sama dibaca di setiap folder home ini, serta di profil layanan dan sistem
(`C:\Windows\ServiceProfiles\<account>`, `C:\Windows\System32\config\systemprofile`). WSL 1 menyimpan berkas
setiap distribusi di folder `rootfs`. WSL 2 menyimpannya di disk `ext4.vhdx`, yang tidak dibaca Juntei: salin
riwayat dari disk tersebut (misalnya dengan me-mount-nya di Linux) lalu urai dengan `-d` atau `-f`.

Masukan direktori dan `auto-parse` hanya membaca nama-nama ini, tanpa membedakan huruf besar/kecil, di dalam
folder profil atau folder home WSL: `.bash_history` di `Documents`, misalnya, tidak dibaca. `HISTFILE`,
`PYTHON_HISTORY`, `NODE_REPL_HISTORY`, dan variabel `fish_history` dapat menyimpan riwayat dengan nama lain atau
di tempat lain, dan Cygwin serta MSYS2 memiliki folder home sendiri (`C:\cygwin64\home\<user>`,
`C:\msys64\home\<user>`): urai berkas-berkas itu dengan `-f`, yang membaca berkas apa pun dan mengenali
formatnya dari isinya bila namanya tidak menunjukkannya. Kumade mengumpulkan riwayat di profil pengguna dan
distribusi WSL.

## Peringatan bagi analis { #analyst-cautions }

- **Sebagian besar entri tidak memiliki waktu.** bash menulis stempel waktu hanya bila `HISTTIMEFORMAT` diatur
  di shell yang menyimpan berkas (sebagian besar distribusi tidak mengaturnya), zsh hanya dengan
  `EXTENDED_HISTORY`, sedangkan Python, Node.js, dan ksh93 tidak pernah. Entri tanpa waktu tersusun sesuai
  urutan penyimpanannya. Gunakan waktu modifikasi berkas dan artefak lain untuk menempatkannya.
- **Waktu adalah saat shell mencatat perintah.** bash dan fish mencatat waktu sebuah perintah dimasukkan,
  sebelum perintah itu berjalan, dan zsh mencatat waktu mulainya beserta berapa lama perintah itu berjalan.
  Item fish yang dijalankan beberapa kali menyimpan waktu eksekusi terakhirnya di `when` setelah fish menulis
  ulang berkas, yang dilakukannya kira-kira setiap 25 perintah. fish 4.8 dan yang lebih baru juga menyimpan
  eksekusi pertamanya, dalam `added_when` milik item tersebut.
- **Riwayat disimpan saat shell ditutup.** bash, Python, Node.js, dan zsh (kecuali `INC_APPEND_HISTORY` atau
  `SHARE_HISTORY` diatur) menulis riwayatnya saat sesi berakhir, sedangkan fish menulisnya setelah setiap
  perintah. Jendela yang ditutup atau proses yang dimatikan dapat membuat sebuah sesi tidak tercatat, dan
  perintah dari sesi yang masih berjalan saat pengumpulan tidak ada di dalam berkas.
- **Tidak setiap perintah disimpan.** Pengguna dapat mematikan atau mengosongkan riwayat (`unset HISTFILE`,
  `history -c`, `HISTFILE=/dev/null`, `fish --private`), mengecualikan perintah yang diawali spasi
  (`HISTCONTROL` milik bash, `HIST_IGNORE_SPACE` milik zsh, fish secara bawaan) atau perintah yang berulang,
  serta mengedit atau menghapus berkas. Shell juga hanya menyimpan entri terbaru (bash 500 secara bawaan,
  Node.js 1,000). Perintah yang tidak ada tidak membuktikan apa pun.
- **Perintah multibaris bash.** Dengan stempel waktu, baris-baris setelah sebuah baris stempel waktu hingga
  stempel waktu berikutnya adalah satu entri, sebagaimana bash membacanya bila `HISTTIMEFORMAT` diatur.
  Perintah yang kemudian ditambahkan ke berkas seperti itu oleh shell tanpa `HISTTIMEFORMAT` tampak sama dan
  menjadi bagian dari entri sebelumnya; baca entri yang panjang baris demi baris. Tanpa stempel waktu, bash
  menyimpan perintah multibaris dalam satu baris (`cmdhist`) atau, dengan `lithist`, dalam beberapa baris yang
  tidak dapat dibedakan dari perintah-perintah terpisah.
- **Node.js meninggalkan teks lama.** Node.js menulis riwayatnya di atas awal berkas tanpa memendekkan berkas,
  sehingga ketika riwayat menjadi lebih pendek, ujung sebuah baris lama yang lebih panjang tertinggal setelah
  baris-baris baru: baris terakhir bisa berupa campuran dua perintah (pengujian Juntei memiliki satu contohnya).
- **ksh93 menulis dua kali perintah yang dijalankan dengan `r` atau `hist -s`.** ksh93 menulis apa yang diketik
  (`r print`), menandainya sebagai dibatalkan, lalu menulis perintah yang dijalankan. Juntei mempertahankan
  perintah yang dibatalkan sebagai catatan tanpa `EntryNumber`.
- **Pengguna adalah nama folder.** `User` adalah folder profil Windows (`Users\<name>`) atau folder home Linux
  (`home\<name>`, atau `root`), yang di WSL merupakan akun Linux, bukan akun Windows. Nama folder profil dapat
  berbeda dari nama akun.

## Mengurai dengan Juntei { #parse-with-juntei }

```text
Usage: juntei parse-file shell-history <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find history files in profiles and WSL home folders
  -f, --file <FILE>      Parse one history file, with any name

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json, or jsonl
  -C, --clobber             Overwrite an existing output
```

```bash
juntei parse-file shell-history -d evidence/ -o shell-history.csv
juntei parse-file shell-history -d evidence/ -t jsonl | jq -r 'select(.Time != null) | [.Time, .User, .Command] | @tsv'
juntei parse-file shell-history -f copied/.zsh_history -o zsh-history.csv
```

CSV adalah format berkas bawaan. Dengan `-t csv`, `-t json`, atau `-t jsonl` tanpa `-o`, catatan ditulis ke
stdout. Tanpa kedua opsi tersebut, hanya ringkasan yang ditampilkan: jumlah berkas dan entri untuk setiap
shell, berapa entri yang memiliki waktu, waktu paling awal dan paling akhir, serta para pengguna. Tambahkan `-C`
untuk menimpa keluaran yang sudah ada. Keluaran tidak pernah ditulis menimpa salah satu berkas masukan, bahkan
dengan `-C`.

Juntei menulis satu catatan untuk setiap entri riwayat, sesuai urutan dalam berkas, dan membaca setiap format
dengan cara program penulisnya membacanya kembali:

- **bash**: satu perintah per baris. Baris yang diawali `#` dan sebuah digit adalah stempel waktu
  (`HIST_TIMESTAMP_START` milik bash 5.3), dan baris-baris setelahnya adalah satu perintah. Stempel waktu yang
  bernilai 0, terlalu besar, sebelum 2004 (saat bash mulai menuliskannya), atau yang memuat karakter selain digit
  setelah `#` tidak memberikan waktu, karena bisa jadi itu adalah baris dari sebuah perintah, dan `Problems`
  menyebutkannya. Stempel waktu tanpa perintah setelahnya menjadi catatan tanpa perintah. CR sebelum line feed
  dihapus. bash tidak membaca baris terakhir yang tidak diakhiri line feed; Juntei menampilkannya dan mencatat
  hal itu.
- **zsh**: baris yang diakhiri `\` berlanjut ke baris berikutnya. `: <start>:<elapsed>;<command>` memberikan
  waktu mulai dan durasi (waktu selesai, yang ditulis versi lama, juga memberikan durasi). Byte zsh yang
  di-metafy didekode, dan `\:` di awal adalah `:`. Baris yang diawali `:` tetapi tidak dalam bentuk ini
  ditampilkan utuh (zsh membaca perintah kosong darinya).
- **fish**: setiap item `- cmd:` beserta baris `when`, `added_when`, dan `paths`-nya; `\\` dan `\n` adalah
  satu-satunya escape. Baris yang diabaikan fish dipertahankan sebagai catatan tanpa `EntryNumber`, beserta
  alasannya.
- **Python**: satu perintah per baris. REPL baru mengakhiri setiap baris perintah multibaris, kecuali baris
  terakhirnya, dengan CR; baris-baris tersebut adalah satu perintah. Berkas yang diawali `_HiStOrY_V2_` adalah
  milik libedit, dan escape-nya (`\040`, `\M-`, `\^`) didekode.
- **Node.js**: satu perintah per baris, yang terbaru lebih dulu: baris pertama memiliki `EntryNumber`
  tertinggi. Node.js 24 dan yang lebih baru menyimpan perintah multibaris dalam satu baris, dengan baris-barisnya
  dalam urutan terbalik dan dipisahkan CR; Juntei menampilkannya sesuai urutan pengetikan.
- **ksh93**: `.sh_history` yang diawali byte 0x81 adalah riwayat biner ksh93: perintah diakhiri NUL, di antara
  penanda nomor perintah dan penanda pembatalan. `.sh_history` tanpa byte itu dibaca sebagai riwayat bash.

Dengan `-f`, berkas yang namanya bukan salah satu dari nama-nama ini dibaca berdasarkan isinya: baris extended
milik zsh, stempel waktu bash, item fish, baris pertama libedit, atau byte pertama ksh93. Teks lain dibaca
sebagai satu perintah per baris, dan `Problems` menyebutkan bahwa formatnya tidak dikenali.

Kerusakan tidak menghentikan proses. UTF-8 yang tidak valid menjadi U+FFFD, perintah yang lebih panjang dari
1 MiB dipotong, dan berkas yang lebih besar dari 256 MiB dibaca hingga ukuran tersebut, masing-masing dengan
keterangan di `Problems`. Berkas tanpa entri (kosong, atau hanya berisi header) dilaporkan dan dilewati.

## Field keluaran { #output-fields }

| Field | Interpretasi |
|---|---|
| `Time` | Kapan shell mencatat perintah (UTC): stempel waktu bash, waktu mulai zsh, atau `when` milik fish (eksekusi terakhirnya). Kosong bila berkas tidak memiliki waktu untuk entri tersebut. |
| `DurationSeconds` | Berapa lama perintah berjalan, dari extended history zsh. |
| `FirstRunTime` | `added_when` milik fish: kapan perintah pertama kali dijalankan, yang tetap tersimpan ketika fish menggabungkan eksekusi berulang menjadi satu item (UTC). |
| `Shell` | `bash`, `sh` (`.sh_history` teks milik bash), `ksh`, `zsh`, `fish`, `python`, atau `node`. Kosong bila berkas yang dibaca dengan `-f` tidak memiliki format yang dapat dikenali. |
| `Command` | Perintah sebagaimana dibaca kembali oleh programnya, beserta line feed dari perintah multibaris. Kosong untuk stempel waktu tanpa perintah. |
| `EntryNumber` | Nomor entri sebagaimana dihitung oleh programnya, mulai dari 1 untuk yang tertua. Kosong untuk catatan yang tidak dihitung program: stempel waktu bash tanpa perintah, baris yang diabaikan fish, serta perintah ksh93 yang dibatalkan atau terpotong. |
| `LineNumber` | Baris pertama entri dalam berkas. Kosong untuk berkas biner ksh93. |
| `Offset` | Offset byte dari baris pertama entri, atau dari perintah ksh93. |
| `User` | Pengguna, dari folder profil (`Users\<name>`, `SYSTEM` untuk profil sistem) atau folder home WSL (`home\<name>`, `root`). |
| `UserSource` | `ProfilePath` (folder profil Windows) atau `HomePath` (folder home Linux di dalam distribusi WSL). |
| `Profile` | Folder profil Windows tempat berkas, atau distribusi WSL, berada. |
| `Distribution` | Distribusi WSL: nama paket (`CanonicalGroupLimited.Ubuntu_79rhkp1fndgsc`), folder di bawah `AppData\Local\wsl` atau folder `WSL` lain, atau `lxss` untuk rilis WSL pertama. |
| `Paths` | Path yang disimpan fish bersama perintah. Dipisahkan `; ` dalam CSV. |
| `SourceFile` | Berkas yang dibaca, relatif terhadap direktori masukan, atau namanya dengan `-f`. |
| `Problems` | Apa pun yang tidak sesuai dengan cara program menuliskannya: stempel waktu yang janggal, baris yang diabaikan program, perintah yang dibatalkan atau terpotong, baris tanpa line feed di akhir berkas, teks yang tidak valid, atau format yang dikenali dari isinya. Jangan disembunyikan. |

JSON dan JSONL mempertahankan field yang sama: `DurationSeconds`, `EntryNumber`, `LineNumber`, dan `Offset`
adalah angka, `Paths` dan `Problems` adalah daftar, dan nilai kosong menjadi `null`.

## Perilaku timeline { #timeline-behavior }

`auto-parse` menyimpan catatan sebagai `ShellHistory/ShellHistory.csv` (atau `.json`/`.jsonl`) dan
menambahkannya ke timeline gabungan `-j`. `-Z` menampilkan waktunya pada offset yang dipilih. `super-timeline`
membuat peristiwa dari setiap entri yang memiliki waktu, `<shell> command (history)` (seperti
`bash command (history)`), dengan perintah sebagai path, dan dari setiap `FirstRunTime`,
`<shell> command first run (history)`. Stempel waktu bash tanpa perintah menjadi peristiwa
`Shell history time stamp without a command`. Entri tanpa waktu tidak menghasilkan peristiwa.

## Strategi investigasi { #investigation-strategy }

1. Kumpulkan riwayat dari setiap profil, profil layanan dan sistem, serta setiap distribusi WSL, dan salin
   riwayat dari disk WSL 2.
2. Cari unduhan (`curl`, `wget`), akses jarak jauh (`ssh`, `scp`), arsip, berkas kredensial, perubahan
   pengaturan riwayat, dan berkas yang dihapus.
3. Tempatkan perintah tanpa waktu di antara perintah yang memiliki waktu, waktu modifikasi berkas, dan artefak
   lain.
4. Cocokkan dengan [Riwayat PowerShell](powershell-history.md), peristiwa pembuatan proses,
   [Prefetch](prefetch.md), dan [Amcache](amcache.md) untuk program yang dijalankan di Windows, serta dengan
   berkas yang dibuat oleh perintah-perintah tersebut.

## Versi yang diuji { #tested-versions }

Pengujian menggunakan berkas publik dan berkas yang ditulis khusus untuk pengujian:

- Sampel bash, zsh, dan fish milik plaso, diperiksa terhadap nilai yang diharapkan oleh plaso sendiri.
- Riwayat yang ditulis di Linux oleh GNU bash 5.3 (dengan dan tanpa stempel waktu, serta dalam mode POSIX),
  zsh 5.9 (dengan dan tanpa `EXTENDED_HISTORY`), fish 4.9, ksh 93u+m 1.0.10, Python 3.14 (REPL baru dan GNU
  readline), libedit 3.1, serta Node.js 22 dan 24, masing-masing dibaca kembali oleh program yang menulisnya,
  yang memberikan perintah dan waktu yang sama dengan Juntei.
- Berkas yang ditulis untuk pengujian: berkas rusak dan tidak biasa dalam setiap format.

## Detail lebih lanjut { #further-details }

- [Riwayat PowerShell](powershell-history.md): riwayat PSReadLine milik PowerShell
- [Manual GNU Bash: Bash History Facilities](https://www.gnu.org/software/bash/manual/html_node/Bash-History-Facilities.html)
- [Manual zsh: opsi History](https://zsh.sourceforge.io/Doc/Release/Options.html#History)
- [Dokumentasi fish: history](https://fishshell.com/docs/current/cmds/history.html)
- [Dokumentasi Python: riwayat interpreter interaktif](https://docs.python.org/3/library/site.html#rlcompleter-config)
- [Dokumentasi Node.js: riwayat persisten REPL](https://nodejs.org/api/repl.html#persistent-history)
- [Microsoft: sistem berkas WSL](https://learn.microsoft.com/en-us/windows/wsl/filesystems)
- [Parser riwayat bash plaso](https://github.com/log2timeline/plaso/blob/main/plaso/parsers/text_plugins/bash_history.py)
