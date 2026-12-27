# .NET CLR Kullanım Günlükleri { #net-clr-usage-logs }

## Günlüğün kaydettikleri { #what-the-log-records }

.NET Framework 4 çalışma zamanı (CLR), çalıştırdığı her program için küçük bir metin günlüğü tutar.
Böylece Auto NGen, yani [yerel görüntü görevi](https://learn.microsoft.com/en-us/dotnet/framework/tools/ngen-exe-native-image-generator#native-image-task),
programların kullandığı kitaplıkların yerel görüntülerini derleyebilir. Günlük, programın görüntü
dosyasının adını taşır ve programı çalıştıran hesabın profilinde tutulur:

```text
C:\Users\analyst\AppData\Local\Microsoft\CLR_v4.0\UsageLogs\QuillSorter.exe.log
```

Günlüğün satırları, bağlama bağlamlarını (binding context) ve programın genel derleme önbelleğinden (GAC)
yüklediği derlemeleri (assembly) listeler:

```text
1,"fusion","GAC",0
1,"WinRT","NotApp",1
3,"System, Version=4.0.0.0, Culture=neutral, PublicKeyToken=b77a5c561934e089","C:\WINDOWS\assembly\NativeImages_v4.0.30319_64\System\d973369fb896a5260fd1c55d1660e08d\System.ni.dll",0
2,"Microsoft.Activities.Build, Version=4.0.0.0, Culture=neutral, PublicKeyToken=31bf3856ad364e35",0
2,"C:\WINDOWS\system32\WinMetadata\Windows.Data.winmd",1
```

- **`1`**, bir bağlama bağlamını ve diğer satırların ona başvururken kullandığı numarayı bildirir. Bir
  masaüstü programının günlüğü `fusion`/`GAC` (0) ve `WinRT`/`NotApp` (1) ile başlar.
- **`3`**, çalışma zamanının yerel görüntüsünden yüklediği bir derlemedir; görüntünün yolu da yazılır.
- **`2`**, yerel görüntü olmadan yüklenen bir derlemedir. `WinRT` bağlamında bu, bir Windows Runtime
  meta veri dosyasının yoludur.

Günlük .NET koduna göre değil, işleme göre adlandırılır: çalışma zamanını barındıran yerel bir program,
örneğin `powershell.exe`, kendi adını taşıyan bir günlük alır. Programın kendisi, `mscorlib`, programın
klasöründen veya `Assembly.LoadFrom` ile yüklenen özel DLL'ler, bayt dizilerinden yüklenen derlemeler ve
kültüre özgü kaynak derlemeleri listelenmez.

<span class="evidence-strength">En iyi sonuç:</span> bu görüntü dosyası adına sahip bir .NET Framework
programı bu profilin hesabıyla çalışmış ve çalışma zamanı en az bir kez normal şekilde kapanmıştır.
Satırlar, dosyayı en son yazan çalıştırmanın GAC derlemelerini listeler. Günlükte yol, komut satırı,
karma veya zaman yoktur.

## Çalışma zamanı günlüğü ne zaman yazar ve siler { #when-the-runtime-writes-and-deletes-a-log }

Bu kurallar, Windows 11 (sürüm 26H2, ARM64) üzerinde çalışma zamanının `clr.dll` 4.8.10011.0 dosyasıyla,
x64, x86 ve ARM64 yapılarında yapılan testlerden ve bu yapının kodundan gelir.

- **Yalnızca çalışma zamanı normal şekilde kapandığında.** Günlük bir kez, `Main` döndüğünde veya
  program `Environment.Exit` çağırdığında yazılır. İşlenmeyen bir özel durumla veya
  `Environment.FailFast` ile sona eren ya da sonlandırılan bir program günlük yazmaz; çalışmakta olan
  bir programın günlüğü ancak program çıktığında ortaya çıkar.
- **En fazla 24 saatte bir.** Çalışma zamanı başlangıçta ve yazmadan önce bir kez daha, mevcut günlüğün
  son yazma zamanını okur. Günlük 24 saatten daha kısa bir süre önce yazılmışsa çalıştırma onu
  değiştirmez.
- **Dosyanın tamamı yeniden yazılır.** Sonraki bir çalıştırma eski günlüğün üzerine yenisini yazar.
  Dosya oluşturma zamanını korur ve satırlar yalnızca en son çalıştırmaya aittir.
- **32 KiB'ı aşan günlük yazılmaz.** Satırlar 32 KiB'lık bir arabellekte tutulur. Satırları bu
  arabelleğe sığmayan bir çalıştırma hiç günlük yazmaz. Testlerde 440 GAC derlemesi yükleyen bir
  program 28.985 baytlık bir günlük yazdı, 500 derleme yükleyen bir program ise hiç yazmadı.
- **Bu yapıda yalnızca bir kayıt defteri değeriyle.** Test edilen yapı, günlükleri yalnızca
  `AllowPotentiallyInsecureAutoNgenBehaviors` DWORD değeri `HKLM\SOFTWARE\Microsoft\.NETFramework`
  altında (32 bit programlar için `HKLM\SOFTWARE\WOW6432Node\Microsoft\.NETFramework` altında) 1
  olduğunda yazar. Bu değer olmadan hiç günlük yazılmadı. 2021 tarihli herkese açık araştırmalar,
  varsayılan ayarlara sahip bilgisayarlardaki günlükleri anlatır; yani önceki yapılar bu değer olmadan
  da günlük yazıyordu. Bir güncellemeden önce yazılmış günlükler silinene kadar kalır. Çalışma zamanının
  bu değeri ne zaman gerektirmeye başladığı test edilmedi.
- **Diğer ayarlar.** `NGenAssemblyUsageLog` çalışma zamanı ayarı (`HKLM\SOFTWARE\Microsoft\.NETFramework`
  veya `HKCU\SOFTWARE\Microsoft\.NETFramework` altında bir dize değeri ya da
  `COMPlus_NGenAssemblyUsageLog` ortam değişkeni) profil klasörünün yerine geçer: değer
  `C:\Temp\ulog` olduğunda günlük `C:\Temp\ulog\Microsoft\CLR_v4.0\UsageLogs` altına yazıldı. Herkese
  açık araştırmalara göre, var olmayan bir klasör hiç günlük yazılmaması demektir. Çalışma zamanının
  koduna göre, `HKLM\SOFTWARE\Microsoft\.NETFramework\NGen\Policy\v4.0` altında 0 olarak ayarlanan
  `OptimizeUsedBinaries` ilke değeri ve 1 olarak ayarlanan `UseLegacyJit` çalışma zamanı ayarı da
  günlük kaydını kapatır (test edilmedi).
- **30 gün sonra silinir.** `.NET Framework NGEN v4.0.30319` zamanlanmış görevlerinin çalıştırdığı
  `NGenTask.exe` dosyasının koduna göre görev günlükleri okur, ardından son yazma zamanı 30 günden
  eski olanları ya da
  `HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\SpaceManagement` altındaki
  `MinDaysInDisuse` ilke değerinde belirtilen gün sayısından eski olanları siler. Görev ya çalıştığı
  hesabın profilini ya da bilgisayardaki her profili işler. Bu test edilmedi. Görev bir profili
  işlemediyse o profildeki daha eski bir günlük kalır.

## Konum ve toplama { #location-and-collection }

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

Çalışma zamanı, işlemin `LOCALAPPDATA` klasörünün altına yazar; bu nedenle profil, programın çalıştığı
hesabı gösterir. Klasör adı çalışma zamanını belirtir: x64 için `CLR_v4.0`, x86 için `CLR_v4.0_32` ve
ARM64 için `CLR_v4.0_ARM64`. ARM64 Windows'ta AnyCPU veya x64 bir program öykünme altında x64 çalışma
zamanında çalıştı ve `CLR_v4.0` klasörüne yazdı; yerel ARM64 Windows PowerShell ise
`CLR_v4.0_ARM64` klasörüne yazdı. SYSTEM olarak çalışan 32 bit bir program, Windows dosya erişimini
yeniden yönlendirdiği için sistem profilinin `SysWOW64` kopyasına yazar. Paketlenmiş uygulamalar
günlüklerini paketlerinin `AC` klasörünün altında tutar (test edilmedi).

Sistem ve hizmet profilleri dahil, her profilin `AppData\Local\Microsoft\CLR_*` klasörlerini toplayın.
Dizin girdisi ve `auto-parse`, hangi profilde veya klasörde olursa olsun, bir `CLR_*` klasörünün
içindeki `UsageLogs` klasöründe bulunan her `.log` dosyasını okur. `UsageLogs` klasörünün yanındaki
`ngen.log`, NGen görevinin kendi günlüğüdür ve okunmaz.

## Zamanları okuma { #reading-the-times }

Günlükte zaman yoktur ve Juntei dosya sisteminden de zaman almaz. Günlük dosyasının zamanlarını
`$MFT` (`parse-ntfs mft`) ve USN Günlüğü (`parse-ntfs usn-journal`) üzerinden okuyun:

- **Oluşturma zamanı:** bu klasörde bu program adı için kaydedilen ilk normal kapanma. Günlük silinip
  yeniden yazıldıysa, örneğin NGen görevi onu sildikten sonra, bu zaman silinmeden sonraki ilk
  çalıştırmadır.
- **Son değiştirme zamanı:** mevcut satırları yazan çalıştırma; bir önceki yazmadan en az 24 saat
  sonradır.
- **Aradaki çalıştırmalar:** bir yazmadan sonraki 24 saat içindeki çalıştırmalar, anormal şekilde sona
  eren çalıştırmalar ve çok fazla derleme yükleyen çalıştırmalar dosyada iz bırakmaz. Oluşturma ve
  değiştirme zamanları arasında bir saniyeden az fark varsa dosyayı yalnızca kaydedilmiş tek bir
  çalıştırma yazmıştır.
- **Zaman, çalıştırmanın sonudur.** Çalışma zamanı günlüğü program kapanırken yazar; program bundan
  saniyeler, hatta günler önce başlamıştır.
- **USN Günlüğü kayıtları**, USN Günlüğü bu kayıtları hâlâ tutuyorsa, dosyanın ne zaman oluşturulduğunu
  ve yeniden yazıldığını gösterir; dosyanın mevcut zamanlarının artık göstermediği yazmalar da buna
  dahildir.

Erişim zamanı bir çalıştırma zamanı değildir.

## Analist için uyarılar { #analyst-cautions }

- **Ad yalnızca bir görüntü dosyası adıdır.** Yeniden adlandırılmış bir kopya yeni adıyla bir günlük
  alır; farklı klasörlerdeki aynı adlı programlar da tek bir günlüğü paylaşır. Günlük yol veya karma
  vermez.
- **Profil kişiyi değil, hesabı gösterir.** SYSTEM, LocalService veya NetworkService olarak çalışan
  hizmetler ve zamanlanmış görevler bu hesapların profillerine yazar. Başka bir kullanıcı olarak
  başlatılan bir program o kullanıcının profiline yazar.
- **Günlüğün bulunmaması pek bir şey kanıtlamaz.** Program .NET Framework kullanmıyor olabilir,
  sonlandırılmış veya çökmüş olabilir, kaydedilmiş önceki bir çalıştırmadan sonraki 24 saat içinde
  çalışmış olabilir, çok fazla derleme yüklemiş olabilir ya da günlükleri yalnızca
  `AllowPotentiallyInsecureAutoNgenBehaviors` ile yazan bir yapıda çalışmış olabilir. Günlüğü NGen
  görevi, bir kullanıcı veya bir temizleme aracı silmiş olabilir; yukarıdaki çalışma zamanı ayarları da
  günlük kaydını kapatabilir.
- **Satırlar son kaydedilen çalıştırmaya aittir.** Önceki çalıştırmalar başka derlemeler yüklemiş
  olabilir.
- **Windows'un kendi programları da günlük yazar.** Windows ile birlikte gelen .NET programlarının ve
  barındırıcılarının günlükleri, örneğin `powershell.exe.log`, yaygındır.
- **Günlükler değiştirilebilir.** Her biri, hesabın kendi profilindeki bir metin dosyasıdır.

## Juntei ile ayrıştırma { #parse-with-juntei }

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

Varsayılan dosya biçimi CSV'dir. `-t csv`, `-t json` veya `-t jsonl` verilip `-o` verilmezse kayıtlar
stdout'a yazılır. İki seçenek de verilmezse yalnızca bir özet gösterilir: günlükler, derleme satırları,
çalışma zamanı klasörleri, kullanıcılar ve programlar. Var olan çıktının üzerine yazmak için `-C`
ekleyin. Çıktı, `-C` ile bile hiçbir zaman girdi dosyalarından birinin üzerine yazılmaz.

Juntei, yol sırasıyla her günlük için bir kayıt yazar. Bir günlük, onu en son yazan çalıştırmanın tek
bir kaydıdır: dosya adı programı, klasörler ise kullanıcıyı ve çalışma zamanını verir. Satırlar
listelere dönüşür. Satır başına bir kayıt, programı ve kullanıcıyı her satırda tekrarlar ve çok sayıda
derleme yükleyen bir programı çok sayıda olay gibi gösterirdi.

`-f` ile her dosya bir kullanım günlüğü olarak okunur. Kullanıcı, dosyanın mutlak yolunda üstündeki
klasörlerden okunur; bu nedenle `-f` ile verilen bir günlük de kullanıcısını korur. Hasar çalışmayı
durdurmaz: boş bir dosya, NUL baytlarından oluşan bir dosya, kesilmiş bir son satır, NUL dolgusu,
UTF-16 metin veya bayt sırası işareti (çalışma zamanı bunları yazmaz), LF satır sonları, UTF-8 olmayan
baytlar, bilinmeyen satır türleri, hatalı biçimlendirilmiş satırlar ve bildirilmemiş bağlamlara yapılan
başvurular okunabilen her şeyi korur ve `Problems` neyin yanlış olduğunu belirtir. Bir dosyanın en
fazla 1 MiB'ı okunur.

## Çıktı alanları { #output-fields }

| Alan | Yorumlama |
|---|---|
| `ExecutableName` | Günlüğün `.log` olmadan dosya adı: programın görüntü dosyası adı, örneğin `powershell.exe`. |
| `User` | Günlüğü tutan profilin hesabı: `Users` veya `ServiceProfiles` altındaki klasör adı ya da sistem profili için `SYSTEM` (32 bit kopyası için `SYSTEM (SysWOW64)`). Günlük bir profilin `AppData\Local` klasörünün altında değilse boş. |
| `UserSource` | `User` klasörlerden okunduysa `ProfilePath`, aksi hâlde boş. |
| `Package` | Paketlenmiş bir uygulamanın günlüğü için paket klasörü (`Packages\<package>\AC`). |
| `Architecture` | `x64`, `x86` veya `ARM64`: klasöre yazan çalışma zamanı. |
| `RuntimeFolder` | `CLR_v4.0`, `CLR_v4.0_32`, `CLR_v4.0_ARM64` veya başka bir `CLR_` klasör adı. |
| `AssemblyCount` | Derleme satırlarının sayısı (`2` ve `3`). |
| `NativeImageCount` | Yerel görüntülerden yüklenen derlemelerin sayısı (`3` satırları). |
| `AssemblyNames` | Derlemelerin basit adları (veya bir meta veri dosyasının adı), günlükteki sırayla. |
| `Assemblies` | Derlemelerin görünen adları (veya meta veri dosyası yolları), yazıldığı hâliyle. |
| `NativeImages` | `3` satırlarındaki yerel görüntü yolları. |
| `Contexts` | Bağlama bağlamları: `0: fusion, GAC; 1: WinRT, NotApp`. |
| `SourceFile` | Günlük, girdi dizinine göre göreli yoluyla. |
| `Problems` | Boş veya hasarlı bir dosya, başka bir kodlama, hatalı biçimlendirilmiş bir satır, bildirilmemiş bir bağlam ya da klasörünkinden farklı bir mimariye ait yerel görüntüler. Gizlemeyin. |

CSV, listeleri `; ` ile birleştirir. JSON ve JSONL'de `AssemblyNames`, `NativeImages` ve `Problems`
dize listeleridir. `Assemblies`, `Line`, `Assembly`, `Name`, `Version`, `Culture`, `PublicKeyToken`,
`NativeImage` ve `Context` (bağlam numarası) alanlarını içeren nesnelerden oluşan bir listedir;
`Contexts` ise `Line`, `ID`, `Binder` ve `Scope` alanlarını içeren nesnelerden oluşan bir listedir. Boş
değerler `null` olur.

## Zaman çizelgesi davranışı { #timeline-behavior }

`auto-parse`, kayıtları `ProcessExecution/CLRUsageLogs.csv` (veya `.json`/`.jsonl`) olarak kaydeder ve
birleştirilmiş `-j` zaman çizelgesine ekler. Günlüklerde zaman bulunmadığından `super-timeline` bunlardan
olay oluşturmaz; kayıtlar ayrıştırılmış girdide kalır. Bir günlüğü zaman çizelgesine yerleştirmek için
dosyasının `$MFT` ve USN Günlüğü kayıtlarını kullanın.

## İnceleme stratejisi { #investigation-strategy }

1. Programları kullanıcıya göre listeleyin; Windows'un kendi .NET programları arasında olmayan ya da
   beklemediğiniz bir hesapla çalışmış adları arayın.
2. Derleme adlarını okuyun: bir programın hangi .NET kitaplıklarını kullandığını gösterirler, örneğin
   `System.Management.Automation` (PowerShell motoru), `System.DirectoryServices` veya
   `System.Net.Http`.
3. Her günlüğün oluşturma ve değiştirme zamanlarını ve USN Günlüğü kayıtlarını `parse-ntfs mft` ve
   `parse-ntfs usn-journal` ile bulun.
4. Programın yolunu ve diğer çalıştırma zamanlarını bulmak için adları [Prefetch](prefetch.md),
   [Amcache](amcache.md), [BAM](bam.md) ve işlem oluşturma olaylarıyla (Security 4688 veya Sysmon 1)
   karşılaştırın.

## Test edilen sürümler { #tested-versions }

Testler, çalışma zamanının `clr.dll` 4.8.10011.0 ile bir Windows 11 sürüm 26H2 (derleme 26300, ARM64)
laboratuvar sanal makinesinde, uydurma adlara sahip küçük test programları ve Windows PowerShell için
yazdığı günlükleri kullanır. Programlar bir WinRM oturumundan, oturum açmış kullanıcının oturumundan,
bir ağ paylaşımından ve `%TEMP%` klasöründen; SYSTEM, LocalService ve NetworkService olarak ve x64, x86
ve ARM64 çalışma zamanlarında çalıştı. Normal ve anormal şekilde sona erdiler, 24 saat içinde ve 24
saat sonra yeniden çalıştılar ve 3'ten 500'ün üzerine kadar GAC derlemesi yüklediler. Sentetik
günlükler hasarlı ve dönüştürülmüş dosyaları ve paketlenmiş bir uygulamanın klasörünü kapsar. Ayrı bir
Python okuyucusu, her günlüğün her alanında aynı değeri verir. Bkz.
[Ayrıştırıcı Doğrulaması](../resources/validation.md#net-clr-usage-logs).

## Daha fazla ayrıntı { #further-details }

- [Prefetch](prefetch.md), [Amcache](amcache.md) ve [BAM](bam.md): program çalıştırmalarının diğer izleri
- [Ana Dosya Tablosu ($MFT)](mft.md) ve [USN Günlüğü](usn-journal.md): günlük dosyalarının zamanları
- [Microsoft: Ngen.exe ve yerel görüntü görevi](https://learn.microsoft.com/en-us/dotnet/framework/tools/ngen-exe-native-image-generator#native-image-task)
- [bohops: EDR atlatma için .NET CLR kullanım günlüğünü kurcalama tekniklerinin incelenmesi](https://bohops.com/2021/03/16/investigating-net-clr-usage-log-tampering-techniques-for-edr-evasion/)
