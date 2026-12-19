# Grup İlkesi { #group-policy }

**Hangi ilke bu bilgisayara bir başlangıç betiği dağıtmış olabilir?**

Yerel önbellek eksik olsa da Windows bağlantıyı saklayabilir. Betiğin kayıtlı olması çalıştırıldığını kanıtlamaz.

## Nerede aranır? { #sources }

İlkeyi ve kapsamı belirlemek için dizin yapısını koruyun. Otomatik yeniden yürütme için kovan dosyalarının yanındaki işlem günlüklerini de alın. Etki alanı denetleyicisinde şablonlar SYSVOL altında da bulunabilir.

- `%SystemRoot%\System32\GroupPolicy` · `%SystemRoot%\System32\GroupPolicyUsers\<SID>`
- `%SystemRoot%\System32\GroupPolicy\DataStore\0\sysvol\<domain>\Policies\{GUID}`
- `%ProgramData%\Microsoft\Group Policy\History` · `%LOCALAPPDATA%\Microsoft\Group Policy\History`
- `%SystemRoot%\SYSVOL\domain\Policies\{GUID}`
- `SOFTWARE\Microsoft\Windows\CurrentVersion\Group Policy`
- `NTUSER.DAT\Software\Microsoft\Windows\CurrentVersion\Group Policy`

## İki kaynağı ayrıştırma { #commands }

```shell
juntei parse-file group-policy -d evidence/ -o policies.csv
juntei parse-registry group-policy -d evidence/ -o policy-state.csv
juntei parse-file group-policy -f Registry.pol -t jsonl
juntei parse-registry group-policy -f SOFTWARE -t jsonl
```

[`auto-parse`](../commands/auto-parse.md) → `<host>/SystemInformation/`

- `GroupPolicy.csv` (`group-policy`) — Yerel ilkeler, önbellekteki şablonlar, kayıt defteri ayarları, güvenlik şablonları, tercihler ve betik kayıtları
- `Registry-GroupPolicy.csv` (`registry-group-policy`) — Bilgisayar ve kullanıcı bağlantıları, ilke listeleri, geçmiş, etki alanı denetleyicileri ve işleme zamanları

## Sonuçları yorumlama { #interpretation }

`GPO-GUID` · `Domain` · `Host` · `Scope` · `User` · `UserSID` · `ItemUID` · `ExtensionGUID`

Kaynaklardaki ilke GUID değerini ve etki alanını eşleştirin. Bilgisayar ve kullanıcı kayıtlarını ayırın. Tercih öğeleri ve uzantıların kendi kimlikleri vardır. Boş alan, kaynakta bilgi bulunmadığını gösterir.

### Grup İlkesi dosyaları { #files }

- `scripts.ini` · `psscripts.ini` → `Section`, `Order`, `Command`, `Parameters`. Komut ve parametrelerini birlikte inceleyin. Sıra alanı betik numarasını, ilke girdisi dizinini veya INI satırını belirtir. Juntei komutu çalıştırmaz.
- `Registry.pol` · `GptTmpl.inf` · `Preferences\*.xml` → `Name`, `Action`, `KeyPath`, `ValueName`, `ValueType`, `ValueData`. Ayarı ve eylemi inceleyin. İlke bir değeri silebilir. Kimlere uygulandığına karar vermeden önce özgün öğedeki hedefleme filtrelerine bakın.
- `GPT.ini` → `Version`, `UserVersion`, `MachineVersion`. Şablon sürümünün üst 16 biti kullanıcı, alt 16 biti bilgisayar tarafındaki değişiklikleri sayar.
- `GPO.cmt` · `comment.cmtx` → `PolicyComment` (`ValueData`, `Raw`).

### Grup İlkesi kayıt defteri durumu { #registry }

- `GPLink-List` → `PolicyLink`. `GPO-List` → `PolicyList`. `History` · `DataStore` · `Shadow` · `ExtensionState`.
- `DisplayName` · `DSPath` · `FileSysPath` · `Link` · `Enabled` · `NoOverride` · `Disabled` · `AccessDenied` · `WQLFilterPass` · `Status` · `DCName`. Bağlantı olası bir ilkeyi gösterir. Listeyi, işleme geçmişini, devre dışı bırakma bayraklarını, erişim denetimini ve WMI filtresi sonucunu ayrı ayrı inceleyin. Denetleyiciyi ancak adı kaydedilmişse belirleyin.
- `Version` → `ContainerVersion`, `FileSystemVersion`. Kayıt defteri listesi aynı kapsamdaki dizin ve dosya sistemi sürümlerini karşılaştırır. Fark varsa araştırın.

### [`super-timeline`](../commands/super-timeline.md) { #timeline }

`Changed` · `KeyLastWritten` · `StartTime` · `EndTime` · `RefreshDateTimeRaw`

Zaman çizelgesi tercihin düzenlendiği UTC saatini, anahtara son yazma zamanını ve işlemenin başlangıç ve bitişini ayırır. Saat farkı bilinmeyen yenileme metni ve zaman damgasız betik kayıtları çizelgeye alınmaz.

`RecordType` · `PolicySource` · `SourcePath` · `HiveType` · `TransactionLogStatus` · `LogsApplied` · `Problems` · `Raw`

Kaynak yolunu, işlem günlüğü durumunu ve ayrıştırma sorunlarını kontrol edin. Ham verilerde ek ayarlar bulunur. Tercih XML dosyasındaki parola öznitelikleri maskelenir. Bağımsız değişkenler ve kayıt defteri verileri gizli bilgiler içerebilir.

```text
SystemInformation/Registry-GroupPolicy.csv
PolicyLink   Machine   11111111-2222-3333-4444-555555555555   Enabled=1

SystemInformation/GroupPolicy.csv
Script       Machine   11111111-2222-3333-4444-555555555555   Startup   example.cmd
```

İlgili dosyanın bulunmaması eksik toplama veya önbelleğin yenilenmesinden kaynaklanabilir. Çalıştırıldığını bildirmeden önce o bilgisayardaki işlem oluşturma olaylarını inceleyin.

UTF-8 ve UTF-16 desteklenir. 32 MiB üzerindeki dosyalar bildirilir ve DTD içeren XML reddedilir. Kayıt defteri görünümünde etkin anahtarlar bulunur. Silinen kayıtlar için genel kovan okuyucusunu kullanın.

```shell
juntei parse-registry read -f SOFTWARE --recover-deleted --key-regex 'Group Policy' -o keys.csv
```

## Ayrıntılar { #further-details }

- [Microsoft Learn · Group Policy processing](https://learn.microsoft.com/en-us/windows-server/identity/ad-ds/manage/group-policy/group-policy-processing)
- [MS-GPOL · GPO list](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-gpol/78591ad0-0aac-40fe-befd-5249191f9b66) · [GPT.ini](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-gpol/59bb540a-64f4-4c52-9c55-5ca2fd2c0270)
- [MS-GPREG · Registry.pol](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-gpreg/5c092c22-bf6b-4e7f-b180-b20743d368f5) · [MS-GPSB · GptTmpl.inf](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-gpsb/fa15485d-ae9f-456e-a08f-81f2e5725a7e)
- [MS-GPSCR · Scripts](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-gpscr/ff1fd13e-1e18-4160-9b50-0263e108e5e1) · [MS-GPPREF · XML](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-gppref/55d49337-d652-4268-95b2-cfdf21e99ca4)
- [Microsoft Learn · Group Policy Preferences history](https://learn.microsoft.com/en-us/troubleshoot/windows-server/group-policy/remove-this-item-if-it-is-no-longer-applied-option)
