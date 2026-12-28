# Kredensial dan Kunci DPAPI { #dpapi-credentials-and-keys }

## Apa yang dilindungi DPAPI { #what-dpapi-protects }

Data Protection API (DPAPI) adalah cara Windows dan banyak program menyimpan rahasia di disk: kata sandi yang
disimpan di Credential Manager dan vault, kunci Wi-Fi, kata sandi scheduled task, serta kunci yang digunakan
browser Chromium untuk mengenkripsi kata sandi dan cookie yang disimpannya. Setiap rahasia adalah "blob" DPAPI
yang dienkripsi dengan sebuah master key, dan setiap master key disimpan dalam keadaan terenkripsi dengan sesuatu
yang hanya dimiliki pemiliknya: kata sandi pengguna atau, untuk rahasia milik komputer itu sendiri, rahasia LSA
`DPAPI_SYSTEM`.

`juntei parse-dpapi` membaca berkas-berkas ini bersama-sama, karena sebuah blob hampir tidak berarti tanpa master
key yang disebutkannya:

- **Tanpa kunci apa pun**, perintah ini melaporkan apa yang tersimpan tanpa enkripsi: untuk setiap master key,
  versi, algoritme, jumlah putaran, dan bagiannya, serta apakah master key itu kunci pilihan (preferred) beserta
  waktu kedaluwarsanya; untuk setiap entri CREDHIST, algoritmenya; untuk setiap kredensial vault, skema, nama
  tampilan, dan waktu penulisan terakhirnya; untuk setiap profil Wi-Fi, nama jaringan dan keamanannya; untuk setiap
  browser, jenis kuncinya; dan, untuk setiap item yang dilindungi, master key mana yang dibutuhkannya dan milik
  siapa master key itu.
- **Dengan kata sandi, hash NT, kunci cadangan domain, master key, atau `DPAPI_SYSTEM`**, perintah ini membuka
  master key, mengikuti rantai CREDHIST ke kunci yang dibuat dengan kata sandi lama, dan membaca item yang
  dilindungi: untuk setiap kredensial, target, nama pengguna, jenis, persistensi, dan waktu penulisan terakhirnya;
  untuk setiap kredensial vault, target dan nama penggunanya.
