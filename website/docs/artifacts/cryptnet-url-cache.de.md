# CryptnetUrlCache { #cryptneturlcache }

## Was der Cache aufzeichnet { #what-the-cache-records }

CryptoAPI legt auf dem Datenträger einen Cache dessen an, was es über eine URL herunterlädt: Zertifikatsperrlisten
(CRLs), OCSP-Antworten, Ausstellerzertifikate und die Zertifikatvertrauenslisten von Windows Update. Jedes Konto
hat einen eigenen Cache. `certutil -urlcache` nutzt denselben Cache. Eine Datei, die ein Angreifer mit
`certutil -urlcache -f <URL> <file>` heruntergeladen hat, bleibt deshalb nicht nur unter dem Pfad erhalten, unter dem
sie gespeichert wurde, sondern auch im Cache, unter der URL, von der sie stammt.

Jeder Eintrag besteht aus zwei gleichnamigen Dateien:

- **`MetaData\<name>`**: ein 116 Byte langer Header, gefolgt von der URL und dem ETag des Servers in UTF-16LE. Der
  Header enthält die letzte Synchronisierungszeit, die Inhaltsgröße und drei Strukturen, die Microsoft in
  `wincrypt.h` dokumentiert: `CRYPTNET_URL_CACHE_PRE_FETCH_INFO` (den Objekttyp, einen Pre-Fetch-Status sowie die
  This-Update- und Next-Update-Zeiten einer CRL oder OCSP-Antwort),
  `CRYPTNET_URL_CACHE_FLUSH_INFO` (wann der Eintrag entfernt werden darf) und
  `CRYPTNET_URL_CACHE_RESPONSE_INFO` (die HTTP-Last-Modified-Zeit, max-age und das ETag).
- **`Content\<name>`**: die heruntergeladenen Bytes, unverändert.

Der Name ist der MD5-Hash der URL in UTF-16LE, in Großbuchstaben. Dem Namen einer OCSP-Antwort ist ein zweiter Hash
vorangestellt: `<hash>_<MD5 of the URL>`.

<span class="evidence-strength">Bestmögliche Schlussfolgerung:</span> Ein Prozess, der unter dem Konto des Caches
lief, hat die URL zur letzten Synchronisierungszeit heruntergeladen oder geprüft, ob seine zwischengespeicherte Kopie
noch aktuell war. Die Content-Datei enthält, was der Server zurückgegeben hat. Welches Programm die Anfrage gestellt
hat, zeichnet der Cache nicht auf.

## Speicherort und Sicherung { #location-and-collection }

```text
C:\Users\<user>\AppData\LocalLow\Microsoft\CryptnetUrlCache\{MetaData,Content}
C:\Users\<user>\AppData\Local\Packages\<package>\AC\Microsoft\CryptnetUrlCache\{MetaData,Content}
C:\Windows\System32\config\systemprofile\AppData\LocalLow\Microsoft\CryptnetUrlCache\{MetaData,Content}
C:\Windows\SysWOW64\config\systemprofile\AppData\LocalLow\Microsoft\CryptnetUrlCache\{MetaData,Content}
C:\Windows\ServiceProfiles\LocalService\AppData\LocalLow\Microsoft\CryptnetUrlCache\{MetaData,Content}
C:\Windows\ServiceProfiles\NetworkService\AppData\LocalLow\Microsoft\CryptnetUrlCache\{MetaData,Content}
```

Der Pfad unter `Packages` ist der Cache eines App-Containers, also einer Microsoft-Store-App oder einer integrierten
App. Sichern Sie bei jedem Cache beide Unterordner. Die MetaData-Dateien allein liefern die URLs und Zeiten, aber
nicht den heruntergeladenen Inhalt. Bei Verzeichniseingabe und mit `auto-parse` wird jeder `CryptnetUrlCache`-Ordner
gefunden, und ein unter anderem Namen kopierter Ordner wird gelesen, wenn er die Unterordner `MetaData` oder
`Content` enthält. Kumade sammelt standardmäßig den `AppData\LocalLow`-Cache jedes Profils, einschließlich der Caches
von SYSTEM und den Dienstkonten.

## Hinweise für die Analyse { #analyst-cautions }

