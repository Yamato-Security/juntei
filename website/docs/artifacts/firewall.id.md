# Log Windows Firewall { #windows-firewall-logs }

## Apa yang dicatat log { #what-the-log-records }

Bila pencatatan diaktifkan, Windows Firewall menulis log teks: satu baris untuk setiap koneksi yang
diizinkannya atau paket yang dibuangnya. Setiap baris memuat protokol, alamat dan port sumber dan tujuan, arah,
ukuran paket, serta detail TCP atau ICMP. Versi Windows 11 terbaru menambahkan ID proses pemilik socket. Log ini
tidak bergantung pada log peristiwa Security dan Sysmon, sehingga dapat menunjukkan aktivitas jaringan di
komputer tempat log tersebut dinonaktifkan, dihapus, atau tidak pernah dikumpulkan.

Log diawali header bergaya W3C, dan baris `#Fields` menyebutkan field dari setiap baris sesudahnya:

```text
#Version: 1.5
#Software: Microsoft Windows Firewall
#Time Format: Local
#Fields: date time action protocol src-ip dst-ip src-port dst-port size tcpflags tcpsyn tcpack tcpwin icmptype icmpcode info path pid

2026-12-26 22:59:39 ALLOW TCP 192.0.2.8 192.0.2.10 50438 5985 0 - 0 0 0 - - - RECEIVE 4
2026-12-26 22:59:47 INFO-EVENTS-LOST - - - - - - - - - - - - 495 -
```

Windows Vista hingga Windows 10 menulis daftar yang sama tanpa `pid`. Juntei membaca setiap baris menurut baris
`#Fields` di atasnya, sehingga dapat membaca kedua tata letak, daftar field dengan urutan lain, dan field yang
tidak ditulis Windows.

- **`ALLOW`**: firewall mengizinkan sebuah koneksi. Windows mencatatnya sekali, saat koneksi dibuat, bukan
  setiap paket. `SEND` berarti keluar, `RECEIVE` berarti masuk.
- **`DROP`**: firewall membuang sebuah paket, misalnya upaya koneksi masuk yang diblokir aturan.
- **`INFO-EVENTS-LOST`**: Windows tidak dapat menulis setiap baris. `Info` menunjukkan jumlah baris yang hilang.

<span class="evidence-strength">Kesimpulan terbaik:</span> firewall komputer mengizinkan koneksi antara alamat
dan port tersebut, atau membuang sebuah paket, pada waktu yang tercatat. Log tidak menyebutkan apakah koneksi itu
kemudian berhasil, pengguna mana yang berada di baliknya, atau apa yang dikirim.

## Lokasi dan pengumpulan { #location-and-collection }

```text
C:\Windows\System32\LogFiles\Firewall\pfirewall.log
C:\Windows\System32\LogFiles\Firewall\pfirewall.log.old
```

Secara default, pencatatan dinonaktifkan. Pencatatan diatur per profil (Domain, Private, dan Public), terpisah
untuk koneksi yang diizinkan dan paket yang dibuang, dan hanya profil yang firewall-nya aktif yang menulis baris.
Administrator atau Kebijakan Grup dapat menetapkan path dan nama berkas lain, dan setiap profil dapat memiliki
log sendiri. Saat log mencapai ukuran maksimumnya (4,096 KB secara default, paling besar 32,767 KB), Windows
mengganti namanya menjadi `pfirewall.log.old`, menggantikan berkas `.old` sebelumnya, lalu memulai log baru.
Komputer yang sibuk dapat memenuhi kedua berkas dalam hitungan jam.

Pengaturannya berada di hive `SYSTEM`, di bawah
`ControlSet00n\Services\SharedAccess\Parameters\FirewallPolicy\<profile>\Logging`
(`LogFilePath`, `LogFileSize`, `LogDroppedPackets`, dan `LogSuccessfulConnections`; profilnya adalah
`DomainProfile`, `StandardProfile` untuk Private, dan `PublicProfile`), dan Kebijakan Grup menuliskannya di bawah
`SOFTWARE\Policies\Microsoft\WindowsFirewall\<profile>\Logging`. Periksa pengaturan ini untuk mengetahui apakah
log yang tidak ada, atau koneksi diizinkan yang tidak tercatat, berarti pencatatan dinonaktifkan. Di komputer
yang sedang berjalan, `Get-NetFirewallProfile` menampilkannya.

