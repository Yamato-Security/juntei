# Analisis Kebijakan Grup { #group-policy-analysis }

Penyerang yang menguasai sebuah domain sering memakai Kebijakan Grup untuk menjangkau semua komputer sekaligus:
tugas terjadwal langsung (immediate scheduled task), skrip startup, atau administrator lokal baru di dalam sebuah GPO
akan berjalan di setiap komputer yang dikenai GPO tersebut pada refresh kebijakan berikutnya. `juntei gpo-analysis`
merekonstruksi Kebijakan Grup secara offline dari `ntds.dit` milik domain controller, bersama SYSVOL dan komputer
yang dikumpulkan bila Anda memilikinya, untuk menjawab:

- GPO apa saja yang ada, mana yang berubah, kapan setiap pengaturan berubah, dan di domain controller mana;
- apa yang dilakukan GPO tersebut (tugas terjadwal, skrip, grup lokal, layanan, nilai registry, hak pengguna);
- di mana GPO ditautkan, dan siapa yang boleh mengeditnya;
- siapa saja yang dikenainya, dan apa yang menurut setiap komputer yang dikumpulkan telah diterapkannya;
- apa yang ada di satu sumber tetapi tidak ada di sumber lain (GPO yang hanya ada di SYSVOL, link ke GPO yang tidak
  ada, GPO yang hanya ada di log transaksi database yang dirty).

[Panduan Kebijakan Grup](../artifacts/group-policy-ad.md) menjelaskan buktinya, setiap tabel, dan sejauh mana setiap nilai
dapat dipercaya.

## Penggunaan { #usage }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei gpo-analysis -f <NTDS.DIT> -o <DIR> [OPTIONS]

Input:
  -d, --directory <DIR>  Evidence directory: its ntds.dit databases, SYSVOL and collected computers are used
  -f, --file <FILE>      File path to one ntds.dit (the transaction logs beside it are searched as well)
      --sysvol <DIR>     SYSVOL: a Policies folder, the SYSVOL folder or a collection holding it
      --hosts <DIR>      Collected computers whose registry and Group Policy cache confirm what applied
      --no-log-replay    Read ntds.dit without replaying logs. Still search the logs for GPO GUIDs

Output:
  -o, --output <DIR>        Directory to save the tables in
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl
  -C, --clobber             Overwrite files when saving
      --affected-limit <N>  Save at most this many Affected rows per GPO (the counts in GPOs stay complete)
      --no-affected         Leave out the Affected table (the counts in GPOs stay complete)

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

## Contoh { #examples }

```bash
# A domain controller's database alone
juntei gpo-analysis -f DC01/C/Windows/NTDS/ntds.dit -o gpo

# With SYSVOL and the collected computers
juntei gpo-analysis -f DC01/C/Windows/NTDS/ntds.dit --sysvol DC01/C/Windows/SYSVOL --hosts collection/ -o gpo

# A collection: the databases, SYSVOL and the computers are found in it
juntei gpo-analysis -d collection/ -o gpo -t jsonl

# A large domain: keep every count, save at most 1,000 Affected rows per GPO
juntei gpo-analysis -f ntds.dit -o gpo --affected-limit 1000
```

## Masukan { #inputs }

- `-f` membaca satu berkas `ntds.dit` dan mencari log transaksi serta checkpoint-nya.
- `-d` membaca setiap `ntds.dit` di bawah direktori tersebut (satu subfolder keluaran per database bila ada
  beberapa), folder GPO di SYSVOL (`Policies\{GUID}`, juga di bawah `SYSVOL_DFSR`), dan setiap komputer yang
  dikumpulkan, yang ditemukan dengan cara yang sama seperti `auto-parse` menemukannya.
- `--sysvol` menunjuk SYSVOL bila letaknya di tempat lain: folder `Policies`, folder `SYSVOL`, atau koleksi yang
  memuatnya. Salinan di folder privat DFS Replication (`DfsrPrivate`) ikut dibaca dan diberi label sebagai salinan
  tersebut.
- `--hosts` menunjuk koleksi komputer. Juntei membaca hive `SOFTWARE` setiap komputer, `NTUSER.DAT` para penggunanya,
  cache Kebijakan Grup-nya, dan kebijakan lokalnya (`System32\GroupPolicy`), dengan log transaksi hive diputar ulang.

`auto-parse` mengikuti jalur SYSVOL yang tercatat di `Netlogon\Parameters\SysVol` meskipun `ntds.dit` dan SYSVOL berada di drive yang berbeda. Pilih folder yang berisi volume-volume domain controller tersebut. `gpo-analysis -d` mencantumkan salinan lain di `Files` dan `Settings` serta menjelaskan alasan pengecualian di `Problems`. Untuk membandingkan pasangan tertentu, gunakan `-f` bersama `--sysvol`.

Berkas kebijakan dan status Kebijakan Grup komputer dibaca dengan parser `parse-file group-policy` dan
`parse-registry group-policy`; lihat
[panduan Kebijakan Grup tentang berkas dan status di registri](../artifacts/group-policy.md).