- **Die meisten Einträge sind Zertifikatsprüfungen von Windows selbst.** CRLs, OCSP-Antworten,
  Ausstellerzertifikate und die CABs der Vertrauenslisten von `ctldl.windowsupdate.com` finden sich auf jedem Computer. Sehen
  Sie sich zuerst Downloads an, deren Inhalt keine Zertifikatsdaten sind. Die Zusammenfassung listet sie auf: alles
  außer ASN.1 (DER), PEM und leerem Inhalt sowie CABs der Objekttypen für Vertrauenslisten.
- **Nur die letzte Synchronisierung bleibt erhalten.** Wird dieselbe URL erneut heruntergeladen, ersetzt das den
  Eintrag. Die letzte Synchronisierungszeit ist daher der jüngste Download oder die jüngste Revalidierung, nicht der
  erste Download. Eine andere Abfragezeichenfolge ergibt eine andere URL und damit einen eigenen Eintrag.
- **Das Konto ist das des Caches, keine Benutzeraktion.** Führt ein Benutzer `certutil` aus, schreibt es in den
  Cache dieses Benutzers. Läuft es als SYSTEM, etwa aus einem Dienst oder einer geplanten Aufgabe, schreibt es in
  `systemprofile`. Dienste, die als LocalService oder NetworkService laufen, schreiben in den Cache des jeweiligen Kontos.
  Juntei schreibt das Konto in `Profile` und das Paket eines App-Containers in `Package`.
- **Einträge können gelöscht werden.** `certutil -urlcache <URL> delete` entfernt einen Eintrag,
  `certutil -urlcache * delete` entfernt alle. Windows schreibt für jeden Eintrag eine Content-Datei, auch wenn sie
  leer ist. Eine MetaData-Datei ohne zugehörige Content-Datei bedeutet daher, dass der Inhalt später entfernt wurde
  (von Hand oder durch einen Virenschutz, der ihn in Quarantäne verschoben hat). Juntei behält solche Einträge und
  vermerkt das in `Problems`. Eine Content-Datei ohne zugehörige MetaData-Datei wird ebenfalls gemeldet, mit ihren
  Hashes.
- **Die Zeiten des Servers beschreiben die Datei auf dem Server.** `LastModified`, das ETag, `ThisUpdate`,
  `NextUpdate` und `PublishTime` stammen vom Server oder aus dem heruntergeladenen Objekt. Sie können dieselbe, an
  anderer Stelle gehostete Payload verknüpfen, sind aber keine Aktivität auf dem Computer.
- **Die Zeiten sind UTC.** Alle Zeiten sind FILETIMEs in UTC.
- **Ein Name, der nicht der MD5-Hash seiner URL ist,** bedeutet, dass die Dateien umbenannt oder von etwas anderem als
  CryptoAPI dort abgelegt wurden. `NameMatchesURL` ist dann `false`, und `Problems` vermerkt es.

## Mit Juntei parsen { #parse-with-juntei }

```text
Usage: juntei parse-file cryptnet-url-cache <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find CryptnetUrlCache folders
  -f, --file <FILE>      Parse one MetaData file (and its Content file)

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json, or jsonl
  -C, --clobber             Overwrite an existing output
```

```bash
juntei parse-file cryptnet-url-cache -d evidence/ -o cryptnet-url-cache.csv
juntei parse-file cryptnet-url-cache -d evidence/ -t jsonl | jq 'select(.ContentKind == "PE")'
juntei parse-file cryptnet-url-cache -f CryptnetUrlCache/MetaData/42144B09D3FB4C625C8B9515846C4CD0
```

CSV ist das Standarddateiformat. Mit `-t csv`, `-t json` oder `-t jsonl` ohne `-o` werden Datensätze auf stdout
ausgegeben. Ohne beide Optionen erscheint nur eine Zusammenfassung: die Caches und Einträge, nach Konto gezählt, die
Objekttypen und Inhaltsarten, Downloads, die keine Zertifikatsdaten sind, und Einträge, deren Content-Datei fehlt.
Mit `-C` überschreiben Sie eine vorhandene Ausgabe. Die Ausgabe wird niemals über eine der Eingabedateien geschrieben,
auch nicht mit `-C`.

