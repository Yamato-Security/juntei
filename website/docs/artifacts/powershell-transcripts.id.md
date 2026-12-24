# Transkrip PowerShell { #powershell-transcripts }

## Apa yang dicatat transkrip { #what-the-transcripts-record }

PowerShell menulis transkrip ketika pengguna menjalankan `Start-Transcript`, dan untuk setiap sesi ketika transkripsi diaktifkan melalui kebijakan (pengaturan Group Policy **Turn on PowerShell Transcription**, atau `powershell.config.json` untuk PowerShell 7). Transkrip adalah berkas teks yang berisi:

- header untuk setiap sesi: waktu mulai, pengguna dan pengguna run-as, konfigurasi sesi, komputer beserta versi OS-nya, aplikasi host beserta seluruh baris perintahnya, ID proses, dan tabel versi PowerShell;
- setiap perintah sebagai prompt yang diikuti teks perintah, beserta keluarannya seperti yang ditampilkan konsol, termasuk kesalahannya;
- dengan header pemanggilan (`Start-Transcript -IncludeInvocationHeader`, atau **Include invocation headers** dalam kebijakan), waktu mulai setiap perintah;
- footer dengan waktu selesai ketika transkrip dihentikan.

<span class="evidence-strength">Kesimpulan terbaik:</span> pengguna di header menjalankan sesi PowerShell di komputer tersebut sejak waktu mulai, dan perintah yang tercatat dijalankan di dalam sesi itu dengan keluaran yang ditampilkan. Dengan header pemanggilan, setiap perintah dimulai pada waktu yang tercatat.

## Lokasi dan pengumpulan { #locations-and-collection }

```text
C:\Users\<user>\Documents\PowerShell_transcript.<computer>.<id>.<time>.txt
C:\Users\<user>\Documents\<yyyyMMdd>\PowerShell_transcript.<computer>.<id>.<time>.txt
<OutputDirectory>\<yyyyMMdd>\PowerShell_transcript.<computer>.<id>.<time>.txt
```

`Start-Transcript` tanpa `-Path` menulis ke folder Dokumen milik pengguna (`$HOME` di Linux dan macOS). Transkripsi melalui kebijakan menulis ke folder untuk setiap hari (`yyyyMMdd`) di bawah direktori keluaran kebijakan. Jika direktori itu tidak diatur, transkrip ditulis ke folder Dokumen pengguna, langsung atau dalam folder untuk setiap hari. Direktori keluaran sering kali berupa share jaringan: baca dari `OutputDirectory` di bawah `HKLM\SOFTWARE\Policies\Microsoft\Windows\PowerShell\Transcription` (`PowerShellCore` untuk PowerShell 7) dan kumpulkan juga isinya. Windows PowerShell 2.0 hingga 4.0 menamai berkasnya `PowerShell_transcript.<time>.txt`.

Masukan direktori dan `auto-parse` menemukan berkas bernama `PowerShell_transcript.*.txt` di folder mana pun, tanpa membedakan huruf besar/kecil. Transkrip yang disimpan dengan `-Path` dapat memiliki nama apa pun: urai dengan `-f`, yang membaca berkas apa pun yang memiliki header transkrip, footer, atau waktu mulai perintah. Kumade mengumpulkan transkrip dengan `--command-output`.

## Peringatan bagi analis { #analyst-cautions }

