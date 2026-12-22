# Log Perlindungan Microsoft Defender { #microsoft-defender-protection-logs }

## Apa yang dicatat log { #what-the-logs-record }

Microsoft Defender menulis log teksnya sendiri untuk pemecahan masalah, terpisah dari log peristiwa. Log ini
sering kali masih menyimpan apa yang berjalan dan apa yang ditemukan setelah log peristiwa tertimpa atau
dihapus. `parse-file defender-logs` membaca:

- **Log perlindungan** (`MPLog-<date>-<time>.log`):
  - program yang untuknya Defender memindai berkas, dengan ID proses setiap program dan berkas yang paling lama
    dipindai (`EstimatedImpact`), serta hitungan dari pemindaian proses (`ProcessCounts`);
  - deteksi (`DetectionAdd`, `DetectionEvent`), tindakan yang diambil terhadapnya (`DetectionClean`,
    `ThreatAction`), dan pemindaian yang menemukannya (`ResourceScan`);
  - baris perintah yang dilaporkan Defender (`Threat`, `Lowfi`), serta pemindaian dan deteksi di memori proses
    (`EmsScan`, `EmsDetection`);
  - berkas yang dicari di cloud, beserta SHA-1 dan SHA-256-nya (`SdnQuery`), berkas yang diblokir atau tidak
    dapat dipindai oleh filter sistem berkas (`BlockedFile`, `UnsuccessfulScan`), berkas yang putusannya tidak
    lagi di-cache oleh Defender (`FilterCachingDisabled`), dan nama asli berkas (`OriginalFileName`);
  - telemetri pemantauan perilaku: sebuah proses dengan ID, path image, SHA-256, dan signature perilaku yang
    cocok dengannya (`BmTelemetry`);
  - pengecualian path dan proses (`Exclusion`, `ProcessExclusion`), pengaturan perlindungan real-time dan
    perubahannya (`RtpPerf`, `RtpConfigChange`), serta header log layanan (`LogHeader`).
- **Log deteksi** (`MPDetection-<date>-<time>.log`): saat layanan dimulai dan dihentikan, serta versi produk,
  engine, dan signature (`ServiceStarted`, `ServiceStopped`, `Version`).

Sebagian besar baris dalam log ini adalah pesan pemecahan masalah milik Defender sendiri. Juntei mengekspor
entri yang tercantum di atas.

<span class="evidence-strength">Kesimpulan terbaik:</span> Defender mencatat entri tersebut pada waktu yang
tercatat. Program dalam entri `EstimatedImpact` atau `BmTelemetry` sedang berjalan ketika Defender memindai
untuknya. Deteksi adalah putusan produk; deteksi tidak menunjukkan bahwa ancaman tersebut berjalan, dan entri
remediasi tidak menunjukkan bahwa ancaman itu dihapus sepenuhnya.

## Lokasi dan pengumpulan { #location-and-collection }

```text
C:\ProgramData\Microsoft\Windows Defender\Support\MPLog-<date>-<time>.log
C:\ProgramData\Microsoft\Windows Defender\Support\MPDetection-<date>-<time>.log
```

Masukan direktori dan `auto-parse` menemukan log ini berdasarkan namanya, di folder mana pun. Berkas Defender
lainnya di `Support`, seperti `MpCmdRun.log`, memiliki format lain dan tidak dibaca. Defender memulai log baru
dari waktu ke waktu dan hanya menyimpan sebagian, sehingga rentang waktu yang dicakupnya bervariasi. Kumpulkan
seluruh folder `Support`. Kumade mengumpulkannya secara bawaan bersama bagian lain dari folder Defender.

Riwayat deteksi dan karantina adalah artefak terpisah: lihat
[Riwayat Deteksi Defender](defender-history.md) dan [Karantina Defender](defender-quarantine.md).

## Peringatan bagi analis { #analyst-cautions }

- **Waktu.** `TimeZone` menyatakan bagaimana setiap `Time` ditulis:
  - `UTC`: baris menulis waktu yang diakhiri `Z`, atau dengan offset, yang diubah Juntei menjadi UTC. Log yang
    lebih baru juga menulis waktu tanpa `Z`: waktu tersebut dibaca sebagai UTC di dalam log layanan yang
    header-nya (`Current time: … UTC`) berjarak paling lama 60 detik dari baris berwaktu pertamanya.
  - `Local`: blok pemindaian resource dan tindakan ancaman menulis waktu lokal komputer, dengan bulan lebih
    dulu (`03-10-2022 14:49:22`). Dalam hal ini `Time` tidak memiliki offset: `super-timeline` hanya
    menggunakannya dengan `--assume-offset`.
  - `Unknown`: waktu lain yang ditulis tanpa zonanya, seperti waktu pada log deteksi, atau pada baris dari log
    yang header-nya tidak menunjukkan bahwa waktunya UTC.

  Juntei tidak pernah mengambil waktu dari waktu milik berkas itu sendiri.
