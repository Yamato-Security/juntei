# Unix kabuğu ve REPL geçmişi { #unix-shell-and-repl-history }

## Geçmişlerin kaydettikleri { #what-the-histories-record }

Unix kabukları ile Python ve Node.js istemleri (REPL'ler), içlerinde yazılan komutları kullanıcının ev klasöründeki bir dosyaya kaydeder. Windows'ta bu dosyalar Git Bash'ten, Windows üzerinde çalıştırılan Python ve Node.js'ten ve WSL dağıtımlarının Linux dosya sistemlerinden gelir:

| Dosya | Yazan | Zamanlar |
|---|---|---|
| `.bash_history` | bash (Git Bash, WSL, Cygwin ve MSYS2) | Yalnızca `HISTTIMEFORMAT` ayarlanmışsa: her komuttan önce bir `#<seconds>` satırı |
| `.sh_history` | ksh93 (ikili bir dosya) veya POSIX modundaki bash (metin) | Yok |
| `.zsh_history`, `.zhistory` | zsh | Yalnızca `EXTENDED_HISTORY` ile: her komutun başlangıç zamanı ve ne kadar sürdüğü |
| `.local\share\fish\fish_history` | fish | Her komutun son çalıştırılması (`when`); fish 4.8 ve sonrasında, komut birden çok kez çalıştırıldıysa ilk çalıştırılması da (`added_when`) |
| `.python_history` | Python istemi: GNU readline, libedit (macOS'taki gibi) veya Python 3.13 ve sonrasının yeni REPL'i (Windows'ta da) | Yok |
| `.node_repl_history` | Node.js istemi (betik verilmeden çalıştırılan `node`) | Yok |

<span class="evidence-strength">En iyi sonuç:</span> birisi komutu o programın isteminde, kullanıcının (veya WSL kullanıcısının) hesabında yazmıştır; kabuk bir zaman kaydettiyse bunu o zamanda yapmıştır. Bir geçmiş girdisi, komutun başarılı olduğunu veya ne yaptığını göstermez.

## Konumlar ve toplama { #locations-and-collection }

```text
C:\Users\<user>\.bash_history                      Git Bash; also .python_history, .node_repl_history and the others
C:\Users\<user>\.local\share\fish\fish_history
C:\Users\<user>\AppData\Local\Packages\<distribution package>\LocalState\rootfs\home\<user>\.bash_history
C:\Users\<user>\AppData\Local\Packages\<distribution package>\LocalState\rootfs\root\.bash_history
C:\Users\<user>\AppData\Local\lxss\home\<user>\.bash_history       the first WSL release
C:\Users\<user>\AppData\Local\lxss\root\.bash_history
C:\Users\<user>\AppData\Local\wsl\<distribution>\rootfs\home\<user>\.bash_history
C:\WSL\<distribution>\rootfs\home\<user>\.bash_history              a distribution imported to a folder
```

Aynı adlar bu ev klasörlerinin her birinde ve hizmet ile sistem profillerinde (`C:\Windows\ServiceProfiles\<account>`, `C:\Windows\System32\config\systemprofile`) okunur. WSL 1 her dağıtımın dosyalarını bir `rootfs` klasöründe tutar. WSL 2 ise bunları Juntei'nin okumadığı bir `ext4.vhdx` diskinde tutar: geçmiş dosyalarını bu diskten dışarı kopyalayın (örneğin diski Linux'ta bağlayarak) ve `-d` veya `-f` ile ayrıştırın.

Dizin girdisi ve `auto-parse`, bir profil veya WSL ev klasöründe yalnızca bu adları büyük/küçük harf ayrımı yapmadan okur: örneğin `Documents` içindeki bir `.bash_history` okunmaz. `HISTFILE`, `PYTHON_HISTORY`, `NODE_REPL_HISTORY` ve `fish_history` değişkeni bir geçmişi başka bir adla veya başka bir yere kaydettirebilir; Cygwin ve MSYS2'nin de kendi ev klasörleri vardır (`C:\cygwin64\home\<user>`, `C:\msys64\home\<user>`). Bu dosyaları, her dosyayı okuyan ve ad biçimi belli etmediğinde biçimi içerikten tanıyan `-f` ile ayrıştırın. Kumade, kullanıcı profillerindeki ve WSL dağıtımlarındaki geçmişleri toplar.

## Analist için uyarılar { #analyst-cautions }

- **Girdilerin çoğunun zamanı yoktur.** bash zaman damgalarını yalnızca dosyayı kaydeden kabukta `HISTTIMEFORMAT` ayarlanmışsa yazar (çoğu dağıtım bunu ayarlamaz), zsh yalnızca `EXTENDED_HISTORY` ile yazar; Python, Node.js ve ksh93 ise hiç yazmaz. Zamanı olmayan girdiler kaydedildikleri sıradadır. Onları yerleştirmek için dosyanın değiştirme zamanını ve diğer artefaktları kullanın.
- **Zaman, kabuğun komutu kaydettiği andır.** bash ve fish, bir komutun girildiği zamanı komut çalışmadan önce not eder; zsh ise başlangıç zamanını ve ne kadar sürdüğünü kaydeder. Birkaç kez çalıştırılmış bir fish öğesi, fish dosyayı yeniden yazdığında son çalıştırılmasının zamanını `when` içinde tutar; fish bunu yaklaşık her 25 komutta bir yapar. fish 4.8 ve sonrası ilk çalıştırmayı da öğenin `added_when` alanında tutar.
- **Geçmişler kabuk kapanırken kaydedilir.** bash, Python, Node.js ve zsh (`INC_APPEND_HISTORY` veya `SHARE_HISTORY` ayarlanmamışsa) geçmişlerini oturum bittiğinde, fish ise her komuttan sonra yazar. Kapatılan bir pencere veya sonlandırılan bir süreç bir oturumu dışarıda bırakabilir; toplama sırasında hâlâ süren bir oturumun komutları da dosyada yer almaz.
- **Her komut kaydedilmez.** Kullanıcılar geçmişi kapatabilir veya temizleyebilir (`unset HISTFILE`, `history -c`, `HISTFILE=/dev/null`, `fish --private`), boşlukla başlayan komutları (bash'te `HISTCONTROL`, zsh'de `HIST_IGNORE_SPACE`, fish'te varsayılan olarak) veya tekrarlananları dışarıda bırakabilir, dosyayı düzenleyebilir veya silebilir. Kabuklar ayrıca yalnızca en yeni girdileri tutar (varsayılan olarak bash 500, Node.js 1000). Bir komutun bulunmaması hiçbir şey kanıtlamaz.
- **bash'in çok satırlı komutları.** Zaman damgaları varsa, bir zaman damgası satırından bir sonrakine kadar olan satırlar tek bir girdidir; bash da `HISTTIMEFORMAT` ayarlıyken onları böyle okur. `HISTTIMEFORMAT` ayarlanmamış bir kabuğun böyle bir dosyaya sonradan eklediği komutlar da aynı görünür ve önlerindeki girdinin parçası olur; uzun girdileri satır satır okuyun. Zaman damgaları yoksa bash çok satırlı bir komutu tek satırda (`cmdhist`) veya `lithist` ile, ayrı komutlardan ayırt edilemeyen birkaç satırda kaydeder.
- **Node.js eski metni geride bırakır.** Node.js geçmişini dosyayı kısaltmadan dosyanın başının üzerine yazar; bu yüzden geçmiş kısaldığında daha eski ve daha uzun bir satırın sonu yeni satırlardan sonra kalır: son satır iki komutun karışımı olabilir (Juntei'nin testlerinde böyle bir örnek vardır).
- **ksh93, `r` veya `hist -s` ile çalıştırılan bir komutu iki kez yazar.** Önce yazılanı (`r print`) yazar ve iptal edildi olarak işaretler, sonra çalışan komutu yazar. Juntei iptal edilen komutu `EntryNumber` olmayan bir satır olarak tutar.
- **Kullanıcı bir klasör adıdır.** `User`, Windows profil klasörü (`Users\<name>`) veya Linux ev klasörüdür (`home\<name>` ya da `root`); WSL'de bu, Windows hesabı değil Linux hesabıdır. Bir profil klasörünün adı hesap adından farklı olabilir.

## Juntei ile ayrıştırma { #parse-with-juntei }

```text
Usage: juntei parse-file shell-history <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find history files in profiles and WSL home folders
  -f, --file <FILE>      Parse one history file, with any name

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json, or jsonl
  -C, --clobber             Overwrite an existing output
```

```bash
juntei parse-file shell-history -d evidence/ -o shell-history.csv
juntei parse-file shell-history -d evidence/ -t jsonl | jq -r 'select(.Time != null) | [.Time, .User, .Command] | @tsv'
juntei parse-file shell-history -f copied/.zsh_history -o zsh-history.csv
```

Varsayılan dosya biçimi CSV'dir. `-t csv`, `-t json` veya `-t jsonl` verilip `-o` verilmezse kayıtlar stdout'a yazılır. İki seçenek de verilmezse yalnızca bir özet gösterilir: her kabuk için dosyalar ve girdiler, kaç girdinin zamanı olduğu, en erken ve en geç zamanlar ve kullanıcılar. Var olan çıktının üzerine yazmak için `-C` ekleyin. Çıktı, `-C` ile bile hiçbir zaman girdi dosyalarından birinin üzerine yazılmaz.

Juntei, dosyadaki sırayla her geçmiş girdisi için bir kayıt yazar ve her biçimi, onu yazan programın geri okuduğu şekilde okur:

- **bash**: her satırda bir komut. `#` ile başlayıp ardından bir rakam gelen satır bir zaman damgasıdır (bash 5.3'ün `HIST_TIMESTAMP_START` tanımı) ve ondan sonraki satırlar tek bir komuttur. 0 olan, çok büyük olan, 2004'ten (bash'in zaman damgası yazmaya başladığı yıl) önceye düşen veya `#` işaretinden sonra rakam dışında karakter içeren bir zaman damgası, bir komutun satırı olabileceği için zaman vermez ve `Problems` bunu belirtir. Ardından komut gelmeyen bir zaman damgası, komutu olmayan bir satır olur. Satır beslemeden önceki CR kaldırılır. bash, sonunda satır besleme olmayan son satırı okumaz; Juntei bu satırı gösterir ve bunu not eder.
- **zsh**: `\` ile biten bir satır sonraki satırda devam eder. `: <start>:<elapsed>;<command>` başlangıç zamanını ve süreyi verir (eski sürümlerin yazdığı bitiş zamanı da süreyi verir). zsh'nin metafied baytlarının kodu çözülür ve baştaki `\:` bir `:` olarak okunur. `:` ile başlayan ama bu biçimde olmayan bir satır olduğu gibi gösterilir (zsh bundan boş bir komut okur).
- **fish**: `when`, `added_when` ve `paths` satırlarıyla birlikte her `- cmd:` öğesi; tek kaçış dizileri `\\` ve `\n` dizileridir. fish'in yok saydığı satırlar, nedeniyle birlikte `EntryNumber` olmayan satırlar olarak tutulur.
- **Python**: her satırda bir komut. Yeni REPL, çok satırlı bir komutun sonuncusu dışındaki her satırını CR ile bitirir; bu satırlar tek bir komuttur. `_HiStOrY_V2_` ile başlayan bir dosya libedit'e aittir ve kaçış dizilerinin (`\040`, `\M-`, `\^`) kodu çözülür.
- **Node.js**: her satırda bir komut, en yeniden en eskiye: ilk satırın `EntryNumber` değeri en yüksektir. Node.js 24 ve sonrası çok satırlı bir komutu tek satırda, satırlarını ters sırada ve aralarına CR koyarak tutar; Juntei bunları yazıldıkları sırayla gösterir.
- **ksh93**: 0x81 baytıyla başlayan bir `.sh_history`, ksh93'ün ikili geçmişidir: komutlar NUL ile biter ve komut numarası ile iptal işaretleri arasında yer alır. Bu bayt olmadan başlayan bir `.sh_history`, bash'inki gibi okunur.

`-f` ile, adı bunlardan biri olmayan bir dosya içeriğine göre okunur: zsh'nin genişletilmiş satırları, bash'in zaman damgaları, fish'in öğeleri, libedit'in ilk satırı veya ksh93'ün ilk baytı. Diğer metinler her satırda bir komut olarak okunur ve `Problems`, biçimin tanınmadığını belirtir.

Hasar çalışmayı durdurmaz. Geçersiz UTF-8, U+FFFD'ye dönüştürülür; 1 MiB'den uzun bir komut kesilir ve 256 MiB'den büyük bir dosya bu boyuta kadar okunur; her durum `Problems` içinde not edilir. Hiç girdisi olmayan bir dosya (boş veya yalnızca bir üst bilgi içeren) raporlanır ve atlanır.

## Çıktı alanları { #output-fields }

| Alan | Yorumlama |
|---|---|
| `Time` | Kabuğun komutu kaydettiği zaman (UTC): bash'in zaman damgası, zsh'nin başlangıç zamanı veya fish'in `when` değeri (son çalıştırma). Dosyada girdi için zaman yoksa boş. |
| `DurationSeconds` | Komutun ne kadar sürdüğü; zsh'nin genişletilmiş geçmişinden alınır. |
| `FirstRunTime` | fish'in `added_when` değeri: komutun ilk çalıştırıldığı zaman; fish tekrarlanan çalıştırmaları tek bir öğede birleştirdiğinde korunur (UTC). |
| `Shell` | `bash`, `sh` (bash'in metin biçimli `.sh_history` dosyası), `ksh`, `zsh`, `fish`, `python` veya `node`. `-f` ile okunan bir dosyanın biçimi tanınamadıysa boş. |
| `Command` | Komut, programın geri okuduğu hâliyle; çok satırlı bir komutun satır beslemeleriyle birlikte. Komutu olmayan bir zaman damgası için boş. |
| `EntryNumber` | Girdinin, programın saydığı şekliyle numarası; en eski girdi için 1'den başlar. Programın saymadığı satırlar için boş: komutu olmayan bir bash zaman damgası, fish'in yok saydığı satırlar, iptal edilmiş veya yarıda kesilmiş bir ksh93 komutu. |
| `LineNumber` | Girdinin dosyadaki ilk satırı. ksh93'ün ikili dosyası için boş. |
| `Offset` | Girdinin ilk satırının veya ksh93 komutunun bayt ofseti. |
| `User` | Profil klasöründen (`Users\<name>`, sistem profili için `SYSTEM`) veya WSL ev klasöründen (`home\<name>`, `root`) alınan kullanıcı. |
| `UserSource` | `ProfilePath` (bir Windows profil klasörü) veya `HomePath` (bir WSL dağıtımındaki Linux ev klasörü). |
| `Profile` | Dosyanın veya WSL dağıtımının bulunduğu Windows profil klasörü. |
| `Distribution` | WSL dağıtımı: paket adı (`CanonicalGroupLimited.Ubuntu_79rhkp1fndgsc`), `AppData\Local\wsl` veya başka bir `WSL` klasörü altındaki klasör ya da ilk WSL sürümü için `lxss`. |
| `Paths` | fish'in komutla birlikte kaydettiği yollar. CSV'de `; ` ile ayrılır. |
| `SourceFile` | Okunan dosya; girdi dizinine göre göreli yolu veya `-f` ile yalnızca adı. |
| `Problems` | Programın yazdığı gibi olmayan her şey: tuhaf bir zaman damgası, programın yok saydığı bir satır, iptal edilmiş veya kesilmiş bir komut, dosyanın sonunda satır beslemesi olmayan bir satır, geçersiz metin, içerikten tanınan bir biçim. Gizlemeyin. |

JSON ve JSONL aynı alanları tutar: `DurationSeconds`, `EntryNumber`, `LineNumber` ve `Offset` sayıdır, `Paths` ve `Problems` listedir ve boş değerler `null` olur.

## Zaman çizelgesi davranışı { #timeline-behavior }

`auto-parse`, kayıtları `ShellHistory/ShellHistory.csv` (veya `.json`/`.jsonl`) olarak kaydeder ve birleştirilmiş `-j` zaman çizelgesine ekler. `-Z` zamanları belirtilen ofsette gösterir. `super-timeline`, zamanı olan her girdiden, yol olarak komutu taşıyan bir `<shell> command (history)` olayı (örneğin `bash command (history)`), her `FirstRunTime` değerinden de bir `<shell> command first run (history)` olayı oluşturur. Komutu olmayan bir bash zaman damgası bir `Shell history time stamp without a command` olayı olur. Zamanı olmayan girdiler olay oluşturmaz.

## İnceleme stratejisi { #investigation-strategy }

1. Geçmişleri her profilden, hizmet ve sistem profillerinden ve her WSL dağıtımından toplayın; WSL 2 disklerindekileri de dışarı kopyalayın.
2. İndirmeleri (`curl`, `wget`), uzaktan erişimi (`ssh`, `scp`), arşivleri, kimlik bilgisi dosyalarını, geçmiş ayarlarındaki değişiklikleri ve silinen dosyaları arayın.
3. Zamanı olmayan komutları zamanı olan komutların, dosyanın değiştirme zamanının ve diğer artefaktların arasına yerleştirin.
4. Bulguları [PowerShell geçmişi](powershell-history.md), süreç oluşturma olayları, Windows'ta çalıştırılan programlar için [Prefetch](prefetch.md) ve [Amcache](amcache.md) ve komutların oluşturduğu dosyalarla doğrulayın.

## Test edilen sürümler { #tested-versions }

Testler herkese açık dosyalar ve testler için yazılmış dosyalar kullanır:

- plaso'nun bash, zsh ve fish örnekleri; plaso'nun kendi beklenen değerleriyle karşılaştırılmıştır.
- GNU bash 5.3 (zaman damgalı ve zaman damgasız, ayrıca POSIX modunda), zsh 5.9 (`EXTENDED_HISTORY` ile ve olmadan), fish 4.9, ksh 93u+m 1.0.10, Python 3.14 (yeni REPL ve GNU readline), libedit 3.1 ile Node.js 22 ve 24'ün Linux'ta yazdığı geçmişler; her biri onu yazan program tarafından geri okunmuş ve Juntei ile aynı komutları ve zamanları vermiştir.
- Testler için yazılmış dosyalar: her biçimde hasarlı ve olağandışı dosyalar.

## Daha fazla ayrıntı { #further-details }

- [PowerShell geçmişi](powershell-history.md): PowerShell'in PSReadLine geçmişi
- [GNU Bash kılavuzu: Bash History Facilities](https://www.gnu.org/software/bash/manual/html_node/Bash-History-Facilities.html)
- [zsh kılavuzu: geçmiş seçenekleri](https://zsh.sourceforge.io/Doc/Release/Options.html#History)
- [fish belgeleri: history](https://fishshell.com/docs/current/cmds/history.html)
- [Python belgeleri: etkileşimli yorumlayıcının geçmişi](https://docs.python.org/3/library/site.html#rlcompleter-config)
- [Node.js belgeleri: REPL'in kalıcı geçmişi](https://nodejs.org/api/repl.html#persistent-history)
- [Microsoft — WSL dosya sistemi](https://learn.microsoft.com/en-us/windows/wsl/filesystems)
- [plaso bash geçmişi ayrıştırıcısı](https://github.com/log2timeline/plaso/blob/main/plaso/parsers/text_plugins/bash_history.py)