- **Waktu bersifat lokal dan tanpa offset.** PowerShell menulis waktu lokal komputer hingga detik. Cari tahu zona waktu komputer (`TimeZoneInformation` di hive `SYSTEM`) sebelum membandingkannya dengan artefak UTC.
- **Tanpa header pemanggilan, perintah tidak memiliki waktu.** Hanya awal dan akhir sesi yang memiliki waktu, dan perintah tercantum sesuai urutan dijalankannya.
- **Tidak semua perintah ditulis.** Skrip yang dijalankan dengan `-Command`, `-File`, atau `-EncodedCommand` menulis keluarannya, tetapi tidak menulis perintahnya. Untuk `-Command`, skripnya ada di `HostApplication`, dan untuk `-EncodedCommand` berupa teks UTF-16LE yang dikodekan base64. Perintah yang diketik dalam `Enter-PSSession` ditulis dengan prompt jarak jauh (`[SRV01]: PS C:\>`); apa yang dijalankan `Invoke-Command` di komputer lain tidak ditulis.
- **Sesi dapat berakhir tanpa footer.** Menutup jendela atau mengakhiri proses tidak meninggalkan waktu selesai, dan keluaran perintah terakhir mungkin tidak lengkap.
- **Transkrip dapat diubah atau dihapus.** Transkrip adalah teks biasa di folder yang dapat ditulisi pengguna, kecuali direktori keluarannya dilindungi. Windows PowerShell 2.0 (`powershell.exe -Version 2`, jika terpasang) mengabaikan kebijakan. Tidak adanya transkrip tidak menunjukkan bahwa PowerShell tidak dijalankan.
- **Juntei mengenali prompt bawaan PowerShell** (`PS <location>>`). Setelah waktu mulai perintah, baris berikutnya adalah perintah, apa pun prompt-nya. Tanpa header pemanggilan, prompt kustom membuat perintahnya tertinggal di dalam keluaran, dan keluaran yang diawali prompt bawaan (seperti contoh dalam keluaran `Get-Help`) dibaca sebagai perintah.

## Mengurai dengan Juntei { #parse-with-juntei }

```text
Usage: juntei parse-file powershell-transcript <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find PowerShell_transcript.*.txt
  -f, --file <FILE>      Parse one transcript, with any name

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json, or jsonl
  -C, --clobber             Overwrite an existing output
```

```bash
juntei parse-file powershell-transcript -d evidence/ -o transcripts.csv
juntei parse-file powershell-transcript -d evidence/ -t jsonl | jq -r 'select(.EntryType == "Command") | .Command'
juntei parse-file powershell-transcript -f transcript-copy.txt -o transcript.csv
```

CSV adalah format berkas bawaan. Dengan `-t csv`, `-t json`, atau `-t jsonl` tanpa `-o`, catatan ditulis ke stdout. Tanpa kedua opsi tersebut, hanya ringkasan yang ditampilkan: jumlah berkas, sesi, dan catatan, sesi yang tidak memiliki akhir, serta pengguna, komputer, dan aplikasi host. Tambahkan `-C` untuk menimpa keluaran yang sudah ada. Keluaran tidak pernah ditulis menimpa salah satu berkas masukan, bahkan dengan `-C`.

Juntei menulis satu catatan untuk setiap awal sesi, perintah, akhir sesi, dan blok teks di luar sesi, sesuai urutan dalam berkas:

- **Header dibaca berdasarkan posisi.** Windows PowerShell 5.1 menulis judul dan label dalam bahasa sistem (bahasa Jerman menulis `Startzeit` dan `Befehlsstartzeit`), sehingga nilai diambil berdasarkan letaknya di dalam header. Header Windows PowerShell 2.0 hingga 4.0 yang lebih pendek dan `-UseMinimalHeader` juga dapat dibaca.
- **Perintah disimpan bersama baris kelanjutannya.** Ketika teks perintah belum lengkap (tanda kurung, string, here-string, atau komentar yang masih terbuka, atau baris yang diakhiri backtick atau pipe), baris-baris berikutnya menjadi bagian dari perintah itu sampai lengkap. Teks yang tidak pernah lengkap hanya menyimpan baris pertamanya. Baris yang diawali `>> ` setelah sebuah perintah, yang ditulis PowerShell untuk baris perintah lanjutan sebelum keluarannya, juga menjadi bagian dari perintah tersebut.
- **Keluaran sebelum perintah pertama termasuk dalam awal sesi**: baris yang menyebutkan nama berkas transkrip, atau seluruh keluaran sebuah skrip.
- **Satu berkas dapat memiliki beberapa header.** Penambahan dengan `-Append` menambahkan sesi ke berkas yang sama, dan sebuah proses dapat menulis header-nya lagi (PowerShell 7 melakukannya dalam pengujian dengan transkripsi melalui kebijakan): setiap header memulai nomor sesi baru.