Kumpulkan folder `Firewall` dan setiap log di path yang disebutkan pengaturan tersebut. Masukan direktori dan
`auto-parse` membaca setiap `pfirewall.log` dan `pfirewall.log.old`, serta berkas `.log` atau `.old` lain yang
diawali header firewall (`#Software: Microsoft Windows Firewall`), seperti `domainfw.log` di path yang ditetapkan
sebuah kebijakan.

## Peringatan bagi analis { #analyst-cautions }

- **Waktu dicatat sebagai waktu lokal.** Windows menulis waktu lokal komputer tanpa offset, dan header-nya
  menyatakan `#Time Format: Local`. `TimeZone` bernilai `Local`, atau `UTC` bila header menyatakannya, atau
  `Unknown` bila header tidak menyebutkannya atau log tidak memiliki header. Juntei menyimpan waktu sebagaimana
  tertulis. Cari zona waktu komputer dengan `parse-registry system-info` dan berikan offset-nya ke
  `super-timeline` dengan `--assume-offset`. Bila log mencakup peralihan ke atau dari daylight saving time, satu
  offset akan salah untuk sebagian log.
- **Hanya yang dikonfigurasi yang dicatat.** Tanpa pencatatan paket yang dibuang tidak ada baris `DROP`, dan
  tanpa pencatatan koneksi yang diizinkan tidak ada baris `ALLOW`. Profil yang firewall-nya nonaktif tidak
  mencatat apa pun. Dalam pengujian di Windows 11, upaya koneksi ke port yang tidak didengarkan program apa pun
  tidak meninggalkan baris sama sekali, sedangkan upaya ke port yang didengarkan tetapi diblokir aturan tercatat
  sebagai `DROP`. Pemindaian port dapat meninggalkan baris yang jauh lebih sedikit daripada paket yang dikirimnya.
- **Baris `ALLOW` bukan sesi yang berhasil.** Firewall mengizinkan koneksi dibuat. Layanan masih dapat
  menolaknya, dan log tidak memuat lama sesi atau byte yang dikirim. `Size` adalah ukuran paket yang dibuang;
  Windows menulis 0 untuk koneksi yang diizinkan.
- **Arah dilihat dari sisi komputer.** Untuk `SEND`, sumbernya adalah komputer itu sendiri; untuk `RECEIVE`,
  tujuannya. Komputer dengan beberapa alamat dapat muncul di bawah masing-masing alamat tersebut.
- **ID proses menunjuk sebuah proses, bukan program atau pengguna.** `ProcessID` hanya ada di log yang memiliki
  field `pid`. ID proses dipakai ulang, jadi cocokkan dengan peristiwa pembuatan proses pada waktu yang sama
  (Security 4688 atau Sysmon 1). ID proses 4 adalah proses System: server SMB milik kernel, HTTP.sys (yang
  melayani WinRM dan IIS), dan ICMP dicatat dengan ID ini.
- **Baris dapat tidak berurutan dan hilang.** Windows menulis log secara berkelompok. Baris `INFO-EVENTS-LOST`
  membawa waktu saat Windows menulisnya, yang dapat lebih lambat daripada baris sesudahnya, dan baris yang hilang
  tidak dapat dipulihkan.
- **Log dapat diubah.** Log ini berkas teks: siapa pun dengan hak administrator dapat menonaktifkan pencatatan,
  mengubah log, atau menghapusnya. Celah bukan bukti manipulasi, tetapi periksa pengaturannya serta `$MFT` dan
  Jurnal USN untuk berkas-berkas tersebut.

## Mengurai dengan Juntei { #parse-with-juntei }

```text
Usage: juntei parse-file firewall <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find Windows Firewall logs
  -f, --file <FILE>      Parse one log

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json, or jsonl
  -C, --clobber             Overwrite an existing output
```

```bash
juntei parse-file firewall -d evidence/ -o firewall.csv
juntei parse-file firewall -d evidence/ -t jsonl | jq 'select(.Action == "DROP")'
juntei parse-file firewall -f Windows/System32/LogFiles/Firewall/pfirewall.log
```