Tidak ada yang didekripsi: hash kata sandi dan kunci enkripsi database tidak pernah dibaca, dan `cpassword` pada
Preferensi Kebijakan Grup hanya dilaporkan keberadaannya, tanpa nilainya. Masukan hanya dibaca, dan direktori keluaran
harus berada di luarnya.

## Tabel keluaran { #output-tables }

Setiap eksekusi menulis 13 tabel yang sama, `GPO-<Table>.csv` (atau `.json` atau `.jsonl`), meskipun ada tabel yang
kosong (hanya tabel Affected yang dapat dihilangkan bila diminta):

| Tabel | Satu baris per |
|---|---|
| `GPOs` | GPO: status, versi, ekstensi, filter WMI, pemilik, waktu perubahan terakhir setiap atribut penting, link, jumlah akun yang dikenainya, perbandingan dengan SYSVOL dan host, tag |
| `Links` | Entri `gPLink` pada domain, OU, atau site: urutan link, enabled, enforced, block inheritance, apakah klien menerapkannya, dan kapan link container terakhir berubah |
| `Permissions` | Entri DACL sebuah GPO, dan pemiliknya: Apply Group Policy, Read, hak yang memungkinkan pengeditan GPO, dan editor yang bukan editor default |
| `WMIFilters` | Filter WMI: nama, pembuat, kueri, waktu, GPO yang menggunakannya |
| `Affected` | Bagian GPO (komputer atau pengguna) dan pengguna atau komputer yang dikenainya (atau yang dikecualikan oleh entri deny), dengan link, rantai grup yang memberikannya, perkiraan filter WMI, dan konfirmasi dari host |
| `Changes` | Atribut sebuah GPO, container yang menautkan (`gPLink`, `gPOptions`), atau filter WMI, dari metadata replikasi: kapan terakhir berubah, versinya, dan domain controller asalnya |
| `Settings` | Record `parse-file group-policy` untuk folder GPO di SYSVOL, di cache Kebijakan Grup sebuah komputer, atau di kebijakan lokal, beserta nama GPO dan tag |
| `Files` | Berkas di folder-folder tersebut, dengan ukuran, waktu sebagaimana ditemukan, dan SHA-256 |
| `AppliedOnHosts` | GPO yang dicantumkan oleh komputer yang dikumpulkan sebagai diterapkan atau ditolak, untuk komputer itu atau untuk seorang pengguna |
| `Orphans` | GUID GPO yang ditemukan di satu sumber tetapi tidak ada di sumber lain |
| `TransactionLogs` | Berkas dari set log transaksi di sebelah database |
| `TransactionLogHits` | GUID GPO yang ditemukan di sebuah log transaksi |
| `Problems` | Masalah yang ditemui: status database, log yang hilang, record yang rusak, berkas yang tidak dapat dibaca |

## Alur kerja investigasi { #investigation-workflow }

