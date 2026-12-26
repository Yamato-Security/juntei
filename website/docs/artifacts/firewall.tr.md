# Windows Güvenlik Duvarı Günlükleri { #windows-firewall-logs }

## Günlüğün kaydettikleri { #what-the-log-records }

Günlük kaydı açık olduğunda Windows Güvenlik Duvarı bir metin günlüğü yazar: izin verdiği her bağlantı veya
bıraktığı her paket için bir satır. Her satırda protokol, kaynak ve hedef adresleri ile bağlantı noktaları, yön,
paketin boyutu ve TCP ya da ICMP ayrıntıları bulunur. Yeni Windows 11 sürümleri, soketin sahibi olan işlemin
kimliğini de ekler. Günlük, Security ve Sysmon olay günlüklerinden bağımsızdır; bu nedenle bu günlüklerin kapalı
olduğu, temizlendiği veya hiç toplanmadığı bir bilgisayarda da ağ etkinliğini gösterebilir.

Günlük W3C tarzı bir başlıkla başlar ve `#Fields` satırı, kendisinden sonraki her satırın alanlarını adlandırır:

```text
#Version: 1.5
#Software: Microsoft Windows Firewall
#Time Format: Local
#Fields: date time action protocol src-ip dst-ip src-port dst-port size tcpflags tcpsyn tcpack tcpwin icmptype icmpcode info path pid

2026-12-26 22:59:39 ALLOW TCP 192.0.2.8 192.0.2.10 50438 5985 0 - 0 0 0 - - - RECEIVE 4
2026-12-26 22:59:47 INFO-EVENTS-LOST - - - - - - - - - - - - 495 -
```

Windows Vista'dan Windows 10'a kadar olan sürümler aynı listeyi `pid` olmadan yazar. Juntei her satırı üstündeki
`#Fields` satırına göre okur; böylece iki düzeni de, farklı sırada bir alan listesini de ve Windows'un yazmadığı
alanları da okuyabilir.

- **`ALLOW`**: güvenlik duvarı bir bağlantıya izin verdi. Windows bunu her paket için değil, bağlantı kurulurken bir
  kez kaydeder. `SEND` giden, `RECEIVE` gelen yöndür.
- **`DROP`**: güvenlik duvarı bir paketi bıraktı; örneğin bir kuralın engellediği gelen bir bağlantı denemesi.
- **`INFO-EVENTS-LOST`**: Windows her satırı yazamadı. `Info`, kaç satırın kaybolduğunu gösterir.

<span class="evidence-strength">En iyi sonuç:</span> bilgisayarın güvenlik duvarı, kaydedilen zamanda bu adresler ve
bağlantı noktaları arasındaki bir bağlantıya izin vermiş veya bir paketi bırakmıştır. Günlük, bağlantının ardından
başarılı olup olmadığını, arkasında hangi kullanıcının olduğunu veya neyin gönderildiğini söylemez.

## Konum ve toplama { #location-and-collection }

```text
C:\Windows\System32\LogFiles\Firewall\pfirewall.log
C:\Windows\System32\LogFiles\Firewall\pfirewall.log.old
```

Günlük kaydı varsayılan olarak kapalıdır. Her profil (Etki Alanı, Özel ve Ortak) için ve izin verilen bağlantılar ile
bırakılan paketler için ayrı ayrı açılır; yalnızca güvenlik duvarı açık olan bir profil satır yazar. Bir yönetici
veya Grup İlkesi başka bir yol ve dosya adı belirleyebilir; her profilin kendi günlüğü de olabilir. Günlük en büyük
boyutuna ulaştığında (varsayılan 4.096 KB, en fazla 32.767 KB) Windows onu `pfirewall.log.old` olarak yeniden
adlandırır, önceki `.old` dosyasının yerine koyar ve yeni bir günlük başlatır. Yoğun bir bilgisayar iki dosyayı da
birkaç saatte doldurabilir.

Ayarlar `SYSTEM` kovanında,
`ControlSet00n\Services\SharedAccess\Parameters\FirewallPolicy\<profile>\Logging` altında bulunur
(`LogFilePath`, `LogFileSize`, `LogDroppedPackets` ve `LogSuccessfulConnections`; profiller `DomainProfile`, Özel
için `StandardProfile` ve `PublicProfile` adlarını taşır). Grup İlkesi ise bunları
`SOFTWARE\Policies\Microsoft\WindowsFirewall\<profile>\Logging` altına yazar. Eksik bir günlüğün veya izin verilen
bağlantıların eksik olmasının günlük kaydının kapalı olduğu anlamına gelip gelmediğini anlamak için bu ayarları
kontrol edin. Çalışan bir bilgisayarda `Get-NetFirewallProfile` bunları gösterir.