- **Entri pemantauan perilaku diberi waktu pembuatan prosesnya**, dari FILETIME yang ditulis Defender
  (`ProcessCreationTime`). Blok tersebut juga menyimpan waktu lokal yang ditulis Defender (`CreationTime` di
  `Details`).
- **Hitungan pemindaian proses tidak memiliki waktu sendiri.** `ProcessCounts` memakai waktu dari baris berwaktu
  sebelumnya, yaitu awal pemindaian.
- **Baris pengecualian juga mencantumkan pengecualian milik Defender sendiri.** Setiap kali perlindungan
  real-time dimulai, Defender menulis pengecualiannya, termasuk pengecualian bawaan untuk programnya sendiri dan
  untuk Windows Error Reporting. Waktu baris pengecualian adalah saat Defender menulisnya, bukan saat
  pengecualian itu ditambahkan.
- **Path ditulis sebagaimana Defender menulisnya**: path dengan huruf drive, path `\Device\HarddiskVolume<n>`,
  atau path `\\?\`, terkadang dengan anggota arsip (`->`).

## Mengurai dengan Juntei { #parse-with-juntei }

```text
Usage: juntei parse-file defender-logs <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find MPLog-*.log and MPDetection-*.log
  -f, --file <FILE>      Parse one log

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json, or jsonl
  -C, --clobber             Overwrite an existing output
```

```bash
juntei parse-file defender-logs -d evidence/ -o defender-logs.csv
juntei parse-file defender-logs -d evidence/ -t jsonl \
  | jq 'select(.EntryType == "DetectionAdd" or .EntryType == "Threat")'
