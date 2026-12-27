# Miniaturansichten-Cache { #thumbnail-cache }

## Was der Miniaturansichten-Cache aufzeichnet { #what-the-thumbnail-cache-records }

Der Explorer speichert die Miniaturansichten, die er von Bildern, Videos, Dokumenten, Ordnern und anderen Dateien
anzeigt, in einem Cache im Profil jedes Benutzers, damit er sie nicht erneut erstellen muss. Die Dialogfelder
„Öffnen“ und „Speichern unter“ sowie andere Programme, die Miniaturansichten von der Shell anfordern, verwenden
denselben Cache. Jede Miniaturansicht wird als das Bild aufbewahrt, das Windows erstellt hat (BMP, JPEG oder PNG),
und zwar unter einer 64-Bit-Cache-ID. Windows Search speichert dieselbe ID für jede indizierte Datei
(`System.ThumbnailCacheId`) und verknüpft so eine Miniaturansicht mit dem Pfad ihrer Datei.

Eine Miniaturansicht bleibt im Cache, auch wenn ihre Datei gelöscht oder verschoben oder das Laufwerk, auf dem sie lag,
entfernt wird, bis der Cache geleert wird (etwa mit der Option *Miniaturansichten* der Datenträgerbereinigung) oder
Windows ihn neu aufbaut. Sie zeigt, wie die Datei aussah, als die Miniaturansicht erstellt wurde.

| Windows | Formatversion | Cachedateien |
|---|---|---|
| Windows Vista | 20 | `thumbcache_32.db`, `_96`, `_256`, `_1024`, `_sr` |
| Windows 7 | 21 | Dieselben wie unter Windows Vista |
| Windows 8 | 30 | `thumbcache_16.db`, `_32`, `_48`, `_96`, `_256`, `_1024`, `_sr`, `_wide`, `_exif` |
| Windows 8.1 | 31 | Die von Windows 8, ergänzt um `_1600` und `_wide_alternate` |
| Windows 10 und 11 | 32 | `thumbcache_16.db`, `_32`, `_48`, `_96`, `_256`, `_768`, `_1280`, `_1920`, `_2560`, `_sr`, `_wide`, `_exif`, `_wide_alternate`, `_custom_stream` |

Die Zahl gibt die maximale Größe der Miniaturansichten in dieser Datei an: Ihre längere Seite ist höchstens so viele
Pixel lang. Microsoft dokumentiert nicht, was `sr`, `wide`, `exif`, `wide_alternate` und `custom_stream` enthalten.
Jede Version hat außerdem `thumbcache_idx.db`, einen Index, der für jede Cache-ID den Offset des Eintrags in jeder
Cachedatei angibt. Der Index von Windows Vista bewahrt zusätzlich die letzte Änderungszeit der Datei auf, aus der die
jeweilige Miniaturansicht erstellt wurde. Die Dateien `iconcache_*.db` im selben Ordner enthalten Symbole, keine
Miniaturansichten, und Juntei liest sie nicht.

<span class="evidence-strength">Bestmögliche Schlussfolgerung:</span> Ein Programm, das unter dem Konto des Benutzers
lief, meist der Explorer, hat eine Miniaturansicht einer Datei oder eines Ordners angefordert, die bzw. der zu diesem
Zeitpunkt diesen Inhalt hatte. Der Cache zeichnet weder auf, wann das war, noch bei den meisten Einträgen, wo die Datei
lag: Den Pfad kann der Windows-Search-Index liefern.

## Speicherorte und Sicherung { #locations-and-collection }

```text
%LOCALAPPDATA%\Microsoft\Windows\Explorer\thumbcache_*.db       the cache files
%LOCALAPPDATA%\Microsoft\Windows\Explorer\thumbcache_idx.db     the index
```

Sichern Sie den gesamten Ordner `Explorer` jedes Profils, auch aus Volumeschattenkopien: Eine ältere Kopie kann
Miniaturansichten enthalten, die die aktuellen Dateien nicht mehr haben. Sichern Sie den Windows-Search-Index
(`Windows.edb` bzw. `Windows.db` unter Windows 11 22H2 und neuer) mit, um die Miniaturansichten mit Pfaden zu
verknüpfen. Der Explorer schreibt in die Dateien, solange der Benutzer angemeldet ist.

## Hinweise für die Analyse { #analyst-cautions }

- Die Caches haben keine Zeitangaben. Nur der Index von Windows Vista hat eine, die letzte Änderungszeit der
  Quelldatei (`FileModified`); sie gibt weder an, wann die Miniaturansicht erstellt, noch, wann sie angezeigt wurde.
  Die Datensätze der Cachedateien in `$MFT` und im USN-Journal zeigen, wann sich diese geändert haben.