Kerusakan tidak menghentikan proses. Berkas kosong, atau berkas tanpa header transkrip, footer, atau waktu mulai perintah, dilaporkan dan dilewati. Berkas yang lebih besar dari 256 MiB tidak dibaca.

## Encoding { #encoding }

PowerShell menulis UTF-8 (Windows PowerShell dengan penanda urutan byte) atau mempertahankan encoding berkas yang ditambahinya. Juntei membaca UTF-8 dengan atau tanpa penanda urutan byte, UTF-16LE dan UTF-16BE dengan penanda urutan byte, serta UTF-16LE tanpa penanda tersebut. Byte yang tidak valid menjadi U+FFFD dan `Problems` menyebutkannya. Akhir baris CRLF dan LF dihapus.

## Field keluaran { #output-fields }

| Field | Interpretasi |
|---|---|
| `Time` | Waktu yang tertulis: waktu mulai sesi, waktu mulai perintah (dengan header pemanggilan), atau waktu selesai, dalam bentuk `YYYY-MM-DD HH:MM:SS` menurut waktu lokal komputer. Kosong untuk perintah tanpa waktu mulai dan untuk teks di luar sesi. |
| `TimeZone` | `Local` bila ada `Time`. Transkrip tidak menyebutkan offset-nya. |
| `EntryType` | `TranscriptStart`, `Command`, `TranscriptEnd`, atau `Output` untuk teks di luar sesi mana pun. `InvocationHeader` menandai waktu mulai tanpa teks perintah. |
| `Session` | Nomor sesi dalam berkas, mulai dari 1. Kosong di luar sesi. |
| `SessionStart` | Waktu mulai sesi. |
| `Prompt` | Prompt sebelum perintah sebagaimana tertulis: `PS C:\Users\alice>`, `PS>`, `PS C:\>>` (prompt bersarang), atau `[SRV01]: PS C:\>`. |
| `Location` | Folder aktif dalam prompt. |
| `RemoteComputer` | Komputer sesi jarak jauh, diambil dari prompt. |
| `Command` | Perintah sebagaimana tertulis, beserta baris kelanjutannya dan baris `>> `. |
| `Output` | Keluaran yang mengikutinya, hingga perintah, header, atau footer berikutnya, tanpa baris kosong sebelum dan sesudahnya. Pada `TranscriptStart`, keluaran sebelum perintah pertama. |
| `User` | Pengguna di header (`Username`). |
| `RunAsUser` | Pengguna run-as di header. |
| `ConfigurationName` | Konfigurasi sesi, seperti endpoint JEA. Biasanya kosong. |
| `Machine` | Nama komputer. |
| `OperatingSystem` | Versi OS setelah nama komputer, seperti `Microsoft Windows NT 10.0.19045.0`. |
| `HostApplication` | Program beserta baris perintahnya, mencakup semua barisnya. |
| `ProcessID` | ID proses sesi. |
| `PowerShellVersion` | `PSVersion` di header. |
| `PowerShellEdition` | `Desktop` (Windows PowerShell) atau `Core` (PowerShell 7). |
| `Details` | Pada `TranscriptStart`, judul dan nilai versi lainnya (`BuildVersion`, `CLRVersion`, `GitCommitId`, `OS`, `Platform`, dan lainnya); pada `TranscriptEnd`, judulnya. Pasangan `Label: value` yang dipisahkan `; ` dalam CSV, objek dalam JSON. |
| `SourceFile` | Berkas yang dibaca, relatif terhadap direktori masukan, atau namanya dengan `-f`. |
| `FirstLine`, `LastLine` | Baris pertama dan terakhir catatan dalam berkas. |
| `Problems` | Waktu yang bukan tanggal, header yang terpotong, teks sebelum header pertama berkas, waktu mulai perintah tanpa perintahnya, teks yang tidak valid, atau path non-Unicode. Jangan disembunyikan. |

