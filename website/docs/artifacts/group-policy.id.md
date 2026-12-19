# Kebijakan Grup { #group-policy }

**Kebijakan mana yang mungkin mengirim skrip startup ke komputer ini?**

Windows dapat menyimpan tautan meski cache lokal tidak lengkap. Pendaftaran skrip saja tidak membuktikan bahwa skrip dijalankan.

## Lokasi bukti { #sources }

Pertahankan struktur direktori agar kebijakan dan cakupannya dapat dikenali. Simpan juga log transaksi di samping berkas hive agar dapat diputar ulang secara otomatis. Pengontrol domain juga dapat menyimpan templat di SYSVOL.

- `%SystemRoot%\System32\GroupPolicy` · `%SystemRoot%\System32\GroupPolicyUsers\<SID>`
- `%SystemRoot%\System32\GroupPolicy\DataStore\0\sysvol\<domain>\Policies\{GUID}`
- `%ProgramData%\Microsoft\Group Policy\History` · `%LOCALAPPDATA%\Microsoft\Group Policy\History`
- `%SystemRoot%\SYSVOL\domain\Policies\{GUID}`
- `SOFTWARE\Microsoft\Windows\CurrentVersion\Group Policy`
- `NTUSER.DAT\Software\Microsoft\Windows\CurrentVersion\Group Policy`

## Mengurai kedua sumber { #commands }

```shell
juntei parse-file group-policy -d evidence/ -o policies.csv
juntei parse-registry group-policy -d evidence/ -o policy-state.csv
juntei parse-file group-policy -f Registry.pol -t jsonl
juntei parse-registry group-policy -f SOFTWARE -t jsonl
```

[`auto-parse`](../commands/auto-parse.md) → `<host>/SystemInformation/`

- `GroupPolicy.csv` (`group-policy`) — Kebijakan lokal, templat dalam cache, pengaturan registri, templat keamanan, preferensi, dan pendaftaran skrip
- `Registry-GroupPolicy.csv` (`registry-group-policy`) — Tautan, daftar dan riwayat kebijakan untuk komputer dan pengguna, pengontrol domain, serta waktu pemrosesan

## Membaca hasil { #interpretation }

`GPO-GUID` · `Domain` · `Host` · `Scope` · `User` · `UserSID` · `ItemUID` · `ExtensionGUID`

Cocokkan GUID kebijakan dan domain di kedua sumber, lalu pisahkan catatan komputer dan pengguna. Item preferensi dan ekstensi memiliki pengenal masing-masing. Kolom kosong menandakan sumber tidak memuat rincian itu.

### Berkas Kebijakan Grup { #files }

- `scripts.ini` · `psscripts.ini` → `Section`, `Order`, `Command`, `Parameters`. Periksa perintah beserta parameternya. Urutan menunjukkan nomor skrip, indeks entri kebijakan, atau baris INI. Juntei tidak menjalankan perintah.
- `Registry.pol` · `GptTmpl.inf` · `Preferences\*.xml` → `Name`, `Action`, `KeyPath`, `ValueName`, `ValueType`, `ValueData`. Tinjau pengaturan dan tindakannya. Kebijakan bisa menghapus nilai. Periksa filter sasaran dalam item asli sebelum menentukan penerima kebijakan.
- `GPT.ini` → `Version`, `UserVersion`, `MachineVersion`. Sebanyak 16 bit atas versi templat menghitung perubahan pengguna dan 16 bit bawah menghitung perubahan komputer.
- `GPO.cmt` · `comment.cmtx` → `PolicyComment` (`ValueData`, `Raw`).

### Status Kebijakan Grup di registri { #registry }

- `GPLink-List` → `PolicyLink`. `GPO-List` → `PolicyList`. `History` · `DataStore` · `Shadow` · `ExtensionState`.
- `DisplayName` · `DSPath` · `FileSysPath` · `Link` · `Enabled` · `NoOverride` · `Disabled` · `AccessDenied` · `WQLFilterPass` · `Status` · `DCName`. Tautan menunjukkan kemungkinan kebijakan. Periksa daftar, riwayat pemrosesan, tanda penonaktifan, pemeriksaan akses, serta hasil filter WMI secara terpisah. Kenali pengontrol hanya jika namanya tercatat.
- `Version` → `ContainerVersion`, `FileSystemVersion`. Daftar registri membandingkan versi direktori dan sistem berkas untuk cakupan yang sama. Selidiki jika berbeda.

### [`super-timeline`](../commands/super-timeline.md) { #timeline }

`Changed` · `KeyLastWritten` · `StartTime` · `EndTime` · `RefreshDateTimeRaw`

Linimasa membedakan waktu penyuntingan preferensi dalam UTC, penulisan terakhir ke kunci, serta awal dan akhir pemrosesan. Waktu penyegaran tanpa offset yang pasti dan pendaftaran skrip tanpa waktu tidak masuk linimasa.

`RecordType` · `PolicySource` · `SourcePath` · `HiveType` · `TransactionLogStatus` · `LogsApplied` · `Problems` · `Raw`

Periksa jalur sumber, status log transaksi, dan masalah penguraian. Data mentah menyimpan pengaturan tambahan. Atribut kata sandi dalam XML preferensi disamarkan. Argumen dan data registri mungkin masih berisi rahasia.

```text
SystemInformation/Registry-GroupPolicy.csv
PolicyLink   Machine   11111111-2222-3333-4444-555555555555   Enabled=1

SystemInformation/GroupPolicy.csv
Script       Machine   11111111-2222-3333-4444-555555555555   Startup   example.cmd
```

Jejak registri tanpa berkas yang sesuai bisa disebabkan pengumpulan yang tidak lengkap atau penyegaran cache. Periksa peristiwa pembuatan proses pada komputer tersebut sebelum menyimpulkan skrip dijalankan.

Pengurai menerima teks UTF-8 dan UTF-16, melaporkan berkas di atas 32 MiB dan menolak XML dengan DTD. Tampilan registri mencakup kunci aktif. Gunakan pembaca hive umum untuk entri yang dihapus.

```shell
juntei parse-registry read -f SOFTWARE --recover-deleted --key-regex 'Group Policy' -o keys.csv
```

## Rincian lebih lanjut { #further-details }

- [Microsoft Learn · Group Policy processing](https://learn.microsoft.com/en-us/windows-server/identity/ad-ds/manage/group-policy/group-policy-processing)
- [MS-GPOL · GPO list](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-gpol/78591ad0-0aac-40fe-befd-5249191f9b66) · [GPT.ini](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-gpol/59bb540a-64f4-4c52-9c55-5ca2fd2c0270)
- [MS-GPREG · Registry.pol](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-gpreg/5c092c22-bf6b-4e7f-b180-b20743d368f5) · [MS-GPSB · GptTmpl.inf](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-gpsb/fa15485d-ae9f-456e-a08f-81f2e5725a7e)
- [MS-GPSCR · Scripts](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-gpscr/ff1fd13e-1e18-4160-9b50-0263e108e5e1) · [MS-GPPREF · XML](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-gppref/55d49337-d652-4268-95b2-cfdf21e99ca4)
- [Microsoft Learn · Group Policy Preferences history](https://learn.microsoft.com/en-us/troubleshoot/windows-server/group-policy/remove-this-item-if-it-is-no-longer-applied-option)