`Firewall` klasörünü ve ayarların belirttiği bir yoldaki her günlüğü toplayın. Dizin girdisi ve `auto-parse`, her
`pfirewall.log` ve `pfirewall.log.old` dosyasını ve güvenlik duvarının başlığıyla
(`#Software: Microsoft Windows Firewall`) başlayan diğer her `.log` veya `.old` dosyasını okur; örneğin bir ilkenin
belirlediği yoldaki `domainfw.log`.

## Analist için uyarılar { #analyst-cautions }

- **Zamanlar yereldir.** Windows bilgisayarın yerel saatini ofset olmadan yazar ve başlıkta `#Time Format: Local`
  yer alır. `TimeZone` değeri `Local` olur; başlık UTC diyorsa `UTC`, başlık bunu belirtmiyorsa veya günlüğün başlığı
  yoksa `Unknown` olur. Juntei zamanı yazıldığı gibi korur. Bilgisayarın saat dilimini `parse-registry system-info`
  ile bulun ve ofsetini `--assume-offset` ile `super-timeline` komutuna verin. Günlük yaz saatine geçişi veya yaz
  saatinden dönüşü kapsıyorsa tek bir ofset, günlüğün bir kısmı için yanlış olur.
- **Yalnızca yapılandırılanlar kaydedilir.** Bırakılan paketlerin günlüğe kaydı kapalıysa `DROP` satırı, izin verilen
  bağlantıların günlüğe kaydı kapalıysa `ALLOW` satırı olmaz. Güvenlik duvarı kapalı olan bir profil hiçbir şey
  kaydetmez. Windows 11 üzerindeki testlerde, hiçbir programın dinlemediği bir bağlantı noktasına yapılan bağlantı
  denemeleri hiç satır bırakmadı; dinlenen ama bir kuralın engellediği bir bağlantı noktasına yapılan denemeler ise
  `DROP` olarak kaydedildi. Bir port taraması, gönderdiği paketlerden çok daha az satır bırakabilir.
- **Bir `ALLOW` satırı başarılı bir oturum değildir.** Güvenlik duvarı bağlantının kurulmasına izin vermiştir. Hizmet
  bağlantıyı yine de reddetmiş olabilir; günlükte oturumun süresi veya gönderilen bayt sayısı yoktur. `Size`,
  bırakılan bir paketin boyutudur; Windows izin verilen bağlantılar için 0 yazar.
- **Yön, bilgisayara göredir.** `SEND` için kaynak bilgisayarın kendisidir; `RECEIVE` için hedef bilgisayarın
  kendisidir. Birden çok adresi olan bir bilgisayar, bu adreslerin her biriyle görünebilir.