CSV adalah format berkas bawaan. Dengan `-t csv`, `-t json`, atau `-t jsonl` tanpa `-o`, catatan ditulis ke
stdout. Tanpa kedua opsi tersebut, hanya ringkasan yang ditampilkan: log beserta versi header-nya, jumlah catatan
per tindakan dan arah, waktu pertama dan terakhir sebagaimana tertulis, baris yang tidak dapat dicatat Windows,
sumber paket yang dibuang, serta koneksi masuk yang diizinkan per protokol dan port lokal. Tambahkan `-C` untuk
menimpa keluaran yang sudah ada. Keluaran tidak pernah ditulis menimpa salah satu berkas masukan, bahkan dengan
`-C`.

Juntei menulis satu catatan per baris, log demi log sesuai urutan path, dan membaca setiap log baris demi baris.
Dengan `-f`, berkas dengan nama apa pun dibaca bila berkas itu diawali header firewall. Log yang header-nya
hilang, misalnya karena awal berkasnya terpotong, hanya dibaca bila bernama seperti buatan Windows
(`pfirewall.log` dan `pfirewall.log.old`), dengan urutan field Windows, dan `Problems` menyebutkannya. Kerusakan
tidak menghentikan proses: baris yang terpotong, memiliki nilai sesudah field terakhirnya, memiliki nilai yang
tidak sesuai dengan field-nya, mengandung byte NUL, atau lebih panjang dari 8,192 byte tetap mempertahankan apa
pun yang dapat dibaca, dan `Problems` menyebutkan apa yang salah.

## Field keluaran { #output-fields }

| Field | Interpretasi |
|---|---|
| `Time` | `date` dan `time` pada baris sebagaimana tertulis (`YYYY-MM-DD HH:MM:SS`), atau dengan `Z` bila header menyatakan log dalam UTC. Kosong bila baris tidak memiliki tanggal atau waktu yang valid. |
| `TimeZone` | `Local`, `UTC`, atau `Unknown`, dari baris `#Time Format` pada log. Lihat peringatan di atas. |
| `Action` | `ALLOW`, `DROP`, atau `INFO-EVENTS-LOST`. Tindakan lain disimpan sebagaimana tertulis. |
| `Protocol` | `TCP`, `UDP`, `ICMP` (termasuk ICMPv6), atau nomor protokol, seperti `2` untuk IGMP. |
| `SourceIP`, `SourcePort` | Asal koneksi atau paket. |
| `DestinationIP`, `DestinationPort` | Tujuannya. |
| `Direction` | Field `path`: `SEND` (keluar), `RECEIVE` (masuk), `FORWARD`, atau `UNKNOWN`. |
| `ProcessID` | Proses pemilik socket (`pid`, hanya pada versi Windows 11 terbaru). |
| `Size` | Ukuran paket dalam byte. 0 untuk koneksi yang diizinkan. |
| `TcpFlags` | Flag paket TCP yang dibuang: `A` (ACK), `F` (FIN), `P` (PSH), `R` (RST), `S` (SYN), dan `U` (URG). |
| `TcpSyn`, `TcpAck` | Nomor sequence dan acknowledgment TCP. |
| `TcpWin` | Ukuran window TCP. |
| `IcmpType`, `IcmpCode` | Type dan code paket ICMP. |
| `Info` | Untuk `INFO-EVENTS-LOST`, jumlah baris yang hilang. |
| `Details` | Field yang tidak ditulis Windows dan nilai sesudah field terakhir (`Extra1`, `Extra2`, dan seterusnya), sebagai pasangan `name: value`. |
| `SourceFile` | Log, relatif terhadap direktori masukan. |
| `Line` | Nomor baris di dalam log. |
| `LinePart` | Urutan bagian mulai dari 1 jika byte NUL memisahkan satu baris menjadi beberapa bagian. Kosong jika baris utuh. |
| `Problems` | Baris yang terpotong atau rusak, nilai yang tidak sesuai dengan field-nya, log tanpa header, atau header tanpa format waktu. Jangan disembunyikan. |

Setiap `-` di log adalah nilai kosong. JSON dan JSONL mempertahankan field yang sama: `Line` adalah angka,
`Details` adalah objek, `Problems` adalah daftar, dan nilai kosong menjadi `null`. Log tidak menyebutkan nama
komputer atau pengguna: komputernya adalah komputer yang disk-nya menyimpan log tersebut.