1. Baca `GPO-Problems` terlebih dahulu. Database dalam status dirty shutdown bisa saja tidak memuat perubahan
   terbarunya: lihat [Database yang dirty](#a-dirty-database).
2. Di `GPOs`, urutkan berdasarkan `Created`, `Changed`, dan kolom `*Changed` untuk menemukan GPO yang baru dibuat dan
   yang baru saja berubah. Baca `Tags`: `VersionMismatch`, `UnexpectedEditor`, `UnregisteredExtension`,
   `VersionZeroWithSettings`, `InTransactionLog`, dan `NoSysvolFolder` patut diperiksa.
3. Di `Changes`, ikuti atribut yang penting (`gPLink` sebuah container, `versionNumber`,
   `nTSecurityDescriptor`, `gPCMachineExtensionNames`) beserta domain controller yang membuat setiap
   perubahan.
4. Di `Permissions`, cari baris `UnexpectedEditor`: akun yang dapat mengedit GPO tetapi bukan editor default.
5. Di `Settings`, filter berdasarkan tag `ImmediateTask`, `ScheduledTask`, `Script`,
   `LocalAdminChange`, `cpassword`, `UserRight`, `Autostart`, dan `DefenderPolicy`, lalu bandingkan
   `Changed` dengan waktu di `Changes`.
6. Di `Orphans` dan `TransactionLogHits`, cari GPO yang hanya diketahui oleh SYSVOL, sebuah komputer, atau log
   transaksi.
7. Di `Affected`, lihat siapa yang dikenai sebuah GPO, lalu konfirmasikan dengan `HostEvidence` dan
   `AppliedOnHosts`, serta dengan log peristiwa Kebijakan Grup di komputer-komputer tersebut (dianalisis dengan
   [Hayabusa](https://github.com/Yamato-Security/hayabusa)).
8. Buat [linimasa gabungan](super-timeline.md) untuk menempatkan pembuatan GPO, perubahan link, dan perubahan
   preferensi di antara bukti lainnya.

## Batas interpretasi { #interpretation-limits }

- Keanggotaan grup, status akun, dan link menggambarkan kondisi saat salinan database dibuat, bukan saat sebuah GPO
  diterapkan.
- Metadata replikasi hanya memberikan perubahan terakhir setiap atribut, beserta versinya (berapa kali atribut itu
  berubah).
- Site komputer tidak dicatat di partisi domain: link site didaftar tetapi tidak di-resolve, sehingga GPO yang
  ditautkan ke site tidak memiliki baris `Affected`.
- Pemrosesan loopback tidak di-resolve. Pengaturan loopback diberi tag `Loopback` di `Settings`.
- Filter WMI diperkirakan dari objek komputer hanya untuk kueri sederhana pada `Win32_OperatingSystem` dan
  `Win32_ComputerSystem`; hasilnya menyatakan hal itu, dan pengguna mendapat `Unknown`. Perkiraan `Fail` tetap
  mempertahankan barisnya.
- Security filtering memodelkan akun, grupnya (bersarang, grup primer), Everyone, Authenticated Users dan, untuk
  domain controller, ENTERPRISE DOMAIN CONTROLLERS serta grup BUILTIN milik domain. SID sesi logon (INTERACTIVE,
  NETWORK, This Organization) tidak dimodelkan.
- Klien biasanya hanya memproses ekstensi sisi klien yang namanya tercantum di daftar ekstensi AD milik GPO; GPO yang
  SYSVOL-nya memuat pengaturan untuk ekstensi yang tidak tercantum mungkin tidak pernah berjalan. Bukti dari host dan
  log peristiwa Kebijakan Grup yang menentukannya.
- Domain controller yang juga merupakan katalog global menyimpan salinan hanya-baca dari domain lain di forest, yang
  hanya memuat atribut dari partial attribute set. GPO, container, dan link domain tersebut didaftar dengan
  `PartialReplica` diisi, tetapi tidak dibandingkan dengan SYSVOL maupun dengan komputer, dan pengguna serta
  komputernya tidak di-resolve. Analisis setiap domain dengan database dari salah satu domain controller milik domain
  itu sendiri.
- Setiap domain memiliki Default Domain Policy dan Default Domain Controllers Policy sendiri, dengan GUID yang sama di
  setiap domain, sehingga folder GPO dan entri komputer dicocokkan berdasarkan domain dan GUID.
  `SYSVOL\domain\Policies` dianggap sebagai domain milik domain controller itu sendiri; `SYSVOL\<domain>\Policies`
  dan `sysvol\<domain>\Policies` di cache menyebutkan nama domainnya. Entri sebuah komputer mengambil domainnya dari
  `DSPath` milik GPO, path SYSVOL-nya, atau link-nya, dan jika tidak ada, dari DN komputer itu sendiri. Entri untuk
  domain yang tidak dimuat sepenuhnya oleh database didaftar di `AppliedOnHosts` sebagai
  `Other domain (not analyzed)`; entri tersebut tidak dihitung dan bukan orphan.

## Database yang dirty { #a-dirty-database }

Perubahan Kebijakan Grup terbaru mungkin hanya ada di log. Juntei memeriksa folder yang ditentukan oleh registri domain controller (`NTDS\Parameters`) terlebih dahulu, lalu folder yang memuat `ntds.dit` (biasanya `Windows\NTDS`). Jika tidak ada konfigurasi registri yang cocok, Juntei juga dapat menggunakan `Windows\Logs`. Juntei memutar ulang log di memori dan tidak mengubah bukti. Jika pemutaran ulang tidak aman atau Anda menggunakan `--no-log-replay`, Juntei membaca halaman asli. Pencarian GUID GPO di log tetap berjalan. GUID saja tidak membuktikan bahwa transaksi telah dikomit.

Untuk mendapatkan salinan yang konsisten, pulihkan salinan seluruh folder di komputer Windows. Jangan pernah
menjalankan ini pada bukti asli:

```bat
:: a copy of the NTDS folder: ntds.dit, every edb*.log and edb.chk
esentutl /mh C:\Case\NTDS\ntds.dit
esentutl /r edb /l C:\Case\NTDS /s C:\Case\NTDS /d C:\Case\NTDS
esentutl /mh C:\Case\NTDS\ntds.dit
```

Dump header yang kedua harus menyatakan `State: Clean Shutdown`. Setelah itu jalankan `gpo-analysis` pada salinan yang
telah dipulihkan. Jika log tidak dikumpulkan, perubahan yang hanya tersimpan di log tersebut tidak dapat diperoleh
kembali dengan metode ini.

## Di auto-parse dan super-timeline { #in-auto-parse-and-super-timeline }

[`auto-parse`](auto-parse.md) menjalankan `gpo-analysis` pada setiap komputer yang dikumpulkan yang memiliki
`ntds.dit`, dengan `--hosts` diatur ke seluruh bukti, sehingga setiap komputer yang dikumpulkan mengonfirmasi apa yang
diterapkan. Tabel-tabelnya berada di `LateralMovement` sebagai `GPO-<Table>.csv` (JSON di
`LateralMovement/GPO/`), beserta `GPO-logs.txt`. [`super-timeline`](super-timeline.md) memberi label pada pembuatan
dan perubahan GPO dan filter WMI serta perubahan terakhir setiap atribut. Penyuntingan preferensi dan pemrosesan
Kebijakan Grup di setiap komputer berasal dari berkas kebijakan dan status registri yang juga diurai `auto-parse`
untuk setiap komputer.