- **İşlem kimliği bir programı veya kullanıcıyı değil, bir işlemi gösterir.** `ProcessID` yalnızca `pid` alanı bulunan
  günlüklerde vardır. İşlem kimlikleri yeniden kullanılır; bu nedenle onları aynı zamana ait işlem oluşturma
  olaylarıyla (Security 4688 veya Sysmon 1) eşleştirin. 4 numaralı işlem kimliği System işlemidir: çekirdeğin SMB
  sunucusu, HTTP.sys (WinRM ve IIS'e hizmet verir) ve ICMP bu kimlikle kaydedilir.
- **Satırlar sırasız olabilir ve kaybolabilir.** Windows günlüğü toplu olarak yazar. Bir `INFO-EVENTS-LOST` satırı,
  Windows'un onu yazdığı zamanı taşır; bu zaman ardından gelen satırlarınkinden sonra olabilir. Kaybolan satırlar
  geri gelmez.
- **Günlük değiştirilebilir.** Günlük bir metin dosyasıdır: yönetici haklarına sahip herkes günlük kaydını
  kapatabilir, günlüğü değiştirebilir veya silebilir. Bir boşluk kurcalamanın kanıtı değildir, ancak ayarları kontrol
  edin ve dosyaları `$MFT` ile USN Günlüğü'nde arayın.

## Juntei ile ayrıştırma { #parse-with-juntei }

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

Varsayılan dosya biçimi CSV'dir. `-t csv`, `-t json` veya `-t jsonl` verilip `-o` verilmezse kayıtlar stdout'a
yazılır. İki seçenek de verilmezse yalnızca bir özet gösterilir: günlükler ve başlık sürümleri, eyleme ve yöne göre
kayıtlar, yazıldığı hâliyle ilk ve son zaman, Windows'un kaydedemediği satırlar, bırakılan paketlerin kaynakları ve
protokole ve yerel bağlantı noktasına göre izin verilen gelen bağlantılar. Var olan çıktının üzerine yazmak için `-C`
ekleyin. Çıktı, `-C` ile bile hiçbir zaman girdi dosyalarından birinin üzerine yazılmaz.

Juntei her satır için bir kayıt yazar; günlükleri yol sırasıyla işler ve her günlüğü satır satır okur. `-f` ile
verilen dosya, güvenlik duvarının başlığıyla başlıyorsa adı ne olursa olsun okunur. Başlığı eksik olan bir günlük
(örneğin dosyanın başı kesildiği için) yalnızca Windows'un verdiği adlarla (`pfirewall.log` ve `pfirewall.log.old`)
ve Windows'un alan sırasıyla okunur; `Problems` bunu belirtir. Hasar çalışmayı durdurmaz: yarıda kesilmiş, son
alanından sonra değerler içeren, alanına uymayan bir değer taşıyan, NUL baytları içeren veya 8.192 bayttan uzun bir
satır, okunabilen kısmını korur ve `Problems` neyin yanlış olduğunu belirtir.

## Çıktı alanları { #output-fields }

| Alan | Yorumlama |
|---|---|
| `Time` | Satırın yazıldığı hâliyle `date` ve `time` değerleri (`YYYY-MM-DD HH:MM:SS`); başlık günlüğün UTC olduğunu söylüyorsa sonunda bir `Z` ile. Satırda geçerli bir tarih veya saat yoksa boş. |
| `TimeZone` | Günlüğün `#Time Format` satırına göre `Local`, `UTC` veya `Unknown`. Yukarıdaki uyarılara bakın. |
| `Action` | `ALLOW`, `DROP` veya `INFO-EVENTS-LOST`. Başka bir eylem yazıldığı gibi korunur. |
| `Protocol` | `TCP`, `UDP`, `ICMP` (ICMPv6 dahil) veya bir protokol numarası; örneğin IGMP için `2`. |
| `SourceIP`, `SourcePort` | Bağlantının veya paketin geldiği yer. |
| `DestinationIP`, `DestinationPort` | Gittiği yer. |
| `Direction` | `path` alanı: `SEND` (giden), `RECEIVE` (gelen), `FORWARD` veya `UNKNOWN`. |
| `ProcessID` | Soketin sahibi olan işlem (`pid`; yalnızca yeni Windows 11 sürümlerinde). |
| `Size` | Paketin bayt cinsinden boyutu. İzin verilen bağlantılar için 0. |
| `TcpFlags` | Bırakılan bir TCP paketinin bayrakları: `A` (ACK), `F` (FIN), `P` (PSH), `R` (RST), `S` (SYN) ve `U` (URG). |
| `TcpSyn`, `TcpAck` | TCP sıra ve onay numaraları. |
| `TcpWin` | TCP pencere boyutu. |
| `IcmpType`, `IcmpCode` | Bir ICMP paketinin türü ve kodu. |
| `Info` | `INFO-EVENTS-LOST` için kaç satırın kaybolduğu. |
| `Details` | Windows'un yazmadığı alanlar ve son alandan sonraki değerler (`Extra1`, `Extra2` vb.), `name: value` çiftleri olarak. |
| `SourceFile` | Günlük, girdi dizinine göre göreli yoluyla. |
| `Line` | Günlükteki satır numarası. |
| `LinePart` | NUL baytları satırı birkaç parçaya böldüğünde 1’den başlayan parça numarası. Satır bölünmemişse boş kalır. |
| `Problems` | Yarıda kesilmiş veya hasarlı bir satır, alanına uymayan bir değer, başlığı olmayan bir günlük veya zaman biçimini belirtmeyen bir başlık. Gizlemeyin. |

Günlükteki her `-` boş bir değerdir. JSON ve JSONL aynı alanları tutar: `Line` bir sayı, `Details` bir nesne,
`Problems` bir listedir ve boş değerler `null` olur. Günlük hiçbir bilgisayarın veya kullanıcının adını içermez:
bilgisayar, günlüğün bulunduğu diskin ait olduğu bilgisayardır.

## Zaman çizelgesi davranışı { #timeline-behavior }

`auto-parse`, kayıtları `NetworkActivity/FirewallLogs.csv` (veya `.json`/`.jsonl`) olarak kaydeder ve birleştirilmiş
`-j` zaman çizelgesine ekler. `-Z` ile UTC zamanları o ofsette gösterilir; yerel ve bilinmeyen zamanlar olduğu gibi
kalır. `super-timeline`, her satırın `Time` değerinden bir olay oluşturur:
`Windows Firewall allowed outbound connection`, `Windows Firewall allowed inbound connection`,
`Windows Firewall dropped inbound packet`, `Windows Firewall dropped outbound packet` veya
`Windows Firewall could not log every event`; yol olarak `TCP 192.0.2.8:50438 -> 192.0.2.10:5985` biçimini
kullanır (IPv6 adresleri köşeli parantez içinde yazılır). Yerel bir zaman yalnızca `--assume-offset` ile olaya
dönüşür.

Her satır dahil edilir. Windows, her biri en fazla 32 MB olan en çok iki dosya tutar ve her birinde birkaç yüz bin
satır bulunur; engellenen taramalar ve beklenmeyen bağlantılar da bir analistin zaman çizelgesinde aradığı şeylerdir.

## İnceleme stratejisi { #investigation-strategy }

1. Özeti okuyun: bırakılan paketlerin kaynakları ve yerel bağlantı noktasına göre izin verilen gelen bağlantılar,
   taramaları ve dışarıya açık hizmetleri bir bakışta gösterir.
2. Beklenmeyen adreslerden uzaktan erişim bağlantı noktalarına (RDP 3389, SMB 445, WinRM 5985 ve 5986, SSH 22) gelen
   bağlantıları ve tanımadığınız adreslere giden bağlantıları arayın; özellikle şüpheli bir işlemle eşleşen bir işlem
   kimliğinden gelenlere dikkat edin.
3. Bir bağlantının gerçekleşmediği sonucuna varmadan önce günlük kaydı ayarlarını ve `INFO-EVENTS-LOST` satırlarını
   kontrol edin.
4. Zamanları bilgisayarın ofsetiyle dönüştürün, ardından oturum açma olaylarıyla (oturum açma türü 3 veya 10 olan
   Security 4624), işlem oluşturma olaylarıyla, [SRUM](srum.md) ağ kullanımıyla ve uzak bilgisayarın günlükleriyle
   karşılaştırın. Filtering Platform Connection denetiminin açık olduğu yerlerde Security 5156 (izin verildi) ve 5157
   (engellendi) olayları aynı kararları programın yoluyla birlikte kaydeder.

## Test edilen sürümler { #tested-versions }

Testler, Windows 11 sürüm 26H2'nin (derleme 26300) bir laboratuvar sanal makinesinde yazdığı günlükleri kullanır:
IPv4 ve IPv6 üzerinden izin verilen ve bırakılan TCP, UDP ve ICMP trafiği, `pfirewall.log.old` dosyasına bir
döndürme, Windows'un başlıktan sonra yazdığı NUL dolgusu ve gerçek bir `INFO-EVENTS-LOST` satırı. Adresler, belgeleme
adresleriyle değiştirilmiştir. plaso'nun herkese açık test günlüğü ve sentetik günlükler, Windows Vista ile Windows
10 arasındaki 17 alanlı düzeni kapsar; sentetik günlükler ayrıca başka bir yoldaki günlükleri, tekrarlanan
başlıkları, farklı alan sıralarını ve zaman biçimlerini, eksik başlıkları ve hasarlı satırları da kapsar. Juntei,
plaso'nun kendi testinin beklediği değerleri verir; ayrı bir Python okuyucusu da her satırın her alanında aynı değeri
verir. Bkz. [Ayrıştırıcı Doğrulaması](../resources/validation.md#windows-firewall-logs).

## Daha fazla ayrıntı { #further-details }

- [Güvenlik Ayarları](security-settings.md): güvenlik duvarı profillerinin açık olup olmadığı
- [Sistem Bilgileri](system-info.md): `--assume-offset` için bilgisayarın saat dilimi
- [SRUM](srum.md): uygulamaya göre ağ kullanımı
- [Microsoft: Windows Güvenlik Duvarı günlük kaydını yapılandırma](https://learn.microsoft.com/en-us/windows/security/threat-protection/windows-firewall/configure-the-windows-firewall-log)
- [Microsoft: Set-NetFirewallProfile](https://learn.microsoft.com/en-us/powershell/module/netsecurity/set-netfirewallprofile)
- [plaso'nun Windows Güvenlik Duvarı ayrıştırıcısı](https://github.com/log2timeline/plaso/blob/main/plaso/parsers/text_plugins/winfirewall.py)