Setiap catatan dalam satu sesi mengulang nilai header-nya, dari `User` hingga `PowerShellEdition`. JSON dan JSONL mempertahankan field yang sama: `Session`, `FirstLine`, dan `LastLine` adalah angka, `Problems` adalah daftar, `Details` adalah objek, dan nilai kosong menjadi `null`.

## Perilaku timeline { #timeline-behavior }

`auto-parse` menyimpan catatan sebagai `ShellHistory/PowerShellTranscripts.csv` (atau `.json`/`.jsonl`) dan menambahkannya ke timeline gabungan `-j`. `-Z` tidak mengubah waktu ini: tidak ada offset yang dapat dikonversi. `super-timeline` dengan `--assume-offset` membuat peristiwa dari setiap `Time`: `PowerShell transcript start`, `PowerShell command (transcript)`, dan `PowerShell transcript end`. Perintah tanpa waktu mulai tidak menghasilkan peristiwa dan dihitung sebagai catatan tanpa waktu.

Jika hanya header pemanggilan yang tersisa, `PowerShell invocation header (command missing)` menyimpan waktunya. Catatan ini saja tidak dapat menunjukkan perintah yang dijalankan atau apakah perintah itu berhasil.

## Strategi investigasi { #investigation-strategy }

1. Kumpulkan transkrip dari folder Dokumen setiap profil, direktori keluaran kebijakan, dan folder yang disebutkan oleh `$Transcript` atau `-Path`.
2. Baca `HostApplication` untuk menemukan skrip yang dijalankan dengan `-Command`, dan dekode `-EncodedCommand`.
3. Cari dalam perintah unduhan, perintah yang dienkode, perubahan pada Defender dan pengaturan keamanan lainnya, akses kredensial, dan sesi jarak jauh, lalu baca keluarannya untuk melihat apa yang berhasil dan apa yang gagal.
4. Cocokkan dengan log peristiwa PowerShell (pencatatan script block, peristiwa 4104), [Riwayat PowerShell](powershell-history.md), peristiwa pembuatan proses, dan Prefetch.

## Versi yang diuji { #tested-versions }

Pengujian menggunakan berkas publik dan transkrip yang ditulis khusus untuk pengujian:

- Transkrip Windows PowerShell 5.1 milik plaso dalam bahasa Inggris dan Jerman, diperiksa terhadap nilai yang diharapkan oleh plaso sendiri: nilai header, serta perintah dan keluarannya.
- Transkrip yang ditulis PowerShell 7.6.6 di Linux: sesi interaktif dengan header pemanggilan, eksekusi `-Command`, header minimal yang diikuti sesi yang ditambahkan, sesi yang diakhiri dengan mematikan prosesnya, dan transkripsi melalui kebijakan.
- Berkas yang ditulis untuk pengujian dengan tata letak Windows PowerShell: perintah yang terdiri dari beberapa baris, prompt jarak jauh dan bersarang, sesi yang ditambahkan dengan tanggal yang tidak ada, transkrip kebijakan UTF-16LE dari skrip yang dijalankan sebagai SYSTEM, header Windows PowerShell 2.0 hingga 4.0, berkas tanpa bagian awalnya, dan berkas yang terpotong di header-nya.

## Detail lebih lanjut { #further-details }

- [Riwayat PowerShell](powershell-history.md): riwayat PSReadLine dari perintah yang diketik
- [Microsoft — Start-Transcript](https://learn.microsoft.com/en-us/powershell/module/microsoft.powershell.host/start-transcript)
- [Microsoft — about_Group_Policy_Settings: Turn on PowerShell Transcription](https://learn.microsoft.com/en-us/powershell/module/microsoft.powershell.core/about/about_group_policy_settings)
- [Microsoft — about_PowerShell_Config: Transcription](https://learn.microsoft.com/en-us/powershell/module/microsoft.powershell.core/about/about_powershell_config)
- [Microsoft — about_Logging_Windows: script block logging](https://learn.microsoft.com/en-us/powershell/module/microsoft.powershell.core/about/about_logging_windows)
- [Parser transkrip PowerShell plaso](https://github.com/log2timeline/plaso/blob/main/plaso/parsers/text_plugins/powershell_transcript.py)