- Eine Cache-ID kennzeichnet eine Datei, nicht ein Bild: Windows vergibt dieselbe ID an alle Miniaturansichten einer
  Datei, eine in jeder Größe. Sie ist kein Hash des Bildes. Windows Search speichert sie für die indizierte Datei; die
  Miniaturansicht einer Datei, die nie indiziert wurde, lässt sich auf diese Weise also keinem Pfad zuordnen.
- `Identifier` ist meist die Cache-ID in hexadezimaler Kleinschreibung ohne führende Nullen. Bei manchen Elementen
  schreibt Windows etwas anderes: ein Laufwerk (`C:\`), die Klassenkennung eines Shellordners
  (`::{645FF040-5081-101B-9F08-00AA002F954E}` ist der Papierkorb) oder die Bezeichnung des Volumes, seine
  Seriennummer und die NTFS-Dateireferenznummer der Datei in Hexadezimal, getrennt durch `?`
  (`?180b1e67?1000000006353` ist der MFT-Eintrag 0x6353 mit der Sequenznummer 1 auf einem Volume ohne Bezeichnung
  mit der Seriennummer 180B-1E67). Yogesh Khatri hat festgestellt, dass Windows 8 und neuer für Dateien auf
  Wechseldatenträgern und Netzwerkfreigaben sowie für manche gelöschten Dateien auch einen Dateinamen oder einen
  UNC-Pfad schreiben können. Diese Bezeichner sind Ansatzpunkte, auch wenn Windows Search nichts enthält.
- `HeaderChecksum` und `DataChecksum` sind die CRC-64-Prüfsummen, die Windows geschrieben hat. `invalid` bedeutet,
  dass der Eintrag beschädigt oder verändert wurde, nachdem Windows ihn geschrieben hat. Bei Daten, die länger als
  1.024 Bytes sind, deckt die Prüfsumme von Windows nur die ersten 1.024 Bytes und danach 4 Bytes von je 400 ab;
  `valid` beweist also nicht, dass jedes Byte unverändert ist. `SHA256` deckt das gesamte Bild ab.
- `Width` und `Height` stammen aus dem Bild selbst; ab Windows 8 sind `StoredWidth` und `StoredHeight` die Angaben
  im Header des Eintrags. In jedem getesteten Cache, den Windows geschrieben hat, stimmen sie überein.
- `InIndex` ist `false`, wenn der Index nicht auf den Eintrag verweist: etwa bei einer älteren Kopie einer
  Miniaturansicht, die in der Datei zurückgeblieben ist, oder bei einem Index, der zu einem anderen Zeitpunkt als die
  Cachedatei kopiert wurde. Eine Zeile ohne `Cache` ist ein Indexeintrag, dessen Cacheeinträge nicht gelesen wurden:
  Die Cachedateien wurden nicht gesichert oder enthalten die Miniaturansicht nicht mehr.
- Gecarvte Einträge (`Carved` ist `true`) wurden im freien Speicherplatz einer Cachedatei oder nach einer Beschädigung
  gefunden: Miniaturansichten, die Windows nicht mehr verwendet. Keiner der getesteten Caches, die Windows geschrieben
  hat, enthielt solche Einträge.
- Windows 8.1 und neuer schreiben `IndexFlags`-Werte, die oft die Größe des Quellbildes enthalten
  (`0x0000000000384258` für ein Bild mit 900 × 600 Pixeln), aber nicht zuverlässig. Juntei zeigt sie so an, wie sie
  geschrieben wurden.

## Mit Juntei parsen { #parse-with-juntei }

```text
Usage: juntei parse-file thumbcache <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find thumbcache_*.db files
  -f, --file <FILE>      Parse one cache file (with the thumbcache_idx.db beside it) or an index

Output:
  -o, --output <FILE>       Save one record per entry
  -t, --output-type <TYPE>  csv, json, or jsonl
  -x, --extract <DIR>       Save each cached image, a folder per cache file
  -C, --clobber             Overwrite existing output and images
```

```bash
juntei parse-file thumbcache -d evidence/ -o thumbcache.csv --extract thumbnails/
juntei parse-file thumbcache -f Explorer/thumbcache_256.db -t jsonl
juntei parse-file thumbcache -d evidence/ -t jsonl | jq 'select((.Identifier // "") | test("[?:]"))'
```

CSV ist das Standarddateiformat. Mit `-t csv`, `-t json` oder `-t jsonl` ohne `-o` werden Datensätze auf stdout
ausgegeben. Ohne beide Optionen erscheint nur eine Zusammenfassung: die gelesenen Cachedateien und Indizes, die
Einträge mit Bilddaten und die gecarvten Einträge, die Indexeinträge ohne Cacheeintrag, die Einträge mit nicht
übereinstimmender Prüfsumme und die Einträge nach Benutzer. Die Ausgabe wird niemals über eine der Eingabedateien
geschrieben, auch nicht mit `-C`.

Mit `-d` liest Juntei die Dateien namens `thumbcache_*.db` Ordner für Ordner und ordnet die Cachedateien jedes Ordners
dessen `thumbcache_idx.db` zu. Eine Datei, die den Namen eines Miniaturansichten-Caches trägt, aber keiner ist, wird
in der Zusammenfassung gezählt und übersprungen. Mit `-f` liest Juntei die Datei unabhängig von ihrem Namen, und eine
Cachedatei wird mit der `thumbcache_idx.db` daneben gelesen, sofern vorhanden.

Beschädigungen brechen den Lauf nicht ab. Juntei folgt den Einträgen ab dem ersten; wo sich ein Eintrag nicht
weiterverfolgen lässt, durchsucht es den Rest der Datei nach Einträgen, deren Header-Prüfsumme stimmt, und den freien
Speicherplatz auf dieselbe Weise. Ein Eintrag, der abgeschnitten ist, mehr Bytes beansprucht, als die Datei hat, oder
einen Bezeichner oder ein Bild enthält, das über das Ende des Eintrags hinausreicht, behält, was gelesen werden konnte, und
`Problems` nennt, was nicht stimmte. Cachedateien über 4 GiB, Indizes über 64 MiB und Caches aus Vorabversionen von
Windows 8 (Versionen 26 und 28) werden nicht gelesen.

### Bilder { #images }

`--extract` legt für jede Cachedatei mit Bilddaten einen Ordner an, `<DIR>/<user>/<cache file>/`, oder
`<DIR>/<cache file>/`, wenn der Pfad keinen Benutzer nennt. Würden sich zwei Cachedateien einen Ordner teilen, etwa
eine Cachedatei und ihre Kopie aus einer Volumeschattenkopie, wird der zweite Ordner nummeriert
(`thumbcache_256.db_2`). Jedes Bild wird so gespeichert, wie Windows es abgelegt hat, und nach seiner Cachedatei und
`EntryIndex` benannt: `thumbcache_256.db_0007.jpg`, je nach Typ mit `.bmp`, `.jpg` oder `.png` oder mit `.bin`, wenn
die Daten kein Bild sind, das Juntei erkennt. Für Einträge ohne Daten wird nichts gespeichert. Ein bereits vorhandenes
Bild wird ohne `-C` nicht ersetzt, und `Problems` des zugehörigen Eintrags vermerkt dies. Die Cachedateien selbst
werden nie ersetzt, auch nicht mit `-C`.

## Ausgabefelder { #output-fields }

| Feld | Bedeutung |
|---|---|
| `SourceFile` | Die Cachedatei oder, bei einem Indexeintrag ohne Cacheeintrag, `thumbcache_idx.db`, relativ zum Eingabeverzeichnis (bei `-f` ihr Name). |
| `User` | Der Benutzer, in dessen Profilordner die Datei liegt, ermittelt aus ihrem Pfad. |
| `Cache` | Der Cache, in dem der Eintrag liegt, laut Dateiheader: `16` bis `2560`, `sr`, `wide`, `exif`, `wide_alternate` oder `custom_stream` (`type 14` für einen Typ, den die Version nicht benennt). Leer bei einem Indexeintrag. |
| `EntryIndex` | Die Nummer des Eintrags in der Datei, ab 0 in Dateireihenfolge gezählt, wie im Namen seines Bildes. |
| `CacheID` | Die Cache-ID, 16 Hexadezimalziffern. Siehe [Eine Miniaturansicht mit ihrer Datei verknüpfen](#link-a-thumbnail-to-its-file). |
| `Identifier` | Die Bezeichner-Zeichenfolge des Eintrags. Siehe die Hinweise oben. |
| `ImageType` | `BMP`, `JPEG` oder `PNG`, anhand der Signatur der Daten, oder `unknown`. Leer, wenn der Eintrag keine Daten hat. |
| `Width`, `Height` | Die Größe des Bildes in Pixeln, aus seinem Header. |
| `DataSize` | Die Größe der Bilddaten in Bytes laut Header des Eintrags. 0 bei einem Eintrag ohne Miniaturansicht. |
| `SHA256` | Der SHA-256 der Bilddaten. |
| `ImageFile` | Mit `--extract`: das gespeicherte Bild. |
| `FileModified` | Windows Vista: die letzte Änderungszeit der Datei, aus der die Miniaturansicht erstellt wurde, aus dem Index (UTC). |
| `InIndex` | `true`, wenn der Index auf diesen Eintrag verweist, `false`, wenn nicht, und leer, wenn neben der Cachedatei kein Index derselben Version gelesen wurde. |
| `IndexCaches` | Die Caches, die der Index für die Cache-ID nennt, verbunden mit `; `. |
| `IndexFlags` | Die Flags des Indexeintrags der Cache-ID, hexadezimal wie geschrieben. |
| `HeaderChecksum`, `DataChecksum` | `valid` oder `invalid`: ob die CRC-64-Prüfsummen des Eintrags stimmen. `DataChecksum` ist leer, wenn die Daten nicht gelesen werden konnten. |
| `Extension` | Windows Vista: die Dateierweiterung, die der Eintrag aufbewahrt. |
| `StoredWidth`, `StoredHeight` | Windows 8 und neuer: die Größe der Miniaturansicht im Header des Eintrags. |
| `FormatVersion`, `WrittenBy` | Die Formatversion und die Windows-Versionen, die sie schreiben: `Windows Vista`, `Windows 7`, `Windows 8`, `Windows 8.1` oder `Windows 10 or 11`. |
| `Offset` | Wo der Eintrag in der Cachedatei beginnt bzw. der Indexeintrag im Index. |
| `Carved` | `true` bei einem Eintrag, der im freien Speicherplatz oder nach einer Beschädigung gefunden wurde. |
| `Problems` | Beschädigungen: ein abgeschnittener Eintrag, ein Bezeichner oder Bild, das über seinen Eintrag hinausreicht, Größen, die der Eintrag nicht haben kann, ein Bild, das nicht gespeichert werden konnte, ein Indexeintrag, der auf einen Offset zeigt, an dem die Cachedatei keinen Eintrag mit seiner Cache-ID hat. Nicht unterdrücken. |

JSON und JSONL haben dieselben Felder, mit typisierten Zahlen und booleschen Werten, `null` für Werte, die ein
Eintrag nicht hat, und `IndexCaches` und `Problems` als Listen. Beschädigungen, die keinen einzelnen Eintrag
betreffen, etwa Daten nach dem letzten Eintrag oder ein Index, dessen Header mehr Einträge zählt, als er enthält,
stehen in den Meldungen des Laufs.

## Eine Miniaturansicht mit ihrer Datei verknüpfen { #link-a-thumbnail-to-its-file }

Der Windows-Search-Index bewahrt `System_ThumbnailCacheId` unter den Eigenschaften jedes Elements auf: in der
CSV-Ausgabe in `OtherProperties`, in JSON und JSONL in `Properties`. Sowohl `parse-ese windows-search`
(`Windows.edb`) als auch `parse-sqlite windows-search` (`Windows.db` von Windows 11 22H2 und neuer) zeigen den Wert
als Dezimalzahl an; hexadezimal mit 16 Ziffern geschrieben, ist er die `CacheID`. Dieses Skript gibt den Pfad jedes
indizierten Elements aus, das eine Miniaturansicht hat, zusammen mit dem Cache, der sie enthält:

```bash
juntei parse-file thumbcache -d evidence/ -t jsonl > thumbcache.jsonl
juntei parse-ese windows-search -d evidence/ -t jsonl > search.jsonl
python3 link-thumbnails.py thumbcache.jsonl search.jsonl
```

```python
import json, sys

thumbs = {}
for line in open(sys.argv[1], encoding="utf-8"):
    row = json.loads(line)
    thumbs.setdefault(row["CacheID"], []).append(row)

for line in open(sys.argv[2], encoding="utf-8"):
    item = json.loads(line)
    for prop in item.get("Properties") or []:
        if prop["Name"] == "System_ThumbnailCacheId" and isinstance(prop["Value"], int):
            cache_id = f"{prop['Value']:016X}"
            for row in thumbs.get(cache_id, []):
                print(item["ItemPath"], cache_id, row["Cache"], row["SourceFile"], sep="\t")
```

Eine Miniaturansicht, deren Cache-ID nicht im Index steht, lässt sich trotzdem zuordnen: mit einer älteren Kopie des
Index aus einer Volumeschattenkopie, über ihren `Identifier` oder nach Augenmaß.

## Verhalten in der Zeitleiste { #timeline-behavior }

`auto-parse` speichert die Einträge als `FileExistence/Thumbcache.csv` (bzw. `.json`/`.jsonl`) und fügt sie der
kombinierten Zeitleiste `-j` hinzu. Die Bilder speichert es nicht: Führen Sie dafür `parse-file thumbcache
--extract` auf den gesicherten Ordnern aus. Aus Datenträgerabbildern werden die Cachedateien und Indizes kopiert. Mit
`-Z` werden die `FileModified`-Zeiten von Windows Vista mit seinem Offset angezeigt.

`super-timeline` erzeugt aus jeder `FileModified`-Zeit von Windows Vista ein Ereignis, `Thumbnail source file
last modified (Windows Vista thumbnail index)`, mit der Cache-ID, dem Cache und den Bilddetails. Jeder Cache, der die
Miniaturansicht enthält, liefert eine Zeile und damit ein Ereignis mit derselben Zeit. Caches ab Windows 7 haben keine
Zeitangaben, daher erzeugt `super-timeline` aus ihnen keine Ereignisse.

## Untersuchungsstrategie { #investigation-strategy }

1. Speichern Sie die Bilder mit `--extract`, und sehen Sie sie durch: Fotos, Dokumente, Ordnervorschauen und
   Einzelbilder aus Videos können Inhalte zeigen, die inzwischen gelöscht wurden.
2. Verknüpfen Sie die Cache-IDs wie oben beschrieben über den Windows-Search-Index mit Pfaden. Sehen Sie sich den
   `Identifier` der Einträge an, die sich nicht verknüpfen lassen: Laufwerke, Volumes, Wechselmedien und
   Netzwerkpfade verweisen auf Dateien außerhalb der eigenen Datenträger des Computers.
3. Vergleichen Sie `SHA256`-Werte zwischen Benutzern, zwischen Computern und mit anderswo gefundenen Bildern: Eine
   identische Miniaturansicht in zwei Profilen deutet darauf hin, dass beide Benutzer dasselbe Bild gesehen haben.
4. Grenzen Sie anhand der `$MFT`-Zeiten und USN-Journal-Datensätze der Cachedateien sowie ihrer Kopien in
   Volumeschattenkopien ein, wann die Miniaturansichten geschrieben wurden.

## Getestete Versionen { #tested-versions }

Die Tests verwenden die öffentlichen Windows-11-Caches des DFIR Artifact Museum und die Windows-Search-Datenbank
desselben Computers (7 Verknüpfungen über die Cache-ID), Caches, die Windows 11 Version 26H2 (Build 26300) auf einer
Labor-VM für eigens für die Tests erstellte Bilder geschrieben hat und deren Cache-IDs Windows über seine API für
Miniaturansichten und die Windows-Search-Eigenschaft gemeldet hat, sowie synthetische Caches aller Formatversionen mit
beschädigten Dateien. Die Testcaches von Windows Vista, 7, 8.1, 10 und 11 aus dissect.thumbcache von fox-it, die
Windows-7-Caches der Greendale-Specimens und die Windows-10-Caches des Museums wurden ebenfalls gelesen und verglichen,
sind aber nicht Teil der Tests. Von Windows 8 geschriebene Caches (Version 30) standen nicht zur Verfügung: Diese
Version folgt dem veröffentlichten Layout. Siehe [Parservalidierung](../resources/validation.md#thumbnail-caches).

## Weitere Informationen { #further-details }

- [Windows-Search-Index](windows-search.md): die Pfade der Dateien, zu denen die Miniaturansichten gehören
- [Papierkorb](recycle-bin.md), [$MFT](mft.md) und [USN-Journal](usn-journal.md): ob diese Dateien noch vorhanden
  sind
- [libwtcdb: Datenbankformat des Miniaturansichten-Caches des Windows-Explorers](https://github.com/libyal/libwtcdb/blob/main/documentation/Windows%20Explorer%20Thumbnail%20Cache%20database%20format.asciidoc)
- [Thumbcache Viewer](https://github.com/thumbcacheviewer/thumbcacheviewer)
- [dissect.thumbcache](https://github.com/fox-it/dissect.thumbcache)
- [Velociraptor Artifact Exchange: Windows.Forensics.ThumbCache](https://github.com/Velocidex/velociraptor-docs/blob/master/content/exchange/artifacts/ThumbCache.yaml)
