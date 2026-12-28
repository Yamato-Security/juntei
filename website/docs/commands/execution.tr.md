# Dosya Komutları { #file-commands }

`parse-file`, artefakta özgü dosyaları işler: Prefetch, kısayollar, Jump Lists, .NET Framework'ün kullanım günlükleri, CryptoAPI'nin URL önbelleği, Defender tespit geçmişi, günlükleri ve karantinası, Windows Güvenlik Duvarı günlükleri, Windows 11 Not Defteri'nin kaydedilmiş sekmeleri, PowerShell geçmişi ve transkriptleri,
Outlook'un PST, OST, MSG ve OFT dosyaları, Geri Dönüşüm Kutusu'nun indeks dosyaları, Görev Zamanlayıcı'nın görev dosyaları, AnyDesk, TeamViewer, Splashtop, RustDesk, Atera ile ScreenConnect günlükleri, IIS, Apache, Nginx ve Tomcat erişim günlükleri, Unix kabukları ile Python ve Node.js istemlerinin geçmişleri ve Explorer'ın küçük resim önbellekleri. Otomatik Jump Lists bileşik dosya (compound file)
kapsayıcısı kullanır; özel Jump Lists farklı bir ikili düzen kullanır. Her ikisi de aynı artefakt
komutuna aittir.

Windows 11 22H2+ · [Program Uyumluluk Yardımcısı Günlükleri](../artifacts/pca.md) · `PcaAppLaunchDic.txt` · `PcaGeneralDb*.txt`

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file <COMMAND> [OPTIONS]

Commands:
  clr-usage-logs         Parse the .NET Framework's assembly usage logs (CLR_v4.0\UsageLogs\<program>.log)
  cryptnet-url-cache     Parse CryptoAPI's URL cache (certutil -urlcache downloads, CRLs and OCSP responses)
  defender-history       Parse Defender detection history
  defender-logs          Parse Defender MPLog and MPDetection logs
  defender-quarantine    Parse Defender quarantine
  firewall               Parse Windows Firewall logs (pfirewall.log and pfirewall.log.old)
  group-policy           Read cached, local and SYSVOL Group Policy files
  help                   Print this message or the help of the given subcommand(s)
  iis                    Parse IIS W3C and HTTPERR logs and optionally evaluate Sigma rules
  jump-lists             Parse Jump Lists
  lnk                    Parse shortcuts
  notepad-tabs           Parse Windows 11 Notepad's saved tabs and windows (TabState and WindowState)
  outlook                Parse Outlook PST, OST, MSG and OFT files
  pca                    Parse Windows 11 Program Compatibility Assistant logs
  powershell-history     Parse PowerShell command history (PSReadLine)
  powershell-transcript  Parse PowerShell transcripts (Start-Transcript and transcription policy)
  prefetch               Parse Prefetch files
  rdp-cache              Parse RDP bitmap caches (Cache????.bin and bcache*.bmc) and save their screen tiles as images
  recycle-bin            Parse Recycle Bin index files ($I files)
  remote-access          Parse AnyDesk, TeamViewer, Splashtop, RustDesk, Atera and ScreenConnect logs
  scheduled-tasks        Parse scheduled task definitions (Windows\System32\Tasks XML, Windows\Tasks .job files and exports)
  shell-history          Parse Unix shell, Python and Node.js command histories (Git Bash and WSL)
  thumbcache             Parse Windows thumbnail caches (thumbcache_*.db) and save their images
  web-access-logs        Parse Apache, Nginx and Tomcat access logs and optionally evaluate Sigma rules
  wmi-repository         Inventory WMI repository classes, instances and permanent event subscriptions

Options:
  -h, --help  Print help
```

## `parse-file clr-usage-logs` { #parse-file-clr-usage-logs }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file clr-usage-logs <INPUT> [OPTIONS]

Read the logs the .NET Framework 4 runtime writes for Auto NGen: UsageLogs\<program>.log in the
CLR_v4.0, CLR_v4.0_32 and CLR_v4.0_ARM64 folders of each profile's AppData\Local\Microsoft. One row
per log, with the program it is named after, the user from the profile path and the GAC assemblies
and native images the program loaded. The logs hold no times.

Input:
  -d, --directory <DIR>  Directory to search recursively for CLR usage logs (.log files in Microsoft\CLR_*\UsageLogs folders)
  -f, --file <FILE>      File path to one CLR usage log

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
  -C, --clobber             Overwrite files when saving

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file clr-usage-logs -d evidence/ -o clr-usage-logs.csv
juntei parse-file clr-usage-logs -f Users/analyst/AppData/Local/Microsoft/CLR_v4.0/UsageLogs/powershell.exe.log -t json
```