Juntei schreibt einen Datensatz pro Eintrag, Cache für Cache in Pfadreihenfolge und darin nach Dateinamen. Mit `-f`
wird die Content-Datei aus dem Ordner `Content` neben dem MetaData-Ordner gelesen. Beschädigungen brechen den Lauf
nicht ab: Eine MetaData-Datei, die für ihren Header zu kurz ist, eine URL oder ein ETag, das über das Dateiende
hinausreicht, oder ein Header mit einem anderen Layout behält alles, was gelesen werden konnte, und `Problems` nennt,
was nicht stimmte.

## Ausgabefelder { #output-fields }

| Feld | Interpretation |
|---|---|
| `LastSyncTime` | Wann Windows die URL zuletzt heruntergeladen oder ihre zwischengespeicherte Kopie geprüft hat (UTC, RFC 3339). Leer bei einer Content-Datei ohne zugehörige MetaData-Datei. |
| `URL` | Die URL wie angefordert, mit ihrer Abfragezeichenfolge. |
| `Host` | Der Hostname oder die Adresse der URL. |
| `Profile` | Das Konto des Caches: der Ordner unter `Users` oder `ServiceProfiles`, `SYSTEM` oder `SYSTEM (SysWOW64)`. Leer, wenn der Pfad keines erkennen lässt. |
| `Package` | Das Paket des App-Containers, bei einem Cache unter `Packages\<package>\AC`. |
| `ObjectType` | `None` (ein einfacher Download, etwa mit `certutil -urlcache`), `Blob`, `CRL`, `OCSP`, `AutoRootCab`, `DisallowedCertCab` oder `PinRulesCab` (die Vertrauenslisten von Windows Update) oder `Unknown (n)`. |
| `ContentKind` | Was die ersten Bytes der Content-Datei zeigen: `PE`, `ELF`, `CAB`, `ZIP`, `7z`, `RAR`, `GZIP`, `OLE`, `PDF`, `PEM`, `ASN.1` (eine einzelne DER-Struktur in der Größe der Datei), `Text`, `Data` oder `Empty`. Leer, wenn es keine Content-Datei gibt. |
| `ContentSize` | Die Inhaltsgröße laut MetaData-Datei oder, wenn es keine MetaData-Datei gibt, die Größe der Content-Datei. |
| `MD5`, `SHA1`, `SHA256` | Hashes der Content-Datei. |
| `ETag` | Das ETag des Servers, wie gesendet, mit seinen Anführungszeichen. |
| `LastModified` | Der `Last-Modified`-Header des Servers (UTC). |
| `MaxAge` | Das `Cache-Control: max-age` des Servers, in Sekunden. |
| `ResponseType` | `HTTP` oder `None`, wenn keine Details der HTTP-Antwort aufbewahrt wurden. |
| `ResponseFlags` | `Validated`, wenn die zwischengespeicherte Kopie mit dem Server abgeglichen wurde, sowie alle weiteren Flags in Hexadezimal. |
| `ThisUpdate`, `NextUpdate` | Die This-Update- und Next-Update-Zeiten einer CRL, einer OCSP-Antwort oder einer Vertrauensliste (UTC). |
| `PublishTime` | Die Veröffentlichungszeit einer Vertrauensliste (UTC). |
| `PreFetchStatus` | Die Aktualisierung einer CRL, OCSP-Antwort oder Vertrauensliste durch Windows im Hintergrund: `Pending`, `OCSP offline` (Fehler 4304), `Unchanged` (Fehler 4350), `Invalid content` (Fehler 13) oder `Error n`. Leer bei einem einfachen Download. |
| `ExpireTime` | Wann Windows den Eintrag entfernen darf (UTC). |
| `FlushExemptSeconds` | `Default` (der Registrierungswert `CryptnetDefaultFlushExemptSeconds`, sofern nicht geändert 28 Tage), `Disabled` (wird nie entfernt) oder eine Anzahl von Sekunden. |
| `ProxyID` | Ein Teil des MD5-Hashes, den Windows aus den Headern `Via`, ETag und `Last-Modified` der Antwort berechnet, in Hexadezimal. Leer, wenn null. |
| `NameMatchesURL` | Ob der Name der Datei (nach einem etwaigen `<hash>_`) der MD5-Hash der URL ist. |
| `SourceFile` | Die MetaData-Datei, relativ zum Eingabeverzeichnis. |
| `ContentFile` | Die Content-Datei, relativ zum Eingabeverzeichnis. |
| `Problems` | Eine fehlende oder beschädigte Datei, eine Größe oder ein Name, die nicht übereinstimmen, oder Text, der kein gültiges UTF-16 ist. Nicht unterdrücken. |