- **Rahasianya sendiri** (kata sandi, kunci Wi-Fi, kunci browser, master key) hanya ditulis dengan `--reveal`.
  Tanpa opsi itu, keluaran hanya menampilkan panjang setiap rahasia. Lihat [Rahasia dan `--reveal`](#reveal).

<span class="evidence-strength">Kesimpulan terbaik:</span> akun ini menyimpan kredensial untuk target ini dengan
nama pengguna ini, yang terakhir ditulis pada waktu ini; atau komputer menyimpan kunci untuk jaringan Wi-Fi ini.
Kredensial yang tersimpan menunjukkan bahwa seseorang menyimpannya di profil tersebut, bukan bahwa kredensial itu
pernah digunakan, ataupun kapan digunakan.

## Berkas dan apa yang dibuktikan masing-masing { #files-and-what-each-proves }

| Catatan | Berkas | Apa yang dibuktikan |
|---|---|---|
| `MasterKey` | `Protect\<SID>\<GUID>` | Akun tersebut memiliki kunci DPAPI, serta kunci mana yang menjadi kunci pilihan dan sampai kapan. Algoritme kunci menunjukkan generasi Windows yang membuatnya (SHA-512 dan AES-256 sejak Windows 7; HMAC SHA-1 dan 3DES sebelumnya). Bagian `DomainKey` menunjukkan akun domain; waktu kedaluwarsa dari `Preferred` dikurangi 90 hari kira-kira adalah waktu pembuatan kunci saat ini. |
| `MasterKey` | `Preferred` | Master key mana yang berlaku saat ini dan kapan Windows akan membuat yang baru. Waktu kedaluwarsanya dilaporkan di baris kunci tersebut. Dengan `-f`, kunci yang disebutnya dibaca dari folder yang sama. |
| `CredHist` | `Protect\CREDHIST` | Kata sandi akun pernah diubah: satu entri untuk setiap kata sandi sebelumnya. Setelah dibuka, setiap entri memberikan hash kata sandi sebelumnya itu, yang dapat membuka master key yang masih dienkripsi dengannya. |
| `Credential` | `Microsoft\Credentials\<32 hex digits>` | Entri Credential Manager: kredensial Remote Desktop, share jaringan, dan kredensial Windows lain yang disimpan (`cmdkey`, "Remember my credentials"), serta, di profil SYSTEM, kata sandi scheduled task yang diatur untuk berjalan sebagai akun lain. Tanpa kunci, hanya master key dan deskripsinya yang dapat dibaca. |
| `VaultPolicy` | `Vault\<GUID>\Policy.vpol` | Vault (`Web Credentials` atau `Windows Credentials`) dan master key yang membuka kedua kuncinya. |
| `VaultCredential` | `Vault\<GUID>\<GUID>.vcrd` | Entri vault: kata sandi web Internet Explorer dan Edge lama, serta kata sandi yang disimpan aplikasi melalui `PasswordVault` Windows. Skema, nama tampilan, dan waktu penulisan terakhirnya tersimpan tanpa enkripsi; target, nama pengguna, dan rahasianya memerlukan kunci vault. |
| `WifiProfile` | `Wlansvc\Profiles\Interfaces\<interface>\<profile>.xml` | Komputer mengenal jaringan nirkabel ini: nama, autentikasi, dan enkripsinya. Kuncinya dilindungi dengan kunci mesin milik SYSTEM. |
| `BrowserKey` | `User Data\Local State` | Browser Chromium (Chrome, Edge, Brave, Opera, Vivaldi, dan lainnya) memiliki profil untuk pengguna ini, beserta kunci yang digunakannya untuk mengenkripsi kata sandi dan cookie yang disimpan (`encrypted_key`, dan sejak Chrome 127, `app_bound_encrypted_key` yang terikat ke aplikasi). |

`parse-dpapi` hanya membaca kunci browser. Perintah ini tidak mendekripsi `Login Data` atau `Cookies`; halaman
[Browser web](browser.md) membaca field yang tidak terenkripsi di dalamnya.

## Lokasi dan pengumpulan { #location-and-collection }

```text
%APPDATA%\Microsoft\Protect\<SID>\<GUID>, Preferred       each user's master keys
%APPDATA%\Microsoft\Protect\CREDHIST                       each user's password history
%APPDATA%\Microsoft\Credentials\                           roaming credentials (Enterprise)
%LOCALAPPDATA%\Microsoft\Credentials\                      local credentials (Local machine)
%LOCALAPPDATA%\Microsoft\Vault\<GUID>\, %APPDATA%\Microsoft\Vault\<GUID>\
%LOCALAPPDATA%\<vendor>\<browser>\User Data\Local State   (Opera: %APPDATA%\Opera Software\Opera Stable\Local State)
C:\Windows\System32\Microsoft\Protect\S-1-5-18\            machine keys
C:\Windows\System32\Microsoft\Protect\S-1-5-18\User\       SYSTEM's user keys
C:\Windows\System32\config\systemprofile\AppData\...       SYSTEM's credentials and vaults
C:\Windows\ServiceProfiles\LocalService\..., NetworkService\...
C:\ProgramData\Microsoft\Vault\
C:\ProgramData\Microsoft\Wlansvc\Profiles\Interfaces\<interface GUID>\<profile GUID>.xml
C:\Windows\System32\config\SYSTEM, SECURITY                DPAPI_SYSTEM (with their logs)
```

Kumpulkan seluruh folder `Protect` milik pengguna beserta kredensial dan vault-nya: blob tidak dapat dibuka tanpa
master key-nya, dan master key yang dibuat dengan kata sandi lama memerlukan `CREDHIST`. Folder `Protect`
tersembunyi, dan kunci mesin hanya dapat dibaca oleh SYSTEM. Masukan direktori menemukan berkas-berkas ini
berdasarkan lokasi Windows menyimpannya, pada kedalaman berapa pun, sehingga folder dari sebuah koleksi atau image
yang di-mount dapat diberikan apa adanya. `DPAPI_SYSTEM` dibaca dari hive `SYSTEM` dan hive `SECURITY` di folder
yang sama, atau dari satu-satunya hive `SYSTEM` dan satu-satunya hive `SECURITY` yang ditemukan, setelah log
transaksinya diputar ulang. `-f` membaca satu berkas dengan nama apa pun, yang dikenali dari nama atau isinya, dan
`--master-keys <DIR>` menambahkan folder berisi master key yang dikumpulkan di tempat lain.

## Materi kunci { #key-material }

Apa yang dibuka oleh masing-masing:

| Materi kunci | Membuka |
|---|---|
| `--password [USER=]PASSWORD` | Master key milik pengguna tersebut. Akun lokal melindunginya dengan SHA-1 dari kata sandi; akun domain dengan hash NT, dan sejak Windows 10 versi 1607 dengan kunci PBKDF2 yang diturunkan dari hash tersebut. Juntei mencoba ketiga bentuk itu. |
| `--ntlm-hash [USER=]HASH` | Master key akun domain, dalam kedua bentuk hash NT. Opsi ini tidak membuka kunci akun lokal, yang memerlukan kata sandinya sendiri. |
| `--pvk FILE` | Master key semua pengguna domain, apa pun kata sandinya, melalui bagian `DomainKey` pada master key. Berkas ini adalah kunci cadangan DPAPI domain dalam bentuk berkas `.pvk` yang tidak terenkripsi (kunci privat RSA), format yang umum dipakai alat-alat untuk mengekspornya. |
| `--dpapi-system HEX` | Kunci mesin dan kunci pengguna milik SYSTEM serta kunci LOCAL SERVICE dan NETWORK SERVICE: kunci Wi-Fi, kredensial SYSTEM (kata sandi scheduled task), dan lapisan SYSTEM dari kunci browser yang terikat ke aplikasi. Nilai ini hanya dicoba pada master key di folder `Protect` milik SYSTEM (`Windows\System32\Microsoft\Protect\S-1-5-18` beserta folder `User`-nya) dan di profil LOCAL SERVICE dan NETWORK SERVICE, di luar folder `Users` mana pun dalam koleksi, serta pada master key yang diberikan dengan `-f` yang SID-nya tidak diketahui atau milik sebuah layanan. Berikan kunci mesin lalu kunci pengguna (total 40 byte, dalam heksadesimal; `0x`, `:`, dan spasi diabaikan, dan rahasia 44 byte beserta versinya juga dapat digunakan). Tanpa opsi ini, nilainya dibaca dari hive `SYSTEM` dan `SECURITY` yang ditemukan `-d`, baik nilai saat ini maupun nilai lama. |
| `--master-key GUID:HEX` | Item yang dilindungi dengan master key tersebut, yang diberikan sebagai kunci 64 byte atau SHA-1 20 byte-nya, misalnya dari image memori. Setiap item diperiksa terhadap tanda tangan kunci, sehingga kunci yang salah menghasilkan `Wrong password or key`. Baris master key itu sendiri berisi `GivenKey` dan tidak mengulang kuncinya. |
| `CREDHIST` (ditemukan dengan `-d`) | Setelah dibuka dengan kata sandi atau hash saat ini, entri terbarunya memberikan hash kata sandi sebelumnya, hash itu membuka entri berikutnya, dan seterusnya. Master key yang masih dienkripsi dengan salah satu kata sandi tersebut kemudian juga terbuka (`KeySource` `CredHist`). |

Kata sandi atau hash dikaitkan dengan pengguna melalui `USER=`, dengan `USER` berupa nama folder profil, seperti
`--password analyst=...`, atau SID, seperti `--ntlm-hash S-1-5-21-...-1105=...`. Nilai tanpa `USER=` dicoba untuk
setiap pengguna. Nama pengguna Windows tidak boleh mengandung `=`, sehingga `=` pertama mengakhiri nama pengguna;
berikan kata sandi yang mengandung `=` sebagai `*=PASSWORD` agar dicoba untuk setiap pengguna. Setiap opsi dapat
diulang. Master key di luar folder `Protect\<SID>` hanya dicoba dengan nilai yang diberikan untuk sebuah SID,
karena SID merupakan bagian dari kunci.

Windows membuat master key baru setiap 90 hari dan menyimpan yang lama, sehingga blob lama tetap dapat dibuka.
Saat pengguna mengubah kata sandinya, Windows mengenkripsi ulang master key yang ada dengan kata sandi baru dan
menambahkan kata sandi lama ke CREDHIST. Berkas master key dari sebelum perubahan, misalnya dari volume shadow
copy atau koleksi sebelumnya, masih dienkripsi dengan kata sandi lama, dan CREDHIST dapat membukanya. Saat
administrator mereset kata sandi, kata sandi lama tidak ditambahkan ke CREDHIST, karena Windows tidak
mengetahuinya: kunci yang dienkripsi dengan kata sandi lama itu hanya dapat dibuka dengan kata sandi lama itu
sendiri atau dengan kunci cadangan domain.

## Rahasia dan `--reveal` { #reveal }

Untuk `-o`, pilih folder dengan akses terbatas di luar pohon direktori bukti. Juntei menolak tautan simbolis sebagai tujuan laporan. Dengan `-C`, laporan lama baru diganti setelah berkas baru berhasil ditulis. Di Linux dan macOS, secara bawaan hanya pemilik yang memiliki akses. Di Windows, periksa izin folder tujuan. Jika Anda mengalihkan keluaran standar, shell mengatur pembuatan berkas.

Tanpa `--reveal`, keluaran memiliki kolom yang sama, tetapi `Secret` dan `SecretFormat` kosong, dan
`SecretLength` berisi panjang rahasia dalam byte. Tidak ada hash atau nilai lain yang diturunkan dari rahasia yang
ditulis. Dengan `--reveal`, Juntei mencetak peringatan satu baris di stderr bahwa keluaran berisi kata sandi dan
kunci yang telah didekripsi, dan `Secret` berisi:

- rahasia kredensial atau kredensial vault, sebagai teks bila berupa teks yang valid tanpa karakter kontrol, atau
  dalam heksadesimal (`Hex`) bila tidak. Kata sandi domain (`CredentialType` `Domain password` dan
  `Domain visible password`) dan kredensial vault dibaca sebagai UTF-16LE (`SecretFormat` `UTF-16LE`). Kredensial lain
  berisi apa pun yang ditulis program yang menyimpannya: UTF-16LE dari alat bawaan Windows, sering kali UTF-8 dari
  program lain, seperti credential helper Git. Juntei menampilkannya sebagai UTF-8 bila berupa teks UTF-8 yang valid,
  atau sebagai UTF-16LE bila tidak. Sebagian byte dapat dibaca sebagai teks dengan kedua cara (teks UTF-16LE `東山`
  adalah teks UTF-8 `qgq\`), dan `Problems` lalu menyebutkan bahwa rahasia tersebut juga dapat dibaca sebagai teks
  UTF-16LE;
- kunci Wi-Fi sebagaimana tertulis di profil (frasa sandi sebagai teks, kunci mentah dalam heksadesimal);
- dalam heksadesimal: master key (64 byte), kedua kunci kebijakan vault secara berurutan, kunci browser (32 byte),
  dan, untuk entri CREDHIST, SHA-1 lalu hash NT dari kata sandi sebelumnya (36 byte).

Kata sandi, hash, dan kunci yang diberikan di baris perintah tidak pernah ditulis ke keluaran, log, `Problems`,
atau pesan kesalahan. Opsi dengan nilai yang salah format disebutkan namanya, bukan nilainya. Namun, kata sandi,
hash, dan kunci itu tetap dapat tertinggal di riwayat shell dan di log proses komputer analisis. Jaga keluaran yang
berisi rahasia yang telah diungkap dengan kehati-hatian yang sama seperti bukti asalnya. `auto-parse` tidak pernah
mengungkap rahasia dan tidak menerima kata sandi.

## Penggunaan yang sah dan etis { #legal-and-ethical-use }

Mendekripsi kredensial mungkin memerlukan kewenangan hukum, seperti surat perintah pengadilan, persetujuan
pemilik, atau kebijakan organisasi Anda, bahkan ketika bukti sudah ada di tangan Anda. Gunakan hanya kata sandi,
hash, dan kunci yang memang Anda berwenang gunakan, buka hanya apa yang dibutuhkan investigasi, dan perlakukan apa
pun yang Anda ungkap sebagai bukti. Jangan gunakan kredensial yang dipulihkan untuk login ke sistem atau layanan,
kecuali hal itu diizinkan secara eksplisit.

## Peringatan bagi analis { #analyst-cautions }

- **Waktu hanya berasal dari isi berkas.** Master key dan entri CREDHIST tidak menyimpan waktu, dan waktu
  penulisan terakhir berkas Credential Manager berada di bagian yang terenkripsi, sehingga waktu itu hanya muncul
  bila berkas tersebut dibuka. Waktu penulisan terakhir kredensial vault tersimpan tanpa enkripsi. Waktu sistem
  berkas tidak pernah digunakan.
- **Kredensial bukan logon.** Kredensial yang tersimpan membuktikan bahwa profil tersebut menyimpannya. Periksa
  peristiwa logon serta log RDP dan SMB di kedua sisi sebelum menyatakan bahwa kredensial itu digunakan.
- **`Wrong password or key` mencakup beberapa penyebab:** kata sandi yang salah, kata sandi untuk akun lain, hash
  NT yang diberikan untuk akun lokal, kunci yang dibuat dengan kata sandi lama tanpa CREDHIST-nya, atau master key
  dari komputer lain. `Master key missing` berarti item tersebut menyebut master key yang tidak ditemukan:
  kumpulkan folder `Protect` milik pemiliknya atau berikan folder itu dengan `--master-keys`.
- **Pengguna** ditentukan dari folder profil dan folder `Protect\<SID>` di profil yang sama (`UserSource`). Item yang
  master key-nya ditemukan mengambil pemilik kunci tersebut (`Master key`) bila profil tidak menunjukkan pemilik atau
  menunjukkan pemilik lain: kunci Wi-Fi, yang dibuka oleh kunci SYSTEM, atau item di folder profil yang berisi kunci
  untuk dua SID. Entri CREDHIST menyebut SID pemiliknya.
- **Kunci browser yang terikat ke aplikasi.** Chrome 127 dan yang lebih baru mengenkripsi kunci dalam tiga lapisan:
  satu langkah dari layanan elevasi Chrome, yang ditandai dengan sebuah flag, lalu kunci DPAPI pengguna, lalu kunci
  pengguna milik SYSTEM. Juntei membukanya dalam urutan terbalik. Flag `1` (AES-256-GCM) dan `2` (ChaCha20-Poly1305)
  dapat dibuka; flag `3` mengenkripsi kunci dengan kunci dari penyimpanan kunci CNG Windows, yang tidak dibaca Juntei,
  dan dilaporkan sebagai `Not supported`, dengan flag-nya di `Flags`. Kunci yang disimpan tanpa langkah flag (32 byte)
  dibaca apa adanya.
- **Kerusakan** dilaporkan tanpa menghentikan proses: berkas yang terpotong atau rusak mempertahankan apa yang dapat
  dibaca, dan `Problems` menyebutkan apa yang salah. Entri CREDHIST yang rusak menghentikan rantai di entri tersebut,
  sehingga kata sandi yang lebih lama tidak dapat dijangkau. Master key dan entri CREDHIST dengan lebih dari 100.000
  putaran PBKDF2 (Windows 10 dan 11 menulis 8.000) tidak dicoba, dan sebuah proses berhenti mencoba kunci setelah
  100.000.000 putaran PBKDF2 (sekitar satu menit), agar berkas yang sengaja ditanam tidak dapat menghambatnya:
  keduanya dilaporkan sebagai `Not tried`. Jika sebuah proses mencapai batas tersebut, berikan setiap kata sandi atau
  hash hanya untuk penggunanya sendiri (`USER=`) atau urai lebih sedikit berkas.

## Mengurai dengan Juntei { #parse-with-juntei }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-dpapi <-d <DIR>|-f <FILE>> [OPTIONS]

Input:
  -d, --directory <DIR>    Directory to search recursively for master keys, CREDHIST, credentials, vaults, Wi-Fi profiles, Chromium Local State files and SYSTEM and SECURITY hives
  -f, --file <FILE>        File path to one master key, Preferred, CREDHIST, credential, vault (.vpol, .vcrd), Wi-Fi profile (.xml) or Local State file
      --master-keys <DIR>  Directory to search for master keys as well (repeatable)

Keys:
      --password <[USER=]PASSWORD>  A user's password: [USER=]PASSWORD, USER a profile folder name or SID; without USER= it is tried for every user, and *=PASSWORD tries a password containing = for every user (repeatable)
      --ntlm-hash <[USER=]HASH>     A user's NT hash: [USER=]HASH, 32 hexadecimal digits (repeatable)
      --pvk <FILE>                  Domain backup key: an unencrypted .pvk file, for domain users' master keys (repeatable)
      --master-key <GUID:HEX>       A decrypted master key: GUID:HEX, the 64-byte key or its 20-byte SHA-1 (repeatable)
      --dpapi-system <HEX>          DPAPI_SYSTEM: the machine key then the user key in hexadecimal (repeatable). Read from SYSTEM and SECURITY hives that -d finds

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
  -C, --clobber             Overwrite files when saving
      --reveal              Write decrypted passwords and keys to the Secret column (otherwise only their length)

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
# What is there, without keys (and what the collected hives' DPAPI_SYSTEM opens)
juntei parse-dpapi -d evidence/HOST1 -o dpapi.csv
# A user's password, with the secrets
juntei parse-dpapi -d evidence/HOST1 --password 'analyst=<password>' --reveal -o dpapi-revealed.csv
# Every domain user, with the domain backup key
juntei parse-dpapi -d evidence/ --pvk backupkey.pvk -t jsonl
# One credential file, with its owner's Protect folder collected elsewhere
juntei parse-dpapi -f Credentials/<FILE> --master-keys Protect/ --ntlm-hash '<SID>=<hash>'
```

Tanpa `-o` atau `-t`, hanya ringkasan yang ditampilkan: berkas yang ditemukan, master key, berapa banyak nilai
`DPAPI_SYSTEM` yang diberikan hive, dan catatan setiap jenis beserta berapa yang berhasil didekripsi. Dengan
`-t csv`, `-t json`, atau `-t jsonl` tanpa `-o`, catatan ditulis ke stdout. Tambahkan `-C` untuk menimpa keluaran
yang sudah ada. Bila tidak ada berkas yang ditemukan, Juntei mencetak `No DPAPI files (...) were found in <DIR>`.
Berkas yang lebih besar dari 16 MiB (64 MiB untuk `Local State`) dilaporkan dan tidak dibaca.

## Field keluaran { #output-fields }

| Field | Interpretasi |
|---|---|
| `RecordType` | `MasterKey`, `CredHist`, `Credential`, `VaultPolicy`, `VaultCredential`, `WifiProfile`, atau `BrowserKey`. |
| `Decrypted` | `Yes` bila bagian yang dilindungi berhasil dibuka (atau kunci Wi-Fi tersimpan tanpa enkripsi), selain itu `No`. |
| `KeySource` | Apa yang membukanya: `Password`, `NTLMHash`, `CredHist` (kata sandi sebelumnya dari CREDHIST), `DomainBackupKey`, `DPAPISystem`, `GivenKey`, atau `Unprotected` (kunci Wi-Fi tanpa enkripsi). Untuk kunci browser yang terikat ke aplikasi, sumber setiap lapisan dicantumkan. |
| `Reason` | Mengapa item tidak dibuka: `No key given`, `Wrong password or key`, `Master key missing`, `Master key damaged`, `Vault policy missing`, `Damaged`, `Not supported`, `Not tried`, atau `No secret stored`. |
| `MasterKeyGUID` | GUID master key, atau master key yang dibutuhkan sebuah item (dua untuk kunci yang terikat ke aplikasi: milik SYSTEM, lalu milik pengguna). |
| `User`, `UserSID`, `UserSource` | Pemiliknya, dan sumber yang menyatakannya: `Profile folder`, `Protect folder`, `System profile`, `Master key`, atau `CREDHIST entry`. |
| `LastWritten` | Waktu penulisan terakhir kredensial (setelah dibuka) atau kredensial vault, dalam UTC. |
| `PreferredExpiryTime`, `Preferred` | Untuk master key: waktu kedaluwarsa yang diberikan berkas `Preferred` kepadanya (UTC), dan apakah berkas itu menyebutnya. |
| `Version`, `Flags` | Versi master key atau entri CREDHIST dan flag master key; flag kredensial; flag kunci yang terikat ke aplikasi. |
| `HashAlgorithm`, `CipherAlgorithm`, `Rounds` | Cara master key atau entri CREDHIST dilindungi, misalnya `SHA-512`, `AES-256`, dan `8000`. |
| `Sections` | Bagian-bagian berkas master key: `MasterKey`, `BackupKey`, `CredHist`, dan `DomainKey`. |
| `CredHistGUID`, `DomainKeyGUID` | Entri CREDHIST yang ditautkan oleh master key atau entri tersebut, dan GUID kunci cadangan domain. |
| `Description` | Deskripsi blob, misalnya `Local Credential Data`, `Enterprise Credential Data`, atau `Google Chrome`. |
| `Name` | Nama vault, nama tampilan kredensial vault, atau nama profil Wi-Fi. |
| `Target`, `TargetAlias`, `Identity` | Untuk apa kredensial itu (misalnya `Domain:target=TERMSRV/rdp.example.test` atau `LegacyGeneric:target=...`), aliasnya, dan nama pengguna yang disimpan bersamanya. Untuk kredensial vault, sumber daya dan nama penggunanya. |
| `CredentialType`, `Persist` | `Generic`, `Domain password`, `Domain certificate`, `Domain visible password`, dan seterusnya; `Session`, `Local machine`, atau `Enterprise` (ikut berpindah bersama profil roaming). |
| `Comment`, `CredentialAttributes` | Komentar kredensial dan nama atributnya. Nilai atribut tidak ditulis, karena dapat berisi rahasia. |
| `Schema` | Nama skema kredensial vault dari berkas `.vsch`-nya atau dari skema Windows yang dikenal, atau GUID-nya bila tidak ada. |
| `SSID`, `Authentication`, `Encryption`, `KeyType` | Nama dan keamanan jaringan Wi-Fi, serta jenis kuncinya (`passPhrase` atau `networkKey`); untuk kunci browser, `encrypted_key` atau `app_bound_encrypted_key`. |
| `Browser`, `ProfilePath` | Browser, ditentukan dari path `Local State`, dan folder `User Data`-nya. |
| `Secret`, `SecretLength`, `SecretFormat` | Lihat [Rahasia dan `--reveal`](#reveal). |
| `SourceFile` | Berkas, relatif terhadap direktori masukan. |
| `Problems` | Berkas yang terpotong atau rusak, blob yang tanda tangannya tidak cocok dengan master key-nya, tata letak yang tidak dikenal, dan catatan serupa. Jangan disembunyikan. |

JSON dan JSONL mempertahankan field yang sama: angka tetap berupa angka, `Problems` adalah daftar, dan nilai kosong
menjadi `null`.

## Penguraian otomatis { #automatic-parsing }

`auto-parse` menjalankan `parse-dpapi -d` pada setiap komputer yang dikumpulkan dan menyimpan catatannya sebagai
`Accounts/DPAPI.csv` (atau `.json`/`.jsonl`), beserta `DPAPI-logs.txt`. Perintah ini tidak memberikan kata sandi
dan tidak pernah mengungkap rahasia: catatan berisi metadata di atas dan apa yang dibuka oleh `DPAPI_SYSTEM` milik
komputer itu sendiri (profil Wi-Fi, kredensial SYSTEM, dan kunci mesin), dengan hanya panjang rahasianya. Jalankan
`parse-dpapi` sendiri dengan materi kunci untuk membuka sisanya. Dari image VHDX dan E01, berkas DPAPI, skema
vault, serta hive `SYSTEM` dan `SECURITY` disalin terlebih dahulu.

## Perilaku timeline { #timeline-behavior }

`super-timeline` membuat tiga jenis peristiwa, dengan pengguna, master key, sumber kunci, serta target, nama pengguna,
jenis, dan komentar kredensial di detail. Tidak ada peristiwa yang berisi rahasia, bahkan dari keluaran yang dibuat
dengan `--reveal`.

| Peristiwa | Sumber | Path |
|---|---|---|
| `Credential Manager credential last written` | `LastWritten` dari kredensial yang telah dibuka | Target, atau berkasnya bila tidak ada |
| `Vault credential last written` | `LastWritten` | Target, atau berkasnya bila tidak ada |
| `DPAPI preferred master key expires` | `PreferredExpiryTime` | GUID master key |

Waktu kedaluwarsa adalah tenggat, bukan sesuatu yang sudah terjadi, tetapi waktu ini menandai umur kunci saat ini:
Windows menetapkannya 90 hari setelah membuat kunci, sehingga waktu ini menunjukkan bahwa DPAPI digunakan di
profil tersebut sekitar 90 hari sebelum waktu kedaluwarsa.

## Strategi investigasi { #investigation-strategy }

1. Jalankan `parse-dpapi` tanpa kunci terlebih dahulu, atau baca `Accounts/DPAPI.csv`: hasilnya menunjukkan
   profil mana yang menyimpan kredensial dan vault, jaringan Wi-Fi mana yang dikenal komputer, dan apa yang dibuka
   oleh kunci milik komputer itu sendiri, tanpa menyentuh rahasia apa pun.
2. Baca kredensial SYSTEM yang telah dibuka: target `Domain:batch=TaskScheduler:Task:{GUID}` adalah scheduled
   task yang disimpan dengan kata sandi, dan nama penggunanya menunjukkan akun yang menjalankannya. Bandingkan
   dengan [Berkas Tugas Terjadwal](scheduled-tasks.md) dan [TaskCache](taskcache.md).
3. Dengan otorisasi dan materi kunci, buka kredensial para pengguna. Target `TERMSRV/<host>` adalah logon Remote
   Desktop yang disimpan, sedangkan target `Domain:target=<host>` adalah share jaringan dan logon Windows lainnya:
   bandingkan dengan [Akses jarak jauh (sisi pengguna)](remote-access.md), [Cache Bitmap RDP](rdp-cache.md), dan
   peristiwa logon di komputer jarak jauh.
4. Gunakan `LastWritten` dan waktu kedaluwarsa kunci pilihan untuk menempatkan penyimpanan kredensial di
   timeline, dan entri CREDHIST untuk menghitung perubahan kata sandi.

## Versi yang diuji { #tested-versions }

Pengujian menggunakan koleksi sintetis yang ditulis oleh generator milik Juntei sendiri (`test_files/dpapi/`):
akun lokal dengan tiga kata sandi, master key bergaya Vista dengan HMAC-SHA-1 dan 3DES, rantai CREDHIST, delapan
berkas Credential Manager, vault dengan satu kredensial web dan satu kredensial aplikasi, kunci Chrome, Edge,
Brave, dan Chromium dengan flag terikat aplikasi 1, 2, dan 3, dua akun domain dengan kunci cadangan domain, hive
SYSTEM dan SECURITY dengan `DPAPI_SYSTEM`, kunci mesin dan kunci pengguna SYSTEM, kredensial scheduled task,
profil Wi-Fi, dan 16 berkas rusak. Berkas yang ditulis Windows 11 versi 26H2 (build 26300) untuk akun lokal
sementara mencakup perubahan kata sandi yang nyata: master key sebelum dan sesudah perubahan, CREDHIST, enam
kredensial, vault dengan dua kredensial, serta kunci Edge 159 dan Brave 1.101 (Chromium 159). Modul `dpapi` dan
`secretsdump` dari impacket membuka setiap rahasia ini dengan hasil yang sama; lihat
[Validasi](../resources/validation.md#dpapi). Edge dan Brave di komputer lab tidak menulis kunci yang terikat ke
aplikasi, sehingga langkah-langkah flag diuji pada isi yang dibuat untuk pengujian: di berkas sintetis, dan di
komputer lab di dalam dua lapisan DPAPI yang ditulis Windows. Tidak ada kunci yang ditulis oleh Chrome sendiri yang
tersedia.

## Detail lebih lanjut { #further-details }

- [Rahasia LSA](lsa-secrets.md): apakah komputer menyimpan `DPAPI_SYSTEM` dan kapan rahasia itu ditetapkan
- [Akun lokal SAM](sam.md) dan [Akun Active Directory](ntds.md): akun di balik SID
- [Browser web](browser.md): riwayat, unduhan, dan cookie browser
- [Jaringan](networks.md): kapan komputer terhubung ke jaringan Wi-Fi
- [Microsoft: CryptProtectData](https://learn.microsoft.com/en-us/windows/win32/api/dpapi/nf-dpapi-cryptprotectdata)
- [Microsoft: Memecahkan masalah Data Protection API](https://learn.microsoft.com/en-us/troubleshoot/windows-server/certificates-and-public-key-infrastructure-pki/troubleshoot-dpapi)
- [Microsoft: Struktur CREDENTIALW](https://learn.microsoft.com/en-us/windows/win32/api/wincred/ns-wincred-credentialw)
- [Modul DPAPI impacket](https://github.com/fortra/impacket/blob/master/impacket/dpapi.py)