Günlük başına bir kayıt: günlüğe adını veren program, profil yolundan alınan kullanıcı, çalışma
zamanının mimarisi ve günlüğün satırlarındaki bağlama bağlamları, GAC derlemeleri ve yerel görüntüler.
Günlüklerde zaman bulunmaz; bunun yerine dosyaların `$MFT` zamanlarını okuyun. Özet, kullanıcıları ve
programları listeler. Bkz. [.NET CLR Kullanım Günlükleri](../artifacts/clr-usage-logs.md).

## `parse-file cryptnet-url-cache` { #parse-file-cryptnet-url-cache }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file cryptnet-url-cache <INPUT> [OPTIONS]

Read the MetaData and Content files of each CryptnetUrlCache folder: the URL, last sync time and HTTP
response details of everything CryptoAPI and certutil -urlcache downloaded, with the content's hashes.

Input:
  -d, --directory <DIR>  Directory to search recursively for CryptnetUrlCache folders
  -f, --file <FILE>      File path to one MetaData file (its Content file is read from ..\Content)

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
  -C, --clobber             Overwrite files when saving

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file cryptnet-url-cache -d evidence/ -o cryptnet-url-cache.csv
juntei parse-file cryptnet-url-cache -f CryptnetUrlCache/MetaData/42144B09D3FB4C625C8B9515846C4CD0 -t jsonl
```

Önbellekteki her girdi için bir kayıt: URL, son eşitleme zamanı (UTC), sunucunun yanıt ayrıntıları
ve içeriğin türü ile karmaları. Özet, `certutil -urlcache` ile getirilen bir dosya gibi sertifika
verisi olmayan indirmeleri listeler. Bkz. [CryptnetUrlCache](../artifacts/cryptnet-url-cache.md).

## `parse-file defender-history` { #parse-file-defender-history }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file defender-history <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Directory to search recursively for detection history files (Scans\History\Service\DetectionHistory\<nn>\<GUID>)
  -f, --file <FILE>      File path to one detection history file (DetectionHistory\<nn>\<GUID>)

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
  -C, --clobber             Overwrite files when saving

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file defender-history -d evidence/ -o defender-history.csv
juntei parse-file defender-history -f DetectionHistory/02/6AFE33A0-19BA-4FFF-892F-B700539D7D63 -t jsonl
```

Her tespitin her kaynağı için bir kayıt üretilir; Defender'ın hiç karantinaya almadığı tehditler de dahildir.
Bkz. [Defender Tespit Geçmişi](../artifacts/defender-history.md).

## `parse-file defender-logs` { #parse-file-defender-logs }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file defender-logs <INPUT> [OPTIONS]

Read the protection logs (MPLog-*.log) and detection logs (MPDetection-*.log) in
ProgramData\Microsoft\Windows Defender\Support.

Input:
  -d, --directory <DIR>  Directory to search recursively for Defender logs (MPLog-*.log and MPDetection-*.log)
  -f, --file <FILE>      File path to one Defender log (MPLog-*.log or MPDetection-*.log)

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
  -C, --clobber             Overwrite files when saving

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file defender-logs -d evidence/ -o defender-logs.csv
juntei parse-file defender-logs -f MPLog-20220310-113238.log -t jsonl
```

Defender'ın koruma ve tespit günlüklerinin yazdığı her girdi için bir kayıt üretilir: taranan programlar,
tespitler ve bunlara karşı ne yapıldığı, komut satırları, karmalarla birlikte bulut sorguları, engellenen
dosyalar, davranış izleme, dışlamalar ve hizmetin başlatılmaları ve sürümleri.
Bkz. [Defender Koruma Günlükleri](../artifacts/defender-logs.md).

## `parse-file defender-quarantine` { #parse-file-defender-quarantine }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file defender-quarantine <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Directory to search recursively for Defender quarantine folders (a volume, a Quarantine folder, a collection of hosts)
  -f, --file <FILE>      File path to one quarantine entry (Quarantine\Entries\{GUID})

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
      --extract <DIR>       Write quarantined files (likely malware, never run) with a .quarantined extension
  -C, --clobber             Overwrite files when saving or extracting

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file defender-quarantine -d evidence/ -o quarantine.csv
juntei parse-file defender-quarantine -d evidence/ -o quarantine.csv --extract isolated-output/
```

Çıkarma işlemi ikili güvenlik akışlarını korur ve ayrıca sahiplik, izinler ve SDDL içeren okunabilir
`.security_descriptor.txt` raporları oluşturur. Bkz. [Defender Karantinası](../artifacts/defender-quarantine.md).

## `parse-file firewall` { #parse-file-firewall }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file firewall <INPUT> [OPTIONS]