## Perilaku timeline { #timeline-behavior }

`auto-parse` menyimpan catatan sebagai `NetworkActivity/FirewallLogs.csv` (atau `.json`/`.jsonl`) dan
menambahkannya ke timeline gabungan `-j`. Dengan `-Z`, waktu UTC ditampilkan dalam offset tersebut; waktu lokal
dan waktu yang tidak diketahui zonanya dibiarkan apa adanya. `super-timeline` membuat satu peristiwa dari `Time`
setiap baris: `Windows Firewall allowed outbound connection`, `Windows Firewall allowed inbound connection`,
`Windows Firewall dropped inbound packet`, `Windows Firewall dropped outbound packet`, atau
`Windows Firewall could not log every event`, dengan `TCP 192.0.2.8:50438 -> 192.0.2.10:5985` sebagai path
(alamat IPv6 di dalam kurung siku). Waktu lokal baru menjadi peristiwa dengan `--assume-offset`.

Setiap baris disertakan. Windows menyimpan paling banyak dua berkas berukuran hingga 32 MB masing-masing, dengan
beberapa ratus ribu baris di setiap berkas, dan pemindaian yang diblokir serta koneksi yang tidak terduga
justru yang dicari penyelidik di timeline.

## Strategi investigasi { #investigation-strategy }

1. Baca ringkasan: sumber paket yang dibuang dan koneksi masuk yang diizinkan per port lokal menunjukkan
   pemindaian dan layanan yang terekspos secara sekilas.
2. Cari koneksi masuk ke port akses jarak jauh (RDP 3389, SMB 445, WinRM 5985 dan 5986, SSH 22) dari alamat
   yang tidak terduga, serta koneksi keluar ke alamat yang tidak dikenal, terutama dari ID proses yang cocok
   dengan proses yang mencurigakan.
3. Periksa pengaturan pencatatan dan baris `INFO-EVENTS-LOST` sebelum menyimpulkan bahwa suatu koneksi tidak
   terjadi.
4. Konversikan waktu dengan offset komputer, lalu bandingkan dengan peristiwa logon (Security 4624 dengan logon
   type 3 atau 10), peristiwa pembuatan proses, penggunaan jaringan di [SRUM](srum.md), dan log komputer jarak
   jauh. Bila audit Filtering Platform Connection diaktifkan, peristiwa Security 5156 (diizinkan) dan 5157
   (diblokir) mencatat keputusan yang sama beserta path programnya.

## Versi yang diuji { #tested-versions }

Pengujian menggunakan log yang ditulis Windows 11 versi 26H2 (build 26300) di VM lab, dengan lalu lintas TCP,
UDP, dan ICMP yang diizinkan dan dibuang melalui IPv4 dan IPv6, rotasi ke `pfirewall.log.old`, padding NUL yang
ditulis Windows sesudah header, dan baris `INFO-EVENTS-LOST` yang nyata. Alamatnya diganti dengan alamat
dokumentasi. Log uji publik milik Plaso dan log sintetis mencakup tata letak 17 field dari Windows Vista hingga
Windows 10, dan log sintetis juga mencakup log di path lain, header berulang, urutan field dan format waktu lain,
header yang hilang, dan baris rusak. Juntei menghasilkan nilai yang diharapkan pengujian milik plaso sendiri,
dan pembaca Python terpisah menghasilkan nilai yang sama di setiap field dari setiap baris. Lihat
[Validasi parser](../resources/validation.md#windows-firewall-logs).

## Detail lebih lanjut { #further-details }

- [Pengaturan keamanan](security-settings.md): apakah profil firewall diaktifkan
- [Informasi sistem](system-info.md): zona waktu komputer, untuk `--assume-offset`
- [SRUM](srum.md): penggunaan jaringan per aplikasi
- [Microsoft: Mengonfigurasi pencatatan Windows Firewall](https://learn.microsoft.com/en-us/windows/security/threat-protection/windows-firewall/configure-the-windows-firewall-log)
- [Microsoft: Set-NetFirewallProfile](https://learn.microsoft.com/en-us/powershell/module/netsecurity/set-netfirewallprofile)
- [Parser Windows Firewall milik plaso](https://github.com/log2timeline/plaso/blob/main/plaso/parsers/text_plugins/winfirewall.py)