JSON und JSONL behalten dieselben Felder: `ContentSize` und `MaxAge` sind Zahlen, `NameMatchesURL` ist ein
boolescher Wert, `Problems` eine Liste, und leere Werte sind `null`.

## Verhalten in der Zeitleiste { #timeline-behavior }

`auto-parse` speichert die Datensätze als `NetworkActivity/CryptnetUrlCache.csv` (bzw. `.json`/`.jsonl`) und fügt
sie der kombinierten Zeitleiste `-j` hinzu. `super-timeline` erzeugt pro Eintrag ein Ereignis zu seiner
`LastSyncTime`, `CryptnetUrlCache download or revalidation`, mit der URL als Pfad und dem Konto des Caches als
Benutzer. Die Zeiten des Servers bleiben in den Details.

## Untersuchungsstrategie { #investigation-strategy }

1. Lesen Sie in der Zusammenfassung die Liste der Downloads, die keine Zertifikatsdaten sind: ausführbare Dateien,
   Skripte, Archive und Dokumente, die über eine URL abgerufen wurden.
2. Suchen Sie nach einfachen Downloads (`ObjectType` `None`) von IP-Adressen oder unbekannten Hosts und nach
   Einträgen in den Caches von SYSTEM und den Dienstkonten.
3. Suchen Sie die Hashes in Threat Intelligence und auf dem Datenträger: Die gespeicherte Kopie wurde womöglich
   umbenannt oder gelöscht, während der Cache sie noch enthält.
4. Vergleichen Sie die letzten Synchronisierungszeiten mit Prozesserstellungsereignissen (Security 4688 oder
   Sysmon 1) für `certutil.exe` und mit Prefetch, und prüfen Sie die Einträge, deren Content-Datei fehlt.

## Getestete Versionen { #tested-versions }

Keine öffentliche Sammlung enthält CryptnetUrlCache-Dateien. Die Tests verwenden daher synthetische Caches, die im
Layout von Windows geschrieben wurden: Caches von Benutzern, App-Containern, SYSTEM und NetworkService, Downloads im
Stil von `certutil`, CRLs, OCSP-Antworten, CABs von Vertrauenslisten, einen Eintrag ohne Content-Datei, eine
Content-Datei ohne MetaData-Datei und beschädigte MetaData-Dateien. Der CryptnetURLCacheParser von AbdulRhman Alfaifi
liest daraus dieselben URLs, Zeiten, Größen, ETags und MD5-Hashes. Das Layout wurde außerdem an realen, nicht
öffentlichen Caches überprüft.

## Weitere Informationen { #further-details }

- [Netzwerke](networks.md): Netzwerkprofile und Schnittstellen
- [Prefetch](prefetch.md): wann `certutil.exe` lief
- [Microsoft: CRYPTNET_URL_CACHE_PRE_FETCH_INFO](https://learn.microsoft.com/en-us/windows/win32/api/wincrypt/ns-wincrypt-cryptnet_url_cache_pre_fetch_info)
- [Microsoft: CRYPTNET_URL_CACHE_FLUSH_INFO](https://learn.microsoft.com/en-us/windows/win32/api/wincrypt/ns-wincrypt-cryptnet_url_cache_flush_info)
- [Microsoft: CRYPTNET_URL_CACHE_RESPONSE_INFO](https://learn.microsoft.com/en-us/windows/win32/api/wincrypt/ns-wincrypt-cryptnet_url_cache_response_info)
- [Microsoft: certutil](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/certutil)
- [CryptnetURLCacheParser](https://github.com/AbdulRhmanAlfaifi/CryptnetURLCacheParser)