juntei parse-file defender-logs -f MPLog-20220310-113238.log -o mplog.csv
```

CSV adalah format berkas bawaan. Dengan `-t csv`, `-t json`, atau `-t jsonl` tanpa `-o`, catatan ditulis ke
stdout. Tanpa kedua opsi tersebut, hanya ringkasan yang ditampilkan: jumlah log dan entri, ancaman yang paling
sering disebut, dan pengecualian yang tercatat. Tambahkan `-C` untuk menimpa keluaran yang sudah ada. Keluaran
tidak pernah ditulis menimpa salah satu berkas masukan, bahkan dengan `-C`.

Juntei menulis satu catatan per entri, sesuai urutan berkas dan baris. Kerusakan tidak menghentikan proses. Log
kosong, seperti log deteksi yang hanya berisi byte order mark, dilaporkan dan dilewati. Blok yang terpotong,
atau teks yang bukan UTF-16 atau UTF-8 yang valid, tetap mempertahankan catatannya, dan `Problems` menyebutkan
apa yang salah.

## Field keluaran { #output-fields }

| Field | Interpretasi |
|---|---|
| `Time` | Waktu entri: UTC (RFC 3339, diakhiri `Z`), atau waktu tanpa offset (`YYYY-MM-DD HH:MM:SS`) bila log tidak menulis zonanya. Presisinya sesuai yang tertulis. Kosong bila entri tidak memiliki waktu, seperti log perlindungan real-time yang ditulis sebelum perlindungan dimulai (`RTP Start:N/A`). |
| `TimeZone` | `UTC`, `Local`, atau `Unknown`. Lihat peringatan di atas. |
| `Log` | `MPLog` atau `MPDetection`. |
| `EntryType` | `EstimatedImpact`, `ProcessCounts`, `DetectionAdd`, `DetectionEvent`, `DetectionClean`, `ThreatAction`, `ResourceScan`, `Threat`, `Lowfi`, `EmsScan`, `EmsDetection`, `SdnQuery`, `BlockedFile`, `UnsuccessfulScan`, `FilterCachingDisabled`, `OriginalFileName`, `BmTelemetry`, `Exclusion`, `ProcessExclusion`, `RtpPerf`, `RtpConfigChange`, `LogHeader`, `ServiceStarted`, `ServiceStopped`, atau `Version`. |
| `ThreatName` | Nama ancaman atau signature, seperti `Trojan:BAT/Vigorf.A`. |
| `Process` | Prosesnya: program yang menjadi alasan Defender memindai, proses yang membuka berkas yang diblokir, proses yang dipindai di memori, atau path image dari entri pemantauan perilaku. |
| `ProcessID` | ID proses yang ditulis Defender. |
| `Path` | Berkas yang menjadi pokok entri: berkas yang dideteksi, dipindai, diblokir, dicari, atau dikecualikan. |
| `CommandLine` | Baris perintah dari entri `Threat` atau `Lowfi`. Jika target deteksi diawali `CmdLine:`, kolom ini juga menampilkan perintah hingga penanda opsional `;internalCmdLine:`. Target lengkap tetap ada di `Details`. |
| `SHA1` | SHA-1 sebuah berkas: milik pencarian cloud, atau milik berkas yang dikenai tindakan ancaman. |
| `SHA256` | SHA-256 sebuah berkas: milik pencarian cloud, atau milik image dari entri pemantauan perilaku. |
| `Action` | Tindakan yang diambil, seperti `MP_THREAT_ACTION_QUARANTINE` atau `quarantine`. |
| `Details` | Setiap nilai lainnya, di bawah label yang ditulis Defender, sesuai urutan penulisannya (`Label: value; …` di CSV). Di JSON, berupa objek dari nilai-nilai tersebut; label yang ditulis lebih dari sekali, seperti resource dari sebuah blok, memuat semua nilainya dalam sebuah daftar. |
| `SourceFile` | Berkas yang dibaca, relatif terhadap direktori masukan, atau namanya bila memakai `-f`. |
| `Line` | Baris tempat entri dimulai. |
| `Problems` | Blok yang terpotong, teks yang tidak valid, atau path non-Unicode. Jangan disembunyikan. |

Nilai yang memiliki kolom sendiri tidak diulang di `Details`. Bila sebuah entri menulis suatu label lebih dari
sekali, nilai pertama ada di kolom dan sisanya tetap di `Details`. JSON dan JSONL mempertahankan field yang
sama: `Line` adalah angka, `Problems` adalah daftar, dan nilai kosong menjadi `null`.

## Perilaku timeline { #timeline-behavior }

`auto-parse` menyimpan catatan sebagai `SecurityProducts/DefenderLogs.csv` (atau `.json`/`.jsonl`) dan
menambahkannya ke timeline gabungan `-j`. Dengan `-Z`, waktu UTC ditampilkan dalam offset tersebut; waktu lokal
dan waktu yang zonanya tidak diketahui dibiarkan apa adanya. `super-timeline` membuat satu peristiwa dari `Time`
setiap catatan, diberi label sesuai apa yang dicatat Defender, seperti `Defender detection added`,
`Defender scanned files for a process`, atau `Process created (Defender behavior monitoring)`. Waktu tanpa
offset hanya menjadi peristiwa dengan `--assume-offset`.

## Strategi investigasi { #investigation-strategy }

1. Daftarkan deteksi (`DetectionAdd`, `DetectionEvent`), ancaman dan path-nya, serta tindakan yang diambil
   terhadapnya (`DetectionClean`, `ThreatAction`). Bandingkan dengan
   [riwayat deteksi](defender-history.md): log dapat menyimpan deteksi yang berkas riwayatnya sudah hilang.
2. Baca baris perintah `Threat` dan `Lowfi`: Defender melaporkan baris perintah yang mencurigakan, seperti
   dumping kredensial atau penjadwalan task. Laporan fidelitas rendah (`Lowfi`) tidak memblokir apa pun.
3. Daftarkan program dalam entri `EstimatedImpact` dan `BmTelemetry`: masing-masing sedang berjalan pada saat
   itu, dengan ID prosesnya. Cari alat yang tidak meninggalkan jejak lain.
4. Gunakan nilai SHA-1 dan SHA-256 dari entri `SdnQuery` dan `BmTelemetry` sebagai indikator, lalu cari nilai
   tersebut di log komputer lain.
5. Periksa entri `Exclusion` dan `ProcessExclusion` untuk path yang bukan milik Defender sendiri: pengecualian
   yang ditambahkan penyerang membuat alat-alatnya tidak dipindai.
6. Cocokkan dengan log peristiwa Defender, Prefetch, Amcache, dan Jurnal USN.

## Versi yang diuji { #tested-versions }

Pengujian menggunakan berkas publik dan menghitung entri dalam teks log itu sendiri:

- Log perlindungan dari Windows 10 dan Windows Server 2022 setelah APT Simulator dijalankan, serta log dari CTF
  Belkasoft, dari DFIRArtifactMuseum. Parser membaca setiap baris yang dibaca `mplog_parser` milik Intrinsec
  dari ketiga log perlindungan, ditambah entri yang terlewat olehnya (baris `DETECTION_ADD#1` yang bernomor,
  peristiwa deteksi dari sumber lain, lebih banyak pemindaian yang gagal, dan pemindaian EMS).
- Satu log deteksi dari CTF yang sama, dan satu log deteksi kosong.
- Log perlindungan yang ditulis untuk pengujian parser dalam bentuk baris yang didokumentasikan CrowdStrike,
  Intrinsec, dan artefacts.help, dengan entri yang tidak ada di log publik.
- Blok yang terpotong, byte terakhir yang ganjil dalam UTF-16, dan berkas lain di folder `Support`.

## Detail lebih lanjut { #further-details }

- [Riwayat Deteksi Defender](defender-history.md): satu berkas untuk setiap deteksi
- [Karantina Defender](defender-quarantine.md): berkas yang dikarantina
- [CrowdStrike: How to Use Microsoft Protection Logging for Forensic Investigations](https://www.crowdstrike.com/en-us/blog/how-to-use-microsoft-protection-logging-for-forensic-investigations/)
- [mplog_parser Intrinsec](https://github.com/Intrinsec/mplog_parser)
- [ys-defender-history-parser](https://github.com/Yamato-Security/ys-defender-history-parser)
