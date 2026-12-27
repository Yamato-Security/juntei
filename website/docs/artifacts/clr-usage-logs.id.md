# Log Penggunaan .NET CLR { #net-clr-usage-logs }

## Apa yang dicatat log { #what-the-log-records }

Runtime .NET Framework 4 (CLR) menyimpan sebuah log teks kecil untuk setiap program yang dijalankannya, agar Auto
NGen, yaitu [tugas native image](https://learn.microsoft.com/en-us/dotnet/framework/tools/ngen-exe-native-image-generator#native-image-task),
dapat mengompilasi native image dari pustaka yang digunakan program. Log tersebut dinamai menurut berkas image
program dan disimpan di profil akun yang menjalankannya:

```text
C:\Users\analyst\AppData\Local\Microsoft\CLR_v4.0\UsageLogs\QuillSorter.exe.log
```

Baris-barisnya mencantumkan konteks binding dan assembly dari global assembly cache (GAC) yang dimuat oleh program:

```text
1,"fusion","GAC",0
1,"WinRT","NotApp",1
3,"System, Version=4.0.0.0, Culture=neutral, PublicKeyToken=b77a5c561934e089","C:\WINDOWS\assembly\NativeImages_v4.0.30319_64\System\d973369fb896a5260fd1c55d1660e08d\System.ni.dll",0
2,"Microsoft.Activities.Build, Version=4.0.0.0, Culture=neutral, PublicKeyToken=31bf3856ad364e35",0
2,"C:\WINDOWS\system32\WinMetadata\Windows.Data.winmd",1
```

- **`1`** mendeklarasikan sebuah konteks binding beserta nomor yang dipakai baris lain untuk merujuknya. Log program
  desktop diawali dengan `fusion`/`GAC` (0) dan `WinRT`/`NotApp` (1).
- **`3`** adalah assembly yang dimuat runtime dari native image-nya, beserta path image tersebut.
- **`2`** adalah assembly yang dimuat tanpa native image. Dalam konteks `WinRT`, baris ini berisi path berkas metadata
  Windows Runtime.

Log dinamai menurut prosesnya, bukan menurut kode .NET-nya: program native yang menjadi host runtime, seperti
`powershell.exe`, mendapat log dengan namanya sendiri. Yang tidak dicantumkan adalah program itu sendiri, `mscorlib`,
DLL privat yang dimuat dari folder program atau dengan `Assembly.LoadFrom`, assembly yang dimuat dari byte, dan
assembly sumber daya khusus budaya.

<span class="evidence-strength">Kesimpulan terbaik:</span> sebuah program .NET Framework dengan nama berkas image ini
berjalan sebagai akun pemilik profil ini, dan runtime-nya berhenti secara normal setidaknya sekali. Baris-barisnya
mencantumkan assembly GAC dari eksekusi yang terakhir menulis berkas tersebut. Log tidak berisi path, baris perintah,
hash, maupun waktu.

## Kapan runtime menulis dan menghapus log { #when-the-runtime-writes-and-deletes-a-log }

Aturan berikut berasal dari pengujian di Windows 11 (versi 26H2, ARM64) dengan `clr.dll` 4.8.10011.0 milik runtime,
dalam build x64, x86, dan ARM64, serta dari kode build tersebut.

- **Hanya saat runtime berhenti secara normal.** Log ditulis sekali, saat `Main` selesai atau program memanggil
  `Environment.Exit`. Program yang berakhir dengan unhandled exception atau `Environment.FailFast`, atau yang
  dimatikan paksa, tidak menulis log, dan log program yang sedang berjalan baru muncul setelah program itu keluar.
- **Paling banyak sekali setiap 24 jam.** Saat mulai dan sekali lagi sebelum menulis, runtime membaca waktu tulis
  terakhir log yang sudah ada. Jika log ditulis kurang dari 24 jam sebelumnya, eksekusi tersebut membiarkannya tidak
  berubah.
- **Seluruh berkas diganti.** Eksekusi berikutnya menulis log baru menimpa log lama. Berkas tetap mempertahankan waktu
  pembuatannya, dan baris-barisnya hanya berasal dari eksekusi terakhir.
- **Tidak ada yang melebihi 32 KiB.** Baris-baris disimpan dalam buffer 32 KiB. Eksekusi yang barisnya tidak muat sama
  sekali tidak menulis log. Dalam pengujian, program yang memuat 440 assembly GAC menulis log sebesar 28.985 byte,
  sedangkan program yang memuat 500 tidak menulis log apa pun.
- **Pada build ini, hanya dengan sebuah nilai registry.** Build yang diuji hanya menulis log jika nilai DWORD
  `AllowPotentiallyInsecureAutoNgenBehaviors` bernilai 1 di `HKLM\SOFTWARE\Microsoft\.NETFramework`
  (`HKLM\SOFTWARE\WOW6432Node\Microsoft\.NETFramework` untuk program 32-bit). Tanpa nilai itu, tidak ada log yang
  ditulis. Riset publik dari tahun 2021 menjelaskan adanya log di komputer dengan pengaturan default, sehingga build
  yang lebih lama menulisnya tanpa nilai ini. Log yang ditulis sebelum pembaruan tetap ada sampai dihapus. Sejak kapan
  runtime mewajibkan nilai tersebut belum diuji.
- **Pengaturan lain.** Pengaturan runtime `NGenAssemblyUsageLog` (nilai string di
  `HKLM\SOFTWARE\Microsoft\.NETFramework` atau `HKCU\SOFTWARE\Microsoft\.NETFramework`, atau variabel lingkungan
  `COMPlus_NGenAssemblyUsageLog`) menggantikan folder profil: dengan `C:\Temp\ulog`, log ditulis ke
  `C:\Temp\ulog\Microsoft\CLR_v4.0\UsageLogs`. Riset publik melaporkan bahwa folder yang tidak ada berarti tidak ada
  log sama sekali. Menurut kode runtime, nilai kebijakan `OptimizeUsedBinaries` yang diatur ke 0 di
  `HKLM\SOFTWARE\Microsoft\.NETFramework\NGen\Policy\v4.0` dan pengaturan runtime `UseLegacyJit` yang diatur ke 1 juga
  mematikan pencatatan log (belum diuji).
- **Dihapus setelah 30 hari.** Menurut kode `NGenTask.exe`, yang dijalankan oleh scheduled task
  `.NET Framework NGEN v4.0.30319`, tugas tersebut membaca log lalu menghapus log yang waktu tulis terakhirnya lebih
  dari 30 hari yang lalu, atau lebih lama dari jumlah hari pada nilai kebijakan `MinDaysInDisuse` di bawah
  `HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\SpaceManagement`. Tugas ini memproses profil akun yang
  menjalankannya atau semua profil di komputer. Hal ini belum diuji. Log yang lebih lama tetap ada jika tugas tersebut
  belum memproses profilnya.

## Lokasi dan pengumpulan { #location-and-collection }

```text
C:\Users\<user>\AppData\Local\Microsoft\CLR_v4.0\UsageLogs\<program>.log
C:\Users\<user>\AppData\Local\Microsoft\CLR_v4.0_32\UsageLogs\<program>.log
C:\Users\<user>\AppData\Local\Microsoft\CLR_v4.0_ARM64\UsageLogs\<program>.log
C:\Users\<user>\AppData\Local\Packages\<package>\AC\Microsoft\CLR_v4.0\UsageLogs\<program>.log
C:\Windows\System32\config\systemprofile\AppData\Local\Microsoft\CLR_v4.0\UsageLogs\<program>.log
C:\Windows\SysWOW64\config\systemprofile\AppData\Local\Microsoft\CLR_v4.0_32\UsageLogs\<program>.log
C:\Windows\ServiceProfiles\LocalService\AppData\Local\Microsoft\CLR_v4.0\UsageLogs\<program>.log
C:\Windows\ServiceProfiles\NetworkService\AppData\Local\Microsoft\CLR_v4.0_32\UsageLogs\<program>.log
```

Runtime menulis di bawah folder `LOCALAPPDATA` milik proses, sehingga profil tersebut adalah akun yang menjalankan
program. Nama folder menunjukkan runtime-nya: `CLR_v4.0` untuk x64, `CLR_v4.0_32` untuk x86, dan `CLR_v4.0_ARM64`
untuk ARM64. Di Windows ARM64, program AnyCPU atau x64 berjalan di runtime x64 melalui emulasi dan menulis ke
`CLR_v4.0`, sedangkan Windows PowerShell ARM64 native menulis ke `CLR_v4.0_ARM64`. Program 32-bit yang berjalan
sebagai SYSTEM menulis ke salinan `SysWOW64` dari profil sistem, karena Windows mengalihkan akses berkasnya.
Aplikasi terpaket menyimpan log-nya di bawah folder `AC` milik paketnya (belum diuji).

Kumpulkan folder `AppData\Local\Microsoft\CLR_*` dari setiap profil, termasuk profil sistem dan profil layanan.
Masukan direktori dan `auto-parse` membaca setiap berkas `.log` di folder `UsageLogs` di dalam folder `CLR_*`, di
profil atau folder mana pun berkas itu berada. `ngen.log`, yang terletak di samping `UsageLogs`, adalah log milik
tugas NGen sendiri dan tidak dibaca.

## Membaca waktu { #reading-the-times }

Log tidak berisi waktu, dan Juntei tidak mengambil waktu apa pun dari sistem berkas. Baca waktu berkas log dari
`$MFT` (`parse-ntfs mft`) dan Jurnal USN (`parse-ntfs usn-journal`):

- **Waktu pembuatan:** penghentian normal pertama yang tercatat untuk nama program ini di folder ini. Jika log
  dihapus lalu ditulis lagi, misalnya setelah dihapus oleh tugas NGen, waktu ini adalah eksekusi pertama setelah itu.
- **Waktu modifikasi terakhir:** eksekusi yang menulis baris-baris saat ini, setidaknya 24 jam setelah penulisan
  sebelumnya.
- **Eksekusi di antaranya:** eksekusi dalam 24 jam setelah sebuah penulisan, eksekusi yang berakhir secara tidak normal, dan
  eksekusi yang memuat terlalu banyak assembly tidak meninggalkan jejak di berkas. Waktu pembuatan dan modifikasi yang
  berselisih kurang dari satu detik berarti hanya satu eksekusi tercatat yang menulis berkas tersebut.
- **Waktunya adalah akhir eksekusi.** Runtime menulis log saat program berhenti, jadi program dimulai lebih awal,
  beberapa detik atau bahkan beberapa hari sebelumnya.
- **Record Jurnal USN** untuk berkas tersebut menunjukkan kapan berkas dibuat dan ditulis ulang, selama jurnal masih
  menyimpannya, termasuk penulisan yang tidak lagi terlihat dari waktu berkas saat ini.

Waktu akses bukanlah waktu eksekusi.

## Peringatan bagi analis { #analyst-cautions }

- **Nama hanyalah nama berkas image.** Salinan yang diganti namanya mendapat log dengan nama barunya, dan program
  bernama sama dari folder yang berbeda berbagi satu log. Log tidak memberikan path atau hash.
- **Profil menunjukkan akun, bukan orangnya.** Layanan dan scheduled task yang berjalan sebagai SYSTEM, LocalService,
  atau NetworkService menulis ke profil akun-akun tersebut. Program yang dijalankan sebagai pengguna lain menulis ke
  profil pengguna itu.
- **Tidak adanya log tidak membuktikan banyak hal.** Program itu mungkin tidak menggunakan .NET Framework, mungkin
  dimatikan paksa atau crash, mungkin berjalan dalam 24 jam setelah eksekusi tercatat sebelumnya, mungkin memuat terlalu
  banyak assembly, atau mungkin berjalan di build yang hanya menulis log dengan
  `AllowPotentiallyInsecureAutoNgenBehaviors`. Tugas NGen, pengguna, atau alat pembersih mungkin telah menghapus log
  tersebut, dan pengaturan runtime di atas dapat mematikan pencatatan log.
- **Baris-barisnya berasal dari eksekusi tercatat yang terakhir.** Eksekusi sebelumnya mungkin memuat assembly lain.
- **Program bawaan Windows juga menulis log.** Log dari program dan host .NET yang disertakan dengan Windows, seperti
  `powershell.exe.log`, umum ditemukan.
- **Log dapat diubah.** Setiap log adalah berkas teks di profil milik akun itu sendiri.

## Mengurai dengan Juntei { #parse-with-juntei }

```text
Usage: juntei parse-file clr-usage-logs <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find CLR usage logs
  -f, --file <FILE>      Parse one log

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json or jsonl
  -C, --clobber             Overwrite an existing output
```

```bash
juntei parse-file clr-usage-logs -d evidence/ -o clr-usage-logs.csv
juntei parse-file clr-usage-logs -d evidence/ -t jsonl | jq 'select(.User == "SYSTEM")'
juntei parse-file clr-usage-logs -f Users/analyst/AppData/Local/Microsoft/CLR_v4.0/UsageLogs/powershell.exe.log -t json
```

CSV adalah format berkas bawaan. Dengan `-t csv`, `-t json`, atau `-t jsonl` tanpa `-o`, catatan ditulis ke
stdout. Tanpa kedua opsi tersebut, hanya ringkasan yang ditampilkan: log, baris assembly, folder runtime, pengguna,
dan program. Tambahkan `-C` untuk menimpa keluaran yang sudah ada. Keluaran tidak pernah ditulis menimpa salah satu
berkas masukan, bahkan dengan `-C`.

Juntei menulis satu catatan per log, sesuai urutan path. Satu log adalah satu catatan dari eksekusi yang terakhir
menulisnya: nama berkas memberikan programnya, dan folder memberikan pengguna serta runtime-nya. Baris-barisnya
menjadi daftar. Satu catatan per baris akan mengulang program dan pengguna di setiap baris keluaran dan membuat
program yang memuat banyak assembly tampak seperti banyak peristiwa.

Dengan `-f`, berkas apa pun dibaca sebagai log penggunaan. Pengguna dibaca dari folder di atas berkas dalam path
absolutnya, sehingga log yang diberikan dengan `-f` tetap mempertahankan penggunanya. Kerusakan tidak menghentikan
proses: berkas kosong, berkas berisi byte NUL, baris terakhir yang terpotong, padding NUL, teks UTF-16 atau byte
order mark (yang tidak ditulis oleh runtime), jeda baris LF, byte yang bukan UTF-8, jenis baris yang tidak dikenal,
baris yang salah format, dan rujukan ke konteks yang tidak dideklarasikan tetap mempertahankan apa yang dapat dibaca,
dan `Problems` menyebutkan apa yang salah. Berkas dibaca hingga 1 MiB.

## Field keluaran { #output-fields }

| Field | Interpretasi |
|---|---|
| `ExecutableName` | Nama berkas log tanpa `.log`: nama berkas image program, seperti `powershell.exe`. |
| `User` | Akun yang profilnya menyimpan log: nama folder di bawah `Users` atau `ServiceProfiles`, atau `SYSTEM` untuk profil sistem (`SYSTEM (SysWOW64)` untuk salinan 32-bit-nya). Kosong bila log tidak berada di bawah `AppData\Local` sebuah profil. |
| `UserSource` | `ProfilePath` bila `User` dibaca dari folder, kosong jika tidak. |
| `Package` | Folder paket untuk log aplikasi terpaket (`Packages\<package>\AC`). |
| `Architecture` | `x64`, `x86`, atau `ARM64`, yaitu runtime yang menulis ke folder tersebut. |
| `RuntimeFolder` | `CLR_v4.0`, `CLR_v4.0_32`, `CLR_v4.0_ARM64`, atau nama folder `CLR_` lainnya. |
| `AssemblyCount` | Jumlah baris assembly (`2` dan `3`). |
| `NativeImageCount` | Jumlah assembly yang dimuat dari native image (baris `3`). |
| `AssemblyNames` | Nama sederhana assembly (atau nama berkas metadata), sesuai urutan dalam log. |
| `Assemblies` | Nama tampilan assembly (atau path berkas metadata) sebagaimana tertulis. |
| `NativeImages` | Path native image dari baris `3`. |
| `Contexts` | Konteks binding: `0: fusion, GAC; 1: WinRT, NotApp`. |
| `SourceFile` | Log, relatif terhadap direktori masukan. |
| `Problems` | Berkas kosong atau rusak, encoding lain, baris yang salah format, konteks yang tidak dideklarasikan, atau native image dengan arsitektur yang berbeda dari folder. Jangan disembunyikan. |

CSV menggabungkan daftar dengan `; `. Dalam JSON dan JSONL, `AssemblyNames`, `NativeImages`, dan `Problems` adalah
daftar string, `Assemblies` adalah daftar objek dengan `Line`, `Assembly`, `Name`, `Version`, `Culture`,
`PublicKeyToken`, `NativeImage`, dan `Context` (nomor konteks), dan `Contexts` adalah daftar objek dengan `Line`,
`ID`, `Binder`, dan `Scope`. Nilai kosong adalah `null`.

## Perilaku timeline { #timeline-behavior }

`auto-parse` menyimpan catatan sebagai `ProcessExecution/CLRUsageLogs.csv` (atau `.json`/`.jsonl`) dan
menambahkannya ke timeline gabungan `-j`. `super-timeline` tidak membuat peristiwa dari catatan ini, karena log
tidak berisi waktu; catatan tetap ada di input yang diurai. Untuk menempatkan sebuah log di timeline, gunakan record
`$MFT` dan Jurnal USN untuk berkasnya.

## Strategi investigasi { #investigation-strategy }

1. Daftarkan program per pengguna, lalu cari nama yang bukan program .NET bawaan Windows atau yang berjalan sebagai
   akun yang tidak Anda duga.
2. Baca nama assembly: nama-nama ini menunjukkan pustaka .NET yang digunakan sebuah program, seperti
   `System.Management.Automation` (mesin PowerShell), `System.DirectoryServices`, atau `System.Net.Http`.
3. Temukan waktu pembuatan dan modifikasi setiap log serta record Jurnal USN-nya dengan `parse-ntfs mft` dan
   `parse-ntfs usn-journal`.
4. Bandingkan nama-nama tersebut dengan [Prefetch](prefetch.md), [Amcache](amcache.md), [BAM](bam.md), dan peristiwa
   pembuatan proses (Security 4688 atau Sysmon 1) untuk menemukan path program dan waktu eksekusi lainnya.

## Versi yang diuji { #tested-versions }

Pengujian menggunakan log yang ditulis runtime di VM lab Windows 11 versi 26H2 (build 26300, ARM64) dengan
`clr.dll` 4.8.10011.0, untuk program uji kecil dengan nama rekaan dan untuk Windows PowerShell. Program-program itu
dijalankan dari sesi WinRM, sesi pengguna yang sedang login, network share, dan `%TEMP%`, sebagai SYSTEM,
LocalService, dan NetworkService, serta di runtime x64, x86, dan ARM64. Program-program itu berakhir secara normal
dan tidak normal, dijalankan lagi dalam 24 jam dan setelah 24 jam, dan memuat dari 3 hingga lebih dari 500 assembly
GAC. Log sintetis mencakup berkas yang rusak dan dikonversi serta folder aplikasi terpaket. Pembaca Python terpisah
memberikan nilai yang sama di setiap field dari setiap log. Lihat
[Validasi parser](../resources/validation.md#net-clr-usage-logs).

## Detail lebih lanjut { #further-details }

- [Prefetch](prefetch.md), [Amcache](amcache.md), dan [BAM](bam.md): jejak lain dari program yang berjalan
- [Master File Table ($MFT)](mft.md) dan [Jurnal USN](usn-journal.md): waktu berkas log
- [Microsoft: Ngen.exe dan tugas native image](https://learn.microsoft.com/en-us/dotnet/framework/tools/ngen-exe-native-image-generator#native-image-task)
- [bohops: Investigating .NET CLR Usage Log Tampering Techniques For EDR Evasion](https://bohops.com/2021/03/16/investigating-net-clr-usage-log-tampering-techniques-for-edr-evasion/)
