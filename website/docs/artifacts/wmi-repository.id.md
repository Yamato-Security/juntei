# Repositori WMI { #wmi-repository }

**Peristiwa apa yang akan memicu perintah atau skrip tersimpan dan apa yang akan dijalankan?**

Windows Management Instrumentation (WMI) memungkinkan administrator menetapkan tindakan saat suatu kondisi terpenuhi. Misalnya, perubahan pada layanan dapat memicu pencatatan pesan. Windows bisa menyimpan langganan setelah komputer dimulai ulang. Periksa kondisi, tindakan, dan akun bersama-sama untuk menilai kewajarannya.

**Adanya langganan di indeks tidak membuktikan bahwa langganan itu aktif atau pernah dijalankan.**

## Kumpulkan salinan yang konsisten { #collection }

Simpan berkas data, indeks, dan semua pemetaan dari komputer dan cuplikan yang sama dalam satu folder. Diperlukan setidaknya satu pemetaan yang dapat dibaca. Cadangan dari waktu lain bisa menunjuk ke halaman yang berbeda. Gunakan salinan tanpa membangun ulang repositori.

```text
Windows\System32\wbem\Repository\
├── OBJECTS.DATA
├── INDEX.BTR
├── MAPPING1.MAP
├── MAPPING2.MAP
└── MAPPING3.MAP
```

## Mengurai dengan Juntei { #parsing }

Gunakan `-d` untuk pencarian rekursif atau `-f` untuk satu berkas data. Tentukan `--computer` hanya jika masukan berasal dari satu host yang diketahui. Dengan `-t` tanpa `-o`, rekaman dikirim ke keluaran standar. Format berkas bawaan adalah CSV. JSONL cocok untuk skrip dengan banyak baris.

```bash
juntei parse-file wmi-repository -d evidence/ -o wmi.csv
juntei parse-file wmi-repository -f Repository/OBJECTS.DATA --computer LAB01 -o wmi.jsonl -t jsonl
juntei auto-parse -d evidence/ -o parsed/ -j combined.jsonl
```

`auto-parse` → `parsed/<host>/Persistence/WMIRepository.csv` · `WMIRepository-logs.txt`

## Menelusuri langganan { #subscriptions }

Mulailah dengan baris `Binding`. Pada host dan berkas sumber yang sama, cocokkan `FilterRecordID` dan `ConsumerRecordID` dengan `RecordID`. Filter menentukan apa yang dipantau Windows, sedangkan konsumen menentukan tindakannya. Ruang nama yang dipantau bisa berbeda dari tempat langganan disimpan.

```bash
jq -c 'select(.RecordType == "Binding") | {SourceFile, RecordID, FilterRecordID, ConsumerRecordID}' wmi.jsonl
```

`tests/wmi_repository_cli.rs` · `LAB01` · `root\Lab`

| `RecordType` | `RecordID` | Kolom |
| --- | --- | --- |
| `Binding` | `9.108` | `FilterRecordID = 6.106` · `ConsumerRecordID = 7.107` |
| `Filter` | `6.106` | `EventNamespace = root\Other` · `Query = SELECT * FROM Example` |
| `Consumer` | `7.107` | `Name = Viewer` · `ScriptingEngine = Demo` |

`Resolved` · `Unresolved` · `Ambiguous` · `MissingReference` · `UnsupportedReference`

Referensi yang hilang, jauh, ambigu, atau tidak didukung tetap ditampilkan dalam bentuk aslinya. Target yang hilang bisa berarti pengumpulan tidak lengkap. Hindari menggabungkan rekaman berdasarkan kemiripan nama atau dari salinan berbeda.

Grup administrator mungkin tercatat sebagai pembuat. Pembuat, akun yang akan menjalankan tindakan, dan pengguna yang masuk bisa berbeda.

Bandingkan tindakan dengan inventaris perangkat lunak yang diharapkan. Periksa pendaftaran di log aktivitas WMI atau peristiwa Sysmon 19–21. Untuk membuktikan eksekusi, cari bukti pembuatan proses secara terpisah, seperti Security 4688 atau Sysmon 1. Perlakukan semua teks skrip sebagai data yang tidak tepercaya.