Read Windows Firewall's text logs: pfirewall.log and pfirewall.log.old in
Windows\System32\LogFiles\Firewall, or a log at another path. One row per allowed connection,
dropped packet or lost-events line, each read by the log's #Fields header. Times stay as written, in
the computer's local time.

Input:
  -d, --directory <DIR>  Directory to search recursively for Windows Firewall logs (pfirewall.log, pfirewall.log.old and .log or .old files with the firewall's header)
  -f, --file <FILE>      File path to one Windows Firewall log

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
  -C, --clobber             Overwrite files when saving

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file firewall -d evidence/ -o firewall.csv
juntei parse-file firewall -f Windows/System32/LogFiles/Firewall/pfirewall.log -t jsonl
```

Günlüğün her satırı için bir kayıt: güvenlik duvarının izin verdiği her bağlantı, bıraktığı her paket ve
kaybolan olayları bildiren her satır. Satırlar günlüğün kendi `#Fields` başlığına göre okunur; zaman, bilgisayarın yerel saatiyle
yazıldığı gibi kalır. Özet, bırakılan paketlerin kaynaklarını ve izin verilen gelen bağlantıları yerel bağlantı
noktasına göre listeler. Bkz. [Windows Güvenlik Duvarı Günlükleri](../artifacts/firewall.md).

## `parse-file group-policy` { #parse-file-group-policy }

[Grup İlkesi dosyaları](../artifacts/group-policy.md#files) — Yerel ilkeler, önbellekteki şablonlar, kayıt defteri ayarları, güvenlik şablonları, tercihler ve betik kayıtları

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file group-policy <INPUT> [OPTIONS]

Read GPT.ini, Registry.pol, GptTmpl.inf, preference XML, policy comments and script registrations.

Input:
  -d, --directory <DIR>  Directory to search recursively for Group Policy evidence
  -f, --file <FILE>      Path to one input file

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. With -t and without -o, the records are written to stdout
  -C, --clobber             Overwrite files when saving

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```shell
juntei parse-file group-policy -d evidence/ -o GroupPolicy.csv
juntei parse-file group-policy -f Registry.pol -t jsonl
```

## `parse-file iis` { #parse-file-iis }

Her IIS W3C isteği o sırada geçerli olan alan başlığına göre ayrıştırılır. Zaman UTC cinsindendir. Yol ve sorgunun kodlaması korunur. Kaynak dosya ve satır numarası kanıtı bulmayı sağlar.

`#Fields:` başlığında `cs-uri-stem` bulunan IIS `.log` dosyalarını kullanın. Juntei, desteklenen ilk başlıktan önceki satırları atlar.

Juntei, `#Fields:` başlığında `cs-uri` ve `s-reason` bulunan HTTP.sys hata günlüklerini de `Windows/System32/LogFiles/HTTPERR` dizininden okur. `LogType` alanını `HTTPERR` değerine göre filtreleyip `ErrorReason` ve `QueueName` alanlarını inceleyin. İstek IIS’e ulaşmadan önce hata oluşabilir. Durum kodu yoksa sonuç bilinmez. Tek kayıtlık Sigma kuralları bu hatalarda da çalışır; IIS korelasyonları ise bu hataları dışarıda bırakır.

`LoggedURI`, HTTP.sys tarafından kaydedilen `cs-uri` değerinin tamamını saklar. HTTP.sys değerin kodunu çözmüş veya değeri kısaltmış olabileceğinden ilk `?` işaretinde `URIStem` ve `URIQuery` olarak yapılan ayrım yaklaşık bir sonuç verir.

Bir HTTPERR kaydı özel bir korelasyonda kullanılan bir temel kuralla eşleşirse Juntei her taramada bir kez uyarı verir ve bastırılan uyarıları sayar. Tekil uyarıları korumak için Sigma'nın `correlation` bloğuna `generate: true` ekleyin. HTTPERR kayıtları korelasyon dışında kalır.

IIS2heal kuralları şüpheli kullanıcı aracılarını, yük parçalarını ve olası web kabuğu yollarını işaretler. Bir korelasyon kuralı, aynı istemci ve site için yönlendirme veya ret sonrasında 30 dakika dolmadan gelen `200` yanıtını arar. Yollar farklı yazılmış olmalı ve normalleştirildikten sonra eşleşmelidir. İkinci isteğin `cs-username` sütununda `-` bulunmalıdır. Sütun yoksa koşul sağlanmaz.

```sh
juntei parse-file iis -d evidence -o iis-results --sigma
juntei parse-file iis -f httperr1.log -o http-errors --sigma
juntei parse-file iis -f u_ex261210.log -o json-results -t jsonl --sigma-rules local-rules
juntei auto-parse -d evidence -o parsed --sigma
```

İsteğe bağlı Sigma taraması NemesIIS ve IIS2Bleed istek göstergelerini içerir. Yoklama ve başarısız girişimler de uyarı oluşturabilir. Kod yürütüldüğünü doğrulamak için HTTP durumunu ve uç nokta kanıtlarını inceleyin. `--sigma-rules` Sigma korelasyon kurallarını da yükler. Yerleşik IIS2Bleed korelasyonu, 8.3 kısa ad isteğinin ardından aynı istemciye bir aralık yanıtı gönderildiğinde uyarı verir. Juntei istekleri sunucu ve siteye göre eşleştirir. IIS bu alanları kaydetmiyorsa her sitenin dönüşümlü günlük dosyalarını o siteye ait ayrı bir dizinde bir arada tutun.

[Ortak IIS kuralları](https://github.com/Yamato-Security/iis-sigma-rules), kodu çözülmüş URI içinde SQL enjeksiyonu, siteler arası betik çalıştırma, işletim sistemi komutu enjeksiyonu, dizin geçişi ve sunucu taraflı istek sahteciliği belirtilerini arar. İstek içeriğini inceleyen altı kural, sıradan `404` yanıtlarını yok sayar. IIS istek filtresi girişimi engellemiş olabileceğinden içerik eşleşirse `404.5`, `404.11`, `404.18` ve `404.19` yanıtlarında da uyarı oluşturur. Günlükleri dışarı aktarırken `sc-substatus` alanını koruyun. Standart W3C günlükleri POST isteğinin gövdesini içermez.

Kurallar ayrıca IIS günlüklerinde Exchange ProxyShell yönlendirme kalıplarını, statik Exchange kaynaklarına yapılan olağan dışı POST isteklerini, SharePoint ToolShell belirtilerini, joker karakterlerle yapılan 8.3 dosya adı sorgularını ve F5 iControl Bash uç noktasına gönderilen POST isteklerini algılar. Varsa `cs-uri-query` ve `cs(Referer)` alanlarını koruyun.

Diğer kurallar hassas yollara yapılan istekleri, zorla gezinmeyi, yükleme klasörlerindeki betikleri ve tarama araçlarının kullanıcı aracısı dizelerini işaretler. `304` yanıtında dosya içeriği yer almaz. Betik yoluna başarılı bir `PUT` isteği, WebDAV `MOVE` veya `COPY` işlemlerinden daha yüksek önceliklidir. Hedefi belirlemek için dosya işlemlerini inceleyin. Parola tahmini kuralı, aynı istemci beş dakika içinde aynı sitede en az 20 kez IIS oturumu açamadığında uyarı verir.

CVE-2026-105519 kuralı, yol ile sorgunun birleştiği noktada dizin geçişi örüntüsü aramak için `cs-uri-stem` ve `cs-uri-query` alanlarını birlikte inceler. Sunucu hata döndürse bile girişimi bildirir. Tek başına `200` yanıtı, yetkilendirme denetiminin aşıldığını kanıtlamaz.

Juntei, IIS günlüklerinde FTP, SMTP veya NNTP olarak tanımlanabilen trafiği atlar. Yoğun bir sunucu milyonlarca istek kaydedebildiğinden [`super-timeline`](super-timeline.md) varsayılan olarak yalnızca Sigma uyarılarını ekler; tüm istekleri eklemek için `--include-iis-requests` kullanın.

Apache, Nginx ve Tomcat için aynı istek sütunlarını yazan ve yalnızca IIS'e özgü olmayan kuralları çalıştıran [`parse-file web-access-logs`](#parse-file-web-access-logs) komutunu kullanın.

[IIS W3C](https://learn.microsoft.com/en-us/iis/configuration/system.applicationhost/sites/site/logfile/) · [Sigma / NemesIIS](https://github.com/Yamato-Security/juntei/blob/dev/THIRD_PARTY_NOTICES/iis/README.md)

## `parse-file jump-lists` { #parse-file-jump-lists }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file jump-lists <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Directory to search recursively for jump lists (*.automaticDestinations-ms, *.customDestinations-ms)
  -f, --file <FILE>      File path to one jump list
      --code-page <CP>   Code page of text in links that isn't Unicode: the system's ANSI code page (932 for Japanese) [default: 1252]

Output:
  -o, --output <PATH>       Save every entry: a directory of CSV tables, or a file (json, jsonl)
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, json and jsonl are written to stdout
  -C, --clobber             Overwrite files when saving

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file jump-lists -d evidence/ -o jump-lists
juntei parse-file jump-lists -f sample.automaticDestinations-ms -t jsonl | jq .
```

Bkz. [Jump Lists](../artifacts/jump-lists.md).

## `parse-file lnk` { #parse-file-lnk }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file lnk <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Directory to search recursively for shortcuts (*.lnk)
  -f, --file <FILE>      File path to one shortcut
      --code-page <CP>   Code page of text that isn't Unicode: the system's ANSI code page (932 for Japanese) [default: 1252]

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
  -C, --clobber             Overwrite files when saving

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file lnk -d evidence/ -o lnk.csv
juntei parse-file lnk -f suspicious.lnk -t jsonl | jq .
```

Bkz. [LNK Kısayolları](../artifacts/lnk.md).

## `parse-file notepad-tabs` { #parse-file-notepad-tabs }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file notepad-tabs <INPUT> [OPTIONS]

Read the files Windows 11 Notepad keeps its session in (LocalState\TabState and WindowState in its
package folder): each tab's file path, encoding, settings and text, with unsaved edits replayed, and
each window's tab order and position.

Input:
  -d, --directory <DIR>  Directory to search recursively for Notepad's TabState and WindowState folders
  -f, --file <FILE>      File path to one tab or WindowState file (the files of the same tab or window beside it are read too)

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
  -C, --clobber             Overwrite files when saving

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file notepad-tabs -d evidence/ -o notepad-tabs.csv
juntei parse-file notepad-tabs -f LocalState/TabState/a5fe7595-b7c3-4a7a-9c86-a14c41a5812d.bin -t jsonl
```

Her sekme için bir kayıt ve her WindowState kopyası için bir kayıt. Bir sekme, kaydedilmiş dosyasının yolunu, kodlamasını ve satır sonlarını, ayarlarını ve metnini gösterir; Not Defteri'nin metnin arkasında tuttuğu kaydedilmemiş düzenlemeler metne yeniden uygulanır. Bir pencere sekmelerini sırayla, etkin sekmeyi ve pencerenin konumunu ve boyutunu gösterir. Özet, kaydedilmemiş metni olan her sekmeyi listeler. Bkz. [Not Defteri Sekmeleri](../artifacts/notepad-tabs.md).

## `parse-file outlook` { #parse-file-outlook }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file outlook <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Directory to search recursively for Outlook files (*.pst, *.ost, *.msg, *.oft)
  -f, --file <FILE>      File path to one PST, OST, MSG or OFT file (told apart by its contents, whatever its name)
      --code-page <CP>   Code page of text that isn't Unicode, for items that don't give theirs: the system's ANSI code page (932 for Japanese) [default: 1252]

Output:
  -o, --output <PATH>              Save every row: a directory of CSV tables, or a file (json, jsonl)
  -t, --output-type <TYPE>         Output type: csv (default), json, jsonl. Without -o, json and jsonl rows are written to stdout
      --properties                 Also write every property of the stores, folders, items, recipients and attachments (the Properties table)
      --extract-attachments <DIR>  Write each attachment's data once to DIR, named by its SHA-256 (attachments can be malware: never run them)
  -C, --clobber                    Overwrite files when saving or extracting

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file outlook -d Users -o outlook-csv
juntei parse-file outlook -f mailbox.ost -t jsonl | jq 'select(.Table == "Items")'
juntei parse-file outlook -f invoice.msg -o msg-csv --properties --extract-attachments isolated-output/
```

Tablolar şunlardır: okunan dosyalar, bunların klasörleri, her öğe (klasörlerin gizli öğeleri ve
eklere gömülü öğelerle birlikte), alıcılar, ekler, kişiler, takvim öğeleri ve görevler; `--properties`
ile de saklandığı haliyle her özellik. Bkz. [Outlook](../artifacts/outlook.md).

## `parse-file pca` { #parse-file-pca }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file pca <INPUT> [OPTIONS]

Read PcaAppLaunchDic.txt (each program's last launch) and PcaGeneralDb0.txt and PcaGeneralDb1.txt
(abnormal exits and other compatibility events) in C:\Windows\appcompat\pca.

Input:
  -d, --directory <DIR>  Directory to search recursively for PcaAppLaunchDic.txt and PcaGeneralDb<n>.txt
  -f, --file <FILE>      File path to one PCA log (PcaAppLaunchDic.txt or PcaGeneralDb<n>.txt)

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
  -C, --clobber             Overwrite files when saving

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file pca -d evidence/ -o pca.csv
juntei parse-file pca -f PcaAppLaunchDic.txt -t jsonl
```

Başlatma sözlüğünün (her programın son başlatılması) ve genel veritabanlarının (anormal çıkışlar,
engellenen sürücüler, başarısız yükleyiciler ve çözümleyici çağrıları) her satırı için, yazıldığı
hâliyle UTC zamanıyla birlikte bir kayıt. Bkz.
[Program Uyumluluk Yardımcısı Günlükleri](../artifacts/pca.md).

## `parse-file powershell-history` { #parse-file-powershell-history }

```text
Usage: juntei parse-file powershell-history <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find PSReadLine history files (PSReadLine\*_history.txt)
  -f, --file <FILE>      Parse one history file, including a renamed copy

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  csv (default), json, jsonl
  -C, --clobber             Overwrite files when saving

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file powershell-history -d evidence/ -o powershell-history.csv
juntei parse-file powershell-history -f copied-history.txt -t jsonl
```

`-o` olmadan kayıtları stdout'a yazmak için `-t` belirtin; ikisi de yoksa komut özet gösterir. `json` ayrı, okunabilir biçimlendirilmiş nesneler; `jsonl` satır başına bir nesne yazar. Bağımsız komutta `-Z` seçeneği yoktur. Kodlama ve yorumlama için [PowerShell geçmişi](../artifacts/powershell-history.md) sayfasına bakın.

## `parse-file powershell-transcript` { #parse-file-powershell-transcript }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file powershell-transcript <INPUT> [OPTIONS]

Read the transcripts that Start-Transcript and transcription policy write
(PowerShell_transcript.<computer>.<id>.<time>.txt): each session's header, commands, output and end.

Input:
  -d, --directory <DIR>  Directory to search recursively for PowerShell_transcript.*.txt
  -f, --file <FILE>      File path to one PowerShell transcript (any name)

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
  -C, --clobber             Overwrite files when saving

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file powershell-transcript -d evidence/ -o transcripts.csv
juntei parse-file powershell-transcript -f transcript-copy.txt -t jsonl
```

Her oturum başlangıcı, komut (çıktısıyla birlikte) ve oturum bitişi için, PowerShell'in bilgisayarın yerel saatinde yazdığı zamanlarla birlikte bir kayıt. Bir komutun zamanı yalnızca çağrı üst bilgileri varsa bulunur. Bkz. [PowerShell transkriptleri](../artifacts/powershell-transcripts.md).

## `parse-file prefetch` { #parse-file-prefetch }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file prefetch <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Directory to search recursively for prefetch files (*.pf)
  -f, --file <FILE>      File path to one prefetch file

Records:
  -T, --timeline  One record per execution (the last 8 run times of every file), sorted by time

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. With -t and without -o, records are written to stdout
  -C, --clobber             Overwrite files when saving

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file prefetch -d evidence/ -o prefetch.csv
juntei parse-file prefetch -d evidence/ -T -o prefetch-timeline.csv
```

Bkz. [Prefetch](../artifacts/prefetch.md).

## `parse-file rdp-cache` { #parse-file-rdp-cache }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file rdp-cache <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Directory to search recursively for RDP bitmap caches (Cache????.bin, bcache*.bmc)
  -f, --file <FILE>      File path to one RDP bitmap cache file

Output:
  -o, --output <FILE>       Save every tile's record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
  -x, --extract <DIR>       Save each cache file's tiles as BMP images (for RdpCacheStitcher) and a PNG collage, a folder per cache file
      --collage-only        With --extract, save only the collages
      --collage-width <N>   Tiles per row of the collages [default: 64]
  -C, --clobber             Overwrite files when saving or extracting

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file rdp-cache -d evidence/ -o rdp-cache.csv --extract rdp-cache/
juntei parse-file rdp-cache -f Cache0000.bin --extract rdp-cache/ --collage-only
```

Bkz. [RDP Bitmap Önbelleği](../artifacts/rdp-cache.md).

## `parse-file recycle-bin` { #parse-file-recycle-bin }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file recycle-bin <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Directory to search recursively for Recycle Bin index files ($I files)
  -f, --file <FILE>      File path to one $I file

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
  -C, --clobber             Overwrite files when saving

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file recycle-bin -d evidence/ -o recycle-bin.csv
juntei parse-file recycle-bin -f '$IABC123.docx' -t jsonl | jq .
```

Bkz. [Geri Dönüşüm Kutusu](../artifacts/recycle-bin.md).

## `parse-file remote-access` { #parse-file-remote-access }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file remote-access <INPUT> [OPTIONS]

Read connection_trace.txt, file_transfer_trace.txt and *.trace (AnyDesk), Connections_incoming.txt,
Connections.txt and TeamViewer*_Logfile.log (TeamViewer), SPLog.txt and FTCLog.txt (Splashtop),
the logs in a RustDesk folder, Atera's package logs (Packages\AgentPackage*\log.txt) and a
ScreenConnect client's user.config.

Input:
  -d, --directory <DIR>  Directory to search recursively for AnyDesk, TeamViewer, Splashtop, RustDesk, Atera and ScreenConnect logs
  -f, --file <FILE>      File path to one log (connection_trace.txt, ad_svc.trace, Connections_incoming.txt, TeamViewer15_Logfile.log, SPLog.txt…)
  -a, --all-lines        Include every log line, not only connections, sessions, addresses and file transfers

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
  -C, --clobber             Overwrite files when saving

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file remote-access -d evidence/ -o remote-access-logs.csv
juntei parse-file remote-access -f "C:/ProgramData/AnyDesk/connection_trace.txt" -t jsonl
```

Her bağlantı, oturum isteği, uzak kimlik veya adres, kimlik doğrulama, dosya aktarımı, komut ve oturum
sonu için bir kayıt yazılır; her kayıt, satırı ve zamanı yazıldığı hâliyle ve UTC zamanının dayanağıyla birlikte
tutar. Bkz. [Uzaktan Erişim Aracı Günlükleri](../artifacts/remote-access-logs.md).

## `parse-file shell-history` { #parse-file-shell-history }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file shell-history <INPUT> [OPTIONS]

Read .bash_history, .sh_history (bash or ksh93), .zsh_history, .zhistory, fish_history (in
.local\share\fish), .python_history and .node_repl_history in user profiles and WSL home folders:
one row per command, with the time the shell wrote for it (bash time stamps, zsh EXTENDED_HISTORY,
fish).

Input:
  -d, --directory <DIR>  Directory to search recursively for history files in user profiles and WSL home folders
  -f, --file <FILE>      File path to one history file (another name is recognized by its content)

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
  -C, --clobber             Overwrite files when saving

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file shell-history -d evidence/ -o shell-history.csv
juntei parse-file shell-history -f copied/.zsh_history -t jsonl
```

Her geçmiş girdisi için dosyadaki sırayla bir kayıt yazılır; kayıt kullanıcıyı, WSL dağıtımını ve kabuğun girdi için
yazdığı zamanı (bash zaman damgaları, zsh'nin `EXTENDED_HISTORY` biçimi ve fish) UTC olarak içerir. Girdilerin çoğunun
zamanı yoktur. Bkz. [Unix kabuğu ve REPL geçmişi](../artifacts/shell-history.md).

## `parse-file scheduled-tasks` { #parse-file-scheduled-tasks }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file scheduled-tasks <INPUT> [OPTIONS]

Read the Task Scheduler's task definitions (the XML files in Windows\System32\Tasks), Task Scheduler 1.0's
.job files (Windows\Tasks) and exported task XML: one record per action, with the task's registration details,
principal, settings and triggers, and a .job file's last run time, exit code and status.

Input:
  -d, --directory <DIR>  Directory to search recursively for Windows\System32\Tasks folders and Windows\Tasks\*.job files (or a copied Tasks folder)
  -f, --file <FILE>      File path to one task file, .job file or exported task XML

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
  -C, --clobber             Overwrite files when saving

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file scheduled-tasks -d evidence/ -o scheduled-tasks.csv
juntei parse-file scheduled-tasks -f exported-task.xml -t jsonl
juntei parse-file scheduled-tasks -f At1.job -t json
```

Her görevin her eylemi için bir kayıt yazılır (eylemi olmayan bir görev için de bir kayıt); kayıt, komutu veya COM
işleyicisini, görevin çalıştığı hesabı, sözcüklerle yazılmış tetikleyicileri, tüm ayarları ve kayıt ayrıntılarını
içerir. Görev Zamanlayıcı 1.0 `.job` dosyaları (`Windows\Tasks\*.job`) aynı sütunları doldurur ve son çalıştırma
zamanını (yerel saat), çıkış kodunu ve durumu ekler; bu dosyalar hesap kaydetmez. Zamanlar, saat dilimi
dayanaklarıyla birlikte yazıldığı gibi kalır. Özet, `\Microsoft\` dışındaki görevlerin çalıştırdığı komutları
listeler. Bkz. [Zamanlanmış Görev Dosyaları](../artifacts/scheduled-tasks.md).

## `parse-file thumbcache` { #parse-file-thumbcache }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file thumbcache <INPUT> [OPTIONS]

Read Explorer's thumbnail caches (thumbcache_16.db to thumbcache_2560.db, thumbcache_sr.db, thumbcache_wide.db,
thumbcache_exif.db, thumbcache_wide_alternate.db, thumbcache_custom_stream.db) and thumbcache_idx.db from
Windows Vista to Windows 11: one row per cached entry with its cache ID, image type, size, SHA-256 and checksum
results. Windows Search keeps the same cache ID for each indexed file (System.ThumbnailCacheId).

Input:
  -d, --directory <DIR>  Directory to search recursively for thumbnail caches (thumbcache_*.db)
  -f, --file <FILE>      File path to one thumbnail cache file or thumbcache_idx.db (a cache file is read with the thumbcache_idx.db beside it)

Output:
  -o, --output <FILE>       Save every entry's record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
  -x, --extract <DIR>       Save each cached image as Windows stored it (BMP, JPEG or PNG), a folder per cache file
  -C, --clobber             Overwrite files when saving or extracting

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file thumbcache -d evidence/ -o thumbcache.csv --extract thumbnails/
juntei parse-file thumbcache -f Explorer/thumbcache_256.db -t jsonl
```

Önbelleğe alınan her küçük resim için bir kayıt yazılır: önbellek kimliği, tanımlayıcısı, görüntü türü ve boyutu,
SHA-256 değeri, Windows'un sağlama toplamlarının uyup uymadığı ve `thumbcache_idx.db` dosyasından, aynı önbellek
kimliğini tutan önbellekler. `--extract`, her görüntüyü Windows'un sakladığı hâliyle, her önbellek dosyası için bir
klasöre kaydeder. Önbellek kimliği, Windows Search'ün `System.ThumbnailCacheId` özelliğidir ve bir küçük resmi
dosyasının yoluna bağlar. Bkz. [Küçük Resim Önbelleği](../artifacts/thumbcache.md).

## `parse-file web-access-logs` { #parse-file-web-access-logs }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file web-access-logs <INPUT> -o <DIR> [OPTIONS]

Read the access logs of Apache httpd (including XAMPP), Nginx and Apache Tomcat in the Common and
Combined Log Formats, with or without a virtual host and extra fields, plain or gzip-compressed: one
request per line with its time in UTC and the logged UTC offset, in the request model of parse-file iis.

Input:
  -d, --directory <DIR>  Directory to search recursively for access logs (recognized by their content)
  -f, --file <FILE>      File path to one access log (plain text or gzip)
      --computer <NAME>  Computer name for the Comp column

Output:
  -o, --output <DIR>        Directory to save WebAccessLogs-Requests and WebAccessLogs-SigmaAlerts in
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl
  -C, --clobber             Replace existing result tables

Sigma:
      --sigma               Scan the requests with the bundled webserver Sigma rules that are not IIS-only
      --sigma-rules <PATH>  Also load webserver rules from a YAML file or directory (enables the scan)
      --rule-notices        Print source credits and license texts for the bundled rules

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file web-access-logs -d evidence/ -o web-logs --sigma
juntei parse-file web-access-logs -f access.log.2.gz -o web-logs -t jsonl
```

Common ve Combined Log Format'taki her istek için bir kayıt yazılır (sanal ana bilgisayar ve ek alanlar
olsun ya da olmasın, düz veya gzip ile sıkıştırılmış); kayıt `parse-file iis` komutunun istek sütunlarını
kullanır: kaydedilen ofsetle birlikte UTC zamanı, istemci, yöntem, yol ve sorgu olarak bölünmüş istek,
durum kodu, boyut, kullanıcı, kullanıcı aracısı ve referer. Kaçış dizilerinin kodu çözülür ve `Raw`
satırı kaydedildiği gibi tutar. Erişim günlüğü satırı olmayan satırlar da kayıtlarını korur ve nedeni
`Problems` alanına yazılır. Dizin girdisi günlükleri içeriklerinden tanır. `--sigma`, istekleri
yalnızca IIS'e özgü olmayan 21 yerleşik web sunucusu kuralıyla tarar. Bkz.
[Web Erişim Günlükleri](../artifacts/web-access-logs.md).

## `parse-file wmi-repository` { #parse-file-wmi-repository }

[WMI Deposu](../artifacts/wmi-repository.md) · Ad alanları, sınıflar, örnekler ve olay filtreleriyle tüketiciler arasındaki bağlar

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file wmi-repository <INPUT> [OPTIONS]

Read offline WMI repository files together. Keep OBJECTS.DATA, INDEX.BTR and MAPPING1.MAP to
MAPPING3.MAP in the same directory. Each binding links to its filter and consumer by record ID
when both can be identified. A subscription record does not establish execution.

Input:
  -d, --directory <DIR>  Directory to search recursively for WMI repositories
  -f, --file <FILE>      One OBJECTS.DATA file beside its index and mapping files
      --computer <NAME>  Attribute these repositories to a known computer

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, write the records to stdout
  -C, --clobber             Overwrite the output file

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file wmi-repository -d evidence/ -o wmi.csv
juntei parse-file wmi-repository -f Repository/OBJECTS.DATA --computer LAB01 -o wmi.jsonl -t jsonl
```