## Kolom keluaran { #fields }

| Kolom | Penafsiran |
| --- | --- |
| `RecordType`, `State` | Jenis baris dan status penguraian. Kelas menjelaskan struktur dan instans berisi nilai. |
| `Comp`, `CompSource` | Host dan sumber namanya. Penguraian otomatis mencatat cara host ditemukan. Kolom dibiarkan kosong jika host tidak diketahui. |
| `User`, `UserSource`, `CreatorSID` | SID pembuat dan label standar jika tersedia. SID yang tidak dikenali tetap berupa angka. |
| `Namespace`, `NamespaceSource`, `ChildNamespace` | Ruang nama, dasar pencarian, dan jalur lengkap ruang nama anak. |
| `NamespaceOwnerSID`, `NamespaceDACL` | Pemilik dan izin diskresioner pada deskriptor keamanan ruang nama sesuai urutan asli. Masker akses berupa angka hak WMI. Properti menyimpan bita asli. |
| `Class`, `SuperClass`, `Name` | Kelas, kelas induk, dan nama instans jika ada. |
| `EventNamespace`, `QueryLanguage`, `Query`, `EventAccess` | Sumber peristiwa, bahasa kueri, kondisi, dan pembatasan akses yang ditentukan filter. |
| `ExecutablePath`, `CommandLineTemplate` | Program dan templat perintah sesuai data tersimpan. Argumen dapat memuat variabel substitusi. |
| `ScriptingEngine`, `ScriptFileName`, `ScriptText` | Mesin skrip, berkas skrip yang dirujuk, dan konten sebaris. Nama berkas saja tidak memuat isinya. |
| `Filter`, `Consumer`, `MaintainSecurityContext` | Jalur asli filter dan konsumen serta pilihan untuk mempertahankan konteks keamanan. |
| `FilterStatus`, `FilterRecordID`, `ConsumerStatus`, `ConsumerRecordID` | Status resolusi setiap ujung dan ID rekaman lokal jika hanya ada satu kecocokan. |
| `ClassTimeUTC`, `InstanceTime1UTC`, `InstanceTime2UTC` | Waktu header dalam UTC. Ini bukan waktu pembuatan. Lihat [Perilaku lini masa](#timeline-behavior). |
| `Properties` | Jenis properti yang dideklarasikan untuk kelas atau nilai bertipe untuk instans. CSV menyimpan objek yang sama sebagai JSON dalam satu sel. `CIMObjectOffset` menunjuk ke wilayah data. Objek tertanam tidak diurai secara rekursif. |
| `SourceFile`, `IndexFile`, `MappingFile`, `MappingGeneration` | Jalur sumber relatif dan nama berkas pendamping di folder yang sama. Generasi pemetaan terbaru yang bisa digunakan dipilih. |
| `IndexKey`, `IndexPage`, `RecordID` | Jalur indeks, halaman indeks logis, dan identitas objek (halaman objek logis dan ID entri). Sertakan berkas sumber dalam identitas. |
| `LogicalPage`, `Offset`, `Size` | Halaman objek logis, offset bita fisik fragmen pertama, dan panjang yang terindeks dalam bita. Halaman berikutnya bisa tidak berurutan. |
| `Problems` | Kesalahan pembacaan atau penguraian. Periksa sebelum menyimpulkan bahwa suatu nilai tidak ada. |

## Perilaku lini masa { #timeline-behavior }

Waktu header tidak menunjukkan kapan objek dibuat atau diubah. Dalam pengujian di Windows 11, setiap kelas dan instans yang ditulis saat layanan WMI berjalan menerima waktu ketika layanan membuka repositori, ditambah 100 nanodetik untuk setiap penulisan. Objek yang dibuat beberapa hari setelah layanan dimulai menunjukkan waktu mulai tersebut. `InstanceTime2UTC` mengulang `ClassTimeUTC` dari kelas instans.

`ClassTimeUTC` dan `InstanceTime1UTC` hanya menunjukkan bahwa Windows terakhir menulis objek pada atau setelah waktu itu. Karena itu `super-timeline` tidak menempatkan baris WMI di lini masa dan menghitungnya sebagai rekaman tanpa waktu. Untuk mengetahui waktu pendaftaran, periksa log aktivitas WMI atau peristiwa Sysmon 19–21.

## Cakupan dan batasan { #limits }

Juntei selalu memasangkan peta objek dan peta indeks dari berkas yang sama. Jika salinan dari generasi yang sama berbeda, Juntei mengutamakan pasangan lengkap, lalu pasangan dengan rekaman yang paling banyak berhasil didekode. Generasi sebelumnya hanya dicoba jika tidak ada satu pun objek pada generasi yang lebih baru yang dapat didekode. Berkas peta yang tidak dapat dibaca juga membuat inventaris tidak lengkap, karena generasinya tidak diketahui dan mungkin merupakan yang terbaru. Lihat `MappingFile` dan `Problems` untuk mengetahui salinan yang dipilih dan alasannya.

Saat membandingkan salinan, Juntei memeriksa stempel waktu, SID pembuat, dan izin ruang nama. Jika jumlah rekaman dan masalah sama, Juntei mengutamakan salinan dengan lebih banyak ikatan yang kedua ujungnya berhasil dikenali, lalu membandingkan jumlah seluruh titik akhir yang dikenali. Jika hasilnya masih sama, Juntei memilih berkas pertama menurut urutan nama dan melaporkan bahwa nilainya sama.

`Indexed` berarti dapat dicapai melalui indeks yang dipilih. `IndexWithWarnings` menandai masalah repositori. `Partial` mempertahankan kolom yang dapat dibaca. `Undecoded` menunjukkan masalah masukan atau objek. Status ini tidak membedakan langganan yang masih aktif dari yang dihapus.

[Persistence Hunter](../persistence-hunter/index.md#wmi_event_subscription) secara terpisah mencari teks tertentu dalam data mentah yang mungkin tertinggal setelah penghapusan. Pembangunan ulang repositori atau penggunaan ulang halaman dapat menghilangkan bukti lama. Kedua metode tidak mendata penyedia WMI yang sedang berjalan.

Pembaca mendukung format 2.2 sejak Vista dengan pengenal 64 karakter. Format XP lama tidak didukung. Batas penelusuran indeks dan data yang diurai bertambah sesuai ukuran berkas repositori, sehingga repositori server yang besar dibaca sepenuhnya. Kedalaman pewarisan juga dibatasi. Setiap batas yang tercapai dilaporkan dalam keluaran.

Diuji dengan Windows 7, Windows 10 22H2, Windows 11, serta Windows Server 2016 dan 2019.

## Bacaan lanjutan { #further-details }

- [`parse-file wmi-repository`](../commands/execution.md#parse-file-wmi-repository) · [Repositori WMI](../resources/validation.md#wmi-repository)
- Microsoft Learn · [WMI](https://learn.microsoft.com/en-us/windows/win32/wmisdk/receiving-events-at-all-times) · [`__EventFilter`](https://learn.microsoft.com/en-us/windows/win32/wmisdk/--eventfilter) · [`__FilterToConsumerBinding`](https://learn.microsoft.com/en-us/windows/win32/wmisdk/--filtertoconsumerbinding)
- [Sysmon 1, 19–21](https://learn.microsoft.com/en-us/sysinternals/downloads/sysmon) · [Security 4688](https://learn.microsoft.com/en-us/windows/security/threat-protection/auditing/event-4688)
- [Joachim Metz, dtformats](https://github.com/libyal/dtformats/blob/main/documentation/WMI%20repository%20file%20format.asciidoc) · [Mandiant FLARE, python-cim](https://github.com/mandiant/flare-wmi/tree/master/python-cim) · [Sootmark WMI](https://github.com/Sootmark/wmi/tree/68c85870619a2a081d96857ab4da584858ddf360/tests/oracle)
